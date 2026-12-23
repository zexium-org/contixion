use std::mem::size_of;
use std::sync::atomic::{AtomicBool, Ordering};

use contixion_layout::Tree;
use contixion_text::Scene;
use ngpu::api::{
    Access, BindlessId, Buffer, BufferDesc, BufferFlags, BufferKind, CommandBuffer, ComputePass,
    ComputePipeline, ComputePipelineDesc, Device, Queue, ResourceAccess, ResourceUse, ShaderDesc,
    SubmissionIndex, Texture, TextureDataLayout, TextureDesc, TextureFlags, TextureFormat,
    TextureKind,
};

use crate::num::{u32_f32, usize_u32};
use crate::trace::trace;

mod error;
mod glyphs;
#[cfg(feature = "test-support")]
mod test_support;

pub use error::RendererError;
use glyphs::{CLIP_CHUNK, GLYPH_CHUNK, SLOT_CHUNK, upload_changed, upload_changed_encoded};
pub use glyphs::{GlyphRaw, pack_glyphs};

const TILE: u32 = 16;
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

/// GPU struct layouts, injected into the Slang sources and layout-checked by
/// ngpu at shader creation. Field-for-field mirrors of the CPU types in
/// contixion-layout / glyphs.rs; sizes must match (asserted below).
mod gpu_types {
    ngpu::gpu_struct! {
        pub struct LayoutNode {
            pub parent_index: u32,
            pub child_start: u32,
            pub child_count: u32,
            pub kind: u32,
            pub size: [f32; 2],
            pub min: [f32; 2],
            pub max: [f32; 2],
            pub padding: [f32; 4],
            pub margin: [f32; 4],
            pub border: [f32; 4],
            pub gap: f32,
            pub axis: u32,
            pub align: u32,
            pub justify: u32,
            pub grow: f32,
            pub shrink: f32,
            pub basis: f32,
            pub scroll: [f32; 2],
        }
    }
    ngpu::gpu_struct! {
        pub struct Paint {
            pub fill: [f32; 4],
            pub fill_end: [f32; 4],
            pub border_color: [f32; 4],
            pub shadow_color: [f32; 4],
            pub corner_radius: [f32; 4],
            pub shadow_offset: [f32; 2],
            pub shadow_blur: f32,
            pub shadow_spread: f32,
            pub gradient_angle: f32,
        }
    }
    ngpu::gpu_struct! {
        pub struct LayoutRect {
            pub x: f32,
            pub y: f32,
            pub width: f32,
            pub height: f32,
        }
    }
    ngpu::gpu_struct! {
        pub struct ClipRect {
            pub x0: f32,
            pub y0: f32,
            pub x1: f32,
            pub y1: f32,
            pub visible: u32,
        }
    }
    // Draw command, 11 float4 (176 B). GPU-only; no CPU counterpart.
    ngpu::gpu_struct! {
        pub struct Cmd {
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
    }
    ngpu::gpu_struct! {
        pub struct GlyphRaw {
            pub origin: [f32; 2],
            pub size: u32,
            pub atlas: u32,
            pub color: u32,
            pub clip: u32,
            pub dest: u32,
            pub pad: u32,
        }
    }
    // Per-frame Broadcast parameters (40 B = 10 words, over the push limit).
    ngpu::gpu_struct! {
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
    }
}

use gpu_types::Frame;

const _: () = {
    assert!(size_of::<gpu_types::LayoutNode>() == size_of::<contixion_layout::LayoutNode>());
    assert!(size_of::<gpu_types::Paint>() == size_of::<contixion_layout::Paint>());
    assert!(size_of::<gpu_types::LayoutRect>() == size_of::<contixion_layout::LayoutRect>());
    assert!(size_of::<gpu_types::ClipRect>() == size_of::<contixion_layout::ClipRect>());
    assert!(size_of::<gpu_types::GlyphRaw>() == size_of::<GlyphRaw>());
    assert!(size_of::<gpu_types::Cmd>() == 176);
    assert!(size_of::<Frame>() == 40);
};

const GPU_TYPES: &[ngpu::api::GpuType<'static>] = &[
    gpu_types::LayoutNode::GPU_TYPE,
    gpu_types::Paint::GPU_TYPE,
    gpu_types::LayoutRect::GPU_TYPE,
    gpu_types::ClipRect::GPU_TYPE,
    gpu_types::Cmd::GPU_TYPE,
    gpu_types::GlyphRaw::GPU_TYPE,
    Frame::GPU_TYPE,
];

macro_rules! shader_source {
    ($entry:literal) => {
        concat!(include_str!("shader/common.slang"), include_str!($entry))
    };
}

struct Pipelines {
    measure: ComputePipeline,
    place: ComputePipeline,
    clip: ComputePipeline,
    emit: ComputePipeline,
    emit_glyph: ComputePipeline,
    bin_count: ComputePipeline,
    scan: ComputePipeline,
    bin_fill: ComputePipeline,
    bin_sort: ComputePipeline,
    raster: ComputePipeline,
}

/// Cached bindless ids, one per resource in the access its stages declare.
struct Ids {
    nodes: BindlessId,
    paints: BindlessId,
    order: BindlessId,
    children: BindlessId,
    natural: BindlessId,
    rects: BindlessId,
    clips: BindlessId,
    cmds: BindlessId,
    slots: BindlessId,
    glyphs: BindlessId,
    glyph_clips: BindlessId,
    atlas: BindlessId,
    tile_count: BindlessId,
    tile_start: BindlessId,
    tile_list: BindlessId,
    stats: BindlessId,
    target: BindlessId,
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
    /// Broadcast Frame buffers: index 0 = whole frame, l+1 = level l.
    /// Frame is 40 B = 10 words, over the 8-word push-constant limit, so it
    /// rides a Broadcast slot instead of push words.
    // Kept alive for frame_ids; never read directly.
    #[allow(dead_code)]
    frames: Vec<Buffer>,
    frame_ids: Vec<BindlessId>,
    nodes: Buffer,
    paints: Buffer,
    order: Buffer,
    children: Buffer,
    natural: Buffer,
    rects: Buffer,
    clips: Buffer,
    cmds: Buffer,
    slots: Buffer,
    glyphs: Buffer,
    glyph_clips: Buffer,
    atlas: Texture,
    tile_count: Buffer,
    tile_start: Buffer,
    tile_list: Buffer,
    stats: Buffer,
    target: Texture,
    ids: Ids,
    /// 前回書き込んだ内容。差分書き込みの比較元。
    slot_shadow: Vec<u32>,
    glyph_shadow: Vec<GlyphRaw>,
    clip_shadow: Vec<[f32; 4]>,
    /// `emit_glyph` で命令を展開し直す必要がある。
    glyphs_pending: AtomicBool,
}

pub struct Renderer {
    device: Device,
    queue: Queue,
    pipelines: Pipelines,
    state: Option<State>,
}

fn pipeline(device: &Device, label: &str, source: &str) -> Result<ComputePipeline, RendererError> {
    trace!("pipeline: creating {label}");
    let shader = device.create_shader(&ShaderDesc {
        label: Some(label),
        source,
        gpu_types: GPU_TYPES,
    })?;
    let pipeline = device.create_compute_pipeline(&ComputePipelineDesc {
        label: Some(label),
        shader: &shader,
    })?;
    trace!("pipeline: created {label}");
    Ok(pipeline)
}

fn storage(
    device: &Device,
    label: &str,
    bytes: u64,
    stride: u32,
    copy_src: bool,
) -> Result<Buffer, RendererError> {
    let mut flags = BufferFlags::COPY_DST;
    if copy_src {
        flags |= BufferFlags::COPY_SRC;
    }
    Ok(device.create_buffer(&BufferDesc {
        label: Some(label),
        size: bytes.max(4),
        kind: BufferKind::Scattered,
        element_stride: Some(stride),
        flags,
    })?)
}

fn texture(
    device: &Device,
    label: &str,
    size: [u32; 2],
    format: TextureFormat,
    kind: TextureKind,
    flags: TextureFlags,
) -> Result<Texture, RendererError> {
    Ok(device.create_texture(&TextureDesc {
        label: Some(label),
        width: size[0].max(1),
        height: size[1].max(1),
        format,
        kind,
        flags,
        mip_levels: 1,
    })?)
}

fn buffer_id(
    buffer: &Buffer,
    access: ResourceAccess,
    label: &'static str,
) -> Result<BindlessId, RendererError> {
    buffer
        .bindless_id(access)
        .ok_or(RendererError::MissingBindlessId(label))
}

fn texture_id(
    texture: &Texture,
    access: ResourceAccess,
    label: &'static str,
) -> Result<BindlessId, RendererError> {
    texture
        .bindless_id(access, 0)
        .ok_or(RendererError::MissingBindlessId(label))
}

const fn groups_count(items: u32, per_group: u32) -> u32 {
    items.div_ceil(per_group)
}

/// Split a 1D workgroup count across x/y at the 65535 limit.
fn split_groups(groups: u32) -> (u32, u32) {
    (groups.min(MAX_GROUPS), groups.div_ceil(MAX_GROUPS))
}

impl Renderer {
    /// # Errors
    ///
    /// シェーダのコンパイルやパイプライン作成に失敗した場合
    /// `RendererError::Ngpu` を返す。
    pub fn new(device: Device, queue: Queue) -> Result<Self, RendererError> {
        trace!("renderer: creating pipelines");
        let pipelines = Pipelines {
            measure: pipeline(&device, "measure", shader_source!("shader/measure.slang"))?,
            place: pipeline(&device, "place", shader_source!("shader/place.slang"))?,
            clip: pipeline(&device, "clip", shader_source!("shader/clip.slang"))?,
            emit: pipeline(&device, "emit", shader_source!("shader/emit.slang"))?,
            emit_glyph: pipeline(
                &device,
                "emit_glyph",
                shader_source!("shader/emit_glyph.slang"),
            )?,
            bin_count: pipeline(
                &device,
                "bin_count",
                shader_source!("shader/bin_count.slang"),
            )?,
            scan: pipeline(&device, "scan", shader_source!("shader/scan.slang"))?,
            bin_fill: pipeline(&device, "bin_fill", shader_source!("shader/bin_fill.slang"))?,
            bin_sort: pipeline(&device, "bin_sort", shader_source!("shader/bin_sort.slang"))?,
            raster: pipeline(&device, "raster", shader_source!("shader/raster.slang"))?,
        };
        trace!("renderer: pipelines ready");
        Ok(Self {
            device,
            queue,
            pipelines,
            state: None,
        })
    }

