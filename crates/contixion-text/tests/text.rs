use std::error::Error;
use std::ops::Range;

use contixion_fixtures::mixed_lines;
use contixion_text::{FontSystem, Scene, ShapedLine, Shaper, TextStyle};

type TestResult = Result<(), Box<dyn Error>>;

const CLIP: [f32; 4] = [0.0, 0.0, 4096.0, 4096.0];
const WHITE: [f32; 4] = [1.0; 4];

fn system() -> Result<FontSystem, Box<dyn Error>> {
    Ok(FontSystem::system()?)
}

fn style(size: f32) -> TextStyle {
    TextStyle {
        size,
        ..TextStyle::default()
    }
}

fn shape(fonts: &mut FontSystem, text: &str, size: f32) -> Result<ShapedLine, Box<dyn Error>> {
    Ok(Shaper::new().shape(fonts, text, &style(size))?)
}

fn slice<'a>(text: &'a str, range: &Range<usize>) -> Result<&'a str, Box<dyn Error>> {
    text.get(range.clone())
        .ok_or_else(|| format!("range {range:?} is not on a char boundary").into())
}

fn is_sorted_by_pair(values: &[u32], ordered: impl Fn(u32, u32) -> bool) -> bool {
    values
        .windows(2)
        .all(|w| matches!(w, &[a, b] if ordered(a, b)))
}

#[test]
fn default_font_resolves() -> TestResult {
    let mut fonts = system()?;
    let default = fonts.default_font();
    assert!(fonts.family(default).is_some());
    Ok(())
}

#[test]
fn glyphs_use_fonts_that_contain_the_character() -> TestResult {
    let mut fonts = system()?;
    let text = "a\u{65e5}ع";
    let line = shape(&mut fonts, text, 16.0)?;
    for g in &line.glyphs {
        let ch = text
            .get(g.cluster as usize..)
            .and_then(|rest| rest.chars().next())
            .ok_or("cluster outside text")?;
        assert!(
            fonts.has_glyph(g.font, ch),
            "{ch:?} missing in {:?}",
            fonts.family(g.font)
        );
        assert_ne!(g.glyph, 0, "{ch:?} maps to .notdef");
    }
    Ok(())
}

#[test]
fn right_to_left_run_is_in_visual_order() -> TestResult {
    let mut fonts = system()?;
    let text = "abc \u{627}\u{644}\u{639}\u{631}\u{628}\u{64a}\u{629} def";
    let line = shape(&mut fonts, text, 16.0)?;
    let clusters: Vec<u32> = line.glyphs.iter().map(|g| g.cluster).collect();
    let arabic_start = u32::try_from(text.find('\u{627}').ok_or("arabic start missing")?)?;
    let arabic_end = u32::try_from(text.find(" def").ok_or("arabic end missing")?)?;
    let arabic: Vec<u32> = clusters
        .iter()
        .copied()
        .filter(|c| (arabic_start..arabic_end).contains(c))
        .collect();
    assert!(arabic.len() >= 2);
    assert!(is_sorted_by_pair(&arabic, |a, b| a >= b), "{arabic:?}");
    let latin: Vec<u32> = clusters
        .iter()
        .copied()
        .filter(|c| *c < arabic_start || *c >= arabic_end)
        .collect();
    assert!(is_sorted_by_pair(&latin, |a, b| a <= b), "{latin:?}");
    Ok(())
}

#[test]
fn glyph_positions_are_monotonic_and_width_is_sum_of_advances() -> TestResult {
    let mut fonts = system()?;
    let line = shape(&mut fonts, "\u{65e5}\u{672c}\u{8a9e} English العربية", 20.0)?;
    let sum: f32 = line.glyphs.iter().map(|g| g.advance).sum();
    assert!((line.width - sum).abs() < 1e-3);
    assert!(
        line.glyphs
            .windows(2)
            .all(|w| matches!(w, [a, b] if b.x >= a.x - 1e-3))
    );
    assert!(line.width > 0.0 && line.ascent > 0.0);
    Ok(())
}

