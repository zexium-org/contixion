//! feature `test`: tests と benches 用の同期実行と読み戻し。

use std::mem::size_of;
use std::time::Duration;

use contixion_layout::{ClipRect, Layout, LayoutRect};
use ngpu::api::{
    Access, BufferDesc, BufferFlags, BufferKind, ComputePipelineDesc, ResourceAccess, ResourceUse,
    ShaderDesc,
};

use super::{Renderer, RendererError, STAGES};
use crate::trace::trace;

impl Renderer {
    /// 先頭 `count` 個のパスだけを発行して完了まで待つ。診断用。
    /// 連続した `count` の所要時間の差が、追加したパスの増分になる。
    ///
    /// # Errors
    ///
    /// `load` 済みでない場合 `RendererError::NotLoaded`、`count` が `STAGES.len()` を超える場合
    /// `RendererError::StageCount`、未知のパス名の場合 `RendererError::UnknownStage`、
    /// 提出・待機に失敗した場合 `RendererError::Ngpu` を返す。
    pub fn draw_prefix_and_wait(&self, count: usize) -> Result<(), RendererError> {
        let s = self.loaded()?;
        let stages = STAGES
            .get(..count)
            .ok_or(RendererError::StageCount { count })?;
        trace!("draw_prefix_and_wait: count={count}");
        let commands = self.encode_frame(s, stages)?;
        let index = self.queue.submit([commands])?;
        trace!("draw_prefix_and_wait: submitted, waiting");
        self.queue.wait_timeout(index, Duration::from_secs(30))?;
        trace!("draw_prefix_and_wait: wait done");
        Ok(())
    }

    /// # Errors
    ///
    /// 待機に失敗すると `RendererError::Ngpu` を返す。
    pub fn wait(&self) -> Result<(), RendererError> {
        trace!("wait: waiting for idle");
        self.queue
            .wait_until_idle_timeout(Duration::from_secs(30))?;
        trace!("wait: done");
        Ok(())
    }

    /// `draw` を発行し完了まで待つ。
    ///
    /// # Errors
    ///
    /// `load` 済みでない場合、または提出・待機に失敗した場合 `RendererError` を返す。
    pub fn draw_and_wait(&self) -> Result<(), RendererError> {
        let index = self.draw()?;
        self.queue.wait_timeout(index, Duration::from_secs(30))?;
        Ok(())
    }

    /// `layout` と `clip` パスの出力を読み戻す。
    ///
    /// # Errors
    ///
    /// `load` 済みでない場合、またはバッファの読み戻しに失敗した場合 `RendererError` を返す。
    pub fn read_layout(&self) -> Result<Layout, RendererError> {
        let s = self.loaded()?;
        let n = u64::from(s.node_count);
        let mut rects = vec![0u8; (n * size_of::<LayoutRect>() as u64) as usize];
        let mut clips = vec![0u8; (n * size_of::<ClipRect>() as u64) as usize];
        self.queue.read_buffer(&s.rects, 0, &mut rects)?;
        self.queue.read_buffer(&s.clips, 0, &mut clips)?;
        Ok(Layout {
            rects: bytemuck::pod_collect_to_vec(&rects),
            clips: bytemuck::pod_collect_to_vec(&clips),
        })
    }

    /// タイル別リストの容量超過で捨てた命令数。0 でなければ描画結果は欠落している。
    ///
    /// # Errors
    ///
    /// `load` 済みでない場合、またはバッファの読み戻しに失敗した場合 `RendererError` を返す。
    pub fn dropped_tile_entries(&self) -> Result<u32, RendererError> {
        let s = self.loaded()?;
        let mut bytes = [0u8; 4];
        self.queue.read_buffer(&s.stats, 0, &mut bytes)?;
        Ok(u32::from_le_bytes(bytes))
    }

