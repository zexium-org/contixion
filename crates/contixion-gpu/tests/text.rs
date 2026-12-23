//! グリフ描画の検証。アダプタがない環境では skip (`CONTIXION_REQUIRE_GPU=1` で失敗)。

use contixion_fixtures::dense_scene;
use contixion_gpu::{Gpu, Renderer, RendererError};
use contixion_layout::{LayoutNode, Paint, Tree, TreeBuilder, TreeError};
use contixion_text::{FontSystem, GlyphInstance, Scene, Shaper, TextStyle};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const VIEW: [u32; 2] = [480, 160];
const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const BLUE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// テスト座標は i16 の範囲内。
fn exact<T: TryInto<i16>>(value: T) -> f32 {
    value.try_into().map_or(f32::NAN, f32::from)
}

/// 小数部を切り捨てる。テスト座標は i32 の範囲内。
#[expect(clippy::cast_possible_truncation, reason = "テスト座標は i32 の範囲内")]
const fn floor_i32(value: f32) -> i32 {
    value as i32
}

fn signed(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

fn index<T: TryInto<usize>>(value: T) -> usize {
    value.try_into().unwrap_or(usize::MAX)
}

fn root() -> LayoutNode {
    LayoutNode {
        size: [exact(VIEW[0]), exact(VIEW[1])],
        ..LayoutNode::default()
    }
}

fn boxed(x: f32, y: f32, w: f32, h: f32) -> LayoutNode {
    LayoutNode {
        size: [w, h],
        margin: [x, y, 0.0, 0.0],
        ..LayoutNode::default()
    }
}

fn renderer() -> Option<Renderer> {
    match Gpu::request() {
        Ok(g) => Some(Renderer::new(g.device, g.queue).expect("Renderer::new")),
        Err(e) => {
            assert!(
                std::env::var_os("CONTIXION_REQUIRE_GPU").is_none(),
                "no GPU: {e}"
            );
            None
        }
    }
}

fn render(r: &mut Renderer, tree: &Tree, scene: &Scene) -> Result<Vec<u8>, RendererError> {
    r.load_with_text(tree, VIEW, Some(scene))?;
    r.draw_and_wait()?;
    assert_eq!(r.dropped_tile_entries()?, 0);
    r.read_pixels()
}

fn at(px: &[u8], x: i32, y: i32) -> [u8; 4] {
    let i = (index(y) * index(VIEW[0]) + index(x)) * 4;
    std::array::from_fn(|k| px.get(i + k).copied().unwrap_or_default())
}

fn coverage(scene: &Scene, g: &GlyphInstance, dx: i32, dy: i32) -> u8 {
    let side = scene.atlas().side() as usize;
    let offset = (g.atlas[1] as usize + index(dy)) * side + g.atlas[0] as usize + index(dx);
    scene
        .atlas()
        .pixels()
        .get(offset)
        .copied()
        .unwrap_or_default()
}

#[test]
fn text_matches_cpu_composite_of_atlas() -> TestResult {
    let Some(mut r) = renderer() else {
        return Ok(());
    };
    let mut fonts = FontSystem::system()?;
    let style = TextStyle {
        size: 12.0,
        ..TextStyle::default()
    };
    let scene = dense_scene(&mut fonts, 40, [exact(VIEW[0]), exact(VIEW[1])], &style)?;
    let tree = TreeBuilder::new(root(), Paint::solid([1.0; 4])).build()?;
    let px = render(&mut r, &tree, &scene)?;
    let mut expected = vec![1.0f32; (VIEW[0] * VIEW[1]) as usize];
    for g in scene.glyphs() {
        let (x0, y0) = (floor_i32(g.quad[0]), floor_i32(g.quad[1]));
        for dy in 0..floor_i32(g.quad[3] - g.quad[1]) {
            for dx in 0..floor_i32(g.quad[2] - g.quad[0]) {
                let (x, y) = (x0 + dx, y0 + dy);
                if (0..signed(VIEW[0])).contains(&x) && (0..signed(VIEW[1])).contains(&y) {
                    let cov = f32::from(coverage(&scene, g, dx, dy)) / 255.0;
                    if let Some(e) = expected.get_mut(index(y) * index(VIEW[0]) + index(x)) {
                        *e *= 1.0 - cov;
                    }
                }
            }
        }
    }
    let ink = expected.iter().filter(|v| **v < 0.5).count();
    assert!(ink > 1500, "ink pixels {ink}");
    let max = expected
        .iter()
        .enumerate()
        .map(|(i, v)| (v * 255.0 - f32::from(px.get(i * 4).copied().unwrap_or_default())).abs())
        .fold(0.0f32, f32::max);
    assert!(max <= 2.0, "max diff {max}/255");
    Ok(())
}

#[test]
fn glyphs_paint_between_their_node_and_the_next_node() -> TestResult {
    let Some(mut r) = renderer() else {
        return Ok(());
    };
    let mut fonts = FontSystem::system()?;
    let mut b = TreeBuilder::new(root(), Paint::solid([1.0; 4]));
    let below = b.add(b.root(), boxed(0.0, 0.0, 200.0, 120.0), Paint::solid(RED))?;
    b.add(
        b.root(),
        boxed(100.0, 0.0, 200.0, 120.0),
        Paint::solid(BLUE),
    )?;
    let tree = b.build()?;
    let style = TextStyle {
        size: 90.0,
        ..TextStyle::default()
    };
    let line = Shaper::new().shape(&mut fonts, "HHH", &style)?;
    let mut scene = Scene::new(1024);
    scene.push_line(
        &fonts,
        &line,
        [10.0, 100.0],
        BLACK,
        [0.0, 0.0, 480.0, 160.0],
        below.0,
    )?;
    let px = render(&mut r, &tree, &scene)?;
    let (mut over_red, mut under_blue) = (0, 0);
    for g in scene.glyphs() {
        for dy in 0..floor_i32(g.quad[3] - g.quad[1]) {
            for dx in 0..floor_i32(g.quad[2] - g.quad[0]) {
                if coverage(&scene, g, dx, dy) != 255 {
                    continue;
                }
                let (x, y) = (floor_i32(g.quad[0]) + dx, floor_i32(g.quad[1]) + dy);
                if !(0..120).contains(&y) {
                    continue;
                }
                if x < 100 {
                    assert!(
                        at(&px, x, y)[..3].iter().all(|c| *c <= 1),
                        "({x},{y}) {:?}",
                        at(&px, x, y)
                    );
                    over_red += 1;
                } else if x < 300 {
                    assert_eq!(at(&px, x, y), [0, 0, 255, 255], "({x},{y})");
                    under_blue += 1;
                }
            }
        }
    }
    assert!(
        over_red > 100 && under_blue > 100,
        "{over_red} {under_blue}"
    );
    Ok(())
}

#[test]
fn glyphs_of_later_node_paint_above_earlier_node() -> TestResult {
    let Some(mut r) = renderer() else {
        return Ok(());
    };
    let mut fonts = FontSystem::system()?;
    let mut b = TreeBuilder::new(root(), Paint::solid([1.0; 4]));
    b.add(b.root(), boxed(0.0, 0.0, 200.0, 120.0), Paint::solid(RED))?;
    let above = b.add(
        b.root(),
        boxed(100.0, 0.0, 200.0, 120.0),
        Paint::solid(BLUE),
    )?;
    let tree = b.build()?;
    let style = TextStyle {
        size: 90.0,
        ..TextStyle::default()
    };
    let line = Shaper::new().shape(&mut fonts, "HHH", &style)?;
    let mut scene = Scene::new(1024);
    scene.push_line(
        &fonts,
        &line,
        [10.0, 100.0],
        BLACK,
        [0.0, 0.0, 480.0, 160.0],
        above.0,
    )?;
    let px = render(&mut r, &tree, &scene)?;
    let mut checked = 0;
    for g in scene.glyphs() {
        for dy in 0..floor_i32(g.quad[3] - g.quad[1]) {
            for dx in 0..floor_i32(g.quad[2] - g.quad[0]) {
                let (x, y) = (floor_i32(g.quad[0]) + dx, floor_i32(g.quad[1]) + dy);
                if coverage(&scene, g, dx, dy) == 255
                    && (0..120).contains(&y)
                    && (100..300).contains(&x)
                {
                    assert!(at(&px, x, y)[..3].iter().all(|c| *c <= 1), "({x},{y})");
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 100, "{checked}");
    Ok(())
}

#[test]
fn atlas_rewritten_in_place_reaches_the_gpu() -> TestResult {
    let (Some(mut reused), Some(mut fresh)) = (renderer(), renderer()) else {
        return Ok(());
    };
    let mut fonts = FontSystem::system()?;
    let tree = TreeBuilder::new(root(), Paint::solid([1.0; 4])).build()?;
    let style = TextStyle {
        size: 90.0,
        ..TextStyle::default()
    };
    let mut shaper = Shaper::new();
    let mut scene = Scene::new(1024);
    let clip = [0.0, 0.0, 480.0, 160.0];
    let first = shaper.shape(&mut fonts, "HHH", &style)?;
    scene.push_line(&fonts, &first, [10.0, 100.0], BLACK, clip, 0)?;
    let before = render(&mut reused, &tree, &scene)?;
    assert_eq!(render(&mut reused, &tree, &scene)?, before);
    let second = shaper.shape(&mut fonts, "III", &style)?;
    scene.clear();
    scene.push_line(&fonts, &second, [10.0, 100.0], BLACK, clip, 0)?;
    assert_eq!(scene.glyphs().len(), 3);
    let after = render(&mut reused, &tree, &scene)?;
    assert_ne!(after, before);
    assert_eq!(after, render(&mut fresh, &tree, &scene)?);
    Ok(())
}

#[test]
fn tree_change_with_same_glyphs_matches_fresh_render() -> TestResult {
    let (Some(mut reused), Some(mut fresh)) = (renderer(), renderer()) else {
        return Ok(());
    };
    let mut fonts = FontSystem::system()?;
    let build = |color: [f32; 4]| -> Result<(Tree, u32), TreeError> {
        let mut b = TreeBuilder::new(root(), Paint::solid([1.0; 4]));
        let id = b.add(b.root(), boxed(0.0, 0.0, 200.0, 120.0), Paint::solid(color))?;
        Ok((b.build()?, id.0))
    };
    let (red, node) = build(RED)?;
    let (blue, _) = build(BLUE)?;
    let style = TextStyle {
        size: 90.0,
        ..TextStyle::default()
    };
    let line = Shaper::new().shape(&mut fonts, "HHH", &style)?;
    let mut scene = Scene::new(1024);
    scene.push_line(
        &fonts,
        &line,
        [10.0, 100.0],
        BLACK,
        [0.0, 0.0, 480.0, 160.0],
        node,
    )?;
    let first = render(&mut reused, &red, &scene)?;
    let second = render(&mut reused, &blue, &scene)?;
    assert_ne!(first, second);
    assert_eq!(second, render(&mut fresh, &blue, &scene)?);
    Ok(())
}