#[test]
fn wrap_respects_width_and_mandatory_breaks() -> TestResult {
    let mut fonts = system()?;
    let mut shaper = Shaper::new();
    let st = style(16.0);
    let text = "alpha beta gamma delta epsilon\nzeta";
    let full = shaper
        .shape(&mut fonts, "alpha beta gamma delta epsilon", &st)?
        .width;
    let max = full / 3.0;
    let lines = shaper.wrap(&mut fonts, text, &st, max)?;
    assert!(lines.len() >= 4, "{}", lines.len());
    for l in &lines {
        let words = slice(text, &l.range)?.split_whitespace().count();
        assert!(l.width <= max + 0.5 || words == 1, "{} > {max}", l.width);
    }
    let last = lines.last().ok_or("no lines")?;
    assert_eq!(slice(text, &last.range)?, "zeta");
    let joined = lines
        .iter()
        .map(|l| slice(text, &l.range))
        .collect::<Result<Vec<_>, _>>()?
        .join(" ");
    assert_eq!(
        joined.split_whitespace().collect::<Vec<_>>(),
        text.split_whitespace().collect::<Vec<_>>()
    );
    Ok(())
}

#[test]
fn wrap_breaks_between_japanese_characters() -> TestResult {
    let mut fonts = system()?;
    let mut shaper = Shaper::new();
    let st = style(16.0);
    let text = "\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{6587}\u{5b57}\u{3092}\u{6298}\u{308a}\u{8fd4}\u{3059}\u{51e6}\u{7406}\u{306e}\u{78ba}\u{8a8d}";
    let lines = shaper.wrap(&mut fonts, text, &st, 16.0 * 6.0)?;
    assert!(lines.len() >= 3);
    assert!(lines.iter().all(|l| l.width <= 16.0f32.mul_add(6.0, 0.5)));
    Ok(())
}

#[test]
fn atlas_quantizes_to_quarter_pixels() -> TestResult {
    let mut fonts = system()?;
    let line = shape(&mut fonts, "l", 24.0)?;
    let mut scene = Scene::new(1024);
    for x in [10.0, 10.1, 10.5, 10.9] {
        scene.push_line(&fonts, &line, [x, 50.0], WHITE, CLIP, 0)?;
    }
    let at: Vec<_> = scene.glyphs().iter().map(|g| g.atlas).collect();
    let [a0, a1, a2, a3] = at.as_slice() else {
        return Err(format!("expected 4 glyphs, got {}", at.len()).into());
    };
    assert_eq!(a0, a1);
    assert_ne!(a0, a2);
    assert_ne!(a2, a3);
    Ok(())
}

#[test]
fn instances_keep_their_node() -> TestResult {
    let mut fonts = system()?;
    let line = shape(&mut fonts, "ab", 16.0)?;
    let mut scene = Scene::new(256);
    scene.push_line(&fonts, &line, [0.0, 20.0], WHITE, CLIP, 7)?;
    assert!(scene.glyphs().iter().all(|g| g.node == 7));
    Ok(())
}

