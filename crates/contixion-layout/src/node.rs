use bytemuck::{Pod, Zeroable};

pub const AUTO: f32 = -1.0;

pub const NONE: u32 = u32::MAX;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum LayoutKind {
    Box = 0,
    Stack = 1,
    Grid = 2,
    Layer = 3,
    Clip = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Axis {
    Row = 0,
    Column = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Align {
    Start = 0,
    Center = 1,
    End = 2,
    /// Stretches children with `AUTO` cross size to the parent.
    Stretch = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Justify {
    Start = 0,
    Center = 1,
    End = 2,
    SpaceBetween = 3,
}

/// GPU buffer compatible. `size`, `min`, `max`, `scroll` are [x, y]; `padding`, `margin`, `border`
/// are [left, top, right, bottom]. Negative margins are allowed. `scroll` applies only to `Clip`
/// nodes. The size (4 B x 31) must match the shader's `Node`.
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
#[repr(C)]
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

impl Default for LayoutNode {
    fn default() -> Self {
        Self {
            parent_index: NONE,
            child_start: 0,
            child_count: 0,
            kind: LayoutKind::Box as u32,
            size: [AUTO; 2],
            min: [0.0; 2],
            max: [f32::MAX; 2],
            padding: [0.0; 4],
            margin: [0.0; 4],
            border: [0.0; 4],
            gap: 0.0,
            axis: Axis::Row as u32,
            align: Align::Start as u32,
            justify: Justify::Start as u32,
            grow: 0.0,
            shrink: 1.0,
            basis: AUTO,
            scroll: [0.0; 2],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum FillSource {
    Color = 0,
    /// The image is stretched to the rect and multiplied by `fill`; glyph commands use value 1.
    Image = 2,
    /// Thickness is `shadow_spread`, color is `fill`.
    SegmentDown = 3,
    SegmentUp = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct LayoutRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Clip rect [x0, y0, x1, y1] and visibility flag (0 / 1).
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct ClipRect {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub visible: u32,
}

/// Straight-alpha RGBA, blended without color space conversion.
/// `corner_radius` is [top-left, top-right, bottom-right, bottom-left].
/// `gradient_angle` is in radians (0 = left to right, π/2 = top to bottom).
/// The shadow is enabled when `shadow_color[3] > 0`.
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
#[repr(C)]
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

impl Default for Paint {
    fn default() -> Self {
        Self::solid([0.0; 4])
    }
}

impl Paint {
    #[must_use]
    pub const fn solid(color: [f32; 4]) -> Self {
        Self {
            fill: color,
            fill_end: color,
            border_color: [0.0; 4],
            shadow_color: [0.0; 4],
            corner_radius: [0.0; 4],
            shadow_offset: [0.0; 2],
            shadow_blur: 0.0,
            shadow_spread: 0.0,
            gradient_angle: 0.0,
            source: FillSource::Color as u32,
        }
    }

    #[must_use]
    pub fn bounds(&self, rect: &LayoutRect) -> [f32; 4] {
        let mut b = [rect.x, rect.y, rect.x + rect.width, rect.y + rect.height];
        if self.shadow_color[3] > 0.0 {
            let e = self.shadow_spread + self.shadow_blur;
            b[0] = b[0].min(rect.x + self.shadow_offset[0] - e);
            b[1] = b[1].min(rect.y + self.shadow_offset[1] - e);
            b[2] = b[2].max(rect.x + rect.width + self.shadow_offset[0] + e);
            b[3] = b[3].max(rect.y + rect.height + self.shadow_offset[1] + e);
        }
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_bounds(actual: [f32; 4], expected: [f32; 4]) {
        assert!(
            actual
                .iter()
                .zip(expected)
                .all(|(left, right)| (left - right).abs() < f32::EPSILON),
            "{actual:?} != {expected:?}"
        );
    }

    #[test]
    fn layout_node_is_31_words() {
        assert_eq!(std::mem::size_of::<LayoutNode>(), 31 * 4);
    }

    #[test]
    fn bounds_without_shadow_equals_rect() {
        let r = LayoutRect {
            x: 1.0,
            y: 2.0,
            width: 3.0,
            height: 4.0,
        };
        assert_bounds(Paint::solid([1.0; 4]).bounds(&r), [1.0, 2.0, 4.0, 6.0]);
    }

    #[test]
    fn bounds_with_shadow_unions_shadow_rect() {
        let r = LayoutRect {
            x: 10.0,
            y: 10.0,
            width: 10.0,
            height: 10.0,
        };
        let p = Paint {
            shadow_color: [0.0, 0.0, 0.0, 1.0],
            shadow_offset: [2.0, 3.0],
            shadow_blur: 4.0,
            shadow_spread: 1.0,
            ..Paint::default()
        };
        assert_bounds(p.bounds(&r), [7.0, 8.0, 27.0, 28.0]);
    }
}
