//! Shared host helpers: hit testing, pointer capture and internal drag.

use contixion_layout::{Layout, NodeId, Tree};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    pub node: NodeId,
    pub tag: u32,
}

/// Topmost target at `point` (largest preorder index). `targets` and `layout` must come from the
/// same `build` and `compute` as `tree`.
#[must_use]
pub fn hit_test(
    tree: &Tree,
    layout: &Layout,
    targets: &[Target],
    point: [f32; 2],
) -> Option<Target> {
    targets
        .iter()
        .map(|target| (tree.index(target.node), *target))
        .filter(|(index, _)| covers(layout, *index, point))
        .max_by_key(|(index, _)| *index)
        .map(|(_, target)| target)
}

fn covers(layout: &Layout, index: usize, [x, y]: [f32; 2]) -> bool {
    let (Some(rect), Some(clip)) = (layout.rects.get(index), layout.clips.get(index)) else {
        return false;
    };
    clip.visible == 1
        && x >= rect.x.max(clip.x0)
        && x < (rect.x + rect.width).min(clip.x1)
        && y >= rect.y.max(clip.y0)
        && y < (rect.y + rect.height).min(clip.y1)
}

pub const DRAG_THRESHOLD: f32 = 4.0;

pub const EDGE_SCROLL_PX: f32 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DragPayload {
    pub kind: u32,
    pub tag: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragSession {
    payload: DragPayload,
    origin: [f32; 2],
    threshold: f32,
    active: bool,
}

impl DragSession {
    #[must_use]
    pub const fn new(payload: DragPayload, origin: [f32; 2], threshold: f32) -> Self {
        Self {
            payload,
            origin,
            threshold,
            active: false,
        }
    }

    pub fn moved(&mut self, [x, y]: [f32; 2]) -> bool {
        if !self.active {
            self.active = (x - self.origin[0]).hypot(y - self.origin[1]) > self.threshold;
        }
        self.active
    }

    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active
    }

    #[must_use]
    pub const fn payload(&self) -> DragPayload {
        self.payload
    }
}

/// Scroll speed by distance from the edge (logical px): 0 beyond `EDGE_SCROLL_PX`, linear up to
/// `speed_max`.
#[must_use]
pub const fn edge_scroll(distance: f32, speed_max: f32) -> f32 {
    if distance.is_nan() {
        return 0.0;
    }
    speed_max * ((EDGE_SCROLL_PX - distance) / EDGE_SCROLL_PX).clamp(0.0, 1.0)
}

/// Moves `items[from]` to the gap index `0..=len` (counted before removal).
pub fn move_item<T>(items: &mut [T], from: usize, gap: usize) -> Option<usize> {
    if from >= items.len() || gap > items.len() {
        return None;
    }
    let to = if gap > from { gap - 1 } else { gap };
    if to >= from {
        items.get_mut(from..=to)?.rotate_left(1);
    } else {
        items.get_mut(to..=from)?.rotate_right(1);
    }
    Some(to)
}

/// Pins the pointer target by `tag`, not node index, so it survives rebuilding the tree each frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PointerCapture {
    tag: Option<u32>,
}

impl PointerCapture {
    pub const fn begin(&mut self, target: Target) {
        self.tag = Some(target.tag);
    }

    pub const fn end(&mut self) -> Option<u32> {
        self.tag.take()
    }

    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.tag.is_some()
    }

    #[must_use]
    pub fn resolve(&self, targets: &[Target], hit: Option<Target>) -> Option<Target> {
        self.tag.map_or(hit, |tag| {
            targets.iter().copied().find(|target| target.tag == tag)
        })
    }
}

#[cfg(test)]
mod tests {
    use contixion_layout::{TreeError, compute};

    use super::*;
    use crate::view::{Built, TextRun, View};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn built(view: &View) -> Result<(Built, Layout), TreeError> {
        let measure = |_: &TextRun| [0.0, 0.0];
        let built = view.build(&measure)?;
        let layout = compute(&built.tree, [800.0, 600.0]);
        Ok((built, layout))
    }

    fn tag_at(view: &View, point: [f32; 2]) -> Result<Option<u32>, TreeError> {
        let (built, layout) = built(view)?;
        Ok(hit_test(&built.tree, &layout, &built.targets, point).map(|target| target.tag))
    }

    fn check(view: &View, cases: &[([f32; 2], Option<u32>)]) -> Result<(), TreeError> {
        for (point, expected) in cases {
            assert_eq!(tag_at(view, *point)?, *expected, "{point:?}");
        }
        Ok(())
    }

