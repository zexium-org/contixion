use std::mem::size_of;
use std::num::NonZeroU64;
use std::sync::atomic::{AtomicBool, Ordering};

use bytemuck::{Pod, Zeroable};
use contixion_layout::{ClipRect, LayoutNode, LayoutRect, Paint, Tree};
use contixion_text::Scene;

use crate::num::{u32_f32, usize_u32};
use crate::trace::trace;
use wgpu::util::DeviceExt as _;

mod error;
mod glyphs;
#[cfg(feature = "test")]
mod test_support;

pub use error::RendererError;
use glyphs::{CLIP_CHUNK, GLYPH_CHUNK, SLOT_CHUNK, upload_changed};
pub use glyphs::{GlyphRaw, pack_glyphs};

const TILE: u32 = 16;
const FRAME_STRIDE: usize = 256;
const MIN_LIST_CAPACITY: u32 = 1 << 20;
const LIST_ENTRIES_PER_NODE: u32 = 128;
const WORKGROUP: u32 = 64;
const MAX_GROUPS: u32 = 65535;
/// シェーダの `Cmd` のバイト数 (`array<f32, 4>` 11 個)。
const CMD_SIZE: u64 = 11 * 16;
pub const STAGES: [&str; 9] = [
    "measure",
    "place",
    "clip",
    "emit",
    "bin_count",
    "scan",
    "bin_fill",
    "bin_sort",
    "raster",
];

/// シェーダの `Frame` (uniform)。
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct Frame {
    pub view_w: f32,
    pub view_h: f32,
    pub node_count: u32,
    pub tiles_x: u32,
    pub tiles_y: u32,
    pub list_capacity: u32,
    pub level_start: u32,
    pub level_count: u32,
    pub cmd_count: u32,
    pub glyph_count: u32,
}

struct Pipelines {
    measure: wgpu::ComputePipeline,
    /// 診断用: `CONTIXION_GPU_MEASURE_VARIANT` 設定時のみ measure の代わりに使う。
    measure_diag: Option<wgpu::ComputePipeline>,
    place: wgpu::ComputePipeline,
    clip: wgpu::ComputePipeline,
    emit: wgpu::ComputePipeline,
    emit_glyph: wgpu::ComputePipeline,
    bin_count: wgpu::ComputePipeline,
    scan: wgpu::ComputePipeline,
    bin_fill: wgpu::ComputePipeline,
    bin_sort: wgpu::ComputePipeline,
    raster: wgpu::ComputePipeline,
}

struct Groups {
    measure: Vec<wgpu::BindGroup>,
    place: Vec<wgpu::BindGroup>,
    clip: wgpu::BindGroup,
    emit: wgpu::BindGroup,
    emit_glyph: wgpu::BindGroup,
    bin_count: wgpu::BindGroup,
    scan: wgpu::BindGroup,
    bin_fill: wgpu::BindGroup,
    bin_sort: wgpu::BindGroup,
    raster: wgpu::BindGroup,
}

struct Resources {
    node_count: u32,
    tiles: [u32; 2],
    frames: wgpu::Buffer,
    nodes: wgpu::Buffer,
    paints: wgpu::Buffer,
    order: wgpu::Buffer,
    children: wgpu::Buffer,
    natural: wgpu::Buffer,
    rects: wgpu::Buffer,
    clips: wgpu::Buffer,
    cmds: wgpu::Buffer,
    slots: wgpu::Buffer,
    glyphs: wgpu::Buffer,
    glyph_clips: wgpu::Buffer,
    atlas: wgpu::Texture,
    atlas_view: wgpu::TextureView,
    tile_count: wgpu::Buffer,
    tile_start: wgpu::Buffer,
    tile_list: wgpu::Buffer,
    stats: wgpu::Buffer,
    target: wgpu::Texture,
    target_view: wgpu::TextureView,
}

