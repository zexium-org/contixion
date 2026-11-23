//! `data/workflow/*.svg` と SDD の `icons/ui.json` を Rust の静的データへ変換する。
//!
//! 対応する要素: path, circle, ellipse, rect, polygon, g。塗りは `currentColor` のみ。
//! 未対応の要素・属性・塗りは `BuildError` でビルドを失敗させる。上流の更新で形式が変わった場合にビルドで検出する。

use std::env;
use std::error::Error;
use std::ffi::OsStr;
use std::fmt::{self, Display, Write as _};
use std::fs;
use std::path::{Path, PathBuf};

type Matrix = [f64; 6];

/// 生成データの小数桁数。10^-5 単位で丸め、`1e-16` 級の三角関数の誤差を 0 にする。
const PRECISION: f64 = 100_000.0;

/// SDD の UI アイコンセット (`contixion-design-data` が保持する)。
const UI_ICONS: &str = "../../third_party/spectrum-design-data/packages/design-data/icons/ui.json";

const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// SVG の検証失敗。メッセージは `<アイコン名>: <詳細>` の形式。
struct BuildError(String);

impl Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// `main` の戻り値として表示されるとき、`Debug` の引用符を付けずにメッセージだけを出す。
impl fmt::Debug for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Display::fmt(self, f)
    }
}

impl Error for BuildError {}

fn at(name: &str, detail: impl Display) -> BuildError {
    BuildError(format!("{name}: {detail}"))
}

fn ensure(condition: bool, name: &str, detail: impl Display) -> Result<(), BuildError> {
    if condition {
        Ok(())
    } else {
        Err(at(name, detail))
    }
}

struct Layer {
    d: String,
    opacity: f64,
    matrix: Matrix,
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=data/workflow");
    println!("cargo:rerun-if-changed={UI_ICONS}");
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let mut entries = workflow_entries(&root)?;
    entries.extend(ui_entries(&root)?);
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    ensure(
        entries
            .windows(2)
            .all(|pair| matches!(pair, [a, b] if a.0 != b.0)),
        "icons",
        "アイコン名が重複している",
    )?;
    fs::write(
        PathBuf::from(env::var("OUT_DIR")?).join("icons.rs"),
        render(&entries),
    )?;
    Ok(())
}

/// `data/workflow/*.svg` を読み、アイコン名と `IconData` 式の組を返す。
fn workflow_entries(root: &Path) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let dir = fs::read_dir(root.join("data/workflow")).map_err(|e| {
        BuildError(format!(
            "data/workflow を読めない ({e})。`tools/update-spectrum.sh icons <workflow_version>` で取得する"
        ))
    })?;
    let mut files = Vec::new();
    for entry in dir {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "svg") {
            files.push(path);
        }
    }
    files.sort();
    ensure(!files.is_empty(), "data/workflow", "SVG がない")?;

    let mut entries: Vec<(String, String)> = Vec::new();
    for path in &files {
        let name = path
            .file_stem()
            .and_then(OsStr::to_str)
            .ok_or_else(|| BuildError(format!("{}: ファイル名が UTF-8 でない", path.display())))?
            .to_owned();
        let text = fs::read_to_string(path)?;
        let doc = roxmltree::Document::parse(&text).map_err(|e| at(&name, e))?;
        let svg = doc.root_element();
        let view_box = parse_numbers(
            svg.attribute("viewBox")
                .ok_or_else(|| at(&name, "viewBox"))?,
        )?;
        let &[min_x, min_y, width, height] = view_box.as_slice() else {
            return Err(at(&name, "viewBox").into());
        };
        ensure(min_x == 0.0 && min_y == 0.0, &name, "viewBox")?;
        let mut layers = Vec::new();
        for child in svg.children().filter(roxmltree::Node::is_element) {
            walk(&name, child, 1.0, IDENTITY, &mut layers)?;
        }
        ensure(!layers.is_empty(), &name, "レイヤーがない")?;
        let mut data = String::new();
        let _ = write!(
            data,
            "    IconData {{ view_box: [{:?}, {:?}], layers: &[",
            narrow(width),
            narrow(height)
        );
        for layer in &layers {
            let matrix = layer.matrix.map(narrow);
            let _ = write!(
                data,
                "Layer {{ d: {:?}, opacity: {:?}, matrix: {:?} }}, ",
                layer.d,
                narrow(layer.opacity),
                matrix
            );
        }
        data.push_str("] },\n");
        entries.push((name, data));
    }
    Ok(entries)
}

