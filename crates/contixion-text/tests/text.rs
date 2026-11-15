use contixion_fixtures::mixed_lines;
use contixion_text::{FontSystem, Scene, ShapedLine, Shaper, TextStyle};

const CLIP: [f32; 4] = [0.0, 0.0, 4096.0, 4096.0];
const WHITE: [f32; 4] = [1.0; 4];

fn system() -> FontSystem {
    FontSystem::system().expect("system fonts")
}

fn style(size: f32) -> TextStyle {
    TextStyle {
        size,
        ..TextStyle::default()
    }
}

fn shape(fonts: &mut FontSystem, text: &str, size: f32) -> ShapedLine {
    Shaper::new().shape(fonts, text, &style(size)).unwrap()
}

#[test]
fn default_font_resolves() {
    let mut fonts = system();
    let default = fonts.default_font();
    assert!(fonts.family(default).is_some());
}

#[test]
fn glyphs_use_fonts_that_contain_the_character() {
    let mut fonts = system();
    let text = "a日ع";
    let line = shape(&mut fonts, text, 16.0);
    for g in &line.glyphs {
        let ch = text[g.cluster as usize..].chars().next().unwrap();
        assert!(
            fonts.has_glyph(g.font, ch),
            "{ch:?} missing in {:?}",
            fonts.family(g.font)
        );
        assert_ne!(g.glyph, 0, "{ch:?} maps to .notdef");
    }
}

#[test]
fn right_to_left_run_is_in_visual_order() {
    let mut fonts = system();
    let text = "abc \u{627}\u{644}\u{639}\u{631}\u{628}\u{64a}\u{629} def";
    let line = shape(&mut fonts, text, 16.0);
    let clusters: Vec<u32> = line.glyphs.iter().map(|g| g.cluster).collect();
    let arabic_start = u32::try_from(text.find('\u{627}').unwrap()).unwrap();
    let arabic_end = u32::try_from(text.find(" def").unwrap()).unwrap();
    let arabic: Vec<u32> = clusters
        .iter()
        .copied()
        .filter(|c| (arabic_start..arabic_end).contains(c))
        .collect();
    assert!(arabic.len() >= 2);
    assert!(arabic.windows(2).all(|w| w[0] >= w[1]), "{arabic:?}");
    let latin: Vec<u32> = clusters
        .iter()
        .copied()
        .filter(|c| *c < arabic_start || *c >= arabic_end)
        .collect();
    assert!(latin.windows(2).all(|w| w[0] <= w[1]), "{latin:?}");
}

#[test]
fn glyph_positions_are_monotonic_and_width_is_sum_of_advances() {
    let mut fonts = system();
    let line = shape(&mut fonts, "日本語 English العربية", 20.0);
    let sum: f32 = line.glyphs.iter().map(|g| g.advance).sum();
    assert!((line.width - sum).abs() < 1e-3);
    assert!(line.glyphs.windows(2).all(|w| w[1].x >= w[0].x - 1e-3));
    assert!(line.width > 0.0 && line.ascent > 0.0);
}

#[test]
fn wrap_respects_width_and_mandatory_breaks() {
    let mut fonts = system();
    let mut shaper = Shaper::new();
    let st = style(16.0);
    let text = "alpha beta gamma delta epsilon\nzeta";
    let full = shaper
        .shape(&mut fonts, "alpha beta gamma delta epsilon", &st)
        .unwrap()
        .width;
    let max = full / 3.0;
    let lines = shaper.wrap(&mut fonts, text, &st, max).unwrap();
    assert!(lines.len() >= 4, "{}", lines.len());
    for l in &lines {
        let words = text[l.range.clone()].split_whitespace().count();
        assert!(l.width <= max + 0.5 || words == 1, "{} > {max}", l.width);
    }
    assert_eq!(&text[lines.last().unwrap().range.clone()], "zeta");
    let joined: String = lines
        .iter()
        .map(|l| text[l.range.clone()].to_owned())
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(
        joined.split_whitespace().collect::<Vec<_>>(),
        text.split_whitespace().collect::<Vec<_>>()
    );
}

#[test]
fn wrap_breaks_between_japanese_characters() {
    let mut fonts = system();
    let mut shaper = Shaper::new();
    let st = style(16.0);
    let text = "日本語の文字を折り返す処理の確認";
    let lines = shaper.wrap(&mut fonts, text, &st, 16.0 * 6.0).unwrap();
    assert!(lines.len() >= 3);
    assert!(lines.iter().all(|l| l.width <= 16.0f32.mul_add(6.0, 0.5)));
}

#[test]
fn atlas_quantizes_to_quarter_pixels() {
    let mut fonts = system();
    let line = shape(&mut fonts, "l", 24.0);
    let mut scene = Scene::new(1024);
    for x in [10.0, 10.1, 10.5, 10.9] {
        scene
            .push_line(&fonts, &line, [x, 50.0], WHITE, CLIP, 0)
            .unwrap();
    }
    let at: Vec<_> = scene.glyphs().iter().map(|g| g.atlas).collect();
    assert_eq!(at[0], at[1]);
    assert_ne!(at[0], at[2]);
    assert_ne!(at[2], at[3]);
}