    /// ツリーを GPU バッファへ書き込む。ノード数・深さ構成・サイズが変わらなければバッファを再利用する。
    ///
    /// # Errors
    ///
    /// GPU 資源の確保や書き込みに失敗した場合 `RendererError` を返す。
    pub fn load(&mut self, tree: &Tree, size: [u32; 2]) -> Result<(), RendererError> {
        self.load_with_text(tree, size, None)
    }

    /// `load` に加えて、グリフとアトラスを書き込む。
    /// グリフは所属ノード (`GlyphInstance::node`) の直後、次のノードの直前に描く。
    /// 同一ノード内の順序は `text.glyphs()` の順。グリフ数・アトラス辺も再利用条件に含む。
    /// アトラスは `Atlas::revision`、グリフは `Scene::glyph_revision` が前回の書き込みと異なるときだけ処理する。
    /// グリフは 1 個 32 B の `GlyphRaw` で転送し、`emit_glyph` パスが 176 B の命令へ展開する。
    /// 前回の書き込みと異なる範囲 (32 グリフ単位) だけを `write_buffer` する。
    ///
    /// # Errors
    ///
    /// グリフの所属ノードが `tree` のノード数の範囲外の場合
    /// `RendererError::GlyphNode`、GPU 資源の確保や書き込みに失敗した場合
    /// `RendererError::Ngpu` 等を返す。所属ノードの検証は資源の確保や
    /// 書き込みより前に行う。
    pub fn load_with_text(
        &mut self,
        tree: &Tree,
        size: [u32; 2],
        text: Option<&Scene>,
    ) -> Result<(), RendererError> {
        trace!(
            "load: nodes={} size={size:?} glyphs={}",
            tree.nodes.len(),
            text.map_or(0, |t| t.glyphs().len())
        );
        let glyphs = text.map_or(&[][..], |t| t.glyphs());
        // Scene はノード数を知らないため、所属ノードの範囲はここで検証する。
        // 資源確保・書き込み前に弾き、失敗時に前回の状態を壊さない。
        for g in glyphs {
            if g.node as usize >= tree.nodes.len() {
                return Err(RendererError::GlyphNode {
                    node: g.node,
                    node_count: tree.nodes.len(),
                });
            }
        }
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
            trace!("load: creating state (buffers/textures)");
            self.state = Some(self.create_state(tree, size, [glyph_count, atlas_side])?);
            trace!("load: state created");
        }
        let Some(s) = self.state.as_mut() else {
            return Err(RendererError::NotLoaded);
        };
        let write = |buffer: &Buffer, bytes: &[u8]| -> Result<(), RendererError> {
            Ok(self.queue.write_buffer(buffer, 0, bytes)?)
        };
        // Node/Paint storage layout pads float4 fields to 16 B alignment
        // (stride 144/112 vs host 124/100); encode into storage bytes.
        write(
            &s.nodes,
            &gpu_types::LayoutNode::GPU_TYPE.encode_pod_slice(&tree.nodes)?,
        )?;
        write(
            &s.paints,
            &gpu_types::Paint::GPU_TYPE.encode_pod_slice(&tree.paints)?,
        )?;
        write(&s.order, bytemuck::cast_slice(&tree.order))?;
        write(&s.children, bytemuck::cast_slice(&tree.children))?;
        let Some(text) = text else {
            if !reusable {
                let identity: Vec<u32> = (0..s.node_count).collect();
                write(&s.slots, bytemuck::cast_slice(&identity))?;
            }
            return Ok(());
        };
        let glyph_revision = text.glyph_revision();
        if s.glyph_revision != Some(glyph_revision) {
            let pack = pack_glyphs(tree.nodes.len(), glyphs)?;
            let queue = &self.queue;
            // 失敗時は glyph_revision を進めない。再試行で未書き込み分を書き直す
            // (書き込み済みの shadow は差分判定で省かれる)。
            let slots =
                upload_changed(queue, &s.slots, &mut s.slot_shadow, pack.slots, SLOT_CHUNK)?;
            let clips = upload_changed(
                queue,
                &s.glyph_clips,
                &mut s.clip_shadow,
                pack.clips,
                CLIP_CHUNK,
            )?;
            let raw = upload_changed_encoded(
                queue,
                &s.glyphs,
                &mut s.glyph_shadow,
                pack.glyphs,
                GLYPH_CHUNK,
                &gpu_types::GlyphRaw::GPU_TYPE,
            )?;
            if slots || clips || raw {
                s.glyphs_pending.store(true, Ordering::Release);
            }
            s.glyph_revision = Some(glyph_revision);
        }
        let revision = text.atlas().revision();
        if s.atlas_revision != Some(revision) {
            self.queue.write_texture(
                &s.atlas,
                text.atlas().pixels(),
                &TextureDataLayout {
                    mip_level: 0,
                    x: 0,
                    y: 0,
                    width: atlas_side,
                    height: atlas_side,
                },
            )?;
            s.atlas_revision = Some(revision);
        }
        Ok(())
    }

