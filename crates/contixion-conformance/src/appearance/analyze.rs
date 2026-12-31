use super::{VIEWPORT, measure};
use crate::schema::{AppearanceFailure, AppearanceTest, Spec};
use crate::showcase;
use contixion_layout::compute;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{Built, View};

/// 仕様表の外観行に対応する標準内容。未登録のコンポーネントは `None`。
struct Analysis {
    nodes: usize,
    texts: Vec<String>,
    problems: Vec<String>,
}

fn analyze(view: &View) -> Analysis {
    let mut problems = Vec::new();
    let Built {
        tree,
        placed,
        icons,
        root: widget,
        ..
    } = match view.build(&measure) {
        Ok(built) => built,
        Err(e) => {
            return Analysis {
                nodes: 0,
                texts: Vec::new(),
                problems: vec![format!("ツリー構築に失敗: {e}")],
            };
        }
    };
    let layout = compute(&tree, VIEWPORT);
    let Some(&root) = layout.rects.get(tree.index(widget)) else {
        problems.push("ウィジェットの矩形がない".to_string());
        return Analysis {
            nodes: 0,
            texts: Vec::new(),
            problems,
        };
    };
    if root.width <= 0.0 || root.height <= 0.0 {
        problems.push(format!(
            "ウィジェットの寸法が 0: {}x{}",
            root.width, root.height
        ));
    }
    let tol = 0.5;
    for (i, r) in layout.rects.iter().enumerate().skip(1) {
        let inside = r.x + r.width > root.x - tol
            && r.x < root.x + root.width + tol
            && r.y + r.height > root.y - tol
            && r.y < root.y + root.height + tol;
        if !inside {
            problems.push(format!("ノード {i} がウィジェットの外にある"));
        }
    }
    for p in &placed {
        let Some(&r) = layout.rects.get(tree.index(p.node)) else {
            problems.push(format!("テキスト {:?} の矩形がない", p.run.text));
            continue;
        };
        let contained = r.x >= root.x - tol
            && r.y >= root.y - tol
            && r.x + r.width <= root.x + root.width + tol
            && r.y + r.height <= root.y + root.height + tol;
        if !contained {
            problems.push(format!(
                "テキスト {:?} がウィジェットの矩形からはみ出す",
                p.run.text
            ));
        }
    }
    for icon in &icons {
        let Some(&r) = layout.rects.get(tree.index(icon.node)) else {
            problems.push(format!("アイコン {:?} の矩形がない", icon.run.name()));
            continue;
        };
        let contained = r.x >= root.x - tol
            && r.y >= root.y - tol
            && r.x + r.width <= root.x + root.width + tol
            && r.y + r.height <= root.y + root.height + tol;
        if !contained {
            problems.push(format!(
                "アイコン {:?} がウィジェットの矩形からはみ出す",
                icon.run.name()
            ));
        }
    }
    let painted = placed.len()
        + icons.len()
        + tree
            .paints
            .iter()
            .zip(&tree.nodes)
            .skip(1)
            .filter(|(p, node)| {
                p.fill[3] > 0.0 || (p.border_color[3] > 0.0 && node.border[0] > 0.0)
            })
            .count();
    if painted == 0 {
        problems.push("描画されるノードがない".to_string());
    }
    Analysis {
        nodes: tree.nodes.len() - 1,
        texts: placed.iter().map(|p| p.run.text.clone()).collect(),
        problems,
    }
}

fn structure_problems(app: &AppearanceTest, analysis: &Analysis) -> Vec<String> {
    let mut problems = Vec::new();
    if analysis.nodes < app.min_nodes {
        problems.push(format!(
            "ノード数が不足: min_nodes={} 実際={}",
            app.min_nodes, analysis.nodes
        ));
    }
    let mut remaining = analysis.texts.clone();
    for expected in &app.texts {
        match remaining.iter().position(|t| t == expected) {
            Some(i) => {
                remaining.swap_remove(i);
            }
            None => problems.push(format!("テキスト {expected:?} が描画されない")),
        }
    }
    problems
}

/// 外観テストを実行する。
#[must_use]
pub fn run_appearance_tests(spec: &Spec) -> Vec<AppearanceFailure> {
    let mut failures = Vec::new();
    for app in &spec.appearance {
        let fail = |failures: &mut Vec<AppearanceFailure>, message: String| {
            failures.push(AppearanceFailure {
                name: app.name.clone(),
                message,
            });
        };
        let max_diff = app.max_diff.unwrap_or(0.001);
        if max_diff > 0.001 {
            fail(
                &mut failures,
                format!("差分許容上限は 0.1% 以下でなければなりません: {max_diff}"),
            );
            continue;
        }
        if app.min_nodes == 0 {
            fail(&mut failures, "min_nodes は 1 以上を指定する".to_string());
            continue;
        }
        let component = spec.meta.component.as_str();
        for (name, theme) in [("light", Theme::Light), ("dark", Theme::Dark)] {
            let Some(view) = showcase::view(component, app, theme, Scale::Desktop) else {
                fail(
                    &mut failures,
                    format!("外観の標準内容が未登録です: {component}"),
                );
                break;
            };
            let analysis = analyze(&view);
            let structure = structure_problems(app, &analysis);
            for problem in analysis.problems.into_iter().chain(structure) {
                fail(&mut failures, format!("[{name}] {problem}"));
            }
        }
    }
    failures
}
