use std::mem::size_of;
use std::num::NonZeroU64;

use bytemuck::{Pod, Zeroable};
use contixion_layout::{ClipRect, Layout, LayoutNode, LayoutRect, Paint, Tree};
use contixion_text::{GlyphInstance, Scene};

use crate::num::{u32_f32, usize_u32};
use wgpu::util::DeviceExt as _;

const TILE: u32 = 16;
const FRAME_STRIDE: usize = 256;
const MIN_LIST_CAPACITY: u32 = 1 << 20;
const LIST_ENTRIES_PER_NODE: u32 = 128;
const WORKGROUP: u32 = 64;
const MAX_GROUPS: u32 = 65535;
const KIND_ATLAS: f32 = 1.0;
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
}

/// シェーダの `Cmd`。`emit` パスの出力。
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct DrawCmd {
    pub bounds: [f32; 4],
    pub rect: [f32; 4],
    pub clip: [f32; 4],
    pub border: [f32; 4],
    pub radius: [f32; 4],
    pub fill: [f32; 4],
    pub fill_end: [f32; 4],
    pub border_color: [f32; 4],
    pub shadow_color: [f32; 4],
    pub shadow: [f32; 4],
    pub gradient: [f32; 4],
}

struct Pipelines {
    measure: wgpu::ComputePipeline,
    place: wgpu::ComputePipeline,
    clip: wgpu::ComputePipeline,
    emit: wgpu::ComputePipeline,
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
    cmds: wgpu::Buffer,
    slots: wgpu::Buffer,
    atlas: wgpu::Texture,
    nodes: wgpu::Buffer,
    paints: wgpu::Buffer,
    order: wgpu::Buffer,
    children: wgpu::Buffer,
    rects: wgpu::Buffer,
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
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(entry),
        layout: None,
        module,
        entry_point: Some(entry),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    })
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

const fn glyph_cmd(g: &GlyphInstance) -> DrawCmd {
    let bounds = [
        g.quad[0].max(g.clip[0]),
        g.quad[1].max(g.clip[1]),
        g.quad[2].min(g.clip[2]),
        g.quad[3].min(g.clip[3]),
    ];
    DrawCmd {
        bounds,
        rect: g.quad,
        clip: g.clip,
        border: [u32_f32(g.atlas[0]), u32_f32(g.atlas[1]), 0.0, 0.0],
        radius: [0.0; 4],
        fill: g.color,
        fill_end: g.color,
        border_color: [0.0; 4],
        shadow_color: [0.0; 4],
        shadow: [0.0; 4],
        gradient: [0.0, 0.0, 0.0, KIND_ATLAS],
    }
}

/// 命令配列の配置。ノード `i` の命令は `slots[i]`、その直後に所属グリフが続く。
/// 戻り値は (`slots`, ノードの穴を零で埋めたグリフ命令配列)。
///
/// # Panics
///
/// グリフの所属ノードが `node_count` 以上のとき panic する。
#[must_use]
pub fn interleave(node_count: usize, glyphs: &[GlyphInstance]) -> (Vec<u32>, Vec<DrawCmd>) {
    let mut counts = vec![0u32; node_count];
    for g in glyphs {
        let owner = g.node as usize;
        assert!(owner < node_count, "glyph node {owner} out of range");
        counts[owner] += 1;
    }
    let mut slots = Vec::with_capacity(node_count);
    let mut before = 0u32;
    for (i, c) in counts.iter().enumerate() {
        slots.push(usize_u32(i) + before);
        before += c;
    }
    let mut next: Vec<u32> = slots.iter().map(|s| s + 1).collect();
    let mut cmds = vec![DrawCmd::zeroed(); node_count + glyphs.len()];
    for g in glyphs {
        let at = &mut next[g.node as usize];
        cmds[*at as usize] = glyph_cmd(g);
        *at += 1;
    }
    (slots, cmds)
}

