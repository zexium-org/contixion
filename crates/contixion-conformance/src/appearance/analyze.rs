use super::{VIEWPORT, measure};
use crate::schema::{AppearanceFailure, AppearanceTest, Spec};
use crate::showcase;
use contixion_layout::compute;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{Built, View};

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
                problems: vec![format!("tree build failed: {e}")],
            };
        }
    };
    let layout = compute(&tree, VIEWPORT);
    let Some(&root) = layout.rects.get(tree.index(widget)) else {
        problems.push("widget rect is missing".to_string());
        return Analysis {
            nodes: 0,
            texts: Vec::new(),
            problems,
        };
    };
    if root.width <= 0.0 || root.height <= 0.0 {
        problems.push(format!("widget size is 0: {}x{}", root.width, root.height));
    }
    let tol = 0.5;
    for (i, r) in layout.rects.iter().enumerate().skip(1) {
        let inside = r.x + r.width > root.x - tol
            && r.x < root.x + root.width + tol
            && r.y + r.height > root.y - tol
            && r.y < root.y + root.height + tol;
        if !inside {
            problems.push(format!("node {i} is outside the widget"));
        }
    }
    for p in &placed {
        let Some(&r) = layout.rects.get(tree.index(p.node)) else {
            problems.push(format!("no rect for text {:?}", p.run.text));
            continue;
        };
        let contained = r.x >= root.x - tol
            && r.y >= root.y - tol
            && r.x + r.width <= root.x + root.width + tol
            && r.y + r.height <= root.y + root.height + tol;
        if !contained {
            problems.push(format!("text {:?} overflows the widget rect", p.run.text));
        }
    }
    for icon in &icons {
        let Some(&r) = layout.rects.get(tree.index(icon.node)) else {
            problems.push(format!("no rect for icon {:?}", icon.run.name()));
            continue;
        };
        let contained = r.x >= root.x - tol
            && r.y >= root.y - tol
            && r.x + r.width <= root.x + root.width + tol
            && r.y + r.height <= root.y + root.height + tol;
        if !contained {
            problems.push(format!(
                "icon {:?} overflows the widget rect",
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
        problems.push("no drawable node".to_string());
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
            "too few nodes: min_nodes={} actual={}",
            app.min_nodes, analysis.nodes
        ));
    }
    let mut remaining = analysis.texts.clone();
    for expected in &app.texts {
        match remaining.iter().position(|t| t == expected) {
            Some(i) => {
                remaining.swap_remove(i);
            }
            None => problems.push(format!("text {expected:?} is not drawn")),
        }
    }
    problems
}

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
                format!("max diff must be 0.1% or less: {max_diff}"),
            );
            continue;
        }
        if app.min_nodes == 0 {
            fail(&mut failures, "min_nodes must be at least 1".to_string());
            continue;
        }
        let component = spec.meta.component.as_str();
        for (name, theme) in [("light", Theme::Light), ("dark", Theme::Dark)] {
            let Some(view) = showcase::view(component, app, theme, Scale::Desktop) else {
                fail(
                    &mut failures,
                    format!("no registered appearance sample: {component}"),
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
