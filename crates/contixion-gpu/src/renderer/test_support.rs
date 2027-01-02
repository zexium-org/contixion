use std::mem::size_of;
use std::time::Duration;

use contixion_layout::{ClipRect, Layout, LayoutRect};
use std::num::{NonZeroU32, NonZeroU64};

use ngpu::api::device::SlotPolicy;
use ngpu::api::encoder::{
    BufferUse, CommandEncoderDesc, ComputePassDesc, PushWords, ResourceUse, TextureUse,
    WorkgroupCount,
};
use ngpu::api::pipeline::ComputePipelineDesc;
use ngpu::api::resource::{
    BufferDesc, BufferUsage, MemoryPlacement, ResourceAccess, ScatteredKind,
};
use ngpu::api::shader::{ComputeStage, ShaderDesc};

use super::{Buffer, ComputePipeline, Renderer, RendererError, STAGES};
use crate::trace::trace;

impl<'d> Renderer<'d> {
    /// Runs only the first `count` passes, for diagnosing per-pass cost.
    pub fn draw_prefix_and_wait(&self, count: usize) -> Result<(), RendererError> {
        let s = self.loaded()?;
        let stages = STAGES
            .get(..count)
            .ok_or(RendererError::StageCount { count })?;
        trace!("draw_prefix_and_wait: count={count}");
        let (commands, pending) = self.encode_frame(s, stages)?;
        let index = match self.queue.submit([commands]) {
            Ok(index) => index,
            Err(error) => {
                self.pending_uploads.borrow_mut().extend(pending);
                return Err(error.into());
            }
        };
        trace!("draw_prefix_and_wait: submitted, waiting");
        self.queue.wait_timeout(index, Duration::from_secs(30))?;
        trace!("draw_prefix_and_wait: wait done");
        Ok(())
    }

    pub fn wait(&self) -> Result<(), RendererError> {
        trace!("wait: waiting for idle");
        self.queue
            .wait_until_idle_timeout(Duration::from_secs(30))?;
        trace!("wait: done");
        Ok(())
    }

    pub fn draw_and_wait(&self) -> Result<(), RendererError> {
        let index = self.draw()?;
        self.queue.wait_timeout(index, Duration::from_secs(30))?;
        Ok(())
    }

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

    /// Number of commands dropped due to tile list overflow; non-zero means incomplete output.
    pub fn dropped_tile_entries(&self) -> Result<u32, RendererError> {
        let s = self.loaded()?;
        let mut bytes = [0u8; 4];
        self.queue.read_buffer(&s.stats, 0, &mut bytes)?;
        Ok(u32::from_le_bytes(bytes))
    }

    /// RGBA8, premultiplied, tightly packed.
    pub fn read_pixels(&self) -> Result<Vec<u8>, RendererError> {
        let s = self.loaded()?;
        let [w, h] = s.size;
        let bytes = u64::from(w) * u64::from(h) * 4;
        let staging = self
            .device
            .create_buffer(
                SlotPolicy::Wait,
                &BufferDesc {
                    label: Some("pixels"),
                    size: NonZeroU64::new(bytes.max(4)).unwrap_or(NonZeroU64::MIN),
                    kind: ScatteredKind {
                        element_stride: NonZeroU32::new(4),
                        placement: MemoryPlacement::DeviceLocal,
                    },
                    usage: BufferUsage::COPY_SRC,
                },
            )?
            .erase_kind();
        let shader = self.device.create_shader_as::<ComputeStage>(&ShaderDesc {
            label: Some("readback"),
            source: include_str!("../shader/readback.slang"),
            gpu_types: &[],
        })?;
        let pipeline: ComputePipeline<'d> = self.device.create_compute_pipeline(
            (),
            None,
            &ComputePipelineDesc {
                label: Some("readback"),
                shader: &shader,
            },
        )?;
        let source_id = s
            .target
            .bindless_id(ResourceAccess::Read, 0)
            .ok_or(RendererError::MissingBindlessId("target"))?;
        let output_id = staging
            .bindless_id(ResourceAccess::Write)
            .ok_or(RendererError::MissingBindlessId("staging"))?;
        let groups = |count: u32| {
            WorkgroupCount::from_u32(count).ok_or(RendererError::WorkgroupCount { count })
        };
        let (x, y) = (groups(w.div_ceil(16))?, groups(h.div_ceil(16))?);
        let mut encoder = self.device.create_command_encoder(&CommandEncoderDesc {
            label: Some("read_pixels"),
        });
        {
            let pass = encoder.begin_compute_pass(&ComputePassDesc {
                label: Some("read_pixels"),
            });
            let mut pass = pass.set_pipeline(&pipeline);
            pass.set_bindings(&[source_id, output_id], PushWords::new([w, h]));
            pass.declare_uses(&[
                ResourceUse::texture(&s.target, TextureUse::COMPUTE_SAMPLED_READ),
                ResourceUse::buffer(&staging, BufferUse::COMPUTE_STORAGE_WRITE),
            ]);
            pass.dispatch_workgroups(x, y, WorkgroupCount::ONE);
        }
        let index = self.queue.submit([encoder.finish()?])?;
        self.queue.wait_timeout(index, Duration::from_secs(30))?;
        let mut out = vec![0u8; bytes as usize];
        self.queue.read_buffer(&staging, 0, &mut out)?;
        Ok(out)
    }

    /// One-line dump of intermediate buffers, to locate from CI logs which stage corrupts values.
    pub fn diag_snapshot(&self) -> Result<String, RendererError> {
        let s = self.loaded()?;
        let n = u64::from(s.node_count);
        let read = |buffer: &Buffer<'d>, bytes: u64| -> Result<Vec<u8>, RendererError> {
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