impl Renderer {
    #[must_use]
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("contixion-gpu"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let pipelines = Pipelines {
            measure: pipeline(&device, &module, "measure"),
            place: pipeline(&device, &module, "place"),
            clip: pipeline(&device, &module, "clip_pass"),
            emit: pipeline(&device, &module, "emit"),
            bin_count: pipeline(&device, &module, "bin_count"),
            scan: pipeline(&device, &module, "scan"),
            bin_fill: pipeline(&device, &module, "bin_fill"),
            bin_sort: pipeline(&device, &module, "bin_sort"),
            raster: pipeline(&device, &module, "raster"),
        };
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

    /// `load` に加えて、グリフ命令とアトラスを書き込む。
    /// グリフは所属ノード (`GlyphInstance::node`) の直後、次のノードの直前に描く。
    /// 同一ノード内の順序は `text.glyphs()` の順。グリフ数・アトラス辺も再利用条件に含む。
    /// アトラスは `Atlas::revision`、グリフ命令は `Scene::glyph_revision` が前回の書き込みと異なるときだけ書き込む。
    pub fn load_with_text(&mut self, tree: &Tree, size: [u32; 2], text: Option<&Scene>) {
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
            self.state = Some(self.create_state(tree, size, [glyph_count, atlas_side]));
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
            let (slots, cmds) = interleave(tree.nodes.len(), glyphs);
            self.queue
                .write_buffer(&s.slots, 0, bytemuck::cast_slice(&slots));
            self.queue
                .write_buffer(&s.cmds, 0, bytemuck::cast_slice(&cmds));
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
        let cmds = storage(
            d,
            "cmds",
            u64::from(cmd_count) * size_of::<DrawCmd>() as u64,
            none,
        );
        let slots = storage(d, "slots", n * 4, none);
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
        };
        let mut frame_bytes = vec![0u8; FRAME_STRIDE * (tree.levels.len() + 1)];
        for slice in 0..=tree.levels.len() {
            let mut f = base;
            if slice > 0 {
                f.level_start = tree.levels[slice - 1][0];
                f.level_count = tree.levels[slice - 1][1];
            }
            let at = slice * FRAME_STRIDE;
            frame_bytes[at..at + size_of::<Frame>()].copy_from_slice(bytemuck::bytes_of(&f));
        }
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
        let measure = (0..level_count)
            .map(|l| {
                group(
                    d,
                    &p.measure,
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

    fn create_groups(&self, resources: &Resources, levels: usize) -> Groups {
        let d = &self.device;
        let Resources {
            frames,
            nodes,
            paints,
            rects,
            clips,
            cmds,
            slots,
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
            emit: group(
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
            ),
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
            cmds,
            slots,
            atlas,
            nodes,
            paints,
            order,
            children,
            rects,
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
            cmds,
            slots,
            atlas,
            nodes,
            paints,
            order,
            children,
            rects,
            clips,
            tile_count,
            stats,
            target,
            groups,
        }
    }

    /// 1 フレーム分のパスを発行する。`load` 済みであること。
    /// # Panics
    ///
    /// `load` 済みでない場合 panic する。
    #[must_use]
    pub fn draw(&self) -> wgpu::SubmissionIndex {
        let s = self
            .state
            .as_ref()
            .expect("load must be called before draw");
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        encoder.clear_buffer(&s.tile_count, 0, None);
        encoder.clear_buffer(&s.stats, 0, None);
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
            for stage in STAGES {
                self.encode_stage(&mut pass, s, stage);
            }
        }
        self.queue.submit([encoder.finish()])
    }

    fn encode_stage(&self, pass: &mut wgpu::ComputePass<'_>, state: &State, pass_name: &str) {
        let pipelines = &self.pipelines;
        let per_node = groups_count(state.node_count, WORKGROUP);
        let tile_total = state.tiles[0] * state.tiles[1];
        let (selected, bind_group, count_x, count_y) = match pass_name {
            "measure" => {
                for (level, bind_group) in state.levels.iter().zip(&state.groups.measure).rev() {
                    pass.set_pipeline(&pipelines.measure);
                    pass.set_bind_group(0, bind_group, &[]);
                    pass.dispatch_workgroups(
                        level[1].min(MAX_GROUPS),
                        level[1].div_ceil(MAX_GROUPS),
                        1,
                    );
                }
                return;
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
                return;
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
            _ => unreachable!("unknown stage"),
        };
        pass.set_pipeline(selected);
        pass.set_bind_group(0, bind_group, &[]);
        pass.dispatch_workgroups(count_x, count_y, 1);
    }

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

    /// 描画結果のテクスチャ (`Rgba8Unorm`)。`load` 前は `None`。
    #[must_use]
    pub fn target_view(&self) -> Option<wgpu::TextureView> {
        self.state.as_ref().map(|s| {
            s.target
                .create_view(&wgpu::TextureViewDescriptor::default())
        })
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
