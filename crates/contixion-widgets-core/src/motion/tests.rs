use super::*;

const ALL: [Easing; 8] = [
    Easing::Linear,
    Easing::EaseIn,
    Easing::EaseOut,
    Easing::EaseInOut,
    Easing::Standard,
    Easing::Decelerate,
    Easing::Accelerate,
    Easing::CubicBezier {
        x1: 0.34,
        y1: 1.56,
        x2: 0.64,
        y2: 1.0,
    },
];

fn close(left: f32, right: f32) -> bool {
    (left - right).abs() < 1e-4
}

#[test]
fn easing_endpoints_are_exact() {
    for easing in ALL {
        assert!(close(easing.apply(0.0), 0.0), "{easing:?}");
        assert!(close(easing.apply(1.0), 1.0), "{easing:?}");
        assert!(close(easing.apply(-0.5), 0.0), "{easing:?}");
        assert!(close(easing.apply(1.5), 1.0), "{easing:?}");
    }
}

#[test]
fn easing_is_monotonic_without_overshoot() {
    for easing in &ALL[..7] {
        let mut prev = 0.0;
        for step in 1..=100 {
            let value = easing.apply(step as f32 / 100.0);
            assert!(value >= prev, "{easing:?} step {step}");
            prev = value;
        }
    }
}

#[test]
fn easing_shapes_match_roles() {
    // ease-in は前半遅く、ease-out は前半速い。
    assert!(Easing::EaseIn.apply(0.5) < 0.5);
    assert!(Easing::EaseOut.apply(0.5) > 0.5);
    assert!(close(Easing::EaseInOut.apply(0.5), 0.5));
    assert!(close(Easing::Linear.apply(0.25), 0.25));
    assert!(Easing::Decelerate.apply(0.5) > Easing::Standard.apply(0.5));
    assert!(Easing::Accelerate.apply(0.5) < 0.5);
}

#[test]
fn cubic_bezier_allows_overshoot() {
    let easing = ALL[7];
    assert!(easing.apply(0.7) > 1.0);
}

#[test]
fn lerp_covers_scalar_color_and_vector() {
    assert!(close(0.0_f32.lerp(10.0, 0.25), 2.5));
    let color = [0.0, 0.2, 0.4, 0.0].lerp([1.0, 0.6, 0.8, 1.0], 0.5);
    assert!(close(color[0], 0.5) && close(color[3], 0.5));
    let point = [0.0, 10.0].lerp([10.0, 20.0], 0.5);
    assert!(close(point[0], 5.0) && close(point[1], 15.0));
}

#[test]
fn tween_runs_from_to() {
    let mut tween = Tween::new(0.0_f32, 100.0, ENTER_DURATION, Easing::Linear);
    assert!(close(tween.value(), 0.0));
    assert!(!tween.advance(Duration::from_millis(100)));
    assert!(close(tween.value(), 50.0));
    assert!(tween.advance(Duration::from_millis(500)));
    assert!(close(tween.value(), 100.0));
    assert!(close(tween.progress(), 1.0));
}

#[test]
fn retarget_keeps_value_continuous() {
    let mut tween = Tween::new(0.0_f32, 100.0, ENTER_DURATION, Easing::Standard);
    tween.advance(Duration::from_millis(80));
    let before = tween.value();
    tween.retarget(0.0, EXIT_DURATION);
    assert!(close(tween.value(), before));
    assert!(!tween.is_finished());
    tween.advance(EXIT_DURATION);
    assert!(close(tween.value(), 0.0));
}

#[test]
fn reduced_motion_completes_immediately() {
    let tween = Tween::with_preference(
        0.0_f32,
        100.0,
        ENTER_DURATION,
        Easing::Standard,
        MotionPreference::Reduced,
    );
    assert!(tween.is_finished());
    assert!(close(tween.value(), 100.0));
    assert_eq!(
        MotionPreference::Reduced.role_duration(MotionRole::Enter),
        Duration::ZERO
    );
    assert_eq!(
        MotionPreference::Full.role_duration(MotionRole::Exit),
        EXIT_DURATION
    );
}

#[test]
fn role_durations_are_fixed() {
    assert_eq!(MotionRole::Enter.duration(), Duration::from_millis(200));
    assert_eq!(MotionRole::Exit.duration(), Duration::from_millis(150));
    assert_eq!(
        MotionRole::Transition.duration(),
        Duration::from_millis(200)
    );
    assert_eq!(MotionRole::Emphasis.duration(), Duration::from_millis(300));
    assert_eq!(MotionRole::Loading.duration(), Duration::from_millis(1000));
}

#[test]
fn env_value_selects_reduced_only_for_affirmative_words() {
    for value in ["1", "true", "TRUE", " yes ", "on"] {
        assert_eq!(
            MotionPreference::from_env_value(Some(value)),
            MotionPreference::Reduced,
            "{value}"
        );
    }
    for value in [None, Some(""), Some("0"), Some("false"), Some("off")] {
        assert_eq!(
            MotionPreference::from_env_value(value),
            MotionPreference::Full
        );
    }
}