    /// 描画結果 (RGBA8, premultiplied, 行詰め)。
    ///
    /// # Errors
    ///
    /// `load` 済みでない場合、または読み戻しに失敗した場合 `RendererError` を返す。
    pub fn read_pixels(&self) -> Result<Vec<u8>, RendererError> {
        let s = self.loaded()?;
        let [w, h] = s.size;
        let bytes = u64::from(w) * u64::from(h) * 4;
        let staging = self.device.create_buffer(&BufferDesc {
            label: Some("pixels"),
            size: bytes.max(4),
            kind: BufferKind::Scattered,
            element_stride: Some(4),
            flags: BufferFlags::COPY_SRC,
        })?;
        let shader = self.device.create_shader(&ShaderDesc {
            label: Some("readback"),
            source: include_str!("../shader/readback.slang"),
            gpu_types: &[],
        })?;
        let pipeline = self.device.create_compute_pipeline(&ComputePipelineDesc {
            label: Some("readback"),
            shader: &shader,
        })?;
        let source_id = s
            .target
            .bindless_id(ResourceAccess::Read, 0)
            .ok_or(RendererError::MissingBindlessId("target"))?;
        let output_id = staging
            .bindless_id(ResourceAccess::Write)
            .ok_or(RendererError::MissingBindlessId("staging"))?;
        let mut encoder = self.device.create_command_encoder(Some("read_pixels"));
        {
            let mut pass = encoder.begin_compute_pass(Some("read_pixels"));
            pass.set_pipeline(&pipeline);
            pass.set_bindings(&[source_id, output_id], &[w, h]);
            pass.declare_uses(&[
                ResourceUse::texture(&s.target, Access::READ | Access::SAMPLED),
                ResourceUse::buffer(&staging, Access::WRITE),
            ]);
            pass.dispatch_workgroups(w.div_ceil(16), h.div_ceil(16), 1);
        }
        let index = self.queue.submit([encoder.finish()?])?;
        self.queue.wait_timeout(index, Duration::from_secs(30))?;
        let mut out = vec![0u8; bytes as usize];
        self.queue.read_buffer(&staging, 0, &mut out)?;
        Ok(out)
    }

    /// 診断用スナップショット: 先頭数件の natural/rects/clips/cmds と
    /// tile_count/tile_start/stats を 1 行に整形する。段ごとの prefix 実行と
    /// 組み合わせ、どの段で値が壊れるかを CI ログから特定するためのもの。
    ///
    /// # Errors
    ///
    /// `load` 済みでない場合、またはバッファの読み戻しに失敗した場合 `RendererError` を返す。
    pub fn diag_snapshot(&self) -> Result<String, RendererError> {
        let s = self.loaded()?;
        let n = u64::from(s.node_count);
        let read = |buffer: &ngpu::api::Buffer, bytes: u64| -> Result<Vec<u8>, RendererError> {
            let mut out = vec![0u8; bytes as usize];
            self.queue.read_buffer(buffer, 0, &mut out)?;
            Ok(out)
        };
        let natural: Vec<f32> = bytemuck::pod_collect_to_vec(&read(&s.natural, n * 8)?);
        let layout = self.read_layout()?;
        let cmds: Vec<f32> = bytemuck::pod_collect_to_vec(&read(
            &s.cmds,
            u64::from(s.node_count + s.glyph_count) * 176,
        )?);
        let tiles = u64::from(s.tiles[0]) * u64::from(s.tiles[1]);
        let tile_count: Vec<u32> = bytemuck::pod_collect_to_vec(&read(&s.tile_count, tiles * 4)?);
        let tile_start: Vec<u32> = bytemuck::pod_collect_to_vec(&read(&s.tile_start, tiles * 4)?);
        let head =
            |v: &[f32], count: usize| -> Vec<f32> { v.iter().take(count).copied().collect() };
        Ok(format!(
            "natural={:?} rects={:?} clips={:?} cmd0.bounds={:?} cmd0.rect={:?} \
             cmd1.bounds={:?} cmd1.rect={:?} tile_count[..8]={:?} tile_count_sum={} \
             tile_start[..8]={:?} dropped={}",
            head(&natural, 8),
            &layout.rects[..layout.rects.len().min(4)],
            &layout.clips[..layout.clips.len().min(4)],
            head(&cmds, 4),
            head(cmds.get(4..).unwrap_or_default(), 4),
            head(cmds.get(44..).unwrap_or_default(), 4),
            head(cmds.get(48..).unwrap_or_default(), 4),
            &tile_count[..tile_count.len().min(8)],
            tile_count.iter().sum::<u32>(),
            &tile_start[..tile_start.len().min(8)],
            self.dropped_tile_entries()?,
        ))
    }
}
