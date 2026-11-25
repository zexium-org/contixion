//! M7: `Meter` の進捗・変種・描画、`LevelMeter` のピークホールドと減衰。時刻は Action で与える。

use contixion_core::Reducer;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{Meter, MeterAction, MeterState, MeterVariant, ProgressBarState};
use contixion_widgets_extras::{LevelMeter, LevelMeterAction, LevelMeterState};

macro_rules! assert_close {
    ($left:expr, $right:expr) => {{
        let (left, right) = (f64::from($left), f64::from($right));
        assert!((left - right).abs() < 1e-4, "{left} != {right}");
    }};
}

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// 1 回の `Update`: 各チャンネルの dB と経過時間 (ms)。
type Step = (&'static [f32], u32);

fn run(steps: &[Step]) -> LevelMeterState {
    let mut state = LevelMeterState::new("Level");
    for &(levels, elapsed_ms) in steps {
        LevelMeter.reduce(
            &mut state,
            LevelMeterAction::Update {
                levels: levels.to_vec(),
                elapsed_ms,
            },
        );
    }
    state
}

#[test]
fn meter_progress_stays_in_range() {
    let mut state = MeterState::new();
    for (input, expected) in [
        (40.0, 40.0),
        (150.0, 100.0),
        (-5.0, 0.0),
        (f32::NAN, 0.0),
        (f32::INFINITY, 100.0),
        (f32::NEG_INFINITY, 0.0),
    ] {
        Meter.reduce(&mut state, MeterAction::SetProgress(input));
        assert_close!(state.progress(), expected);
    }
    assert_close!(MeterState::new().with_progress(250.0).progress(), 100.0);
}

#[test]
fn meter_variant_defaults_and_switches() {
    let mut state = MeterState::new();
    assert_eq!(state.variant, MeterVariant::Informative);
    Meter.reduce(&mut state, MeterAction::SetVariant(MeterVariant::Negative));
    assert_eq!(state.variant, MeterVariant::Negative);
    assert_eq!(state.role(), accesskit::Role::Meter);
}

#[test]
fn meter_variants_use_distinct_colors() {
    let color = |variant| {
        MeterState::new()
            .with_variant(variant)
            .fill_color(Theme::Light, Scale::Desktop)
    };
    let all = [
        MeterVariant::Informative,
        MeterVariant::Positive,
        MeterVariant::Notice,
        MeterVariant::Negative,
    ];
    for (i, a) in all.iter().enumerate() {
        for b in all.iter().skip(i + 1) {
            assert_ne!(color(*a), color(*b), "{a:?} / {b:?}");
        }
    }
}

#[test]
fn meter_view_shares_progress_bar_structure() {
    let meter = MeterState::new().with_label("Storage").with_progress(40.0);
    let mut bar = ProgressBarState::new().with_value(0.4);
    bar.label = Some("Storage".into());
    bar.show_value_label = true;
    for scale in [Scale::Desktop, Scale::Mobile] {
        assert_eq!(
            meter.view(Theme::Light, scale).node_count(),
            bar.view(Theme::Light, scale).node_count()
        );
    }
}

#[test]
fn meter_view_node_counts() {
    let base = MeterState::new().with_label("Storage").with_progress(40.0);
    for (state, nodes) in [
        (base.clone(), 6),
        (base.with_side_label(true), 5),
        (MeterState::new().with_progress(40.0), 5),
    ] {
        assert_eq!(state.view(Theme::Light, Scale::Desktop).node_count(), nodes);
    }
}

#[test]
fn meter_node_exposes_value() {
    let node = MeterState::new()
        .with_label("Storage")
        .with_progress(40.0)
        .node();
    assert_eq!(node.role(), accesskit::Role::Meter);
    assert_eq!(node.label(), Some("Storage"));
    assert_eq!(node.numeric_value(), Some(40.0));
    assert_eq!(node.min_numeric_value(), Some(0.0));
    assert_eq!(node.max_numeric_value(), Some(100.0));
}

#[test]
fn level_meter_peak_hold_and_decay() {
    type Case = (
        &'static str,
        &'static [Step],
        &'static [f32],
        &'static [f32],
    );
    let cases: [Case; 9] = [
        (
            "sets levels",
            &[(&[-30.0, -12.0], 0)],
            &[-30.0, -12.0],
            &[-30.0, -12.0],
        ),
        (
            "holds in window",
            &[(&[-6.0], 0), (&[-30.0], 1500)],
            &[-30.0],
            &[-6.0],
        ),
        (
            "decays after hold",
            &[(&[-6.0], 0), (&[-30.0], 1500), (&[-30.0], 500)],
            &[-30.0],
            &[-16.0],
        ),
        (
            "stops at level",
            &[(&[-6.0], 0), (&[-30.0], 6500)],
            &[-30.0],
            &[-30.0],
        ),
        (
            "new peak restarts hold",
            &[
                (&[-6.0], 0),
                (&[-30.0], 2000),
                (&[-10.0], 100),
                (&[-30.0], 1000),
            ],
            &[-30.0],
            &[-10.0],
        ),
        (
            "clamps to range",
            &[(&[-90.0, 12.0], 0)],
            &[-60.0, 0.0],
            &[-60.0, 0.0],
        ),
        (
            "channel count follows update",
            &[(&[-10.0, -20.0], 0), (&[-30.0], 0)],
            &[-30.0],
            &[-10.0],
        ),
        ("nan is floor", &[(&[f32::NAN], 0)], &[-60.0], &[-60.0]),
        (
            "channels decay independently",
            &[(&[-6.0, -12.0], 0), (&[-40.0, -40.0], 2500)],
            &[-40.0, -40.0],
            &[-26.0, -32.0],
        ),
    ];
    for (name, steps, levels, peaks) in cases {
        let state = run(steps);
        assert_eq!(state.levels().collect::<Vec<_>>(), levels, "{name}: levels");
        assert_eq!(state.peaks().collect::<Vec<_>>(), peaks, "{name}: peaks");
    }
}

#[test]
fn level_meter_peak_never_below_level() {
    let state = run(&[
        (&[-6.0, -50.0], 0),
        (&[-20.0, -10.0], 700),
        (&[-3.0, -30.0], 900),
        (&[-60.0, -60.0], 4000),
    ]);
    for (level, peak) in state.levels().zip(state.peaks()) {
        assert!(peak >= level, "{peak} < {level}");
    }
}

#[test]
fn level_meter_is_deterministic() {
    let steps: &[Step] = &[(&[-6.0, -12.0], 0), (&[-40.0, -40.0], 2500)];
    assert_eq!(run(steps), run(steps));
}

#[test]
fn level_meter_view_node_counts() {
    let cases: [(&[Step], usize); 4] = [
        (&[], 1),
        (&[(&[-20.0], 0)], 4),
        (&[(&[-20.0, -8.0], 0)], 8),
        (&[(&[-60.0], 0)], 2),
    ];
    for (steps, nodes) in cases {
        let state = run(steps);
        assert_eq!(state.view(Theme::Light, Scale::Desktop).node_count(), nodes);
    }
}

#[test]
fn level_meter_channel_nodes_expose_range() -> TestResult {
    let state = run(&[(&[-20.0, -8.0], 0)]);
    assert_eq!(state.role(), accesskit::Role::Meter);
    assert_eq!(state.channel_count(), 2);
    let node = state.channel_node(1).ok_or("2 番目のチャンネルがない")?;
    assert_eq!(node.role(), accesskit::Role::Meter);
    assert_eq!(node.label(), Some("Level (2)"));
    assert_eq!(node.numeric_value(), Some(-8.0));
    assert_eq!(node.min_numeric_value(), Some(-60.0));
    assert_eq!(node.max_numeric_value(), Some(0.0));
    assert!(state.channel_node(2).is_none());
    Ok(())
}