/// 名前順に並んだ `(名前, IconData 式)` から生成コードを組み立てる。
fn render(entries: &[(String, String)]) -> String {
    let mut out = String::new();
    let names: Vec<&String> = entries.iter().map(|entry| &entry.0).collect();
    let data: String = entries.iter().map(|entry| entry.1.as_str()).collect();

    let _ = writeln!(
        out,
        "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]\n#[repr(u16)]\npub enum IconName {{"
    );
    for name in &names {
        let _ = writeln!(out, "    {name},");
    }
    out.push_str("}\n\n");
    let _ = writeln!(
        out,
        "impl IconName {{\n    pub const ALL: [Self; {}] = [",
        names.len()
    );
    for name in &names {
        let _ = writeln!(out, "        Self::{name},");
    }
    out.push_str("    ];\n\n    #[must_use]\n    pub fn as_str(self) -> &'static str {\n        NAMES.get(self as usize).copied().unwrap_or_default()\n    }\n}\n\n");
    let _ = writeln!(out, "static NAMES: [&str; {}] = [", names.len());
    for name in &names {
        let _ = writeln!(out, "    {name:?},");
    }
    out.push_str("];\n\n");
    let _ = writeln!(out, "static DATA: [IconData; {}] = [", names.len());
    out.push_str(&data);
    out.push_str(
        "];\n\nstatic EMPTY: IconData = IconData { view_box: [0.0, 0.0], layers: &[] };\n\n",
    );
    out.push_str("/// `IconName` の判別値は `DATA` の添字と一致するため、通常 `EMPTY` は返らない。\n#[must_use]\npub fn data(name: IconName) -> &'static IconData {\n    DATA.get(name as usize).unwrap_or(&EMPTY)\n}\n\n");
    out.push_str(
        "#[must_use]\npub fn icon_by_name(name: &str) -> Option<IconName> {\n    NAMES\n        .binary_search(&name)\n        .ok()\n        .and_then(|index| IconName::ALL.get(index).copied())\n}\n",
    );
    out
}

fn walk(
    name: &str,
    node: roxmltree::Node,
    opacity: f64,
    matrix: Matrix,
    out: &mut Vec<Layer>,
) -> Result<(), BuildError> {
    let tag = node.tag_name().name();
    for attribute in node.attributes() {
        let ok = match (attribute.name(), attribute.value()) {
            ("fill", value) => value == "currentColor",
            ("stroke-width", value) => value == "0",
            ("id" | "data-name" | "opacity" | "transform", _) => true,
            (key, _) => allowed_geometry(tag, key),
        };
        ensure(
            ok,
            name,
            format_args!(
                "<{tag}> の属性 {}=\"{}\" は未対応",
                attribute.name(),
                attribute.value()
            ),
        )?;
    }
    let opacity = opacity
        * node
            .attribute("opacity")
            .map_or(Ok(1.0), |value| parse_number(name, "opacity", value))?;
    let matrix = match node.attribute("transform") {
        Some(text) => mul(matrix, parse_transform(name, text)?),
        None => matrix,
    };
    let num = |key: &str, default: f64| -> Result<f64, BuildError> {
        node.attribute(key)
            .map_or(Ok(default), |value| parse_number(name, key, value))
    };
    let path = match tag {
        "g" => {
            for child in node.children().filter(roxmltree::Node::is_element) {
                walk(name, child, opacity, matrix, out)?;
            }
            return Ok(());
        }
        "path" => node
            .attribute("d")
            .ok_or_else(|| at(name, "d"))?
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
        "circle" => ellipse(
            num("cx", 0.0)?,
            num("cy", 0.0)?,
            num("r", 0.0)?,
            num("r", 0.0)?,
        ),
        "ellipse" => ellipse(
            num("cx", 0.0)?,
            num("cy", 0.0)?,
            num("rx", 0.0)?,
            num("ry", 0.0)?,
        ),
        "rect" => rect(
            num("x", 0.0)?,
            num("y", 0.0)?,
            num("width", 0.0)?,
            num("height", 0.0)?,
            node.attribute("rx").map(|_| num("rx", 0.0)).transpose()?,
            node.attribute("ry").map(|_| num("ry", 0.0)).transpose()?,
        ),
        "polygon" => {
            let points =
                parse_numbers(node.attribute("points").ok_or_else(|| at(name, "points"))?)?;
            ensure(
                points.len() >= 6 && points.len().rem_euclid(2) == 0,
                name,
                "points",
            )?;
            let mut path = String::new();
            let (pairs, _) = points.as_chunks::<2>();
            for (index, [x, y]) in pairs.iter().enumerate() {
                let command = if index == 0 { "M" } else { "L" };
                let _ = write!(path, "{command}{x} {y} ");
            }
            path.push('Z');
            path
        }
        other => return Err(at(name, format_args!("要素 <{other}> は未対応"))),
    };
    out.push(Layer {
        d: path,
        opacity,
        matrix,
    });
    Ok(())
}

