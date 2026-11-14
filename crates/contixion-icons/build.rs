//! `data/workflow/*.svg` を Rust の静的データへ変換する。
//!
//! 対応する要素: path, circle, ellipse, rect, polygon, g。塗りは `currentColor` のみ。
//! 未対応の要素・属性・塗りは panic する。上流の更新で形式が変わった場合にビルドで検出する。

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

type Matrix = [f64; 6];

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
        .expect("data/workflow")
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
        for child in svg.children().filter(|n| n.is_element()) {
            walk(&name, child, 1.0, IDENTITY, &mut layers);
        }
        assert!(!layers.is_empty(), "{name}: レイヤーがない");
        let _ = write!(
            data,
            "    IconData {{ view_box: [{:?}, {:?}], layers: &[",
            view_box[2] as f32, view_box[3] as f32
        );
        for l in &layers {
            let m = l.matrix.map(|v| v as f32);
            let _ = write!(
                data,
                "Layer {{ d: {:?}, opacity: {:?}, matrix: {:?} }}, ",
                l.d, l.opacity as f32, m
            );
        }
        data.push_str("] },\n");
        names.push(name);
    }

    let _ = writeln!(
        out,
        "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]\n#[repr(u16)]\npub enum IconName {{"
    );
    for n in &names {
        let _ = writeln!(out, "    {n},");
    }
    out.push_str("}\n\n");
    let _ = writeln!(
        out,
        "impl IconName {{\n    pub const ALL: [IconName; {}] = [",
        names.len()
    );
    for n in &names {
        let _ = writeln!(out, "        IconName::{n},");
    }
    out.push_str("    ];\n\n    pub fn as_str(self) -> &'static str {\n        NAMES[self as usize]\n    }\n}\n\n");
    let _ = writeln!(out, "static NAMES: [&str; {}] = [", names.len());
    for n in &names {
        let _ = writeln!(out, "    {n:?},");
    }
    out.push_str("];\n\n");
    let _ = writeln!(out, "static DATA: [IconData; {}] = [", names.len());
    out.push_str(&data);
    out.push_str("];\n\n");
    out.push_str(
        "pub fn data(name: IconName) -> &'static IconData {\n    &DATA[name as usize]\n}\n\n\
         pub fn icon_by_name(name: &str) -> Option<IconName> {\n    NAMES.binary_search(&name).ok().map(|i| IconName::ALL[i])\n}\n",
    );
    fs::write(
        PathBuf::from(env::var("OUT_DIR").unwrap()).join("icons.rs"),
        out,
    )
    .unwrap();
}