    fn square(x: f32, y: f32, side: f32, tag: u32) -> View {
        View::boxed().size(side, side).at(x, y).target(tag)
    }

    #[test]
    fn overlapping_targets_return_the_frontmost() -> TestResult {
        let view = View::boxed()
            .size(200.0, 200.0)
            .with(square(0.0, 0.0, 100.0, 1))
            .with(square(50.0, 50.0, 100.0, 2));
        check(
            &view,
            &[
                ([25.0, 25.0], Some(1)),
                ([75.0, 75.0], Some(2)),
                ([125.0, 125.0], Some(2)),
                ([60.0, 10.0], Some(1)),
                ([175.0, 175.0], None),
            ],
        )?;
        Ok(())
    }

    #[test]
    fn child_is_in_front_of_its_parent() -> TestResult {
        let view = square(0.0, 0.0, 100.0, 1).with(square(10.0, 10.0, 20.0, 2));
        check(
            &view,
            &[
                ([15.0, 15.0], Some(2)),
                ([50.0, 50.0], Some(1)),
                ([30.0, 30.0], Some(1)),
            ],
        )?;
        Ok(())
    }

    #[test]
    fn edges_include_left_top_and_exclude_right_bottom() -> TestResult {
        let view = square(0.0, 0.0, 100.0, 1);
        check(
            &view,
            &[
                ([0.0, 0.0], Some(1)),
                ([99.9, 99.9], Some(1)),
                ([100.0, 50.0], None),
                ([50.0, 100.0], None),
                ([-0.1, 50.0], None),
            ],
        )?;
        Ok(())
    }

    #[test]
    fn point_outside_the_clip_is_not_a_hit() -> TestResult {
        let view = View::clip()
            .size(100.0, 100.0)
            .with(View::boxed().size(100.0, 50.0).at(80.0, 0.0).target(3));
        check(
            &view,
            &[
                ([90.0, 10.0], Some(3)),
                ([99.9, 10.0], Some(3)),
                ([120.0, 10.0], None),
                ([90.0, 60.0], None),
            ],
        )?;
        Ok(())
    }

    #[test]
    fn target_outside_the_clip_is_invisible() -> TestResult {
        let view = View::clip()
            .size(100.0, 100.0)
            .with(View::boxed().size(50.0, 50.0).at(150.0, 0.0).target(4));
        let (built, layout) = built(&view)?;
        let target = built.targets.first().ok_or("no target")?;
        let index = built.tree.index(target.node);
        assert_eq!(layout.clips.get(index).map(|clip| clip.visible), Some(0));
        assert_eq!(
            hit_test(&built.tree, &layout, &built.targets, [160.0, 10.0]),
            None
        );
        Ok(())
    }

    #[test]
    fn zero_size_target_is_not_a_hit() -> TestResult {
        let view = View::empty().target(5);
        check(&view, &[([0.0, 0.0], None)])?;
        Ok(())
    }

    #[test]
    fn non_finite_point_is_not_a_hit() -> TestResult {
        let view = square(0.0, 0.0, 100.0, 1);
        check(
            &view,
            &[
                ([f32::NAN, 10.0], None),
                ([10.0, f32::NAN], None),
                ([f32::INFINITY, 10.0], None),
            ],
        )?;
        Ok(())
    }

    #[test]
    fn view_without_target_yields_no_targets() -> TestResult {
        let (built, _) = built(&View::boxed().size(10.0, 10.0))?;
        assert_eq!(built.targets, Vec::<Target>::new());
        Ok(())
    }

    #[test]
    fn targets_keep_preorder() -> TestResult {
        let view = square(0.0, 0.0, 100.0, 7)
            .with(square(0.0, 0.0, 10.0, 8))
            .with(square(20.0, 0.0, 10.0, 9));
        let (built, _) = built(&view)?;
        let tags: Vec<u32> = built.targets.iter().map(|target| target.tag).collect();
        assert_eq!(tags, [7, 8, 9]);
        let indices: Vec<usize> = built
            .targets
            .iter()
            .map(|target| built.tree.index(target.node))
            .collect();
        assert!(indices.is_sorted());
        Ok(())
    }

