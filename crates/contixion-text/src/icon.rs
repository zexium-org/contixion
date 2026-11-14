//! アイコンのラスタライズ。`IconData` の各レイヤーを `px` × `px` の R8 カバレッジへ合成する。

use contixion_icons::{IconName, data};
use swash::zeno::{Format, Mask, Origin, Transform};

/// 戻り値は `px * px` byte。レイヤーは同色の source-over で重ねる。
pub(crate) fn rasterize(name: IconName, px: u32) -> Vec<u8> {
    let icon = data(name);
    let [sx, sy] = [px as f32 / icon.view_box[0], px as f32 / icon.view_box[1]];
    let mut coverage = vec![0.0f32; (px * px) as usize];
    for layer in icon.layers {
        let [a, b, c, d, e, f] = layer.matrix;
        let matrix =
            Transform::new(a, b, c, d, e, f).then(&Transform::new(sx, 0.0, 0.0, sy, 0.0, 0.0));
        let (mask, placement) = Mask::new(layer.d)
            .size(px, px)
            .origin(Origin::TopLeft)
            .format(Format::Alpha)
            .transform(Some(matrix))
            .render();
        debug_assert_eq!((placement.width, placement.height), (px, px));
        for (dst, &src) in coverage.iter_mut().zip(&mask) {
            let s = f32::from(src) / 255.0 * layer.opacity;
            *dst += s * (1.0 - *dst);
        }
    }
    coverage.iter().map(|c| (c * 255.0).round() as u8).collect()
}