struct State {
    size: [u32; 2],
    levels: Vec<[u32; 2]>,
    node_count: u32,
    glyph_count: u32,
    atlas_side: u32,
    atlas_revision: Option<u64>,
    glyph_revision: Option<u64>,
    tiles: [u32; 2],
    slots: wgpu::Buffer,
    glyphs: wgpu::Buffer,
    glyph_clips: wgpu::Buffer,
    /// 前回書き込んだ内容。差分書き込みの比較元。
    slot_shadow: Vec<u32>,
    glyph_shadow: Vec<GlyphRaw>,
    clip_shadow: Vec<[f32; 4]>,
    /// `emit_glyph` で命令を展開し直す必要がある。
    glyphs_pending: AtomicBool,
    atlas: wgpu::Texture,
    nodes: wgpu::Buffer,
    paints: wgpu::Buffer,
    order: wgpu::Buffer,
    children: wgpu::Buffer,
    #[cfg(feature = "test")]
    rects: wgpu::Buffer,
    #[cfg(feature = "test")]
    clips: wgpu::Buffer,
    tile_count: wgpu::Buffer,
    stats: wgpu::Buffer,
    target: wgpu::Texture,
    groups: Groups,
}

pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipelines: Pipelines,
    state: Option<State>,
}

fn pipeline(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    entry: &str,
) -> wgpu::ComputePipeline {
    trace!("pipeline: creating {entry}");
    let scopes = crate::trace::DrawScopes::push(device);
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(entry),
        layout: None,
        module,
        entry_point: Some(entry),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    });
    scopes.finish(device, &format!("pipeline {entry}"));
    trace!("pipeline: created {entry}");
    pipeline
}

fn storage(
    device: &wgpu::Device,
    label: &str,
    bytes: u64,
    extra: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: bytes.max(4),
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | extra,
        mapped_at_creation: false,
    })
}

fn texture(
    device: &wgpu::Device,
    label: &str,
    size: [u32; 2],
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

const fn frame_binding(frames: &wgpu::Buffer, slice: u64) -> wgpu::BindingResource<'_> {
    wgpu::BindingResource::Buffer(wgpu::BufferBinding {
        buffer: frames,
        offset: slice * FRAME_STRIDE as u64,
        size: NonZeroU64::new(size_of::<Frame>() as u64),
    })
}

fn group(
    device: &wgpu::Device,
    pipeline: &wgpu::ComputePipeline,
    entries: &[(u32, wgpu::BindingResource<'_>)],
) -> wgpu::BindGroup {
    let entries: Vec<_> = entries
        .iter()
        .map(|(binding, resource)| wgpu::BindGroupEntry {
            binding: *binding,
            resource: resource.clone(),
        })
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    })
}

const fn groups_count(items: u32, per_group: u32) -> u32 {
    items.div_ceil(per_group)
}

/// 全体用 (`level_count` = 0) と各レベル用の `Frame` を `FRAME_STRIDE` 間隔で並べたバイト列。
fn frame_bytes(base: Frame, tree: &Tree) -> Vec<u8> {
    let mut bytes = vec![0u8; FRAME_STRIDE * (tree.levels.len() + 1)];
    let slices = std::iter::once(None).chain(tree.levels.iter().map(Some));
    for (chunk, level) in bytes
        .as_chunks_mut::<FRAME_STRIDE>()
        .0
        .iter_mut()
        .zip(slices)
    {
        let mut f = base;
        if let Some(&[start, count]) = level {
            f.level_start = start;
            f.level_count = count;
        }
        if let Some(dst) = chunk.get_mut(..size_of::<Frame>()) {
            dst.copy_from_slice(bytemuck::bytes_of(&f));
        }
    }
    bytes
}

impl Renderer {
    #[must_use]
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        trace!("renderer: creating shader module");
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("contixion-gpu"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let measure_diag = crate::trace::measure_variant().map(|variant| {
            trace!("renderer: measure variant {variant:?}");
            pipeline(&device, &module, variant.entry())
        });
        let pipelines = Pipelines {
            measure: pipeline(&device, &module, "measure"),
            measure_diag,
            place: pipeline(&device, &module, "place"),
            clip: pipeline(&device, &module, "clip_pass"),
            emit: pipeline(&device, &module, "emit"),
            emit_glyph: pipeline(&device, &module, "emit_glyph"),
            bin_count: pipeline(&device, &module, "bin_count"),
            scan: pipeline(&device, &module, "scan"),
            bin_fill: pipeline(&device, &module, "bin_fill"),
            bin_sort: pipeline(&device, &module, "bin_sort"),
            raster: pipeline(&device, &module, "raster"),
        };
        trace!("renderer: pipelines ready");
        Self {
            device,
            queue,
            pipelines,
            state: None,
        }
    }

