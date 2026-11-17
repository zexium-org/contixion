//! ホスト共通部品: ヒット判定とポインタの捕捉。
//!
//! ホストは `View::target` で対象に `tag` を付け、`View::build` が返す `Built::targets` と
//! `compute` の `Layout` を `hit_test` へ渡す。`tag` の意味はホストが決める。

use contixion_layout::{Layout, NodeId, Tree};

/// `View::target` を持つノードと、その `tag`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    pub node: NodeId,
    pub tag: u32,
}

/// `point` にある最前面の対象を返す。
///
/// 対象は次の全てを満たす。
/// - `ClipRect.visible == 1`
/// - `point` が `ClipRect` と `LayoutRect` の共通部分に含まれる (左・上は含み、右・下は含まない)
///
/// 該当が複数なら、ノード添字 (前順) が最大の対象を返す。添字順が描画順であり、後が前面になる。
/// `targets` と `layout` は、`tree` を構築した同一の `View::build` と `compute` の結果であること。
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

/// 押下から解放までポインタの対象を 1 つに固定する。
///
/// 固定するのは `tag` であり、ノード添字ではない。フレームごとにツリーを再構築しても、
/// 同じ `tag` を持つ現フレームの対象を `resolve` が返す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PointerCapture {
    tag: Option<u32>,
}

impl PointerCapture {
    /// `target` を固定する。固定中なら置き換える。
    pub const fn begin(&mut self, target: Target) {
        self.tag = Some(target.tag);
    }

    /// 固定を解除し、固定していた `tag` を返す。
    pub const fn end(&mut self) -> Option<u32> {
        self.tag.take()
    }

    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.tag.is_some()
    }

    /// 固定中は、固定した `tag` を持つ `targets` 内の対象を返す。該当がなければ `None`。
    /// 固定していなければ `hit` を返す。`tag` は `targets` 内で一意であること。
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
        let target = built.targets.first().ok_or("target がありません")?;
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

        capture.begin(first.ok_or("先頭の対象が存在しません")?);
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
        capture.begin(*before.targets.get(1).ok_or("target 1 がありません")?);

        let after = frame([2, 1])?;
        let resolved = capture
            .resolve(&after.targets, None)
            .ok_or("tag 2 の対象が存在しません")?;
        assert_eq!(resolved.tag, 2);
        assert_eq!(Some(resolved), after.targets.first().copied());

        let vanished = frame([3, 4])?;
        assert_eq!(capture.resolve(&vanished.targets, None), None);
        Ok(())
    }
}
