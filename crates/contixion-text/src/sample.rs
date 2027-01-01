//! Mixed Japanese / English / Arabic strings for measurement and tests.

const JA: [&str; 12] = [
    "\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{6587}\u{5b57}",
    "\u{52d5}\u{753b}\u{7de8}\u{96c6}",
    "\u{6620}\u{50cf}\u{5236}\u{4f5c}\u{306e}\u{5de5}\u{7a0b}",
    "\u{6642}\u{9593}\u{8ef8}\u{306e}\u{8868}\u{793a}",
    "\u{753b}\u{9762}\u{306e}\u{63cf}\u{753b}",
    "\u{62e1}\u{5f35}\u{6a5f}\u{80fd}",
    "\u{9ad8}\u{901f}\u{306a}\u{51e6}\u{7406}",
    "\u{54c1}\u{8cea}\u{306e}\u{78ba}\u{8a8d}",
    "\u{4e26}\u{5217}\u{8a08}\u{7b97}",
    "\u{8a2d}\u{5b9a}\u{753b}\u{9762}",
    "\u{66f8}\u{4f53}\u{306e}\u{9078}\u{629e}",
    "\u{5b57}\u{5f62}\u{306e}\u{8f2a}\u{90ed}",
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

#[must_use]
pub fn mixed_lines(count: usize) -> Vec<String> {
    let mut state = 0x9e37_79b9u32;
    let mut next = |n: usize| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 8) as usize % n
    };
    (0..count)
        .map(|_| {
            format!(
                "{}{} {} {} {}",
                JA[next(JA.len())],
                JA[next(JA.len())],
                EN[next(EN.len())],
                EN[next(EN.len())],
                AR[next(AR.len())],
            )
        })
        .collect()
}

use crate::num::{f32_usize, usize_f32};
use crate::{FontSystem, Scene, Shaper, TextStyle};

pub fn dense_scene(
    fonts: &mut FontSystem,
    count: usize,
    view: [f32; 2],
    style: &TextStyle,
) -> Scene {
    let mut shaper = Shaper::new();
    let lines: Vec<_> = mixed_lines(count)
        .iter()
        .map(|t| shaper.shape(fonts, t, style).expect("shape"))
        .collect();
    let height = (lines[0].ascent + lines[0].descent).ceil();
    let rows = f32_usize((view[1] / height).floor());
    let column = view[0] / usize_f32(count.div_ceil(rows));
    let mut scene = Scene::new(2048);
    for (i, line) in lines.iter().enumerate() {
        let origin = [
            usize_f32(i / rows).mul_add(column, 2.0),
            usize_f32(i % rows).mul_add(height, lines[0].ascent.round()),
        ];
        scene
            .push_line(
                fonts,
                line,
                origin,
                [0.0, 0.0, 0.0, 1.0],
                [0.0, 0.0, view[0], view[1]],
                0,
            )
            .expect("push");
    }
    scene
}
