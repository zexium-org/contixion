//! `Scene::push_baked`: 行全体を 1 枚のアトラス画像として出す。

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "座標・寸法は 2^24 未満の整数値の f32 で、変換で値は変わらない"
)]

use std::error::Error;

use contixion_text::{FontSystem, GlyphInstance, Scene, ShapedLine, Shaper, TextStyle};

type TestResult = Result<(), Box<dyn Error>>;

const CLIP: [f32; 4] = [0.0, 0.0, 512.0, 512.0];
const WHITE: [f32; 4] = [1.0; 4];

fn line(fonts: &mut FontSystem, text: &str) -> Result<ShapedLine, Box<dyn Error>> {
    let style = TextStyle {
        size: 16.0,
        ..TextStyle::default()
    };
    Ok(Shaper::new().shape(fonts, text, &style)?)
}

/// `a + b - a * b` による合成。
fn union(a: u8, b: u8) -> u8 {
    let (a, b) = (u16::from(a), u16::from(b));
    u8::try_from(a + b - (a * b + 127) / 255).unwrap_or(u8::MAX)
}

/// インスタンス群を (x0, y0) 起点の画像へ合成する。戻り値は (幅, 高さ, 画素)。
fn composite(scene: &Scene, glyphs: &[GlyphInstance]) -> (usize, usize, [i32; 2], Vec<u8>) {
    let x0 = glyphs.iter().map(|g| g.quad[0] as i32).min().unwrap_or(0);
    let y0 = glyphs.iter().map(|g| g.quad[1] as i32).min().unwrap_or(0);
    let x1 = glyphs.iter().map(|g| g.quad[2] as i32).max().unwrap_or(0);
    let y1 = glyphs.iter().map(|g| g.quad[3] as i32).max().unwrap_or(0);
    let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut out = vec![0u8; w * h];
    let side = scene.atlas().side() as usize;
    for g in glyphs {
        let (gw, gh) = ((g.quad[2] - g.quad[0]) as usize, (g.quad[3] - g.quad[1]) as usize);
        for row in 0..gh {
            for col in 0..gw {
                let src = (g.atlas[1] as usize + row) * side + g.atlas[0] as usize + col;
                let dst = (g.quad[1] as i32 - y0) as usize + row;
                let dst = dst * w + (g.quad[0] as i32 - x0) as usize + col;
                if let (Some(&s), Some(d)) = (scene.atlas().pixels().get(src), out.get_mut(dst)) {
                    *d = union(*d, s);
                }
            }
        }
    }
    (w, h, [x0, y0], out)
}

#[test]
fn a_multi_glyph_line_becomes_one_instance() -> TestResult {
    let mut fonts = FontSystem::system()?;
    let shaped = line(&mut fonts, "00:01:23")?;
    let mut scene = Scene::new(512);
    scene.push_baked(&fonts, &shaped, [10.0, 40.0], WHITE, CLIP, 3)?;
    assert_eq!(scene.glyphs().len(), 1);
    assert!(scene.glyphs().iter().all(|g| g.node == 3));
    Ok(())
}

#[test]
fn baked_image_equals_composited_glyphs() -> TestResult {
    let mut fonts = FontSystem::system()?;
    let shaped = line(&mut fonts, "Fit 12:30")?;
    let mut plain = Scene::new(512);
    plain.push_line(&fonts, &shaped, [10.25, 40.0], WHITE, CLIP, 0)?;
    let mut baked = Scene::new(512);
    baked.push_baked(&fonts, &shaped, [10.25, 40.0], WHITE, CLIP, 0)?;
    let (w, h, origin, expected) = composite(&plain, plain.glyphs());
    let (bw, bh, borigin, actual) = composite(&baked, baked.glyphs());
    assert_eq!((w, h, origin), (bw, bh, borigin));
    assert_eq!(expected, actual);
    Ok(())
}

#[test]
fn integer_shift_reuses_the_image() -> TestResult {
    let mut fonts = FontSystem::system()?;
    let shaped = line(&mut fonts, "Label")?;
    let mut scene = Scene::new(512);
    scene.push_baked(&fonts, &shaped, [10.5, 40.0], WHITE, CLIP, 0)?;
    let revision = scene.atlas().revision();
    scene.push_baked(&fonts, &shaped, [110.5, 90.0], WHITE, CLIP, 0)?;
    assert_eq!(scene.atlas().revision(), revision);
    let [a, b] = scene.glyphs() else {
        return Err("expected two instances".into());
    };
    assert_eq!(a.atlas, b.atlas);
    assert!((b.quad[0] - a.quad[0] - 100.0).abs() < f32::EPSILON);
    assert!((b.quad[1] - a.quad[1] - 50.0).abs() < f32::EPSILON);
    Ok(())
}

#[test]
fn different_phase_makes_a_new_image() -> TestResult {
    let mut fonts = FontSystem::system()?;
    let shaped = line(&mut fonts, "Label")?;
    let mut scene = Scene::new(512);
    scene.push_baked(&fonts, &shaped, [10.0, 40.0], WHITE, CLIP, 0)?;
    let revision = scene.atlas().revision();
    scene.push_baked(&fonts, &shaped, [10.5, 40.0], WHITE, CLIP, 0)?;
    assert_ne!(scene.atlas().revision(), revision);
    Ok(())
}

#[test]
fn blank_line_draws_nothing() -> TestResult {
    let mut fonts = FontSystem::system()?;
    let shaped = line(&mut fonts, "   ")?;
    let mut scene = Scene::new(256);
    scene.push_baked(&fonts, &shaped, [0.0, 20.0], WHITE, CLIP, 0)?;
    assert!(scene.glyphs().is_empty());
    Ok(())
}