fn allowed_geometry(tag: &str, attr: &str) -> bool {
    matches!(
        (tag, attr),
        ("path", "d")
            | ("circle", "cx" | "cy" | "r")
            | ("ellipse", "cx" | "cy" | "rx" | "ry")
            | ("rect", "x" | "y" | "width" | "height" | "rx" | "ry")
            | ("polygon", "points")
    )
}

fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64) -> String {
    format!(
        "M{} {}A{rx} {ry} 0 1 0 {} {}A{rx} {ry} 0 1 0 {} {}Z",
        cx - rx,
        cy,
        cx + rx,
        cy,
        cx - rx,
        cy
    )
}

fn rect(left: f64, top: f64, width: f64, height: f64, rx: Option<f64>, ry: Option<f64>) -> String {
    let (rx, ry) = match (rx, ry) {
        (None, None) => (0.0, 0.0),
        (Some(radius), None) | (None, Some(radius)) => (radius, radius),
        (Some(horizontal), Some(vertical)) => (horizontal, vertical),
    };
    let rx = rx.min(width / 2.0);
    let ry = ry.min(height / 2.0);
    let right = left + width;
    let bottom = top + height;
    if rx == 0.0 || ry == 0.0 {
        return format!("M{left} {top}H{right}V{bottom}H{left}Z");
    }
    format!(
        "M{} {top}H{}A{rx} {ry} 0 0 1 {right} {}V{}A{rx} {ry} 0 0 1 {} {bottom}H{}A{rx} {ry} 0 0 1 {left} {}V{}A{rx} {ry} 0 0 1 {} {top}Z",
        left + rx,
        right - rx,
        top + ry,
        bottom - ry,
        right - rx,
        left + rx,
        bottom - ry,
        top + ry,
        left + rx
    )
}

fn parse_number(name: &str, key: &str, text: &str) -> Result<f64, BuildError> {
    text.parse()
        .map_err(|_| at(name, format_args!("{key}=\"{text}\" は数値でない")))
}

fn parse_numbers(text: &str) -> Result<Vec<f64>, BuildError> {
    text.split(|ch: char| ch == ',' || ch.is_whitespace())
        .filter(|token| !token.is_empty())
        .map(|token| {
            token
                .parse()
                .map_err(|_| BuildError(format!("数値でない: {token}")))
        })
        .collect()
}

/// `a * b`。b を先に適用する。
fn mul(a: Matrix, b: Matrix) -> Matrix {
    [
        a[2].mul_add(b[1], a[0] * b[0]),
        a[3].mul_add(b[1], a[1] * b[0]),
        a[2].mul_add(b[3], a[0] * b[2]),
        a[3].mul_add(b[3], a[1] * b[2]),
        a[2].mul_add(b[5], a[0].mul_add(b[4], a[4])),
        a[3].mul_add(b[5], a[1].mul_add(b[4], a[5])),
    ]
}