#[test]
fn loading_phase_wraps_and_freezes_when_reduced() {
    let full = MotionPreference::Full;
    assert_eq!(full.loading_phase(Duration::ZERO), 0.0);
    assert!((full.loading_phase(Duration::from_millis(250)) - 0.25).abs() < 1e-6);
    assert!((full.loading_phase(Duration::from_millis(1250)) - 0.25).abs() < 1e-6);
    assert_eq!(
        MotionPreference::Reduced.loading_phase(Duration::from_millis(250)),
        0.0
    );
}

#[test]
fn advance_tweens_reports_any_running() {
    let mut tweens = [
        Tween::new(0.0f32, 1.0, Duration::from_millis(100), Easing::Linear),
        Tween::new(0.0f32, 1.0, Duration::from_millis(300), Easing::Linear),
    ];
    assert!(advance_tweens(&mut tweens, Duration::from_millis(100)));
    assert!(tweens[0].is_finished() && tweens[1].is_running());
    assert!(!advance_tweens(&mut tweens, Duration::from_millis(200)));
}

#[test]
fn presence_enters_exits_and_reverses_continuously() {
    let mut presence = Presence::closed();
    assert!(!presence.is_present() && !presence.is_animating());
    presence.set_open(true);
    assert!(presence.is_open() && presence.is_present() && presence.is_animating());
    assert!(presence.advance(Duration::from_millis(100)));
    let mid = presence.value();
    assert!(mid > 0.0 && mid < 1.0);
    // 途中反転は現在値から連続。
    presence.set_open(false);
    assert!(!presence.is_open() && presence.is_exiting());
    assert!(close(presence.value(), mid));
    assert!(presence.advance(Duration::from_millis(75)));
    assert!(presence.value() < mid && presence.is_present());
    assert!(!presence.advance(Duration::from_millis(500)));
    assert_eq!(presence.value(), 0.0);
    assert!(!presence.is_present() && !presence.is_exiting());
}

#[test]
fn presence_reduced_and_direct_assignment_are_immediate() {
    let mut presence = Presence::closed();
    presence.set_preference(MotionPreference::Reduced);
    presence.set_open(true);
    assert_eq!(presence.value(), 1.0);
    assert!(!presence.is_animating());
    presence.set_open(false);
    assert_eq!(presence.value(), 0.0);
    assert!(!presence.is_present());
    // 論理開閉の直接代入 (静止状態) は即時反映する。
    let settled = Presence::closed();
    assert_eq!(settled.effective_value(true), 1.0);
    assert!(settled.is_present_for(true));
    let settled = Presence::open();
    assert_eq!(settled.effective_value(false), 0.0);
    assert!(!settled.is_present_for(false));
}

#[test]
fn blend_transition_weights_sum_to_one_and_retarget_is_continuous() {
    let weight_of = |blend: &BlendTransition<u32>, endpoint: u32| {
        blend
            .weights()
            .iter()
            .filter(|(e, _)| *e == endpoint)
            .map(|(_, w)| *w)
            .sum::<f32>()
    };
    let mut blend = BlendTransition::new(0_u32);
    assert_eq!(blend.weights(), vec![(0, 1.0)]);
    blend.set(1, TRANSITION_DURATION, Easing::Linear);
    assert!(blend.is_animating());
    assert!(blend.advance(Duration::from_millis(100)));
    assert!(close(weight_of(&blend, 0), 0.5));
    assert!(close(weight_of(&blend, 1), 0.5));
    // 途中で別の端点へ差し替えても重み分布は連続 (跳ばない)。
    let before = blend.weights();
    blend.set(2, TRANSITION_DURATION, Easing::Linear);
    assert_eq!(blend.weights(), before);
    assert!(blend.advance(Duration::from_millis(100)));
    let total: f32 = blend.weights().iter().map(|(_, w)| *w).sum();
    assert!(close(total, 1.0));
    assert!(close(weight_of(&blend, 2), 0.5));
    assert!(!blend.advance(Duration::from_millis(500)));
    assert_eq!(blend.weights(), vec![(2, 1.0)]);
    assert_eq!(blend.target(), 2);
}

#[test]
fn blend_transition_reduced_snaps_immediately() {
    let mut blend = BlendTransition::new(0_u32);
    blend.set_preference(MotionPreference::Reduced);
    blend.set(1, TRANSITION_DURATION, Easing::Standard);
    assert!(!blend.is_animating());
    assert_eq!(blend.weights(), vec![(1, 1.0)]);
    // 遷移中に縮小設定へ変えると遷移先へ寄る。
    let mut blend = BlendTransition::new(0_u32);
    blend.set(1, TRANSITION_DURATION, Easing::Linear);
    blend.advance(Duration::from_millis(50));
    blend.set_preference(MotionPreference::Reduced);
    assert!(!blend.is_animating());
    assert_eq!(blend.weights(), vec![(1, 1.0)]);
}
