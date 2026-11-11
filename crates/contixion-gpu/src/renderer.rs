use std::mem::size_of;
use std::num::NonZeroU64;

use bytemuck::{Pod, Zeroable};
use contixion_layout::{ClipRect, Layout, LayoutNode, LayoutRect, Paint, Tree};
use wgpu::util::DeviceExt as _;

const TILE: u32 = 16;
const FRAME_STRIDE: u64 = 256;
const MIN_LIST_CAPACITY: u32 = 1 << 20;
const LIST_ENTRIES_PER_NODE: u32 = 128;
const WORKGROUP: u32 = 64;
const MAX_GROUPS: u32 = 65535;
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

struct State {
    size: [u32; 2],
    levels: Vec<[u32; 2]>,
    node_count: u32,
    tiles: [u32; 2],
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
        compilation_options: Default::default(),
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

fn groups_count(items: u32, per_group: u32) -> u32 {
    items.div_ceil(per_group)
}

impl Renderer {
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
        let reusable = self.state.as_ref().is_some_and(|s| {
            s.size == size && s.levels == tree.levels && s.node_count as usize == tree.nodes.len()
        });
        if !reusable {
            self.state = Some(self.create_state(tree, size));
        }
        let s = self.state.as_ref().expect("state is created above");
        self.queue
            .write_buffer(&s.nodes, 0, bytemuck::cast_slice(&tree.nodes));
        self.queue
            .write_buffer(&s.paints, 0, bytemuck::cast_slice(&tree.paints));
        self.queue
            .write_buffer(&s.order, 0, bytemuck::cast_slice(&tree.order));
        self.queue
            .write_buffer(&s.children, 0, bytemuck::cast_slice(&tree.children));
    }

