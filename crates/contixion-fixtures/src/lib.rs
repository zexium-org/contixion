//! tests と benches が共有する日本語・英語・アラビア語の混在文字列と、その密配置シーン。
#![allow(
    clippy::multiple_crate_versions,
    reason = "上流依存 (winit・wgpu・fontique 等) の重複版数で、本 crate では解消できない"
)]

use contixion_text::{FontSystem, Scene, SceneError, Shaper, TextError, TextStyle};

/// `dense_scene` の失敗。
#[derive(Debug, thiserror::Error)]
pub enum FixtureError {
    #[error(transparent)]
    Shape(#[from] TextError),
    #[error(transparent)]
    Scene(#[from] SceneError),
}

const JA: [&str; 12] = [
    "日本語の文字",
    "動画編集",
    "映像制作の工程",
    "時間軸の表示",
    "画面の描画",
    "拡張機能",
    "高速な処理",
    "品質の確認",
    "並列計算",
    "設定画面",
    "書体の選択",
    "字形の輪郭",
];
const EN: [&str; 12] = [
    "timeline", "render", "frame", "layout", "shader", "glyph", "atlas", "outline", "kerning",
    "bidi", "cluster", "weight",
];
const AR: [&str; 8] = [
    "مرحبا بالعالم",
    "تحرير الفيديو",
    "الخط العربي",
    "واجهة المستخدم",
    "عرض النص",
    "اللغة العربية",
    "سرعة المعالجة",
    "جودة الصورة",
];

/// 各行に日本語 2 語、英語 2 語、アラビア語 1 語を並べる。同じ `count` なら同じ結果になる。
#[must_use]
pub fn mixed_lines(count: usize) -> Vec<String> {
    let mut state = 0x9e37_79b9u32;
    let mut pick = |words: &[&'static str]| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        words
            .get((state >> 8) as usize % words.len().max(1))
            .copied()
            .unwrap_or_default()
    };
    (0..count)
        .map(|_| {
            format!(
                "{}{} {} {} {}",
                pick(&JA),
                pick(&JA),
                pick(&EN),
                pick(&EN),
                pick(&AR),
            )
        })
        .collect()
}

/// `value` は 2^24 以下。
#[expect(
    clippy::cast_precision_loss,
    reason = "引数は 2^24 以下で f32 が厳密に表せる"
)]
const fn usize_f32(value: usize) -> f32 {
    value as f32
}

/// 小数部を切り捨てる。負値と `NaN` は 0 に飽和する。
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` の float から整数への変換は飽和し、負値と NaN は 0 になる"
)]
const fn f32_usize(value: f32) -> usize {
    value as usize
}

/// `count` 行を `view` に列優先で隙間なく並べたシーン。黒い文字、クリップは `view` 全体、所属ノードは 0。
///
/// # Errors
///
/// シェーピングまたは配置に失敗すると `FixtureError` を返す。
pub fn dense_scene(
    fonts: &mut FontSystem,
    count: usize,
    view: [f32; 2],
    style: &TextStyle,
) -> Result<Scene, FixtureError> {
    let mut shaper = Shaper::new();
    let texts = mixed_lines(count);
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    let lines = shaper.shape_many(fonts, &refs, style)?;
    let Some(first) = lines.first() else {
        return Ok(Scene::new(2048));
    };
    let height = (first.ascent + first.descent).ceil();
    let rows = f32_usize((view[1] / height).floor());
    let column = view[0] / usize_f32(count.div_ceil(rows));
    let mut scene = Scene::new(2048);
    for (i, line) in lines.iter().enumerate() {
        let origin = [
            usize_f32(i / rows).mul_add(column, 2.0),
            usize_f32(i % rows).mul_add(height, first.ascent.round()),
        ];
        scene.push_line(
            fonts,
            line,
            origin,
            [0.0, 0.0, 0.0, 1.0],
            [0.0, 0.0, view[0], view[1]],
            0,
        )?;
    }
    Ok(scene)
}