#[test]
fn variable_weight_changes_advance_and_pixels() -> TestResult {
    let Ok(mut fonts) = FontSystem::with_default_family(Some("Lora")) else {
        return Ok(());
    };
    if fonts.family(fonts.default_font()).as_deref() != Some("Lora") {
        return Ok(());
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
    let a = shaper.shape(&mut fonts, "Hamburg", &light)?;
    let b = shaper.shape(&mut fonts, "Hamburg", &bold)?;
    assert!(b.width > a.width, "{} <= {}", b.width, a.width);
    let mut s400 = Scene::new(512);
    let mut s700 = Scene::new(512);
    s400.push_line(&fonts, &a, [0.0, 40.0], WHITE, CLIP, 0)?;
    s700.push_line(&fonts, &b, [0.0, 40.0], WHITE, CLIP, 0)?;
    let ink = |s: &Scene| {
        s.atlas()
            .pages()
            .iter()
            .flat_map(|p| p.pixels().iter())
            .map(|p| u64::from(*p))
            .sum::<u64>()
    };
    assert!(ink(&s700) > ink(&s400));
    Ok(())
}

#[test]
fn mixed_sample_lines_shape_without_notdef() -> TestResult {
    let mut fonts = system()?;
    let mut shaper = Shaper::new();
    let st = style(12.0);
    let mut missing = 0usize;
    for text in mixed_lines(50) {
        let line = shaper.shape(&mut fonts, &text, &st)?;
        missing += line.glyphs.iter().filter(|g| g.glyph == 0).count();
    }
    assert_eq!(missing, 0);
    Ok(())
}

#[test]
fn shape_cache_returns_the_uncached_result() -> TestResult {
    let mut fonts = system()?;
    let mut shaper = Shaper::new();
    let st = style(14.0);
    let text = "\u{65e5}\u{672c}\u{8a9e} English العربية";
    let first = shaper.shape(&mut fonts, text, &st)?;
    let second = shaper.shape(&mut fonts, text, &st)?;
    let fresh = Shaper::new().shape(&mut fonts, text, &st)?;
    assert_eq!(first, second);
    assert_eq!(first, fresh);
    Ok(())
}

#[test]
fn shape_cache_separates_size_and_weight() -> TestResult {
    let mut fonts = system()?;
    let mut shaper = Shaper::new();
    let small = shaper.shape(&mut fonts, "Hamburg", &style(12.0))?;
    let large = shaper.shape(&mut fonts, "Hamburg", &style(24.0))?;
    assert!(large.width > small.width * 1.5);
    assert!((large.style.size - 24.0).abs() < f32::EPSILON);
    let again = shaper.shape(&mut fonts, "Hamburg", &style(12.0))?;
    assert_eq!(again, small);
    Ok(())
}

#[test]
fn shape_cache_stays_correct_after_eviction() -> TestResult {
    let mut fonts = system()?;
    let mut shaper = Shaper::new();
    let st = style(12.0);
    let first = shaper.shape(&mut fonts, "0", &st)?;
    for i in 1..9000 {
        shaper.shape(&mut fonts, &i.to_string(), &st)?;
    }
    assert_eq!(shaper.shape(&mut fonts, "0", &st)?, first);
    Ok(())
}

#[test]
fn font_systems_have_distinct_ids() -> TestResult {
    assert_ne!(system()?.id(), system()?.id());
    Ok(())
}

#[test]
fn atlas_revision_changes_only_when_pixels_change() -> TestResult {
    let mut fonts = system()?;
    let line = shape(&mut fonts, "ab", 16.0)?;
    let other = shape(&mut fonts, "cd", 16.0)?;
    let mut scene = Scene::new(256);
    let empty = scene.atlas().revision();
    scene.push_line(&fonts, &line, [0.0, 20.0], WHITE, CLIP, 0)?;
    let written = scene.atlas().revision();
    assert_ne!(written, empty);
    scene.push_line(&fonts, &line, [0.0, 40.0], WHITE, CLIP, 0)?;
    assert_eq!(scene.atlas().revision(), written);
    scene.clear();
    scene.push_line(&fonts, &line, [0.0, 20.0], WHITE, CLIP, 0)?;
    assert_eq!(scene.atlas().revision(), written);
    scene.push_line(&fonts, &other, [0.0, 20.0], WHITE, CLIP, 0)?;
    assert_ne!(scene.atlas().revision(), written);
    assert_ne!(Scene::new(256).atlas().revision(), empty);
    Ok(())
}

#[test]
fn glyph_revision_changes_on_push_and_clear() -> TestResult {
    let mut fonts = system()?;
    let line = shape(&mut fonts, "ab", 16.0)?;
    let mut scene = Scene::new(256);
    let empty = scene.glyph_revision();
    scene.push_line(&fonts, &line, [0.0, 20.0], WHITE, CLIP, 0)?;
    let pushed = scene.glyph_revision();
    assert_ne!(pushed, empty);
    assert_eq!(scene.glyph_revision(), pushed);
    scene.clear();
    assert_ne!(scene.glyph_revision(), pushed);
    assert_ne!(Scene::new(256).glyph_revision(), empty);
    Ok(())
}

#[test]
fn failed_push_line_rolls_back_glyphs_and_revision() -> TestResult {
    let mut fonts = system()?;
    let line = shape(&mut fonts, "abcdefghijklmnopqrstuvwxyz0123456789", 16.0)?;
    let mut scene = Scene::new(32);
    let revision = scene.glyph_revision();
    // The atlas fills up partway; no partial glyphs may remain.
    assert!(
        scene
            .push_line(&fonts, &line, [0.0, 20.0], WHITE, CLIP, 0)
            .is_err()
    );
    assert!(scene.glyphs().is_empty());
    assert_eq!(scene.glyph_revision(), revision);
    assert!(
        scene
            .push_line(&fonts, &line, [0.0, 20.0], WHITE, CLIP, 0)
            .is_err()
    );
    assert!(scene.glyphs().is_empty());
    assert_eq!(scene.glyph_revision(), revision);
    Ok(())
}

#[test]
fn push_icon_larger_than_atlas_is_rejected_before_rasterizing() {
    let mut scene = Scene::new(256);
    let result = scene.push_icon(
        contixion_icons::data(contixion_icons::IconName::Add),
        1.0e9,
        [0.0, 0.0],
        WHITE,
        CLIP,
        0,
    );
    assert!(matches!(
        result,
        Err(contixion_text::SceneError::AtlasFull(256))
    ));
    assert!(scene.glyphs().is_empty());
}

#[test]
fn full_atlas_resets_generation_on_clear() {
    let icon = contixion_icons::data(contixion_icons::IconName::Add);
    let mut scene = Scene::new(64);
    // Distinct sizes are distinct cache entries; fill the atlas within one frame
    // (across frames the page would be evicted instead) until one fails.
    let mut filled = false;
    for size in 8u8..=64 {
        if scene
            .push_icon(icon, f32::from(size), [0.0, 0.0], WHITE, CLIP, 0)
            .is_err()
        {
            filled = true;
            break;
        }
    }
    assert!(filled, "atlas never filled");
    // The next frame starts a new generation instead of failing forever.
    scene.clear();
    scene
        .push_icon(icon, 32.0, [0.0, 0.0], WHITE, CLIP, 0)
        .expect("push after generation reset");
    assert_eq!(scene.glyphs().len(), 1);
    let glyph = scene.glyphs()[0];
    assert!(glyph.atlas[0] + 32 <= 64 && glyph.atlas[1] + 32 <= 64);
}

#[test]
fn atlas_dirty_rect_tracks_writes_until_marked() {
    let icon = contixion_icons::data(contixion_icons::IconName::Add);
    let mut scene = Scene::new(256);
    assert_eq!(scene.atlas().page(0).expect("page").dirty_rect(), None);
    scene
        .push_icon(icon, 16.0, [0.0, 0.0], WHITE, CLIP, 0)
        .expect("icon fits");
    let dirty = scene
        .atlas()
        .page(0)
        .expect("page")
        .dirty_rect()
        .expect("write is dirty");
    assert!(dirty[2] <= 16 && dirty[3] <= 16, "{dirty:?}");
    assert_eq!(
        scene.atlas().page(0).expect("page").rect_bytes(dirty).len(),
        (dirty[2] * dirty[3]) as usize
    );
    scene
        .atlas()
        .page(0)
        .expect("page")
        .mark_uploaded(scene.atlas().page(0).expect("page").revision());
    assert_eq!(scene.atlas().page(0).expect("page").dirty_rect(), None);
    // A cached icon writes nothing, so the atlas stays clean.
    scene.clear();
    scene
        .push_icon(icon, 16.0, [0.0, 0.0], WHITE, CLIP, 0)
        .expect("cached icon");
    assert_eq!(scene.atlas().page(0).expect("page").dirty_rect(), None);
}

#[test]
fn atlas_grows_pages_to_viewport_cap_and_evicts_lru() {
    let icon = contixion_icons::data(contixion_icons::IconName::Add);
    let mut scene = Scene::new(64);
    // 64x64 viewport, 64px pages: live set 1 page + 1 retained = cap 2.
    scene.set_viewport([64, 64]);
    assert_eq!(scene.atlas().max_pages(), 2);
    // Distinct sizes are distinct entries; over many frames the atlas must grow to
    // the cap and then evict the page the current frame did not reference, instead
    // of failing or resetting the whole generation.
    for size in 8u8..=64 {
        scene.clear();
        scene
            .push_icon(icon, f32::from(size), [0.0, 0.0], WHITE, CLIP, 0)
            .expect("eviction keeps pushes working");
        assert!(scene.atlas().page_count() <= 2);
        assert!(scene.glyphs().iter().all(|g| g.page < 2));
    }
    assert_eq!(scene.atlas().page_count(), 2);
    // Shrinking the viewport below one page still retains the live+retained pair;
    // a larger side relative to the viewport caps at the same formula.
    scene.set_viewport([1920, 1080]);
    assert_eq!(scene.atlas().max_pages(), 508);
}
