//! SD4: SDD の scene (`design-data render --batch` の出力) と contixion のレイアウト結果の比較 (D-S10)。
//!
//! 比較する値: 高さ、角丸、アイコン寸法、文字サイズ、色。テキスト幅に依存する幅と位置は比較しない。
//! scene は `scenes/<id>.scene.json` に置く。入力は `scenes/requests.json`。
//! 許容する差分は `scenes/expected_diffs.toml` に理由付きで記録する。

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use contixion_layout::{Layout, LayoutRect, NodeId, Paint, compute};
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{Built, IconRun, TextRun};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::appearance::measure;
use crate::error::ConformanceError;
use crate::load::read_toml;
use crate::scene_views::{COMPARED, component_view, part_tag};

const SCENES_DIR: &str = "crates/contixion-conformance/scenes";
const VISUALS_DIR: &str = "third_party/spectrum-design-data/packages/design-data/visuals";
const VIEWPORT: [f32; 2] = [800.0, 600.0];

/// 長さの許容差 (px)。D-S10 の初期仮説。
pub const SIZE_TOLERANCE: f32 = 0.01;
/// 色の許容差 (0〜255 の最大チャネル差。alpha は 255 倍)。初期仮説。
pub const COLOR_TOLERANCE: f32 = 1.0;

#[derive(Debug, Deserialize)]
struct RequestFile {
    states: Vec<Request>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Request {
    id: String,
    component: String,
    size: String,
    states: Vec<String>,
    color_scheme: String,
    scale: String,
}

#[derive(Debug, Deserialize)]
struct ExpectedFile {
    #[serde(default)]
    diffs: Vec<ExpectedDiff>,
}

#[derive(Debug, Deserialize)]
struct ExpectedDiff {
    id: String,
    part: String,
    property: String,
    #[serde(rename = "reason")]
    _reason: String,
}

/// scene 比較の結果。
#[derive(Debug, Default)]
pub struct SceneReport {
    /// 比較した行数。
    pub compared: usize,
    /// scene が未取得の行の id。
    pub missing: Vec<String>,
    /// 比較できなかった行と理由。
    pub unsupported: Vec<String>,
    /// 許容差を超え、`expected_diffs.toml` にもない差分。
    pub differences: Vec<String>,
    /// 比較対象外の recipe 部品。
    pub uncompared: Vec<String>,
}

/// 値を取り出した contixion 側のノード。
struct Measured {
    rect: LayoutRect,
    paint: Paint,
    text: Option<TextRun>,
    icon: Option<IconRun>,
}

struct Diff {
    part: String,
    property: &'static str,
    expected: String,
    actual: String,
}

type Prop = (&'static str, String, String);

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, ConformanceError> {
    let text = fs::read_to_string(path).map_err(|source| ConformanceError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    serde_json::from_str(&text).map_err(|source| ConformanceError::ParseJson {
        path: path.to_path_buf(),
        source,
    })
}

/// 全要求行の scene を比較する。
///
/// # Errors
///
/// 要求ファイル、期待差分表、scene を読み込めない、またはパースできない場合 `ConformanceError` を返す。
pub fn run_scene_comparison(root: &Path) -> Result<SceneReport, ConformanceError> {
    let dir = root.join(SCENES_DIR);
    let requests: RequestFile = read_json(&dir.join("requests.json"))?;
    let expected: ExpectedFile = read_toml(&dir.join("expected_diffs.toml"))?;
    let allowed: BTreeSet<(&str, &str, &str)> = expected
        .diffs
        .iter()
        .map(|diff| (diff.id.as_str(), diff.part.as_str(), diff.property.as_str()))
        .collect();

    let mut report = SceneReport::default();
    for request in &requests.states {
        let path = dir.join(format!("{}.scene.json", request.id));
        if !path.is_file() {
            report.missing.push(request.id.clone());
            continue;
        }
        let scene: Value = read_json(&path)?;
        match row_diffs(request, &scene) {
            Err(reason) => report.unsupported.push(format!("{}: {reason}", request.id)),
            Ok(diffs) => {
                report.compared += 1;
                report.differences.extend(
                    diffs
                        .into_iter()
                        .filter(|diff| {
                            !allowed.contains(&(
                                request.id.as_str(),
                                diff.part.as_str(),
                                diff.property,
                            ))
                        })
                        .map(|diff| {
                            format!(
                                "{} {}.{}: SDD {} / contixion {}",
                                request.id, diff.part, diff.property, diff.expected, diff.actual
                            )
                        }),
                );
            }
        }
    }
    report.uncompared = uncompared_recipes(root)?;
    Ok(report)
}

/// recipe を持つが比較対象でない部品の名前。
fn uncompared_recipes(root: &Path) -> Result<Vec<String>, ConformanceError> {
    let dir = root.join(VISUALS_DIR);
    let entries = fs::read_dir(&dir).map_err(|source| ConformanceError::Read {
        path: dir.clone(),
        source,
    })?;
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let path = entry.path();
            (path.extension()? == "json")
                .then(|| path.file_stem()?.to_str().map(str::to_owned))
                .flatten()
        })
        .filter(|name| !COMPARED.contains(&name.as_str()))
        .collect();
    names.sort();
    Ok(names)
}

fn row_diffs(request: &Request, scene: &Value) -> Result<Vec<Diff>, String> {
    let theme = match request.color_scheme.as_str() {
        "light" => Theme::Light,
        "dark" => Theme::Dark,
        other => return Err(format!("未対応の colorScheme: {other}")),
    };
    let scale = match request.scale.as_str() {
        "desktop" => Scale::Desktop,
        "mobile" => Scale::Mobile,
        other => return Err(format!("未対応の scale: {other}")),
    };
    let view = component_view(
        &request.component,
        &request.size,
        &request.states,
        theme,
        scale,
    )?;
    let built = view
        .build(&measure)
        .map_err(|error| format!("ツリー構築に失敗: {error}"))?;
    let layout = compute(&built.tree, VIEWPORT);
    let nodes = scene
        .get("nodes")
        .and_then(Value::as_array)
        .ok_or("scene に nodes がない")?;
    let root_part = nodes
        .first()
        .and_then(|node| node.get("part"))
        .and_then(Value::as_str)
        .ok_or("scene の根に part がない")?;
    Ok(nodes
        .iter()
        .filter_map(|node| {
            let part = node.get("part")?.as_str()?;
            let id = node_of(&built, &request.component, part, root_part)?;
            let measured = measured(&built, &layout, id)?;
            Some((part, node, measured))
        })
        .flat_map(|(part, node, measured)| {
            node_diffs(node, &measured)
                .into_iter()
                .map(move |(property, expected, actual)| Diff {
                    part: part.to_owned(),
                    property,
                    expected,
                    actual,
                })
        })
        .collect())
}

/// part に対応するノード。tag がなければ、recipe の根だけウィジェットの根へ対応させる。
fn node_of(built: &Built, component: &str, part: &str, root_part: &str) -> Option<NodeId> {
    part_tag(component, part)
        .and_then(|tag| built.targets.iter().find(|target| target.tag == tag))
        .map(|target| target.node)
        .or_else(|| (part == root_part).then_some(built.root))
}

fn measured(built: &Built, layout: &Layout, node: NodeId) -> Option<Measured> {
    let index = built.tree.index(node);
    Some(Measured {
        rect: *layout.rects.get(index)?,
        paint: *built.tree.paints.get(index)?,
        text: built
            .placed
            .iter()
            .find(|placed| placed.node == node)
            .map(|placed| placed.run.clone()),
        icon: built
            .icons
            .iter()
            .find(|placed| placed.node == node)
            .map(|placed| placed.run),
    })
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "scene の値は px。f32 の精度で足りる"
)]
fn number(node: &Value, key: &str) -> Option<f32> {
    node.get(key)?.as_f64().map(|value| value as f32)
}

