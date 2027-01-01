use super::*;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn style() -> TextStyle {
    TextStyle {
        size: 20.0,
        ..TextStyle::default()
    }
}

#[test]
fn symbol_path_matches_full_shaping() -> TestResult {
    let mut fonts = FontSystem::system()?;
    let mut shaper = Shaper::new();
    let st = style();
    for text in ["00:01:23:14", "-12.5,+7", "9"] {
        if let Some(fast) = shaper.shape_symbols(&mut fonts, text, st)? {
            let full = shaper.shape_uncached(&mut fonts, text, st)?;
            assert_eq!(fast, full, "{text}");
        }
    }
    Ok(())
}

#[test]
fn symbol_path_ignores_other_text() -> TestResult {
    let mut fonts = FontSystem::system()?;
    let mut shaper = Shaper::new();
    for text in ["", "12 34", "abc", "1:2a"] {
        assert!(shaper.shape_symbols(&mut fonts, text, style())?.is_none());
    }
    Ok(())
}

#[test]
fn token_path_keeps_glyphs_and_clusters() -> TestResult {
    let mut fonts = FontSystem::system()?;
    let mut shaper = Shaper::new();
    let st = style();
    let text = "alpha beta gamma, delta";
    let tokens = shaper.shape_tokens(&mut fonts, text, st)?;
    let full = shaper.shape_uncached(&mut fonts, text, st)?;
    let ids = |line: &ShapedLine| -> Vec<(u32, u32)> {
        line.glyphs.iter().map(|g| (g.glyph, g.cluster)).collect()
    };
    assert_eq!(ids(&tokens), ids(&full));
    assert!((tokens.width - full.width).abs() < 0.1 * st.size);
    assert_eq!(tokens.range, full.range);
    Ok(())
}

#[test]
fn edited_word_reuses_other_words() -> TestResult {
    let mut fonts = FontSystem::system()?;
    let mut shaper = Shaper::new();
    let st = style();
    shaper.shape(&mut fonts, "one two three", &st)?;
    let before = shaper.tokens.current.len;
    shaper.shape(&mut fonts, "one 2 three", &st)?;
    assert_eq!(shaper.tokens.current.len, before + 1);
    Ok(())
}

#[test]
fn shape_many_matches_sequential_shape() -> TestResult {
    let mut fonts = FontSystem::system()?;
    let st = style();
    let owned: Vec<String> = (0..200)
        .map(|i| format!("\u{884c}{i} abc {i} \u{645}\u{631}\u{62d}\u{628}\u{627}"))
        .chain(["00:01:23:14".to_owned(), "hello world".to_owned()])
        .chain(std::iter::repeat_n("\u{884c}0 abc 0 \u{645}".to_owned(), 2))
        .collect();
    let texts: Vec<&str> = owned.iter().map(String::as_str).collect();
    let many = Shaper::new().shape_many(&mut fonts, &texts, &st)?;
    let mut sequential = Shaper::new();
    let expected = texts
        .iter()
        .map(|t| sequential.shape(&mut fonts, t, &st))
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(many, expected);
    Ok(())
}
