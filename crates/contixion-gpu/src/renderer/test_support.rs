//! feature `test`: tests と benches 用の同期実行と読み戻し。

use std::mem::size_of;

use contixion_layout::{ClipRect, Layout, LayoutRect};

use super::{Renderer, STAGES};

impl Renderer {
    /// 先頭 `count` 個のパスだけを発行して完了まで待つ。診断用。
    /// 連続した `count` の所要時間の差が、追加したパスの増分になる。
    ///
    /// # Panics
    ///
    /// `load` 済みでない場合、または `count` が `STAGES.len()` を超える場合 panic する。
    pub fn draw_prefix_and_wait(&self, count: usize) {
        let s = self
            .state
            .as_ref()
            .expect("load must be called before draw_prefix_and_wait");
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        encoder.clear_buffer(&s.tile_count, 0, None);
        encoder.clear_buffer(&s.stats, 0, None);
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
            for stage in &STAGES[..count] {
                self.encode_stage(&mut pass, s, stage);
            }
        }
        self.queue.submit([encoder.finish()]);
        self.wait();
    }

    /// # Panics
    ///
    /// デバイスのポーリングに失敗すると panic する。
    pub fn wait(&self) {
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("device poll failed");
    }

    /// `draw` を発行し完了まで待つ。
    pub fn draw_and_wait(&self) {
        let _submission = self.draw();
        self.wait();
    }

    fn read_buffer(&self, source: &wgpu::Buffer, bytes: u64) -> Vec<u8> {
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
        self.queue.submit([encoder.finish()]);
        staging
            .slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.expect("map failed"));
        self.wait();
        let data = staging
            .slice(..)
            .get_mapped_range()
            .expect("mapped range")
            .to_vec();
        staging.unmap();
        data
    }

    /// `layout` と `clip` パスの出力を読み戻す。
    ///
    /// # Panics
    ///
    /// `load` 済みでない場合 panic する。
    #[must_use]
    pub fn read_layout(&self) -> Layout {
        let s = self
            .state
            .as_ref()
            .expect("load must be called before read_layout");
        let n = u64::from(s.node_count);
        let rects = self.read_buffer(&s.rects, n * size_of::<LayoutRect>() as u64);
        let clips = self.read_buffer(&s.clips, n * size_of::<ClipRect>() as u64);
        Layout {
            rects: bytemuck::pod_collect_to_vec(&rects),
            clips: bytemuck::pod_collect_to_vec(&clips),
        }
    }

    /// タイル別リストの容量超過で捨てた命令数。0 でなければ描画結果は欠落している。
    ///
    /// # Panics
    ///
    /// `load` 済みでない場合 panic する。
    #[must_use]
    pub fn dropped_tile_entries(&self) -> u32 {
        let s = self
            .state
            .as_ref()
            .expect("load must be called before dropped_tile_entries");
        let bytes = self.read_buffer(&s.stats, 4);
        bytemuck::pod_read_unaligned(&bytes[..4])
    }

    /// 描画結果 (RGBA8, premultiplied, 行詰め)。
    ///
    /// # Panics
    ///
    /// `load` 済みでない場合、またはバッファのマップに失敗した場合 panic する。
    #[must_use]
    pub fn read_pixels(&self) -> Vec<u8> {
        let s = self
            .state
            .as_ref()
            .expect("load must be called before read_pixels");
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
        self.queue.submit([encoder.finish()]);
        staging
            .slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.expect("map failed"));
        self.wait();
        let mapped = staging.slice(..).get_mapped_range().expect("mapped range");
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for row in mapped.chunks(padded as usize).take(h as usize) {
            out.extend_from_slice(&row[..(w * 4) as usize]);
        }
        drop(mapped);
        staging.unmap();
        out
    }
}