    /// ツリーを GPU バッファへ書き込む。ノード数・深さ構成・サイズが変わらなければバッファを再利用する。
    pub fn load(&mut self, tree: &Tree, size: [u32; 2]) {
        self.load_with_text(tree, size, None);
    }

    /// `load` に加えて、グリフとアトラスを書き込む。
    /// グリフは所属ノード (`GlyphInstance::node`) の直後、次のノードの直前に描く。
    /// 同一ノード内の順序は `text.glyphs()` の順。グリフ数・アトラス辺も再利用条件に含む。
    /// アトラスは `Atlas::revision`、グリフは `Scene::glyph_revision` が前回の書き込みと異なるときだけ処理する。
    /// グリフは 1 個 28 B の `GlyphRaw` で転送し、`emit_glyph` パスが 176 B の命令へ展開する。
    /// 前回の書き込みと異なる範囲 (32 グリフ単位) だけを `write_buffer` する。
    pub fn load_with_text(&mut self, tree: &Tree, size: [u32; 2], text: Option<&Scene>) {
        trace!(
            "load: nodes={} size={size:?} glyphs={}",
            tree.nodes.len(),
            text.map_or(0, |t| t.glyphs().len())
        );
        let glyphs = text.map_or(&[][..], |t| t.glyphs());
        let glyph_count = usize_u32(glyphs.len());
        let atlas_side = text.map_or(1, |t| t.atlas().side());
        let reusable = self.state.as_ref().is_some_and(|s| {
            s.size == size
                && s.levels == tree.levels
                && s.node_count as usize == tree.nodes.len()
                && s.glyph_count == glyph_count
                && s.atlas_side == atlas_side
        });
        if !reusable {
            trace!("load: creating state (buffers/textures/bind groups)");
            self.state = Some(self.create_state(tree, size, [glyph_count, atlas_side]));
            trace!("load: state created");
        }
        let Some(s) = self.state.as_mut() else {
            return;
        };
        self.queue
            .write_buffer(&s.nodes, 0, bytemuck::cast_slice(&tree.nodes));
        self.queue
            .write_buffer(&s.paints, 0, bytemuck::cast_slice(&tree.paints));
        self.queue
            .write_buffer(&s.order, 0, bytemuck::cast_slice(&tree.order));
        self.queue
            .write_buffer(&s.children, 0, bytemuck::cast_slice(&tree.children));
        let Some(text) = text else {
            if !reusable {
                let identity: Vec<u32> = (0..s.node_count).collect();
                self.queue
                    .write_buffer(&s.slots, 0, bytemuck::cast_slice(&identity));
            }
            return;
        };
        let glyph_revision = text.glyph_revision();
        if s.glyph_revision != Some(glyph_revision) {
            let pack = pack_glyphs(tree.nodes.len(), glyphs);
            let queue = &self.queue;
            let slots = upload_changed(queue, &s.slots, &mut s.slot_shadow, pack.slots, SLOT_CHUNK);
            let clips = upload_changed(
                queue,
                &s.glyph_clips,
                &mut s.clip_shadow,
                pack.clips,
                CLIP_CHUNK,
            );
            let raw = upload_changed(
                queue,
                &s.glyphs,
                &mut s.glyph_shadow,
                pack.glyphs,
                GLYPH_CHUNK,
            );
            if slots || clips || raw {
                s.glyphs_pending.store(true, Ordering::Release);
            }
            s.glyph_revision = Some(glyph_revision);
        }
        let revision = text.atlas().revision();
        if s.atlas_revision != Some(revision) {
            self.queue.write_texture(
                s.atlas.as_image_copy(),
                text.atlas().pixels(),
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(atlas_side),
                    rows_per_image: Some(atlas_side),
                },
                wgpu::Extent3d {
                    width: atlas_side,
                    height: atlas_side,
                    depth_or_array_layers: 1,
                },
            );
            s.atlas_revision = Some(revision);
        }
    }

    fn create_resources(&self, tree: &Tree, size: [u32; 2], text: [u32; 2]) -> Resources {
        let d = &self.device;
        let n = tree.nodes.len() as u64;
        let node_count = usize_u32(tree.nodes.len());
        let [glyph_count, atlas_side] = text;
        let cmd_count = node_count + glyph_count;
        let tiles = [size[0].div_ceil(TILE), size[1].div_ceil(TILE)];
        let tile_total = u64::from(tiles[0]) * u64::from(tiles[1]);
        let list_capacity = MIN_LIST_CAPACITY.max(cmd_count.saturating_mul(LIST_ENTRIES_PER_NODE));
        let copy_src = wgpu::BufferUsages::COPY_SRC;
        let none = wgpu::BufferUsages::empty();

        let nodes = storage(d, "nodes", n * size_of::<LayoutNode>() as u64, none);
        let paints = storage(d, "paints", n * size_of::<Paint>() as u64, none);
        let order = storage(d, "order", n * 4, none);
        let children = storage(d, "children", n * 4, none);
        let natural = storage(d, "natural", n * 8, none);
        let rects = storage(d, "rects", n * size_of::<LayoutRect>() as u64, copy_src);
        let clips = storage(d, "clips", n * size_of::<ClipRect>() as u64, copy_src);
        let cmds = storage(d, "cmds", u64::from(cmd_count) * CMD_SIZE, none);
        let slots = storage(d, "slots", n * 4, none);
        let glyph_slots = u64::from(glyph_count.max(1));
        let glyphs = storage(
            d,
            "glyphs",
            glyph_slots * size_of::<GlyphRaw>() as u64,
            none,
        );
        let glyph_clips = storage(d, "glyph_clips", glyph_slots * 16, none);
        let atlas = texture(
            d,
            "atlas",
            [atlas_side, atlas_side],
            wgpu::TextureFormat::R8Unorm,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        );
        let atlas_view = atlas.create_view(&wgpu::TextureViewDescriptor::default());
        let tile_count = storage(d, "tile_count", tile_total * 4, copy_src);
        let tile_start = storage(d, "tile_start", tile_total * 4, none);
        let tile_list = storage(d, "tile_list", u64::from(list_capacity) * 4, none);
        let stats = storage(d, "stats", 4, copy_src);
        let target = texture(
            d,
            "target",
            [size[0].max(1), size[1].max(1)],
            wgpu::TextureFormat::Rgba8Unorm,
            wgpu::TextureUsages::STORAGE_BINDING
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
        );
        let target_view = target.create_view(&wgpu::TextureViewDescriptor::default());

        let base = Frame {
            view_w: u32_f32(size[0]),
            view_h: u32_f32(size[1]),
            node_count,
            tiles_x: tiles[0],
            tiles_y: tiles[1],
            list_capacity,
            level_start: 0,
            level_count: 0,
            cmd_count,
            glyph_count,
        };
        let frame_bytes = frame_bytes(base, tree);
        let frames = d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("frames"),
            contents: &frame_bytes,
            usage: wgpu::BufferUsages::UNIFORM,
        });
        Resources {
            node_count,
            tiles,
            frames,
            nodes,
            paints,
            order,
            children,
            natural,
            rects,
            clips,
            cmds,
            slots,
            glyphs,
            glyph_clips,
            atlas,
            atlas_view,
            tile_count,
            tile_start,
            tile_list,
            stats,
            target,
            target_view,
        }
    }

    fn create_level_groups(
        &self,
        resources: &Resources,
        levels: usize,
    ) -> (Vec<wgpu::BindGroup>, Vec<wgpu::BindGroup>) {
        let d = &self.device;
        let Resources {
            frames,
            nodes,
            order,
            children,
            natural,
            rects,
            ..
        } = resources;
        let p = &self.pipelines;
        let level_count = levels as u64;
        let measure_pipeline = p.measure_diag.as_ref().unwrap_or(&p.measure);
        let measure = (0..level_count)
            .map(|l| {
                group(
                    d,
                    measure_pipeline,
                    &[
                        (0, frame_binding(frames, l + 1)),
                        (1, nodes.as_entire_binding()),
                        (3, order.as_entire_binding()),
                        (13, children.as_entire_binding()),
                        (4, natural.as_entire_binding()),
                    ],
                )
            })
            .collect();
        let place = (0..level_count)
            .map(|l| {
                group(
                    d,
                    &p.place,
                    &[
                        (0, frame_binding(frames, l + 1)),
                        (1, nodes.as_entire_binding()),
                        (3, order.as_entire_binding()),
                        (13, children.as_entire_binding()),
                        (4, natural.as_entire_binding()),
                        (5, rects.as_entire_binding()),
                    ],
                )
            })
            .collect();
        (measure, place)
    }

    /// `emit` と `emit_glyph` の束縛。
    fn create_emit_groups(&self, resources: &Resources) -> (wgpu::BindGroup, wgpu::BindGroup) {
        let d = &self.device;
        let Resources {
            frames,
            nodes,
            paints,
            rects,
            clips,
            cmds,
            slots,
            glyphs,
            glyph_clips,
            ..
        } = resources;
        let p = &self.pipelines;
        let emit = group(
            d,
            &p.emit,
            &[
                (0, frame_binding(frames, 0)),
                (1, nodes.as_entire_binding()),
                (2, paints.as_entire_binding()),
                (5, rects.as_entire_binding()),
                (6, clips.as_entire_binding()),
                (7, cmds.as_entire_binding()),
                (16, slots.as_entire_binding()),
            ],
        );
        let emit_glyph = group(
            d,
            &p.emit_glyph,
            &[
                (0, frame_binding(frames, 0)),
                (7, cmds.as_entire_binding()),
                (17, glyphs.as_entire_binding()),
                (18, glyph_clips.as_entire_binding()),
            ],
        );
        (emit, emit_glyph)
    }

    fn create_groups(&self, resources: &Resources, levels: usize) -> Groups {
        let d = &self.device;
        let Resources {
            frames,
            nodes,
            paints,
            rects,
            clips,
            cmds,
            atlas_view,
            tile_count,
            tile_start,
            tile_list,
            stats,
            target_view,
            ..
        } = resources;
        let p = &self.pipelines;
        let (measure, place) = self.create_level_groups(resources, levels);
        let (emit, emit_glyph) = self.create_emit_groups(resources);
        Groups {
            measure,
            place,
            clip: group(
                d,
                &p.clip,
                &[
                    (0, frame_binding(frames, 0)),
                    (1, nodes.as_entire_binding()),
                    (2, paints.as_entire_binding()),
                    (5, rects.as_entire_binding()),
                    (6, clips.as_entire_binding()),
                ],
            ),
            emit,
            emit_glyph,
            bin_count: group(
                d,
                &p.bin_count,
                &[
                    (0, frame_binding(frames, 0)),
                    (7, cmds.as_entire_binding()),
                    (8, tile_count.as_entire_binding()),
                ],
            ),
            scan: group(
                d,
                &p.scan,
                &[
                    (0, frame_binding(frames, 0)),
                    (8, tile_count.as_entire_binding()),
                    (9, tile_start.as_entire_binding()),
                ],
            ),
            bin_fill: group(
                d,
                &p.bin_fill,
                &[
                    (0, frame_binding(frames, 0)),
                    (7, cmds.as_entire_binding()),
                    (8, tile_count.as_entire_binding()),
                    (9, tile_start.as_entire_binding()),
                    (10, tile_list.as_entire_binding()),
                    (11, stats.as_entire_binding()),
                ],
            ),
            bin_sort: group(
                d,
                &p.bin_sort,
                &[
                    (0, frame_binding(frames, 0)),
                    (8, tile_count.as_entire_binding()),
                    (9, tile_start.as_entire_binding()),
                    (10, tile_list.as_entire_binding()),
                ],
            ),
            raster: group(
                d,
                &p.raster,
                &[
                    (0, frame_binding(frames, 0)),
                    (7, cmds.as_entire_binding()),
                    (8, tile_count.as_entire_binding()),
                    (9, tile_start.as_entire_binding()),
                    (10, tile_list.as_entire_binding()),
                    (12, wgpu::BindingResource::TextureView(target_view)),
                    (14, wgpu::BindingResource::TextureView(atlas_view)),
                ],
            ),
        }
    }

    fn create_state(&self, tree: &Tree, size: [u32; 2], text: [u32; 2]) -> State {
        let [glyph_count, atlas_side] = text;
        let resources = self.create_resources(tree, size, text);
        let groups = self.create_groups(&resources, tree.levels.len());
        let Resources {
            node_count,
            tiles,
            slots,
            glyphs,
            glyph_clips,
            atlas,
            nodes,
            paints,
            order,
            children,
            #[cfg(feature = "test")]
            rects,
            #[cfg(feature = "test")]
            clips,
            tile_count,
            stats,
            target,
            ..
        } = resources;
        State {
            size,
            levels: tree.levels.clone(),
            node_count,
            glyph_count,
            atlas_side,
            atlas_revision: None,
            glyph_revision: None,
            tiles,
            slots,
            glyphs,
            glyph_clips,
            slot_shadow: Vec::new(),
            glyph_shadow: Vec::new(),
            clip_shadow: Vec::new(),
            glyphs_pending: AtomicBool::new(false),
            atlas,
            nodes,
            paints,
            order,
            children,
            #[cfg(feature = "test")]
            rects,
            #[cfg(feature = "test")]
            clips,
            tile_count,
            stats,
            target,
            groups,
        }
    }

    /// 1 フレーム分のパスを発行する。発行した提出の待機が不可能なバックエンドでは `None` を返す。
    /// 前回の `draw` 以降にグリフが書き換わっていれば、先頭で `emit_glyph` パスが命令を展開する。
    ///
    /// # Errors
    ///
    /// `load` 済みでない場合 `RendererError::NotLoaded`、未知のパス名の場合
    /// `RendererError::UnknownStage` を返す。
    pub fn draw(&self) -> Result<Option<wgpu::SubmissionIndex>, RendererError> {
        let s = self.loaded()?;
        let stages = match crate::trace::stage_limit() {
            Some(limit) => {
                trace!(
                    "draw: stage limit {limit}/{} stages={:?}",
                    STAGES.len(),
                    &STAGES[..limit]
                );
                &STAGES[..limit]
            }
            None => &STAGES[..],
        };
        trace!("draw: encoding");
        let scopes = crate::trace::DrawScopes::push(&self.device);
        let commands = self.encode_frame(s, stages)?;
        trace!("draw: submitting");
        let index = self.queue.submit([commands]);
        trace!("draw: submitted");
        scopes.finish(&self.device, "draw");
        Ok(index)
    }

    /// `stages` を順に発行するコマンドを作る。展開待ちのグリフがあれば先頭に `emit_glyph` を置き、
    /// 成功したときだけ展開待ちを解除する。
    fn encode_frame(
        &self,
        s: &State,
        stages: &[&str],
    ) -> Result<wgpu::CommandBuffer, RendererError> {
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let mode = crate::trace::measure_mode();
        trace!("encode_frame: measure mode {mode:?}");
        if mode != Some(crate::trace::MeasureMode::NoClear) {
            encoder.clear_buffer(&s.tile_count, 0, None);
            encoder.clear_buffer(&s.stats, 0, None);
        }
        if mode == Some(crate::trace::MeasureMode::SplitPass) {
            // 診断用: 段ごとに compute pass を分ける。
            if s.glyphs_pending.load(Ordering::Acquire) {
                let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
                self.encode_glyph_expansion(&mut pass, s);
            }
            for stage in stages {
                if *stage == "measure" {
                    for (level, bind_group) in s.levels.iter().zip(&s.groups.measure).rev() {
                        let mut pass =
                            encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
                        pass.set_pipeline(self.measure_pipeline());
                        pass.set_bind_group(0, bind_group, &[]);
                        pass.dispatch_workgroups(
                            level[1].min(MAX_GROUPS),
                            level[1].div_ceil(MAX_GROUPS),
                            1,
                        );
                    }
                } else {
                    let mut pass =
                        encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
                    self.encode_stage(&mut pass, s, stage)?;
                }
            }
        } else {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
            if s.glyphs_pending.load(Ordering::Acquire) {
                self.encode_glyph_expansion(&mut pass, s);
            }
            for stage in stages {
                self.encode_stage(&mut pass, s, stage)?;
            }
        }
        s.glyphs_pending.store(false, Ordering::Release);
        Ok(encoder.finish())
    }

    /// 診断 variant が設定されていればそちら、なければ通常の measure。
    fn measure_pipeline(&self) -> &wgpu::ComputePipeline {
        self.pipelines
            .measure_diag
            .as_ref()
            .unwrap_or(&self.pipelines.measure)
    }

    fn encode_glyph_expansion(&self, pass: &mut wgpu::ComputePass<'_>, state: &State) {
        if state.glyph_count == 0 {
            return;
        }
        let groups = groups_count(state.glyph_count, WORKGROUP);
        pass.set_pipeline(&self.pipelines.emit_glyph);
        pass.set_bind_group(0, &state.groups.emit_glyph, &[]);
        pass.dispatch_workgroups(groups.min(MAX_GROUPS), groups.div_ceil(MAX_GROUPS), 1);
    }

    fn loaded(&self) -> Result<&State, RendererError> {
        self.state.as_ref().ok_or(RendererError::NotLoaded)
    }

    fn encode_stage(
        &self,
        pass: &mut wgpu::ComputePass<'_>,
        state: &State,
        pass_name: &str,
    ) -> Result<(), RendererError> {
        let pipelines = &self.pipelines;
        let per_node = groups_count(state.node_count, WORKGROUP);
        let tile_total = state.tiles[0] * state.tiles[1];
        let (selected, bind_group, count_x, count_y) = match pass_name {
            "measure" => {
                let mode = crate::trace::measure_mode();
                let levels: Vec<_> = state.levels.iter().zip(&state.groups.measure).collect();
                let selected: Vec<_> = match mode {
                    Some(crate::trace::MeasureMode::Deepest) => levels.last().into_iter().collect(),
                    Some(crate::trace::MeasureMode::Root) => levels.first().into_iter().collect(),
                    _ => levels.iter().rev().collect(),
                };
                for (level, bind_group) in selected {
                    pass.set_pipeline(self.measure_pipeline());
                    pass.set_bind_group(0, *bind_group, &[]);
                    if mode != Some(crate::trace::MeasureMode::NoDispatch) {
                        pass.dispatch_workgroups(
                            level[1].min(MAX_GROUPS),
                            level[1].div_ceil(MAX_GROUPS),
                            1,
                        );
                    }
                }
                return Ok(());
            }
            "place" => {
                for (level, bind_group) in state.levels.iter().zip(&state.groups.place) {
                    pass.set_pipeline(&pipelines.place);
                    pass.set_bind_group(0, bind_group, &[]);
                    pass.dispatch_workgroups(
                        level[1].min(MAX_GROUPS),
                        level[1].div_ceil(MAX_GROUPS),
                        1,
                    );
                }
                return Ok(());
            }
            "clip" => (&pipelines.clip, &state.groups.clip, per_node, 1),
            "emit" => (&pipelines.emit, &state.groups.emit, per_node, 1),
            "bin_count" => (
                &pipelines.bin_count,
                &state.groups.bin_count,
                (state.node_count + state.glyph_count).min(MAX_GROUPS),
                (state.node_count + state.glyph_count).div_ceil(MAX_GROUPS),
            ),
            "scan" => (&pipelines.scan, &state.groups.scan, 1, 1),
            "bin_fill" => (
                &pipelines.bin_fill,
                &state.groups.bin_fill,
                (state.node_count + state.glyph_count).min(MAX_GROUPS),
                (state.node_count + state.glyph_count).div_ceil(MAX_GROUPS),
            ),
            "bin_sort" => (
                &pipelines.bin_sort,
                &state.groups.bin_sort,
                groups_count(tile_total, WORKGROUP),
                1,
            ),
            "raster" => (
                &pipelines.raster,
                &state.groups.raster,
                state.tiles[0],
                state.tiles[1],
            ),
            unknown => return Err(RendererError::UnknownStage(unknown.to_string())),
        };
        pass.set_pipeline(selected);
        pass.set_bind_group(0, bind_group, &[]);
        pass.dispatch_workgroups(count_x, count_y, 1);
        Ok(())
    }

    /// 描画結果のテクスチャ (`Rgba8Unorm`)。`load` 前は `None`。
    #[must_use]
    pub fn target_view(&self) -> Option<wgpu::TextureView> {
        self.state.as_ref().map(|s| {
            s.target
                .create_view(&wgpu::TextureViewDescriptor::default())
        })
    }
}
