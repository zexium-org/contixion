use super::*;

pub(super) mod gpu_types {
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
            pub source: u32,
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
    // Per-frame Broadcast parameters (32 B). Exact counts, never capacities: every shader
    // loop is bounded by these, which is what makes over-capacity buffers inert.
    // Per-level ranges are push words in measure/place, not fields here.
    ngpu::gpu_struct! {
        pub struct Frame {
            pub view_w: f32,
            pub view_h: f32,
            pub node_count: u32,
            pub tiles_x: u32,
            pub tiles_y: u32,
            pub list_capacity: u32,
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
    assert!(size_of::<Frame>() == 32);
};

pub(super) const GPU_TYPES: &[ngpu::api::reflection::GpuType<'static>] = &[
    gpu_types::LayoutNode::GPU_TYPE,
    gpu_types::Paint::GPU_TYPE,
    gpu_types::LayoutRect::GPU_TYPE,
    gpu_types::ClipRect::GPU_TYPE,
    gpu_types::Cmd::GPU_TYPE,
    gpu_types::GlyphRaw::GPU_TYPE,
    Frame::GPU_TYPE,
];