fn node_diffs(node: &Value, measured: &Measured) -> Vec<Prop> {
    let mut out = Vec::new();
    let rect = measured.rect;
    match node.get("kind").and_then(Value::as_str) {
        Some("box") => {
            push_size(&mut out, "height", number(node, "h"), rect.height);
            if node.get("radii").is_none_or(Value::is_null) {
                push_radius(&mut out, node, measured);
            }
            push_color(
                &mut out,
                "fill",
                node.get("fill").and_then(Value::as_str),
                measured.paint.fill,
            );
        }
        Some("icon") => {
            push_size(&mut out, "width", number(node, "w"), rect.width);
            push_size(&mut out, "height", number(node, "h"), rect.height);
            if let Some(icon) = measured.icon {
                push_color(
                    &mut out,
                    "color",
                    node.get("color").and_then(Value::as_str),
                    icon.color,
                );
            }
        }
        Some("text") => {
            if let Some(run) = &measured.text {
                push_size(&mut out, "font_size", number(node, "font_size"), run.size);
                push_color(
                    &mut out,
                    "color",
                    node.get("color").and_then(Value::as_str),
                    run.color,
                );
            }
        }
        _ => {}
    }
    out
}

fn push_size(out: &mut Vec<Prop>, property: &'static str, expected: Option<f32>, actual: f32) {
    let Some(expected) = expected else { return };
    if (expected - actual).abs() > SIZE_TOLERANCE {
        out.push((property, expected.to_string(), actual.to_string()));
    }
}

/// 角丸は描画時に短辺の半分へ収められるため、収めた値で比べる。
fn effective_radius(radius: f32, width: f32, height: f32) -> f32 {
    radius.min(width.min(height) / 2.0)
}

fn push_radius(out: &mut Vec<Prop>, node: &Value, measured: &Measured) {
    let (Some(radius), Some(width), Some(height)) =
        (number(node, "radius"), number(node, "w"), number(node, "h"))
    else {
        return;
    };
    let expected = effective_radius(radius, width, height);
    let actual = effective_radius(
        measured.paint.corner_radius[0],
        measured.rect.width,
        measured.rect.height,
    );
    push_size(out, "radius", Some(expected), actual);
}