    fn create_state(
        &self,
        tree: &Tree,
        size: [u32; 2],
        text: [u32; 2],
    ) -> Result<State, RendererError> {
        let d = &self.device;
        let n = tree.nodes.len() as u64;
        let node_count = usize_u32(tree.nodes.len());
        let [glyph_count, atlas_side] = text;
        let cmd_count = node_count + glyph_count;
        let tiles = [size[0].div_ceil(TILE), size[1].div_ceil(TILE)];
        let tile_total = u64::from(tiles[0]) * u64::from(tiles[1]);
        let list_capacity = MIN_LIST_CAPACITY.max(cmd_count.saturating_mul(LIST_ENTRIES_PER_NODE));

        let node_stride = gpu_types::LayoutNode::GPU_TYPE.storage_stride()? as u64;
        let paint_stride = gpu_types::Paint::GPU_TYPE.storage_stride()? as u64;
        let nodes = storage(d, "nodes", n * node_stride, node_stride as u32, false)?;
        let paints = storage(d, "paints", n * paint_stride, paint_stride as u32, false)?;
        let order = storage(d, "order", n * 4, 4, false)?;
        let children = storage(d, "children", n * 4, 4, false)?;
        let natural = storage(d, "natural", n * 8, 8, false)?;
        let rects = storage(d, "rects", n * 16, 16, true)?;
        let clips = storage(d, "clips", n * 20, 20, true)?;
        let cmds = storage(d, "cmds", u64::from(cmd_count) * 176, 176, false)?;
        let slots = storage(d, "slots", n * 4, 4, false)?;
        let glyph_slots = u64::from(glyph_count.max(1));
        // GlyphRaw storage stride follows the GPU type (32, = host; SPIR-V std430 rounds float2 struct stride to 32).
        let glyph_stride = gpu_types::GlyphRaw::GPU_TYPE.storage_stride()? as u64;
        let glyphs = storage(
            d,
            "glyphs",
            glyph_slots * glyph_stride,
            glyph_stride as u32,
            false,
        )?;
        let glyph_clips = storage(d, "glyph_clips", glyph_slots * 16, 16, false)?;
        let atlas = texture(
            d,
            "atlas",
            [atlas_side, atlas_side],
            TextureFormat::R8Unorm,
            TextureKind::Interpolated,
            TextureFlags::COPY_DST,
        )?;
        let tile_count = storage(d, "tile_count", tile_total * 4, 4, true)?;
        let tile_start = storage(d, "tile_start", tile_total * 4, 4, false)?;
        let tile_list = storage(d, "tile_list", u64::from(list_capacity) * 4, 4, false)?;
        let stats = storage(d, "stats", 4, 4, true)?;
        let target = texture(
            d,
            "target",
            size,
            TextureFormat::Rgba8Unorm,
            TextureKind::DirectInterpolated,
            TextureFlags::COPY_SRC,
        )?;

        let ids = Ids {
            nodes: buffer_id(&nodes, ResourceAccess::Read, "nodes")?,
            paints: buffer_id(&paints, ResourceAccess::Read, "paints")?,
            order: buffer_id(&order, ResourceAccess::Read, "order")?,
            children: buffer_id(&children, ResourceAccess::Read, "children")?,
            natural: buffer_id(&natural, ResourceAccess::ReadWrite, "natural")?,
            rects: buffer_id(&rects, ResourceAccess::ReadWrite, "rects")?,
            clips: buffer_id(&clips, ResourceAccess::ReadWrite, "clips")?,
            cmds: buffer_id(&cmds, ResourceAccess::ReadWrite, "cmds")?,
            slots: buffer_id(&slots, ResourceAccess::Read, "slots")?,
            glyphs: buffer_id(&glyphs, ResourceAccess::Read, "glyphs")?,
            glyph_clips: buffer_id(&glyph_clips, ResourceAccess::Read, "glyph_clips")?,
            atlas: texture_id(&atlas, ResourceAccess::Read, "atlas")?,
            tile_count: buffer_id(&tile_count, ResourceAccess::ReadWrite, "tile_count")?,
            tile_start: buffer_id(&tile_start, ResourceAccess::ReadWrite, "tile_start")?,
            tile_list: buffer_id(&tile_list, ResourceAccess::ReadWrite, "tile_list")?,
            stats: buffer_id(&stats, ResourceAccess::ReadWrite, "stats")?,
            target: texture_id(&target, ResourceAccess::Write, "target")?,
        };

        let base_frame = Frame {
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
        let frames: Vec<Buffer> = std::iter::once(None)
            .chain(tree.levels.iter().map(Some))
            .map(|level| {
                let mut frame = base_frame;
                if let Some(&[start, count]) = level {
                    frame.level_start = start;
                    frame.level_count = count;
                }
                d.create_buffer_init(&ngpu::api::BufferInitDesc {
                    label: Some("frame"),
                    contents: bytemuck::bytes_of(&frame),
                    kind: BufferKind::Broadcast,
                    element_stride: None,
                    flags: BufferFlags::empty(),
                })
                .map_err(RendererError::from)
            })
            .collect::<Result<_, _>>()?;
        let frame_ids: Vec<BindlessId> = frames
            .iter()
            .map(|f| buffer_id(f, ResourceAccess::Read, "frame"))
            .collect::<Result<_, _>>()?;

        Ok(State {
            size,
            levels: tree.levels.clone(),
            node_count,
            glyph_count,
            atlas_side,
            atlas_revision: None,
            glyph_revision: None,
            tiles,
            frames,
            frame_ids,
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
            tile_count,
            tile_start,
            tile_list,
            stats,
            target,
            ids,
            slot_shadow: Vec::new(),
            glyph_shadow: Vec::new(),
            clip_shadow: Vec::new(),
            glyphs_pending: AtomicBool::new(false),
        })
    }

    /// 1 フレーム分のパスを発行する。
    /// 前回の `draw` 以降にグリフが書き換わっていれば、先頭で `emit_glyph` パスが命令を展開する。
    ///
    /// # Errors
    ///
    /// `load` 済みでない場合 `RendererError::NotLoaded`、未知のパス名の場合
    /// `RendererError::UnknownStage`、提出に失敗した場合 `RendererError::Ngpu`。
    pub fn draw(&self) -> Result<SubmissionIndex, RendererError> {
        let s = self.loaded()?;
        trace!("draw: encoding");
        let commands = self.encode_frame(s, &STAGES)?;
        trace!("draw: submitting");
        let index = self.queue.submit([commands])?;
        trace!("draw: submitted");
        Ok(index)
    }

    /// `stages` を順に発行するコマンドを作る。展開待ちのグリフがあれば先頭に `emit_glyph` を置き、
    /// 成功したときだけ展開待ちを解除する。
    ///
    /// 全 dispatch は 1 pass 内。段間依存は `declare_uses` の宣言から
    /// submit 時に導出される (計画書 §7)。
    fn encode_frame(&self, s: &State, stages: &[&str]) -> Result<CommandBuffer, RendererError> {
        let mut encoder = self.device.create_command_encoder(Some("contixion-frame"));
        encoder.clear_buffer(&s.tile_count, 0, None);
        encoder.clear_buffer(&s.stats, 0, None);
        {
            let mut pass = encoder.begin_compute_pass(Some("contixion"));
            if s.glyphs_pending.load(Ordering::Acquire) {
                self.encode_glyph_expansion(&mut pass, s);
            }
            for stage in stages {
                self.encode_stage(&mut pass, s, stage)?;
            }
        }
        s.glyphs_pending.store(false, Ordering::Release);
        Ok(encoder.finish()?)
    }

    fn encode_glyph_expansion(&self, pass: &mut ComputePass<'_>, s: &State) {
        if s.glyph_count == 0 {
            return;
        }
        let (x, y) = split_groups(groups_count(s.glyph_count, WORKGROUP));
        dispatch(
            pass,
            &self.pipelines.emit_glyph,
            &[s.ids.cmds, s.ids.glyphs, s.ids.glyph_clips],
            s.frame_ids[0],
            &[
                ResourceUse::buffer(&s.glyphs, Access::READ),
                ResourceUse::buffer(&s.glyph_clips, Access::READ),
                ResourceUse::buffer(&s.cmds, Access::WRITE),
            ],
            x,
            y,
        );
    }

    fn loaded(&self) -> Result<&State, RendererError> {
        self.state.as_ref().ok_or(RendererError::NotLoaded)
    }

    fn encode_stage(
        &self,
        pass: &mut ComputePass<'_>,
        s: &State,
        pass_name: &str,
    ) -> Result<(), RendererError> {
        trace!("encode stage {pass_name}");
        let p = &self.pipelines;
        let ids = &s.ids;
        let per_node = groups_count(s.node_count, WORKGROUP);
        let tile_total = s.tiles[0] * s.tiles[1];
        let cmd_groups = split_groups(s.node_count + s.glyph_count);
        match pass_name {
            "measure" => {
                for (l, level) in s.levels.iter().enumerate().rev() {
                    let (x, y) = split_groups(level[1]);
                    dispatch(
                        pass,
                        &p.measure,
                        &[ids.nodes, ids.order, ids.children, ids.natural],
                        s.frame_ids[l + 1],
                        &[
                            ResourceUse::buffer(&s.nodes, Access::READ),
                            ResourceUse::buffer(&s.order, Access::READ),
                            ResourceUse::buffer(&s.children, Access::READ),
                            ResourceUse::buffer(&s.natural, Access::READ | Access::WRITE),
                        ],
                        x,
                        y,
                    );
                }
            }
            "place" => {
                for (l, level) in s.levels.iter().enumerate() {
                    let (x, y) = split_groups(level[1]);
                    dispatch(
                        pass,
                        &p.place,
                        &[ids.nodes, ids.order, ids.children, ids.natural, ids.rects],
                        s.frame_ids[l + 1],
                        &[
                            ResourceUse::buffer(&s.nodes, Access::READ),
                            ResourceUse::buffer(&s.order, Access::READ),
                            ResourceUse::buffer(&s.children, Access::READ),
                            ResourceUse::buffer(&s.natural, Access::READ),
                            ResourceUse::buffer(&s.rects, Access::READ | Access::WRITE),
                        ],
                        x,
                        y,
                    );
                }
            }
            "clip" => dispatch(
                pass,
                &p.clip,
                &[ids.nodes, ids.paints, ids.rects, ids.clips],
                s.frame_ids[0],
                &[
                    ResourceUse::buffer(&s.nodes, Access::READ),
                    ResourceUse::buffer(&s.paints, Access::READ),
                    ResourceUse::buffer(&s.rects, Access::READ),
                    ResourceUse::buffer(&s.clips, Access::WRITE),
                ],
                per_node,
                1,
            ),
            "emit" => dispatch(
                pass,
                &p.emit,
                &[
                    ids.nodes, ids.paints, ids.rects, ids.clips, ids.cmds, ids.slots,
                ],
                s.frame_ids[0],
                &[
                    ResourceUse::buffer(&s.nodes, Access::READ),
                    ResourceUse::buffer(&s.paints, Access::READ),
                    ResourceUse::buffer(&s.rects, Access::READ),
                    ResourceUse::buffer(&s.clips, Access::READ),
                    ResourceUse::buffer(&s.slots, Access::READ),
                    ResourceUse::buffer(&s.cmds, Access::WRITE),
                ],
                per_node,
                1,
            ),
            "bin_count" => dispatch(
                pass,
                &p.bin_count,
                &[ids.cmds, ids.tile_count],
                s.frame_ids[0],
                &[
                    ResourceUse::buffer(&s.cmds, Access::READ),
                    ResourceUse::buffer(&s.tile_count, Access::READ | Access::WRITE),
                ],
                cmd_groups.0,
                cmd_groups.1,
            ),
            "scan" => dispatch(
                pass,
                &p.scan,
                &[ids.tile_count, ids.tile_start],
                s.frame_ids[0],
                &[
                    ResourceUse::buffer(&s.tile_count, Access::READ | Access::WRITE),
                    ResourceUse::buffer(&s.tile_start, Access::WRITE),
                ],
                1,
                1,
            ),
            "bin_fill" => dispatch(
                pass,
                &p.bin_fill,
                &[
                    ids.cmds,
                    ids.tile_count,
                    ids.tile_start,
                    ids.tile_list,
                    ids.stats,
                ],
                s.frame_ids[0],
                &[
                    ResourceUse::buffer(&s.cmds, Access::READ),
                    ResourceUse::buffer(&s.tile_start, Access::READ),
                    ResourceUse::buffer(&s.tile_count, Access::READ | Access::WRITE),
                    ResourceUse::buffer(&s.tile_list, Access::WRITE),
                    ResourceUse::buffer(&s.stats, Access::READ | Access::WRITE),
                ],
                cmd_groups.0,
                cmd_groups.1,
            ),
            "bin_sort" => dispatch(
                pass,
                &p.bin_sort,
                &[ids.tile_count, ids.tile_start, ids.tile_list],
                s.frame_ids[0],
                &[
                    ResourceUse::buffer(&s.tile_count, Access::READ),
                    ResourceUse::buffer(&s.tile_start, Access::READ),
                    ResourceUse::buffer(&s.tile_list, Access::READ | Access::WRITE),
                ],
                groups_count(tile_total, WORKGROUP),
                1,
            ),
            "raster" => dispatch(
                pass,
                &p.raster,
                &[
                    ids.cmds,
                    ids.tile_count,
                    ids.tile_start,
                    ids.tile_list,
                    ids.target,
                    ids.atlas,
                ],
                s.frame_ids[0],
                &[
                    ResourceUse::buffer(&s.cmds, Access::READ),
                    ResourceUse::buffer(&s.tile_count, Access::READ),
                    ResourceUse::buffer(&s.tile_start, Access::READ),
                    ResourceUse::buffer(&s.tile_list, Access::READ),
                    ResourceUse::texture(&s.atlas, Access::READ | Access::SAMPLED),
                    ResourceUse::texture(&s.target, Access::Write),
                ],
                s.tiles[0],
                s.tiles[1],
            ),
            unknown => return Err(RendererError::UnknownStage(unknown.to_string())),
        }
        Ok(())
    }

    /// 描画結果のテクスチャ (`Rgba8Unorm`)。`load` 前は `None`。
    #[must_use]
    pub(crate) fn target(&self) -> Option<&Texture> {
        self.state.as_ref().map(|s| &s.target)
    }
}

/// One dispatch: pipeline + bindless ids + Frame push words + declared uses.
fn dispatch(
    pass: &mut ComputePass<'_>,
    pipeline: &ComputePipeline,
    bindings: &[BindlessId],
    frame_id: BindlessId,
    uses: &[ResourceUse<'_>],
    x: u32,
    y: u32,
) {
    pass.set_pipeline(pipeline);
    // Frame is the last shader parameter in every entry point.
    let mut all = [frame_id; 8];
    all[..bindings.len()].copy_from_slice(bindings);
    pass.set_bindings(&all[..=bindings.len()], &[]);
    pass.declare_uses(uses);
    pass.dispatch_workgroups(x, y, 1);
}

#[cfg(test)]
mod stride_tests {
    use super::gpu_types;

    /// 全 GPU 型の storage stride 監査。host サイズと異なる型は
    /// encode + stride 追随の確保が必須 (Node/Paint/GlyphRaw)。
    #[test]
    fn storage_strides_match_buffer_allocation() {
        let stride = |t: &ngpu::api::GpuType<'_>| t.storage_stride().expect("stride");
        assert_eq!(stride(&gpu_types::LayoutNode::GPU_TYPE), 144);
        assert_eq!(stride(&gpu_types::Paint::GPU_TYPE), 112);
        assert_eq!(stride(&gpu_types::LayoutRect::GPU_TYPE), 16);
        assert_eq!(stride(&gpu_types::ClipRect::GPU_TYPE), 20);
        assert_eq!(stride(&gpu_types::Cmd::GPU_TYPE), 176);
        assert_eq!(stride(&gpu_types::GlyphRaw::GPU_TYPE), 32);
        assert_eq!(stride(&gpu_types::Frame::GPU_TYPE), 40);
    }
}
