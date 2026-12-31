use bytemuck::{Pod, Zeroable};

/// 値が未指定であることを示す。`size` と `basis` に使う。
pub const AUTO: f32 = -1.0;

/// 親を持たないノードの `parent_index`。
pub const NONE: u32 = u32::MAX;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum LayoutKind {
    /// 子を `padding` 内の左上に重ねる。
    Box = 0,
    /// 子を `axis` 方向に並べる。
    Stack = 1,
    Grid = 2,
    Layer = 3,
    /// Box と同じ配置。子孫を自身の矩形で切り取る。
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
    /// 交差軸の `size` が `AUTO` の子を、親の内側いっぱいに伸ばす。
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

/// レイアウトノード (GPU バッファ互換)。
///
/// 配列の添字: `size`, `min`, `max`, `scroll` は [x, y]。`padding`, `margin`, `border` は [左, 上, 右, 下]。
/// `margin` は負にできる。子は親の原点より左・上に置かれ、`Clip` の外側は描かれない。
/// `parent_index`, `child_start`, `child_count` (`Tree::children` 内の範囲) は `TreeBuilder` が設定する。
/// `scroll` は `kind == Clip` のノードだけが使い、子の原点を `-scroll` だけ移動する。自身の矩形と `Clip` 矩形は動かない。
/// 構造体の大きさは `contixion-gpu` の `shader.wgsl` の `Node` と一致させる (4 byte × 31)。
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

/// 塗りの出どころ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum FillSource {
    /// `fill` から `fill_end` への補間。
    Color = 0,
    /// レンダラーに設定した画像を矩形いっぱいに伸縮し、`fill` を乗算する。値 1 はグリフの命令が使う。
    Image = 2,
    /// 矩形の左上から右下への線分。太さは `shadow_spread`、色は `fill`。
    SegmentDown = 3,
    /// 矩形の左下から右上への線分。`SegmentDown` と同じ指定。
    SegmentUp = 4,
}

/// レイアウト出力: 矩形。
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct LayoutRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// クリップ出力: 描画に適用するクリップ矩形 [x0, y0, x1, y1] と可視フラグ (0 / 1)。
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct ClipRect {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub visible: u32,
}

/// 見た目。色は RGBA (straight alpha)。ブレンドは色空間変換なしで行う。
///
/// `corner_radius` は [左上, 右上, 右下, 左下]。
/// 塗りは `fill` から `fill_end` へ `gradient_angle` (rad) 方向に補間する。
/// 0 は左から右、π/2 は上から下。単色は `fill_end == fill`。
/// 影は `shadow_color[3] > 0` で有効。矩形を `shadow_offset` だけ移動し `shadow_spread` だけ拡大し、
/// 境界の ±`shadow_blur` の範囲で透明度を減衰させる。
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
    /// `FillSource` の値。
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

    /// 矩形・影を含む描画範囲 [x0, y0, x1, y1]。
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