/// `#rgb`, `#rrggbb`, `#rrggbbaa`, `rgb()`, `rgba()`, `transparent`, `none` を [r, g, b, alpha × 255] (0〜255) へ変換する。
fn parse_css_color(text: &str) -> Option<[f32; 4]> {
    let text = text.trim().to_ascii_lowercase();
    if text == "transparent" || text == "none" {
        return Some([0.0; 4]);
    }
    if let Some(hex) = text.strip_prefix('#') {
        let digit = |start: usize, len: usize| -> Option<f32> {
            let value = u8::from_str_radix(hex.get(start..start + len)?, 16).ok()?;
            Some(f32::from(if len == 1 { value * 17 } else { value }))
        };
        return match hex.len() {
            3 => Some([digit(0, 1)?, digit(1, 1)?, digit(2, 1)?, 255.0]),
            6 => Some([digit(0, 2)?, digit(2, 2)?, digit(4, 2)?, 255.0]),
            8 => Some([digit(0, 2)?, digit(2, 2)?, digit(4, 2)?, digit(6, 2)?]),
            _ => None,
        };
    }
    let inner = text
        .strip_prefix("rgba(")
        .or_else(|| text.strip_prefix("rgb("))?
        .strip_suffix(')')?;
    let parts: Vec<&str> = inner
        .split(|c: char| c == ',' || c == '/' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .collect();
    let channel = |part: &str| -> Option<f32> {
        part.strip_suffix('%').map_or_else(
            || part.parse().ok(),
            |percent| percent.parse::<f32>().ok().map(|value| value * 2.55),
        )
    };
    let alpha = match parts.get(3) {
        Some(part) => match part.strip_suffix('%') {
            Some(percent) => percent.parse::<f32>().ok()? / 100.0,
            None => part.parse().ok()?,
        },
        None => 1.0,
    };
    (parts.len() == 3 || parts.len() == 4).then_some(())?;
    Some([
        channel(parts.first()?)?,
        channel(parts.get(1)?)?,
        channel(parts.get(2)?)?,
        alpha * 255.0,
    ])
}

/// 最大チャネル差。両方が透明なら色を問わず 0。
fn color_distance(expected: [f32; 4], actual: [f32; 4]) -> f32 {
    let actual = actual.map(|channel| channel * 255.0);
    if expected[3] < 0.5 && actual[3] < 0.5 {
        return 0.0;
    }
    expected
        .iter()
        .zip(actual)
        .map(|(left, right)| (left - right).abs())
        .fold(0.0, f32::max)
}

fn push_color(
    out: &mut Vec<Prop>,
    property: &'static str,
    expected: Option<&str>,
    actual: [f32; 4],
) {
    let parsed = expected.map_or(Some([0.0; 4]), parse_css_color);
    let differs = parsed.is_none_or(|color| color_distance(color, actual) > COLOR_TOLERANCE);
    if differs {
        out.push((
            property,
            expected.unwrap_or("none").to_owned(),
            format!("{actual:?}"),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_colors_parse_to_channels() {
        assert_eq!(parse_css_color("#fff"), Some([255.0, 255.0, 255.0, 255.0]));
        assert_eq!(parse_css_color("#102030"), Some([16.0, 32.0, 48.0, 255.0]));
        assert_eq!(
            parse_css_color("rgb(1, 2, 3)"),
            Some([1.0, 2.0, 3.0, 255.0])
        );
        assert_eq!(
            parse_css_color("rgba(0 0 0 / 0.5)"),
            Some([0.0, 0.0, 0.0, 127.5])
        );
        assert_eq!(parse_css_color("transparent"), Some([0.0; 4]));
        assert_eq!(parse_css_color("none"), Some([0.0; 4]));
        assert_eq!(parse_css_color("#12"), None);
        assert_eq!(parse_css_color("red"), None);
    }

    #[test]
    fn transparent_colors_are_equal_whatever_their_channels() {
        assert!(color_distance([0.0; 4], [0.3, 0.2, 0.1, 0.0]).abs() < f32::EPSILON);
    }

    #[test]
    fn color_distance_is_the_largest_channel_difference() {
        let distance = color_distance(
            [10.0, 20.0, 30.0, 255.0],
            [11.0 / 255.0, 20.0 / 255.0, 33.0 / 255.0, 1.0],
        );
        assert!((distance - 3.0).abs() < 1e-3);
    }

    #[test]
    fn radius_is_limited_to_half_the_short_side() {
        assert!((effective_radius(100.0, 40.0, 20.0) - 10.0).abs() < f32::EPSILON);
        assert!((effective_radius(4.0, 40.0, 20.0) - 4.0).abs() < f32::EPSILON);
    }

    #[test]
    fn sizes_within_tolerance_are_equal() {
        let mut out = Vec::new();
        push_size(&mut out, "height", Some(32.0), 32.005);
        assert_eq!(out.as_slice(), &[]);
        push_size(&mut out, "height", Some(32.0), 32.1);
        assert_eq!(out.len(), 1);
    }
}
