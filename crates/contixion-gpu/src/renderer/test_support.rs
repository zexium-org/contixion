//! feature `test`: tests と benches 用の同期実行と読み戻し。

use std::mem::size_of;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use contixion_layout::{ClipRect, Layout, LayoutRect};

use super::{Renderer, RendererError, STAGES};
use crate::trace::trace;

/// マップ完了を待つ上限。
const MAP_TIMEOUT: Duration = Duration::from_secs(10);
/// 1 回の再ポーリングごとに受信を待つ時間。
const MAP_POLL_INTERVAL: Duration = Duration::from_millis(1);

impl Renderer {
    /// 先頭 `count` 個のパスだけを発行して完了まで待つ。診断用。
    /// 連続した `count` の所要時間の差が、追加したパスの増分になる。
    ///
    /// # Errors
    ///
    /// `load` 済みでない場合 `RendererError::NotLoaded`、`count` が `STAGES.len()` を超える場合
    /// `RendererError::StageCount`、未知のパス名の場合 `RendererError::UnknownStage`、
    /// デバイスのポーリングに失敗した場合 `RendererError::Poll` を返す。
    pub fn draw_prefix_and_wait(&self, count: usize) -> Result<(), RendererError> {
        let s = self.loaded()?;
        let stages = STAGES
            .get(..count)
            .ok_or(RendererError::StageCount { count })?;
        trace!("draw_prefix_and_wait: count={count}");
        let scopes = crate::trace::DrawScopes::push(&self.device);
        let commands = self.encode_frame(s, stages)?;
        self.queue.submit([commands]);
        trace!("draw_prefix_and_wait: submitted, waiting");
        let result = self.wait();
        trace!("draw_prefix_and_wait: wait done");
        scopes.finish(&self.device, "draw_prefix_and_wait");
        result
    }

    /// # Errors
    ///
    /// デバイスのポーリングに失敗すると `RendererError::Poll` を返す。
    pub fn wait(&self) -> Result<(), RendererError> {
        trace!("wait: polling device");
        self.device.poll(wgpu::PollType::wait_indefinitely())?;
        trace!("wait: done");
        Ok(())
    }

    /// `draw` を発行し完了まで待つ。
    ///
    /// # Errors
    ///
    /// `load` 済みでない場合、またはデバイスのポーリングに失敗した場合 `RendererError` を返す。
    pub fn draw_and_wait(&self) -> Result<(), RendererError> {
        let _submission = self.draw()?;
        self.wait()
    }

    /// コールバックは結果を受信側へ送る。デバイスを共有する別スレッドが先に待機を終えると、
    /// 1 回の `wait` ではコールバックが届かないため、届くまで `MAP_TIMEOUT` を上限に再ポーリングする。
    fn map_for_read(&self, staging: &wgpu::Buffer) -> Result<(), RendererError> {
        let (sender, receiver) = std::sync::mpsc::channel();
        staging
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                sender.send(result).unwrap_or_default();
            });
        let deadline = Instant::now() + MAP_TIMEOUT;
        loop {
            self.wait()?;
            match receiver.recv_timeout(MAP_POLL_INTERVAL) {
                Ok(result) => return Ok(result?),
                Err(RecvTimeoutError::Timeout) if Instant::now() < deadline => {}
                Err(_) => return Err(RendererError::MapIncomplete),
            }
        }
    }

    fn read_buffer(&self, source: &wgpu::Buffer, bytes: u64) -> Result<Vec<u8>, RendererError> {
        let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: bytes.max(4),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        encoder.copy_buffer_to_buffer(source, 0, &staging, 0, Some(bytes.max(4)));
        trace!("read_buffer: submitting copy of {bytes} bytes");
        self.queue.submit([encoder.finish()]);
        self.map_for_read(&staging)?;
        trace!("read_buffer: mapped");
        let data = staging.slice(..).get_mapped_range()?.to_vec();
        staging.unmap();
        Ok(data)
    }

    /// `layout` と `clip` パスの出力を読み戻す。
    ///
    /// # Errors
    ///
    /// `load` 済みでない場合、またはバッファの読み戻しに失敗した場合 `RendererError` を返す。
    pub fn read_layout(&self) -> Result<Layout, RendererError> {
        let s = self.loaded()?;
        let n = u64::from(s.node_count);
        let rects = self.read_buffer(&s.rects, n * size_of::<LayoutRect>() as u64)?;
        let clips = self.read_buffer(&s.clips, n * size_of::<ClipRect>() as u64)?;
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
        let bytes = self.read_buffer(&s.stats, 4)?;
        Ok(bytes.get(..4).map_or(0, bytemuck::pod_read_unaligned))
    }

    /// 描画結果 (RGBA8, premultiplied, 行詰め)。
    ///
    /// # Errors
    ///
    /// `load` 済みでない場合、またはバッファの読み戻しに失敗した場合 `RendererError` を返す。
    pub fn read_pixels(&self) -> Result<Vec<u8>, RendererError> {
        let s = self.loaded()?;
        let [w, h] = s.size;
        let padded = (w * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("pixels"),
            size: u64::from(padded) * u64::from(h),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        encoder.copy_texture_to_buffer(
            s.target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        trace!("read_pixels: submitting copy {w}x{h}");
        self.queue.submit([encoder.finish()]);
        self.map_for_read(&staging)?;
        trace!("read_pixels: mapped");
        let mapped = staging.slice(..).get_mapped_range()?;
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for row in mapped.chunks(padded as usize).take(h as usize) {
            out.extend_from_slice(row.get(..(w * 4) as usize).unwrap_or_default());
        }
        drop(mapped);
        staging.unmap();
        Ok(out)
    }
}
