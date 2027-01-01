//! `LevelMeter` (stage `NeoUtl`): per-channel dB bars with peaks.
//!
//! Invariants: dB values are in `FLOOR_DB..=CEIL_DB` and `peak >= level`.
//! The reducer has no clock; time arrives as `Update::elapsed_ms`.

use crate::tokens::{Scale, Theme};
use accesskit::{Node, Role};
use contixion_core::{Effect, Reducer};

use crate::common::Size;
use crate::num::f64_f32;
use crate::view::{self, View};
use contixion_widgets::meter::{rail_color, thickness, width};

const FLOOR_DB: f32 = -60.0;
const CEIL_DB: f32 = 0.0;
const NOTICE_FROM_DB: f32 = -18.0;
const NEGATIVE_FROM_DB: f32 = -6.0;
const PEAK_HOLD_MS: u32 = 1500;
const DECAY_DB_PER_S: f64 = 20.0;
const PEAK_WIDTH: f32 = 2.0;
const CHANNEL_GAP: f32 = 4.0;

const POSITIVE_TOKEN: &str = "positive-visual-color";
const NOTICE_TOKEN: &str = "notice-visual-color";
const NEGATIVE_TOKEN: &str = "negative-visual-color";

/// `(lower, upper, color token)`; lower exclusive, upper inclusive.
const ZONES: [(f32, f32, &str); 3] = [
    (FLOOR_DB, NOTICE_FROM_DB, POSITIVE_TOKEN),
    (NOTICE_FROM_DB, NEGATIVE_FROM_DB, NOTICE_TOKEN),
    (NEGATIVE_FROM_DB, CEIL_DB, NEGATIVE_TOKEN),
];

const fn clamp_db(db: f32) -> f32 {
    if db.is_nan() {
        FLOOR_DB
    } else {
        db.clamp(FLOOR_DB, CEIL_DB)
    }
}

const fn position(db: f32) -> f32 {
    (db - FLOOR_DB) / (CEIL_DB - FLOOR_DB)
}

fn zone_token(db: f32) -> &'static str {
    ZONES
        .iter()
        .rev()
        .find(|&&(from, ..)| db > from)
        .map_or(POSITIVE_TOKEN, |&(_, _, token)| token)
}

fn segments(level: f32) -> Vec<(f32, f32, &'static str)> {
    ZONES
        .iter()
        .filter(|&&(from, ..)| level > from)
        .map(|&(from, to, token)| (position(from), position(level.min(to)), token))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Channel {
    level: f32,
    peak: f32,
    held_ms: u32,
}

impl Channel {
    const fn new(level: f32) -> Self {
        let level = clamp_db(level);
        Self {
            level,
            peak: level,
            held_ms: 0,
        }
    }

    /// A peak resets when exceeded, and decays only past the hold time.
    fn advance(&mut self, level: f32, elapsed_ms: u32) {
        self.level = clamp_db(level);
        if self.level >= self.peak {
            self.peak = self.level;
            self.held_ms = 0;
            return;
        }
        let total = self.held_ms.saturating_add(elapsed_ms);
        self.held_ms = total.min(PEAK_HOLD_MS);
        let decay_db = DECAY_DB_PER_S * f64::from(total - self.held_ms) / 1000.0;
        self.peak = f64_f32((f64::from(self.peak) - decay_db).max(f64::from(self.level)));
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LevelMeterState {
    pub label: String,
    pub size: Size,
    channels: Vec<Channel>,
}

impl LevelMeterState {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            size: Size::M,
            channels: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    #[must_use]
    pub const fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn with_channel(mut self, level: f32) -> Self {
        self.channels.push(Channel::new(level));
        self
    }

    #[must_use]
    pub fn with_levels(mut self, levels: impl IntoIterator<Item = f32>) -> Self {
        self.channels = levels.into_iter().map(Channel::new).collect();
        self
    }

    #[must_use]
    pub const fn channel_count(&self) -> usize {
        self.channels.len()
    }

    pub fn levels(&self) -> impl Iterator<Item = f32> {
        self.channels.iter().map(|channel| channel.level)
    }

    pub fn peaks(&self) -> impl Iterator<Item = f32> {
        self.channels.iter().map(|channel| channel.peak)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Meter
    }

    #[must_use]
    pub fn channel_node(&self, index: usize) -> Option<Node> {
        let channel = self.channels.get(index)?;
        let mut node = Node::new(Role::Meter);
        node.set_label(format!("{} ({})", self.label, index + 1));
        node.set_numeric_value(f64::from(channel.level));
        node.set_min_numeric_value(f64::from(FLOOR_DB));
        node.set_max_numeric_value(f64::from(CEIL_DB));
        Some(node)
    }

    fn update(&mut self, levels: &[f32], elapsed_ms: u32) {
        self.channels.truncate(levels.len());
        let known = self.channels.len();
        for (channel, &level) in self.channels.iter_mut().zip(levels) {
            channel.advance(level, elapsed_ms);
        }
        self.channels
            .extend(levels.iter().skip(known).map(|&level| Channel::new(level)));
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let length = width(scale);
        let thick = thickness(self.size, scale);
        let rail = rail_color(theme, scale);
        View::column().width(length).gap(CHANNEL_GAP).with_all(
            self.channels
                .iter()
                .map(|channel| channel_view(channel, [length, thick], rail, theme, scale)),
        )
    }
}

fn channel_view(
    channel: &Channel,
    size: [f32; 2],
    rail: [f32; 4],
    theme: Theme,
    scale: Scale,
) -> View {
    let [length, thick] = size;
    let radius = thick / 2.0;
    let segments = segments(channel.level);
    let last = segments.len().saturating_sub(1);
    let fills = segments
        .into_iter()
        .enumerate()
        .map(|(index, (from, to, token))| {
            let left = if index == 0 { radius } else { 0.0 };
            let right = if index == last { radius } else { 0.0 };
            View::boxed()
                .size(length * (to - from), thick)
                .at(length * from, 0.0)
                .radii([left, right, right, left])
                .fill(view::token_color(token, theme, scale))
        });
    let peak = (channel.peak > FLOOR_DB).then(|| {
        View::boxed()
            .size(PEAK_WIDTH, thick)
            .at((length - PEAK_WIDTH) * position(channel.peak), 0.0)
            .fill(view::token_color(zone_token(channel.peak), theme, scale))
    });
    View::boxed()
        .size(length, thick)
        .radius(radius)
        .fill(rail)
        .with_all(fills)
        .with_all(peak)
}

#[derive(Debug, Clone, PartialEq)]
pub enum LevelMeterAction {
    Update { levels: Vec<f32>, elapsed_ms: u32 },
}

#[derive(Debug, Default, Clone, Copy)]
pub struct LevelMeter;

impl Reducer for LevelMeter {
    type State = LevelMeterState;
    type Action = LevelMeterAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        let LevelMeterAction::Update { levels, elapsed_ms } = action;
        state.update(&levels, elapsed_ms);
        Effect::none()
    }
}