fn parse_transform(name: &str, text: &str) -> Result<Matrix, BuildError> {
    let mut accumulated = IDENTITY;
    let mut rest = text.trim();
    while !rest.is_empty() {
        let Some((function, after_open)) = rest.split_once('(') else {
            return Err(at(name, format_args!("transform {text}")));
        };
        let Some((arguments, after_close)) = after_open.split_once(')') else {
            return Err(at(name, format_args!("transform {text}")));
        };
        let args = parse_numbers(arguments)?;
        let step = match (function.trim(), args.as_slice()) {
            ("translate", [tx]) => [1.0, 0.0, 0.0, 1.0, *tx, 0.0],
            ("translate", [tx, ty]) => [1.0, 0.0, 0.0, 1.0, *tx, *ty],
            ("scale", [factor]) => [*factor, 0.0, 0.0, *factor, 0.0, 0.0],
            ("scale", [sx, sy]) => [*sx, 0.0, 0.0, *sy, 0.0, 0.0],
            ("rotate", [angle]) => rotation(*angle),
            ("rotate", [angle, cx, cy]) => mul(
                mul([1.0, 0.0, 0.0, 1.0, *cx, *cy], rotation(*angle)),
                [1.0, 0.0, 0.0, 1.0, -cx, -cy],
            ),
            ("matrix", [m11, m12, m21, m22, tx, ty]) => [*m11, *m12, *m21, *m22, *tx, *ty],
            (other, _) => {
                return Err(at(name, format_args!("transform {other} は未対応")));
            }
        };
        accumulated = mul(accumulated, step);
        rest = after_close.trim_start_matches([',', ' ']);
    }
    Ok(accumulated)
}

fn rotation(deg: f64) -> Matrix {
    let (sin, cos) = deg.to_radians().sin_cos();
    [cos, sin, -sin, cos, 0.0, 0.0]
}

/// SVG の座標値は絶対値が 2^24 未満であり、f32 の整数精度内に収まる。
/// 生成データの型が f32 のため、ここで 1 回だけ縮小する。
#[expect(clippy::cast_possible_truncation, reason = "SVG 座標は f32 の範囲内")]
fn narrow(value: f64) -> f32 {
    ((value * PRECISION).round() / PRECISION) as f32
}

/// SDD の UI アイコンを `Ui<PascalCase>` として読む。サイズ別の描画のうち、100 を優先し、
/// なければ 100 より大きい最小のサイズ、それもなければ最大のサイズを使う。
fn ui_entries(root: &std::path::Path) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let text = fs::read_to_string(root.join(UI_ICONS))
        .map_err(|e| BuildError(format!("{UI_ICONS} を読めない ({e})")))?;
    let set: serde_json::Value = serde_json::from_str(&text)?;
    ensure(
        set.get("set").and_then(serde_json::Value::as_str) == Some("ui"),
        UI_ICONS,
        "set が ui でない",
    )?;
    let icons = set
        .get("icons")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(|| at(UI_ICONS, "icons"))?;
    let mut entries = Vec::new();
    for (id, icon) in icons {
        let name = ui_name(id);
        let sizes = icon
            .get("sizes")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(|| at(&name, "sizes"))?;
        let mut keys: Vec<u32> = sizes.keys().filter_map(|key| key.parse().ok()).collect();
        keys.sort_unstable();
        let key = keys
            .iter()
            .copied()
            .find(|&key| key == 100)
            .or_else(|| keys.iter().copied().find(|&key| key > 100))
            .or_else(|| keys.last().copied())
            .ok_or_else(|| at(&name, "サイズがない"))?;
        let drawing = sizes
            .get(&key.to_string())
            .ok_or_else(|| at(&name, "サイズ"))?;
        let view_box = parse_numbers(
            drawing
                .get("viewBox")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| at(&name, "viewBox"))?,
        )?;
        let &[min_x, min_y, width, height] = view_box.as_slice() else {
            return Err(at(&name, "viewBox").into());
        };
        ensure(min_x == 0.0 && min_y == 0.0, &name, "viewBox")?;
        let paths = drawing
            .get("paths")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| at(&name, "paths"))?;
        ensure(!paths.is_empty(), &name, "レイヤーがない")?;
        let mut data = format!(
            "    IconData {{ view_box: [{:?}, {:?}], layers: &[",
            narrow(width),
            narrow(height)
        );
        for path in paths {
            let d = path
                .get("d")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| at(&name, "d"))?
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            let _ = write!(
                data,
                "Layer {{ d: {d:?}, opacity: {:?}, matrix: {:?} }}, ",
                narrow(1.0),
                IDENTITY.map(narrow)
            );
        }
        data.push_str("] },\n");
        entries.push((name, data));
    }
    Ok(entries)
}

/// `drag-handle` → `UiDragHandle`。
fn ui_name(id: &str) -> String {
    let mut name = String::from("Ui");
    for word in id.split('-') {
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            name.push(first.to_ascii_uppercase());
            name.push_str(chars.as_str());
        }
    }
    name
}