#[test]
fn instances_keep_their_node() {
    let mut fonts = system();
    let line = shape(&mut fonts, "ab", 16.0);
    let mut scene = Scene::new(256);
    scene
        .push_line(&fonts, &line, [0.0, 20.0], WHITE, CLIP, 7)
        .unwrap();
    assert!(scene.glyphs().iter().all(|g| g.node == 7));
}

#[test]
fn variable_weight_changes_advance_and_pixels() {
    let Ok(mut fonts) = FontSystem::with_default_family(Some("Lora")) else {
        return;
    };
    if fonts.family(fonts.default_font()).as_deref() != Some("Lora") {
        return;
    }
    let mut shaper = Shaper::new();
    let light = TextStyle {
        size: 32.0,
        weight: 400.0,
    };
    let bold = TextStyle {
        size: 32.0,
        weight: 700.0,
    };
    let a = shaper.shape(&mut fonts, "Hamburg", &light).unwrap();
    let b = shaper.shape(&mut fonts, "Hamburg", &bold).unwrap();
    assert!(b.width > a.width, "{} <= {}", b.width, a.width);
    let mut s400 = Scene::new(512);
    let mut s700 = Scene::new(512);
    s400.push_line(&fonts, &a, [0.0, 40.0], WHITE, CLIP, 0)
        .unwrap();
    s700.push_line(&fonts, &b, [0.0, 40.0], WHITE, CLIP, 0)
        .unwrap();
    let ink = |s: &Scene| {
        s.atlas()
            .pixels()
            .iter()
            .map(|p| u64::from(*p))
            .sum::<u64>()
    };
    assert!(ink(&s700) > ink(&s400));
}

#[test]
fn mixed_sample_lines_shape_without_notdef() {
    let mut fonts = system();
    let mut shaper = Shaper::new();
    let st = style(12.0);
    let mut missing = 0usize;
    for text in mixed_lines(50) {
        let line = shaper.shape(&mut fonts, &text, &st).unwrap();
        missing += line.glyphs.iter().filter(|g| g.glyph == 0).count();
    }
    assert_eq!(missing, 0);
}

#[test]
fn shape_cache_returns_the_uncached_result() {
    let mut fonts = system();
    let mut shaper = Shaper::new();
    let st = style(14.0);
    let text = "日本語 English العربية";
    let first = shaper.shape(&mut fonts, text, &st).unwrap();
    let second = shaper.shape(&mut fonts, text, &st).unwrap();
    let fresh = Shaper::new().shape(&mut fonts, text, &st).unwrap();
    assert_eq!(first, second);
    assert_eq!(first, fresh);
}

#[test]
fn shape_cache_separates_size_and_weight() {
    let mut fonts = system();
    let mut shaper = Shaper::new();
    let small = shaper.shape(&mut fonts, "Hamburg", &style(12.0)).unwrap();
    let large = shaper.shape(&mut fonts, "Hamburg", &style(24.0)).unwrap();
    assert!(large.width > small.width * 1.5);
    assert!((large.style.size - 24.0).abs() < f32::EPSILON);
    let again = shaper.shape(&mut fonts, "Hamburg", &style(12.0)).unwrap();
    assert_eq!(again, small);
}

#[test]
fn shape_cache_stays_correct_after_eviction() {
    let mut fonts = system();
    let mut shaper = Shaper::new();
    let st = style(12.0);
    let first = shaper.shape(&mut fonts, "0", &st).unwrap();
    for i in 1..9000 {
        shaper.shape(&mut fonts, &i.to_string(), &st).unwrap();
    }
    assert_eq!(shaper.shape(&mut fonts, "0", &st).unwrap(), first);
}

#[test]
fn font_systems_have_distinct_ids() {
    assert_ne!(system().id(), system().id());
}

#[test]
fn atlas_revision_changes_only_when_pixels_change() {
    let mut fonts = system();
    let line = shape(&mut fonts, "ab", 16.0);
    let other = shape(&mut fonts, "cd", 16.0);
    let mut scene = Scene::new(256);
    let empty = scene.atlas().revision();
    scene
        .push_line(&fonts, &line, [0.0, 20.0], WHITE, CLIP, 0)
        .unwrap();
    let written = scene.atlas().revision();
    assert_ne!(written, empty);
    scene
        .push_line(&fonts, &line, [0.0, 40.0], WHITE, CLIP, 0)
        .unwrap();
    assert_eq!(scene.atlas().revision(), written);
    scene.clear();
    scene
        .push_line(&fonts, &line, [0.0, 20.0], WHITE, CLIP, 0)
        .unwrap();
    assert_eq!(scene.atlas().revision(), written);
    scene
        .push_line(&fonts, &other, [0.0, 20.0], WHITE, CLIP, 0)
        .unwrap();
    assert_ne!(scene.atlas().revision(), written);
    assert_ne!(Scene::new(256).atlas().revision(), empty);
}

#[test]
fn glyph_revision_changes_on_push_and_clear() {
    let mut fonts = system();
    let line = shape(&mut fonts, "ab", 16.0);
    let mut scene = Scene::new(256);
    let empty = scene.glyph_revision();
    scene
        .push_line(&fonts, &line, [0.0, 20.0], WHITE, CLIP, 0)
        .unwrap();
    let pushed = scene.glyph_revision();
    assert_ne!(pushed, empty);
    assert_eq!(scene.glyph_revision(), pushed);
    scene.clear();
    assert_ne!(scene.glyph_revision(), pushed);
    assert_ne!(Scene::new(256).glyph_revision(), empty);
}
