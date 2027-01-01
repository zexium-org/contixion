//! Measurement tests: node values of a built `View` against resolved SDD tokens.
//!
//! `path` is a list of child indices from the root. Rows without SDD backing set `unsourced = true`
//! and use `pinned`; sourced rows must use `token`, as pinning them would be tautological.

use std::collections::HashMap;
use std::sync::OnceLock;

use contixion_widgets::Built;
use contixion_widgets::tokens::{Scale, Theme, TokenValue, resolve, token_by_name};

use contixion_layout::compute;
use serde::Deserialize;

use crate::appearance::measure;
use crate::schema::{AppearanceTest, MeasureFailure, MeasureTest, Spec};
use crate::showcase;
use crate::token::parse_expected_value;

const VIEWPORT: [f32; 2] = [800.0, 600.0];
/// Length tolerance in px.
const LENGTH_TOLERANCE: f32 = 0.01;
/// Color tolerance: max channel difference (0-255).
const COLOR_TOLERANCE: f32 = 1.0;

#[derive(Deserialize)]
struct PlatformTokenEntry {
    name: PlatformTokenName,
    value: String,
}

#[derive(Deserialize)]
struct PlatformTokenName {
    #[serde(rename = "legacyKey")]
    legacy_key: String,
}

fn platform_token(name: &str) -> Option<TokenValue> {
    static PLATFORM: OnceLock<HashMap<String, TokenValue>> = OnceLock::new();
    let map = PLATFORM.get_or_init(|| {
        let entries: Vec<PlatformTokenEntry> = serde_json::from_str(include_str!(
            "../../../platform/extensions/tokens/platform.tokens.json"
        ))
        .unwrap_or_default();
        entries
            .into_iter()
            .filter_map(|entry| {
                parse_expected_value(&entry.value).map(|value| (entry.name.legacy_key, value))
            })
            .collect()
    });
    map.get(name).copied()
}

/// Each pair is (passed, total).
#[derive(Debug, Default)]
pub struct MeasureReport {
    pub dimensions: (usize, usize),
    pub colors: (usize, usize),
    pub unsourced: (usize, usize),
    pub failures: Vec<MeasureFailure>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Dimension,
    Color,
}

#[derive(Debug, Clone, Copy)]
enum Property {
    Width,
    Height,
    MinWidth,
    MinHeight,
    MaxWidth,
    MaxHeight,
    BorderWidth,
    PaddingLeft,
    PaddingTop,
    PaddingRight,
    PaddingBottom,
    MarginLeft,
    MarginTop,
    MarginRight,
    MarginBottom,
    Gap,
    Radius,
    ShadowBlur,
    ShadowOffsetY,
    FontSize,
    IconSize,
    Fill,
    BorderColor,
    ShadowColor,
    TextColor,
    IconColor,
}

