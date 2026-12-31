//! アイコンのラスタライズ。`IconData` の各レイヤーを `px` × `px` の R8 カバレッジへ合成する。

use contixion_icons::IconData;
use swash::zeno::{Format, Mask, Origin, Transform};

use crate::num::{u32_f32, unit_u8};

/// 戻り値は `px * px` byte。レイヤーは同色の source-over で重ねる。
/// `view_box` が正方形でないアイコン (UiGripper 等) も、縦横比を保って
/// 中央へ置く。軸ごとに別々の倍率を掛けると形が歪む。
pub fn rasterize(icon: &IconData, px: u32) -> Vec<u8> {
    let side = u32_f32(px);
    let scale = side / icon.view_box[0].max(icon.view_box[1]);
    let offset = [
        (side - icon.view_box[0] * scale) / 2.0,
        (side - icon.view_box[1] * scale) / 2.0,
    ];
    let mut coverage = vec![0.0f32; (px * px) as usize];
    for layer in icon.layers {
        let [m11, m12, m21, m22, tx, ty] = layer.matrix;
        let matrix = Transform::new(m11, m12, m21, m22, tx, ty).then(&Transform::new(
            scale, 0.0, 0.0, scale, offset[0], offset[1],
        ));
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

#[cfg(test)]
mod tests {
    use contixion_icons::{IconName, data};

    use super::rasterize;

    fn bbox(icon: &super::IconData, px: u32) -> [u32; 4] {
        let pixels = rasterize(icon, px);
        let mut bounds = [px, px, 0, 0];
        for y in 0..px {
            for x in 0..px {
                if pixels[(y * px + x) as usize] > 32 {
                    bounds[0] = bounds[0].min(x);
                    bounds[1] = bounds[1].min(y);
                    bounds[2] = bounds[2].max(x);
                    bounds[3] = bounds[3].max(y);
                }
            }
        }
        bounds
    }

    #[test]
    fn non_square_view_box_keeps_aspect() {
        // UiGripper は viewBox 24x4。軸別倍率だと縦へ 6 倍に伸びる。
        let gripper = data(IconName::UiGripper);
        assert_eq!(gripper.view_box, [24.0, 4.0]);
        let [x0, y0, x1, y1] = bbox(gripper, 48);
        assert!(x1 - x0 > (y1 - y0) * 3, "bbox x{x0}..{x1} y{y0}..{y1}");
        // 中央に置かれる。
        assert!(y0 > 12 && y1 < 36, "bbox y{y0}..{y1}");
    }

    #[test]
    fn square_icon_fills_canvas() {
        let [x0, y0, x1, y1] = bbox(data(IconName::InfoCircle), 36);
        assert!(x1 - x0 > 28 && y1 - y0 > 28, "bbox x{x0}..{x1} y{y0}..{y1}");
    }
}
