//! `data/workflow/*.svg` を Rust の静的データへ変換する。
//!
//! 対応する要素: path, circle, ellipse, rect, polygon, g。塗りは `currentColor` のみ。
//! 未対応の要素・属性・塗りは panic する。上流の更新で形式が変わった場合にビルドで検出する。

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

type Matrix = [f64; 6];

/// 生成データの小数桁数。10^-5 単位で丸め、`1e-16` 級の三角関数の誤差を 0 にする。
const PRECISION: f64 = 100_000.0;

const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

struct Layer {
    d: String,
    opacity: f64,
    matrix: Matrix,
}

fn main() {
    println!("cargo:rerun-if-changed=data/workflow");
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let mut files: Vec<_> = fs::read_dir(root.join("data/workflow"))
        .expect(
            "data/workflow がない。`tools/update-spectrum.sh icons <workflow_version>` で取得する",
        )
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "svg"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "data/workflow に SVG がない");

    let mut names = Vec::new();
    let mut out = String::new();
    let mut data = String::new();
    for path in &files {
        let name = path.file_stem().unwrap().to_str().unwrap().to_string();
        let text = fs::read_to_string(path).unwrap();
        let doc = roxmltree::Document::parse(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        let svg = doc.root_element();
        let view_box = parse_numbers(
            svg.attribute("viewBox")
                .unwrap_or_else(|| panic!("{name}: viewBox")),
        );
        assert!(
            view_box.len() == 4 && view_box[0] == 0.0 && view_box[1] == 0.0,
            "{name}: viewBox"
        );
        let mut layers = Vec::new();
        for child in svg.children().filter(roxmltree::Node::is_element) {
            walk(&name, child, 1.0, IDENTITY, &mut layers);
        }
        assert!(!layers.is_empty(), "{name}: レイヤーがない");
        let _ = write!(
            data,
            "    IconData {{ view_box: [{:?}, {:?}], layers: &[",
            narrow(view_box[2]),
            narrow(view_box[3])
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
        names.push(name);
    }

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
    out.push_str("    ];\n\n    #[must_use]\n    pub const fn as_str(self) -> &'static str {\n        NAMES[self as usize]\n    }\n}\n\n");
    let _ = writeln!(out, "static NAMES: [&str; {}] = [", names.len());
    for name in &names {
        let _ = writeln!(out, "    {name:?},");
    }
    out.push_str("];\n\n");
    let _ = writeln!(out, "static DATA: [IconData; {}] = [", names.len());
    out.push_str(&data);
    out.push_str("];\n\n");
    out.push_str(
        "#[must_use]\npub const fn data(name: IconName) -> &'static IconData {\n    &DATA[name as usize]\n}\n\n\
         #[must_use]\npub fn icon_by_name(name: &str) -> Option<IconName> {\n    NAMES.binary_search(&name).ok().map(|index| IconName::ALL[index])\n}\n",
    );
    fs::write(
        PathBuf::from(env::var("OUT_DIR").unwrap()).join("icons.rs"),
        out,
    )
    .unwrap();
}

fn walk(name: &str, node: roxmltree::Node, opacity: f64, matrix: Matrix, out: &mut Vec<Layer>) {
    let tag = node.tag_name().name();
    for attribute in node.attributes() {
        let ok = match (attribute.name(), attribute.value()) {
            ("fill", value) => value == "currentColor",
            ("stroke-width", value) => value == "0",
            ("id" | "data-name" | "opacity" | "transform", _) => true,
            (key, _) => allowed_geometry(tag, key),
        };
        assert!(
            ok,
            "{name}: <{tag}> の属性 {}=\"{}\" は未対応",
            attribute.name(),
            attribute.value()
        );
    }
    let opacity = opacity
        * node
            .attribute("opacity")
            .map_or(1.0, |value| value.parse::<f64>().unwrap());
    let matrix = node
        .attribute("transform")
        .map_or(matrix, |text| mul(matrix, parse_transform(name, text)));
    let num = |key: &str, default: f64| {
        node.attribute(key).map_or(default, |value| {
            value
                .parse::<f64>()
                .unwrap_or_else(|_| panic!("{name}: {key}"))
        })
    };
    let path = match tag {
        "g" => {
            for child in node.children().filter(roxmltree::Node::is_element) {
                walk(name, child, opacity, matrix, out);
            }
            return;
        }
        "path" => node
            .attribute("d")
            .unwrap_or_else(|| panic!("{name}: d"))
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
        "circle" => ellipse(num("cx", 0.0), num("cy", 0.0), num("r", 0.0), num("r", 0.0)),
        "ellipse" => ellipse(
            num("cx", 0.0),
            num("cy", 0.0),
            num("rx", 0.0),
            num("ry", 0.0),
        ),
        "rect" => rect(
            num("x", 0.0),
            num("y", 0.0),
            num("width", 0.0),
            num("height", 0.0),
            node.attribute("rx").map(|_| num("rx", 0.0)),
            node.attribute("ry").map(|_| num("ry", 0.0)),
        ),
        "polygon" => {
            let points = parse_numbers(
                node.attribute("points")
                    .unwrap_or_else(|| panic!("{name}: points")),
            );
            assert!(
                points.len() >= 6 && points.len().rem_euclid(2) == 0,
                "{name}: points"
            );
            let mut path = String::new();
            for (index, pair) in points.chunks(2).enumerate() {
                let command = if index == 0 { "M" } else { "L" };
                let _ = write!(path, "{command}{} {} ", pair[0], pair[1]);
            }
            path.push('Z');
            path
        }
        other => panic!("{name}: 要素 <{other}> は未対応"),
    };
    out.push(Layer {
        d: path,
        opacity,
        matrix,
    });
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

fn parse_numbers(text: &str) -> Vec<f64> {
    text.split(|ch: char| ch == ',' || ch.is_whitespace())
        .filter(|token| !token.is_empty())
        .map(|token| {
            token
                .parse()
                .unwrap_or_else(|_| panic!("数値でない: {token}"))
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

fn parse_transform(name: &str, text: &str) -> Matrix {
    let mut accumulated = IDENTITY;
    let mut rest = text.trim();
    while !rest.is_empty() {
        let open = rest
            .find('(')
            .unwrap_or_else(|| panic!("{name}: transform {text}"));
        let close = rest
            .find(')')
            .unwrap_or_else(|| panic!("{name}: transform {text}"));
        let args = parse_numbers(&rest[open + 1..close]);
        let step = match (rest[..open].trim(), args.as_slice()) {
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
            (other, _) => panic!("{name}: transform {other} は未対応"),
        };
        accumulated = mul(accumulated, step);
        rest = rest[close + 1..].trim_start_matches([',', ' ']);
    }
    accumulated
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