impl Property {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "width" => Self::Width,
            "height" => Self::Height,
            "min_width" => Self::MinWidth,
            "min_height" => Self::MinHeight,
            "max_width" => Self::MaxWidth,
            "max_height" => Self::MaxHeight,
            "border_width" => Self::BorderWidth,
            "padding_left" => Self::PaddingLeft,
            "padding_top" => Self::PaddingTop,
            "padding_right" => Self::PaddingRight,
            "padding_bottom" => Self::PaddingBottom,
            "margin_left" => Self::MarginLeft,
            "margin_top" => Self::MarginTop,
            "margin_right" => Self::MarginRight,
            "margin_bottom" => Self::MarginBottom,
            "gap" => Self::Gap,
            "radius" => Self::Radius,
            "shadow_blur" => Self::ShadowBlur,
            "shadow_offset_y" => Self::ShadowOffsetY,
            "font_size" => Self::FontSize,
            "icon_size" => Self::IconSize,
            "fill" => Self::Fill,
            "border_color" => Self::BorderColor,
            "shadow_color" => Self::ShadowColor,
            "text_color" => Self::TextColor,
            "icon_color" => Self::IconColor,
            _ => return None,
        })
    }

    const fn kind(self) -> Kind {
        match self {
            Self::Fill
            | Self::BorderColor
            | Self::ShadowColor
            | Self::TextColor
            | Self::IconColor => Kind::Color,
            _ => Kind::Dimension,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Value {
    Length(f32),
    Color([f32; 4]),
}

fn scale_of(text: &str) -> Result<Scale, String> {
    match text {
        "desktop" => Ok(Scale::Desktop),
        "mobile" => Ok(Scale::Mobile),
        other => Err(format!("unsupported scale: {other}")),
    }
}

fn theme_of(text: &str) -> Result<Theme, String> {
    match text {
        "light" => Ok(Theme::Light),
        "dark" => Ok(Theme::Dark),
        other => Err(format!("unsupported theme: {other}")),
    }
}

fn opacity_of(row: &MeasureTest, theme: Theme, scale: Scale) -> Result<f32, String> {
    let Some(token) = &row.opacity else {
        return Ok(1.0);
    };
    let name = token_by_name(token).ok_or_else(|| format!("undeclared token: {token}"))?;
    match resolve(name, theme, scale) {
        Some(TokenValue::Number(value) | TokenValue::Length(value)) => Ok(value),
        other => Err(format!("opacity is not a number: {token} = {other:?}")),
    }
}

fn expected_of(row: &MeasureTest, kind: Kind, theme: Theme, scale: Scale) -> Result<Value, String> {
    let token_value = match (&row.token, &row.pinned) {
        (Some(_), Some(_)) | (None, None) => {
            return Err("specify exactly one of token and pinned".to_owned());
        }
        (_, Some(_)) if !row.unsourced => {
            return Err(
                "sourced rows must use token (pinned is only for unsourced = true rows)".to_owned(),
            );
        }
        (Some(token), None) => {
            if let Some(name) = token_by_name(token) {
                resolve(name, theme, scale).ok_or_else(|| format!("unresolved token: {token}"))?
            } else if let Some(value) = platform_token(token) {
                value
            } else {
                return Err(format!("undeclared token: {token}"));
            }
        }
        (None, Some(text)) => parse_expected_value(text)
            .ok_or_else(|| format!("cannot parse pinned value: {text}"))?,
    };
    match (kind, token_value) {
        (Kind::Dimension, TokenValue::Length(value) | TokenValue::Number(value)) => {
            Ok(Value::Length(value))
        }
        (Kind::Color, TokenValue::Color(red, green, blue, alpha)) => Ok(Value::Color([
            f32::from(red),
            f32::from(green),
            f32::from(blue),
            f32::from(alpha) * opacity_of(row, theme, scale)?,
        ])),
        (_, other) => Err(format!(
            "value type does not match the measured property: {other:?}"
        )),
    }
}

fn descend(built: &Built, path: &[usize]) -> Option<usize> {
    path.iter()
        .try_fold(built.tree.index(built.root), |index, &child| {
            let node = built.tree.nodes.get(index)?;
            let start = usize::try_from(node.child_start).ok()?;
            let count = usize::try_from(node.child_count).ok()?;
            if child >= count {
                return None;
            }
            built
                .tree
                .children
                .get(start + child)
                .and_then(|&next| usize::try_from(next).ok())
        })
}

fn channels(color: [f32; 4]) -> [f32; 4] {
    color.map(|channel| channel * 255.0)
}

fn measured_of(
    built: &Built,
    layout: &contixion_layout::Layout,
    index: usize,
    property: Property,
) -> Option<Value> {
    let node = built.tree.nodes.get(index)?;
    let paint = built.tree.paints.get(index)?;
    let rect = layout.rects.get(index)?;
    let placed = || {
        built
            .placed
            .iter()
            .find(|placed| built.tree.index(placed.node) == index)
    };
    let icon = || {
        built
            .icons
            .iter()
            .find(|icon| built.tree.index(icon.node) == index)
    };
    Some(match property {
        Property::Width => Value::Length(rect.width),
        Property::Height => Value::Length(rect.height),
        Property::MinWidth => Value::Length(node.min[0]),
        Property::MinHeight => Value::Length(node.min[1]),
        Property::MaxWidth => Value::Length(node.max[0]),
        Property::MaxHeight => Value::Length(node.max[1]),
        Property::BorderWidth => Value::Length(node.border[0]),
        Property::PaddingLeft => Value::Length(node.padding[0]),
        Property::PaddingTop => Value::Length(node.padding[1]),
        Property::PaddingRight => Value::Length(node.padding[2]),
        Property::PaddingBottom => Value::Length(node.padding[3]),
        Property::MarginLeft => Value::Length(node.margin[0]),
        Property::MarginTop => Value::Length(node.margin[1]),
        Property::MarginRight => Value::Length(node.margin[2]),
        Property::MarginBottom => Value::Length(node.margin[3]),
        Property::Gap => Value::Length(node.gap),
        Property::Radius => Value::Length(paint.corner_radius[0]),
        Property::ShadowBlur => Value::Length(paint.shadow_blur),
        Property::ShadowOffsetY => Value::Length(paint.shadow_offset[1]),
        Property::FontSize => Value::Length(placed()?.run.size),
        Property::IconSize => Value::Length(icon()?.run.size),
        Property::Fill => Value::Color(channels(paint.fill)),
        Property::BorderColor => Value::Color(channels(paint.border_color)),
        Property::ShadowColor => Value::Color(channels(paint.shadow_color)),
        Property::TextColor => Value::Color(channels(placed()?.run.color)),
        Property::IconColor => Value::Color(channels(icon()?.run.color)),
    })
}

fn differs(expected: Value, actual: Value) -> bool {
    match (expected, actual) {
        (Value::Length(left), Value::Length(right)) => (left - right).abs() > LENGTH_TOLERANCE,
        (Value::Color(left), Value::Color(right)) => {
            let both_transparent = left[3] < 0.5 && right[3] < 0.5;
            let distance = left
                .iter()
                .zip(right)
                .map(|(l, r)| (l - r).abs())
                .fold(0.0, f32::max);
            !both_transparent && distance > COLOR_TOLERANCE
        }
        _ => true,
    }
}

fn check_row(component: &str, row: &MeasureTest, property: Property) -> Result<(), String> {
    let scale = scale_of(&row.scale)?;
    let theme = theme_of(&row.theme)?;
    let expected = expected_of(row, property.kind(), theme, scale)?;
    let appearance = AppearanceTest {
        name: row.name.clone(),
        size: row.size.clone(),
        variant: row.variant.clone(),
        treatment: row.treatment.clone(),
        min_nodes: 0,
        texts: Vec::new(),
        max_diff: None,
    };
    let view = showcase::view(component, &appearance, theme, scale)
        .ok_or_else(|| format!("no registered appearance sample: {component}"))?;
    let built = view
        .build(&measure)
        .map_err(|error| format!("tree build failed: {error}"))?;
    let layout = compute(&built.tree, VIEWPORT);
    let index =
        descend(&built, &row.path).ok_or_else(|| format!("no node at path {:?}", row.path))?;
    let actual = measured_of(&built, &layout, index, property)
        .ok_or_else(|| format!("cannot measure {} (path {:?})", row.property, row.path))?;
    if differs(expected, actual) {
        return Err(format!(
            "{} expected {expected:?} / actual {actual:?}",
            row.token.as_deref().or(row.pinned.as_deref()).unwrap_or("")
        ));
    }
    Ok(())
}

#[must_use]
pub fn run_measure_tests(spec: &Spec) -> MeasureReport {
    let mut report = MeasureReport::default();
    for row in &spec.measure {
        let property = Property::parse(&row.property);
        let result = property.map_or_else(
            || Err(format!("unsupported property: {}", row.property)),
            |property| check_row(&spec.meta.component, row, property),
        );
        let bucket = if row.unsourced {
            &mut report.unsourced
        } else if property.is_some_and(|p| p.kind() == Kind::Color) {
            &mut report.colors
        } else {
            &mut report.dimensions
        };
        bucket.1 += 1;
        match result {
            Ok(()) => bucket.0 += 1,
            Err(message) => report.failures.push(MeasureFailure {
                name: row.name.clone(),
                message,
            }),
        }
    }
    report
}