    #[test]
    fn capture_pins_the_target_while_the_pointer_moves() -> TestResult {
        let view = View::boxed()
            .size(200.0, 100.0)
            .with(square(0.0, 0.0, 100.0, 1))
            .with(square(100.0, 0.0, 100.0, 2));
        let (built, layout) = built(&view)?;
        let at = |point| hit_test(&built.tree, &layout, &built.targets, point);
        let (first, second) = (at([10.0, 10.0]), at([150.0, 10.0]));
        assert_eq!(first.map(|target| target.tag), Some(1));
        assert_eq!(second.map(|target| target.tag), Some(2));

        let mut capture = PointerCapture::default();
        assert!(!capture.is_active());
        assert_eq!(capture.resolve(&built.targets, second), second);

        capture.begin(first.ok_or("no first target")?);
        assert!(capture.is_active());
        assert_eq!(capture.resolve(&built.targets, second), first);
        assert_eq!(capture.resolve(&built.targets, None), first);

        assert_eq!(capture.end(), Some(1));
        assert!(!capture.is_active());
        assert_eq!(capture.resolve(&built.targets, second), second);
        assert_eq!(capture.end(), None);
        Ok(())
    }

    #[test]
    fn capture_follows_the_tag_across_rebuilds() -> TestResult {
        let frame = |tags: [u32; 2]| {
            let view = View::boxed()
                .size(200.0, 100.0)
                .with(square(0.0, 0.0, 100.0, tags[0]))
                .with(square(100.0, 0.0, 100.0, tags[1]));
            built(&view).map(|(built, _)| built)
        };
        let before = frame([1, 2])?;
        let mut capture = PointerCapture::default();
        capture.begin(*before.targets.get(1).ok_or("no target 1")?);

        let after = frame([2, 1])?;
        let resolved = capture
            .resolve(&after.targets, None)
            .ok_or("no target with tag 2")?;
        assert_eq!(resolved.tag, 2);
        assert_eq!(Some(resolved), after.targets.first().copied());

        let vanished = frame([3, 4])?;
        assert_eq!(capture.resolve(&vanished.targets, None), None);
        Ok(())
    }

    #[test]
    fn drag_session_starts_beyond_the_threshold() {
        let payload = DragPayload { kind: 1, tag: 9 };
        let mut session = DragSession::new(payload, [10.0, 10.0], DRAG_THRESHOLD);
        let steps: [([f32; 2], bool); 6] = [
            ([10.0, 10.0], false),
            ([12.0, 13.0], false),
            ([14.0, 10.0], false),
            ([13.0, 14.0], true),
            ([10.0, 10.0], true),
            ([f32::NAN, 0.0], true),
        ];
        for (point, expected) in steps {
            assert_eq!(session.moved(point), expected, "{point:?}");
            assert_eq!(session.is_active(), expected, "{point:?}");
        }
        assert_eq!(session.payload(), payload);
    }

    #[test]
    fn drag_session_ignores_non_finite_points() {
        let mut session = DragSession::new(DragPayload { kind: 0, tag: 0 }, [0.0, 0.0], 4.0);
        for point in [[f32::NAN, 0.0], [0.0, f32::NAN], [f32::NAN, f32::NAN]] {
            assert!(!session.moved(point), "{point:?}");
        }
    }

    #[test]
    fn edge_scroll_table() {
        let cases = [
            (24.0, 0.0),
            (100.0, 0.0),
            (f32::INFINITY, 0.0),
            (f32::NAN, 0.0),
            (12.0, 50.0),
            (6.0, 75.0),
            (0.0, 100.0),
            (-10.0, 100.0),
            (f32::NEG_INFINITY, 100.0),
        ];
        for (distance, expected) in cases {
            let speed = edge_scroll(distance, 100.0);
            assert!((speed - expected).abs() < 1e-4, "{distance}: {speed}");
        }
    }

    #[test]
    fn move_item_table() {
        type Case = (usize, usize, [i32; 4], Option<usize>);
        let cases: [Case; 9] = [
            (0, 0, [1, 2, 3, 4], Some(0)),
            (0, 1, [1, 2, 3, 4], Some(0)),
            (0, 3, [2, 3, 1, 4], Some(2)),
            (0, 4, [2, 3, 4, 1], Some(3)),
            (3, 0, [4, 1, 2, 3], Some(0)),
            (3, 1, [1, 4, 2, 3], Some(1)),
            (2, 2, [1, 2, 3, 4], Some(2)),
            (4, 0, [1, 2, 3, 4], None),
            (0, 5, [1, 2, 3, 4], None),
        ];
        for (from, gap, expected, moved) in cases {
            let mut items = [1, 2, 3, 4];
            assert_eq!(move_item(&mut items, from, gap), moved, "{from} -> {gap}");
            assert_eq!(items, expected, "{from} -> {gap}");
        }
    }
}
