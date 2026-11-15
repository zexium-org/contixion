//! アイコンのラスタライズ。`IconData` の各レイヤーを `px` × `px` の R8 カバレッジへ合成する。

use contixion_icons::{IconName, data};
use swash::zeno::{Format, Mask, Origin, Transform};

use crate::num::{u32_f32, unit_u8};

/// 戻り値は `px * px` byte。レイヤーは同色の source-over で重ねる。
pub fn rasterize(name: IconName, px: u32) -> Vec<u8> {
    let icon = data(name);
    let [sx, sy] = [
        u32_f32(px) / icon.view_box[0],
        u32_f32(px) / icon.view_box[1],
    ];
    let mut coverage = vec![0.0f32; (px * px) as usize];
    for layer in icon.layers {
        let [m11, m12, m21, m22, tx, ty] = layer.matrix;
        let matrix = Transform::new(m11, m12, m21, m22, tx, ty)
            .then(&Transform::new(sx, 0.0, 0.0, sy, 0.0, 0.0));
        let (mask, placement) = Mask::new(layer.d)
            .size(px, px)
            .origin(Origin::TopLeft)
            .format(Format::Alpha)
            .transform(Some(matrix))
            .render();
        debug_assert_eq!((placement.width, placement.height), (px, px));
        for (dst, &src) in coverage.iter_mut().zip(&mask) {
            let source = f32::from(src) / 255.0 * layer.opacity;
            *dst = source.mul_add(1.0 - *dst, *dst);
        }
    }
    coverage.into_iter().map(unit_u8).collect()
}