    fn create_state(&self, tree: &Tree, size: [u32; 2]) -> State {
        let d = &self.device;
        let n = tree.nodes.len() as u64;
        let node_count = tree.nodes.len() as u32;
        let tiles = [size[0].div_ceil(TILE), size[1].div_ceil(TILE)];
        let tile_total = u64::from(tiles[0]) * u64::from(tiles[1]);
        let list_capacity = MIN_LIST_CAPACITY.max(node_count.saturating_mul(LIST_ENTRIES_PER_NODE));
        let copy_src = wgpu::BufferUsages::COPY_SRC;
        let none = wgpu::BufferUsages::empty();

        let nodes = storage(d, "nodes", n * size_of::<LayoutNode>() as u64, none);
        let paints = storage(d, "paints", n * size_of::<Paint>() as u64, none);
        let order = storage(d, "order", n * 4, none);
        let children = storage(d, "children", n * 4, none);
        let natural = storage(d, "natural", n * 8, none);
        let rects = storage(d, "rects", n * size_of::<LayoutRect>() as u64, copy_src);
        let clips = storage(d, "clips", n * size_of::<ClipRect>() as u64, copy_src);
        let cmds = storage(d, "cmds", n * size_of::<DrawCmd>() as u64, none);
        let tile_count = storage(d, "tile_count", tile_total * 4, copy_src);
        let tile_start = storage(d, "tile_start", tile_total * 4, none);
        let tile_list = storage(d, "tile_list", u64::from(list_capacity) * 4, none);
        let stats = storage(d, "stats", 4, copy_src);
        let target = d.create_texture(&wgpu::TextureDescriptor {
            label: Some("target"),
            size: wgpu::Extent3d {
                width: size[0].max(1),
                height: size[1].max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let target_view = target.create_view(&wgpu::TextureViewDescriptor::default());

        let base = Frame {
            view_w: size[0] as f32,
            view_h: size[1] as f32,
            node_count,
            tiles_x: tiles[0],
            tiles_y: tiles[1],
            list_capacity,
            level_start: 0,
            level_count: 0,
        };
        let mut frame_bytes = vec![0u8; (FRAME_STRIDE as usize) * (tree.levels.len() + 1)];
        for slice in 0..=tree.levels.len() {
            let mut f = base;
            if slice > 0 {
                f.level_start = tree.levels[slice - 1][0];
                f.level_count = tree.levels[slice - 1][1];
            }
            let at = slice * FRAME_STRIDE as usize;
            frame_bytes[at..at + size_of::<Frame>()].copy_from_slice(bytemuck::bytes_of(&f));
        }
        let frames = d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("frames"),
            contents: &frame_bytes,
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let frame_at = |slice: u64| {
            wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &frames,
                offset: slice * FRAME_STRIDE,
                size: NonZeroU64::new(size_of::<Frame>() as u64),
            })
        };

        let p = &self.pipelines;
        let level_count = tree.levels.len() as u64;
        let measure = (0..level_count)
            .map(|l| {
                group(
                    d,
                    &p.measure,
                    &[
                        (0, frame_at(l + 1)),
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
                        (0, frame_at(l + 1)),
                        (1, nodes.as_entire_binding()),
                        (3, order.as_entire_binding()),
                        (13, children.as_entire_binding()),
                        (4, natural.as_entire_binding()),
                        (5, rects.as_entire_binding()),
                    ],
                )
            })
            .collect();
        let groups = Groups {
            measure,
            place,
            clip: group(
                d,
                &p.clip,
                &[
                    (0, frame_at(0)),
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
                    (0, frame_at(0)),
                    (1, nodes.as_entire_binding()),
                    (2, paints.as_entire_binding()),
                    (5, rects.as_entire_binding()),
                    (6, clips.as_entire_binding()),
                    (7, cmds.as_entire_binding()),
                ],
            ),
            bin_count: group(
                d,
                &p.bin_count,
                &[
                    (0, frame_at(0)),
                    (7, cmds.as_entire_binding()),
                    (8, tile_count.as_entire_binding()),
                ],
            ),
            scan: group(
                d,
                &p.scan,
                &[
                    (0, frame_at(0)),
                    (8, tile_count.as_entire_binding()),
                    (9, tile_start.as_entire_binding()),
                ],
            ),
            bin_fill: group(
                d,
                &p.bin_fill,
                &[
                    (0, frame_at(0)),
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
                    (0, frame_at(0)),
                    (8, tile_count.as_entire_binding()),
                    (9, tile_start.as_entire_binding()),
                    (10, tile_list.as_entire_binding()),
                ],
            ),
            raster: group(
                d,
                &p.raster,
                &[
                    (0, frame_at(0)),
                    (7, cmds.as_entire_binding()),
                    (8, tile_count.as_entire_binding()),
                    (9, tile_start.as_entire_binding()),
                    (10, tile_list.as_entire_binding()),
                    (12, wgpu::BindingResource::TextureView(&target_view)),
                ],
            ),
        };

        State {
            size,
            levels: tree.levels.clone(),
            node_count,
            tiles,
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

    fn encode_stage(&self, pass: &mut wgpu::ComputePass<'_>, s: &State, stage: &str) {
        let p = &self.pipelines;
        let per_node = groups_count(s.node_count, WORKGROUP);
        let tile_total = s.tiles[0] * s.tiles[1];
        let (pipe, g, x, y) = match stage {
            "measure" => {
                for (level, g) in s.levels.iter().zip(&s.groups.measure).rev() {
                    pass.set_pipeline(&p.measure);
                    pass.set_bind_group(0, g, &[]);
                    pass.dispatch_workgroups(
                        level[1].min(MAX_GROUPS),
                        level[1].div_ceil(MAX_GROUPS),
                        1,
                    );
                }
                return;
            }
            "place" => {
                for (level, g) in s.levels.iter().zip(&s.groups.place) {
                    pass.set_pipeline(&p.place);
                    pass.set_bind_group(0, g, &[]);
                    pass.dispatch_workgroups(
                        level[1].min(MAX_GROUPS),
                        level[1].div_ceil(MAX_GROUPS),
                        1,
                    );
                }
                return;
            }
            "clip" => (&p.clip, &s.groups.clip, per_node, 1),
            "emit" => (&p.emit, &s.groups.emit, per_node, 1),
            "bin_count" => (
                &p.bin_count,
                &s.groups.bin_count,
                s.node_count.min(MAX_GROUPS),
                s.node_count.div_ceil(MAX_GROUPS),
            ),
            "scan" => (&p.scan, &s.groups.scan, 1, 1),
            "bin_fill" => (
                &p.bin_fill,
                &s.groups.bin_fill,
                s.node_count.min(MAX_GROUPS),
                s.node_count.div_ceil(MAX_GROUPS),
            ),
            "bin_sort" => (
                &p.bin_sort,
                &s.groups.bin_sort,
                groups_count(tile_total, WORKGROUP),
                1,
            ),
            "raster" => (&p.raster, &s.groups.raster, s.tiles[0], s.tiles[1]),
            _ => unreachable!("unknown stage"),
        };
        pass.set_pipeline(pipe);
        pass.set_bind_group(0, g, &[]);
        pass.dispatch_workgroups(x, y, 1);
    }

    /// 先頭 `count` 個のパスだけを発行して完了まで待つ。診断用。
    /// 連続した `count` の所要時間の差が、追加したパスの増分になる。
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

    pub fn wait(&self) {
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("device poll failed");
    }

    /// `draw` を発行し完了まで待つ。
    pub fn draw_and_wait(&self) {
        self.draw();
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
    pub fn dropped_tile_entries(&self) -> u32 {
        let s = self
            .state
            .as_ref()
            .expect("load must be called before dropped_tile_entries");
        let bytes = self.read_buffer(&s.stats, 4);
        bytemuck::pod_read_unaligned(&bytes[..4])
    }

    /// 描画結果 (RGBA8, premultiplied, 行詰め)。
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
