//! contixion-layout: UI ツリーとレイアウト入力。
//!
//! GPU バッファ形式でのレイアウト入力を定義する。

use bytemuck::{Pod, Zeroable};

/// レイアウト種別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum LayoutKind {
    Box = 0,
    Stack = 1,
    Grid = 2,
    Layer = 3,
    Clip = 4,
}

/// レイアウトノード (GPU バッファ互換)。
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct LayoutNode {
    pub parent_index: u32,
    pub kind: u32, // LayoutKind
    pub width: f32,
    pub height: f32,
    pub min_width: f32,
    pub max_width: f32,
    pub min_height: f32,
    pub max_height: f32,
    pub padding: [f32; 4],
    pub margin: [f32; 4],
    pub border: [f32; 4],
    pub gap: f32,
    pub stack_axis: u32, // 0 = row, 1 = column
    pub align: u32,
    pub justify: u32,
    pub grow: f32,
    pub shrink: f32,
    pub basis: f32,
    pub corner_radius: [f32; 4],
    pub clip: u32,
}

impl Default for LayoutNode {
    fn default() -> Self {
        Self {
            parent_index: 0,
            kind: 0,
            width: f32::NAN,
            height: f32::NAN,
            min_width: 0.0,
            max_width: f32::INFINITY,
            min_height: 0.0,
            max_height: f32::INFINITY,
            padding: [0.0; 4],
            margin: [0.0; 4],
            border: [0.0; 4],
            gap: 0.0,
            stack_axis: 0,
            align: 0,
            justify: 0,
            grow: 0.0,
            shrink: 1.0,
            basis: 0.0,
            corner_radius: [0.0; 4],
            clip: 0,
        }
    }
}

/// レイアウト出力: 矩形。
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct LayoutRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub visible: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_node_default() {
        let node = LayoutNode::default();
        assert_eq!(node.parent_index, 0);
    }
}