fn walk(name: &str, node: roxmltree::Node, opacity: f64, matrix: Matrix, out: &mut Vec<Layer>) {
    let tag = node.tag_name().name();
    for a in node.attributes() {
        let ok = match (a.name(), a.value()) {
            ("fill", v) => v == "currentColor",
            ("stroke-width", v) => v == "0",
            ("id" | "data-name" | "opacity" | "transform", _) => true,
            (k, _) => allowed_geometry(tag, k),
        };
        assert!(
            ok,
            "{name}: <{tag}> の属性 {}=\"{}\" は未対応",
            a.name(),
            a.value()
        );
    }
    let opacity = opacity
        * node
            .attribute("opacity")
            .map_or(1.0, |v| v.parse::<f64>().unwrap());
    let matrix = node
        .attribute("transform")
        .map_or(matrix, |t| mul(matrix, parse_transform(name, t)));
    let num = |k: &str, default: f64| {
        node.attribute(k).map_or(default, |v| {
            v.parse::<f64>().unwrap_or_else(|_| panic!("{name}: {k}"))
        })
    };
    let d = match tag {
        "g" => {
            for c in node.children().filter(|n| n.is_element()) {
                walk(name, c, opacity, matrix, out);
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
            let p = parse_numbers(
                node.attribute("points")
                    .unwrap_or_else(|| panic!("{name}: points")),
            );
            assert!(p.len() >= 6 && p.len().rem_euclid(2) == 0, "{name}: points");
            let mut d = String::new();
            for (i, c) in p.chunks(2).enumerate() {
                let _ = write!(d, "{}{} {} ", if i == 0 { "M" } else { "L" }, c[0], c[1]);
            }
            d.push('Z');
            d
        }
        other => panic!("{name}: 要素 <{other}> は未対応"),
    };
    out.push(Layer { d, opacity, matrix });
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

fn rect(x: f64, y: f64, w: f64, h: f64, rx: Option<f64>, ry: Option<f64>) -> String {
    let (rx, ry) = match (rx, ry) {
        (None, None) => (0.0, 0.0),
        (Some(r), None) | (None, Some(r)) => (r, r),
        (Some(a), Some(b)) => (a, b),
    };
    let rx = rx.min(w / 2.0);
    let ry = ry.min(h / 2.0);
    if rx == 0.0 || ry == 0.0 {
        return format!("M{x} {y}H{}V{}H{x}Z", x + w, y + h);
    }
    format!(
        "M{} {y}H{}A{rx} {ry} 0 0 1 {} {}V{}A{rx} {ry} 0 0 1 {} {}H{}A{rx} {ry} 0 0 1 {x} {}V{}A{rx} {ry} 0 0 1 {} {y}Z",
        x + rx,
        x + w - rx,
        x + w,
        y + ry,
        y + h - ry,
        x + w - rx,
        y + h,
        x + rx,
        y + h - ry,
        y + ry,
        x + rx
    )
}

fn parse_numbers(s: &str) -> Vec<f64> {
    s.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|t| !t.is_empty())
        .map(|t| t.parse().unwrap_or_else(|_| panic!("数値でない: {t}")))
        .collect()
}

/// `a * b`。b を先に適用する。
fn mul(a: Matrix, b: Matrix) -> Matrix {
    [
        a[0] * b[0] + a[2] * b[1],
        a[1] * b[0] + a[3] * b[1],
        a[0] * b[2] + a[2] * b[3],
        a[1] * b[2] + a[3] * b[3],
        a[0] * b[4] + a[2] * b[5] + a[4],
        a[1] * b[4] + a[3] * b[5] + a[5],
    ]
}

fn parse_transform(name: &str, s: &str) -> Matrix {
    let mut m = IDENTITY;
    let mut rest = s.trim();
    while !rest.is_empty() {
        let open = rest
            .find('(')
            .unwrap_or_else(|| panic!("{name}: transform {s}"));
        let close = rest
            .find(')')
            .unwrap_or_else(|| panic!("{name}: transform {s}"));
        let args = parse_numbers(&rest[open + 1..close]);
        let t = match (rest[..open].trim(), args.as_slice()) {
            ("translate", [x]) => [1.0, 0.0, 0.0, 1.0, *x, 0.0],
            ("translate", [x, y]) => [1.0, 0.0, 0.0, 1.0, *x, *y],
            ("scale", [k]) => [*k, 0.0, 0.0, *k, 0.0, 0.0],
            ("scale", [x, y]) => [*x, 0.0, 0.0, *y, 0.0, 0.0],
            ("rotate", [a]) => rotation(*a),
            ("rotate", [a, cx, cy]) => mul(
                mul([1.0, 0.0, 0.0, 1.0, *cx, *cy], rotation(*a)),
                [1.0, 0.0, 0.0, 1.0, -cx, -cy],
            ),
            ("matrix", [a, b, c, d, e, f]) => [*a, *b, *c, *d, *e, *f],
            (other, _) => panic!("{name}: transform {other} は未対応"),
        };
        m = mul(m, t);
        rest = rest[close + 1..].trim_start_matches([',', ' ']);
    }
    m
}

fn rotation(deg: f64) -> Matrix {
    let (s, c) = deg.to_radians().sin_cos();
    [c, s, -s, c, 0.0, 0.0]
}
