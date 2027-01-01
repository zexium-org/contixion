//! Selection model (D6) shared by `ActionGroup`, `ListView`, `TreeView` and `Table`.
//!
//! `order` lists selectable keys in display order, excluding disabled ones. `None` mode keeps
//! `selected` and `anchor` empty; `Single` holds at most one key, which is the anchor.

use std::collections::BTreeSet;

use contixion_input::Modifiers;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SelectionMode {
    #[default]
    None,
    Single,
    Multiple,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionAction<K> {
    Click {
        key: K,
        modifiers: Modifiers,
    },
    /// `Single` selects only `key`, deselecting a selected one only with `single_deselect`;
    /// `Multiple` toggles.
    Toggle(K),
    Range(K),
    SelectAll,
    Clear,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection<K> {
    mode: SelectionMode,
    anchor: Option<K>,
    selected: BTreeSet<K>,
    single_deselect: bool,
}

impl<K: Ord + Copy> Selection<K> {
    #[must_use]
    pub const fn new(mode: SelectionMode) -> Self {
        Self {
            mode,
            anchor: None,
            selected: BTreeSet::new(),
            single_deselect: false,
        }
    }

    #[must_use]
    pub const fn with_single_deselect(mut self, enabled: bool) -> Self {
        self.single_deselect = enabled;
        self
    }

    #[must_use]
    pub const fn mode(&self) -> SelectionMode {
        self.mode
    }

    #[must_use]
    pub const fn anchor(&self) -> Option<K> {
        self.anchor
    }

    #[must_use]
    pub const fn selected(&self) -> &BTreeSet<K> {
        &self.selected
    }

    #[must_use]
    pub fn contains(&self, key: &K) -> bool {
        self.selected.contains(key)
    }

    pub fn set_mode(&mut self, mode: SelectionMode) {
        self.mode = mode;
        match mode {
            SelectionMode::None => {
                self.selected.clear();
                self.anchor = None;
            }
            SelectionMode::Single => {
                self.selected = self.selected.first().copied().into_iter().collect();
                self.anchor = self.selected.first().copied();
            }
            SelectionMode::Multiple => {}
        }
    }

    pub fn apply(&mut self, action: SelectionAction<K>, order: &[K]) {
        match action {
            SelectionAction::Click { key, modifiers } if modifiers.shift => self.range(key, order),
            SelectionAction::Click { key, .. } | SelectionAction::Toggle(key) => {
                self.toggle(key, order);
            }
            SelectionAction::Range(key) => self.range(key, order),
            SelectionAction::SelectAll => {
                if self.mode == SelectionMode::Multiple {
                    self.selected = order.iter().copied().collect();
                }
            }
            SelectionAction::Clear => {
                self.selected.clear();
                self.anchor = None;
            }
        }
    }

    /// Call after removing rows or items.
    pub fn retain(&mut self, keep: impl Fn(&K) -> bool) {
        self.selected.retain(&keep);
        self.anchor = self.anchor.filter(&keep);
    }

    fn toggle(&mut self, key: K, order: &[K]) {
        if !order.contains(&key) {
            return;
        }
        match self.mode {
            SelectionMode::None => {}
            SelectionMode::Single => {
                self.selected = if self.single_deselect && self.selected.contains(&key) {
                    BTreeSet::new()
                } else {
                    BTreeSet::from([key])
                };
                self.anchor = Some(key);
            }
            SelectionMode::Multiple => {
                if !self.selected.remove(&key) {
                    self.selected.insert(key);
                }
                self.anchor = Some(key);
            }
        }
    }

    fn range(&mut self, key: K, order: &[K]) {
        if self.mode != SelectionMode::Multiple {
            self.toggle(key, order);
            return;
        }
        let position = |target: K| order.iter().position(|candidate| *candidate == target);
        let (Some(from), Some(to)) = (self.anchor.and_then(position), position(key)) else {
            self.toggle(key, order);
            return;
        };
        self.selected = order
            .get(from.min(to)..=from.max(to))
            .unwrap_or_default()
            .iter()
            .copied()
            .collect();
    }
}

impl Selection<usize> {
    /// `apply` for contiguous rows `0..count`, avoiding a full `Vec` per click in virtual lists.
    pub fn apply_contiguous(&mut self, action: SelectionAction<usize>, count: usize) {
        match action {
            SelectionAction::Click { key, modifiers } if modifiers.shift => {
                self.range_contiguous(key, count);
            }
            SelectionAction::Click { key, .. } | SelectionAction::Toggle(key) => {
                self.toggle_contiguous(key, count);
            }
            SelectionAction::Range(key) => self.range_contiguous(key, count),
            SelectionAction::SelectAll => {
                if self.mode == SelectionMode::Multiple {
                    self.selected = (0..count).collect();
                }
            }
            SelectionAction::Clear => {
                self.selected.clear();
                self.anchor = None;
            }
        }
    }

    fn toggle_contiguous(&mut self, key: usize, count: usize) {
        if key >= count {
            return;
        }
        match self.mode {
            SelectionMode::None => {}
            SelectionMode::Single => {
                self.selected = if self.single_deselect && self.selected.contains(&key) {
                    BTreeSet::new()
                } else {
                    BTreeSet::from([key])
                };
                self.anchor = Some(key);
            }
            SelectionMode::Multiple => {
                if !self.selected.remove(&key) {
                    self.selected.insert(key);
                }
                self.anchor = Some(key);
            }
        }
    }

    fn range_contiguous(&mut self, key: usize, count: usize) {
        if self.mode != SelectionMode::Multiple {
            self.toggle_contiguous(key, count);
            return;
        }
        let Some(from) = self.anchor.filter(|&anchor| anchor < count) else {
            self.toggle_contiguous(key, count);
            return;
        };
        if key >= count {
            self.toggle_contiguous(key, count);
            return;
        }
        self.selected = (from.min(key)..=from.max(key)).collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORDER: &[usize] = &[0, 1, 2, 3];

    fn click(key: usize) -> SelectionAction<usize> {
        SelectionAction::Click {
            key,
            modifiers: Modifiers::default(),
        }
    }

    fn shift_click(key: usize) -> SelectionAction<usize> {
        SelectionAction::Click {
            key,
            modifiers: Modifiers {
                shift: true,
                ..Modifiers::default()
            },
        }
    }

    fn ctrl_click(key: usize) -> SelectionAction<usize> {
        SelectionAction::Click {
            key,
            modifiers: Modifiers {
                ctrl: true,
                ..Modifiers::default()
            },
        }
    }

    fn run(mode: SelectionMode, order: &[usize], actions: &[SelectionAction<usize>]) -> Vec<usize> {
        let mut selection = Selection::new(mode);
        for action in actions {
            selection.apply(*action, order);
        }
        selection.selected().iter().copied().collect()
    }

    fn multiple(actions: &[SelectionAction<usize>]) -> Vec<usize> {
        run(SelectionMode::Multiple, ORDER, actions)
    }

    fn single(actions: &[SelectionAction<usize>]) -> Vec<usize> {
        run(SelectionMode::Single, ORDER, actions)
    }

    #[test]
    fn none_ignores_every_action() {
        let actions = [click(1), SelectionAction::SelectAll];
        assert_eq!(run(SelectionMode::None, ORDER, &actions), [] as [usize; 0]);
    }

    #[test]
    fn single_replaces_and_keeps() {
        assert_eq!(single(&[click(0), click(2)]), [2]);
        assert_eq!(single(&[click(1), click(1)]), [1]);
        assert_eq!(single(&[click(0), shift_click(3)]), [3]);
        assert_eq!(single(&[SelectionAction::SelectAll]), [] as [usize; 0]);
    }

    #[test]
    fn single_deselect_toggles_off() {
        let mut selection = Selection::new(SelectionMode::Single).with_single_deselect(true);
        selection.apply(click(1), ORDER);
        selection.apply(click(2), ORDER);
        assert_eq!(
            selection.selected().iter().copied().collect::<Vec<_>>(),
            [2]
        );
        selection.apply(click(2), ORDER);
        assert!(selection.selected().is_empty());
    }

    #[test]
    fn multiple_toggles() {
        assert_eq!(multiple(&[click(0), click(2), click(0)]), [2]);
        assert_eq!(multiple(&[click(0), ctrl_click(2)]), [0, 2]);
    }

    #[test]
    fn multiple_shift_selects_range() {
        assert_eq!(multiple(&[click(1), shift_click(3)]), [1, 2, 3]);
        assert_eq!(multiple(&[click(3), shift_click(1)]), [1, 2, 3]);
        assert_eq!(multiple(&[shift_click(2)]), [2]);
        let replaced = [click(0), click(1), shift_click(3)];
        assert_eq!(multiple(&replaced), [1, 2, 3]);
    }

    #[test]
    fn multiple_select_all_and_clear() {
        assert_eq!(multiple(&[SelectionAction::SelectAll]), [0, 1, 2, 3]);
        let cleared = [SelectionAction::SelectAll, SelectionAction::Clear];
        assert_eq!(multiple(&cleared), [] as [usize; 0]);
    }

    #[test]
    fn keys_outside_order_are_excluded() {
        let order = [0, 1, 3];
        let run_in =
            |actions: &[SelectionAction<usize>]| run(SelectionMode::Multiple, &order, actions);
        assert_eq!(run_in(&[click(2)]), [] as [usize; 0]);
        assert_eq!(run_in(&[SelectionAction::SelectAll]), [0, 1, 3]);
        assert_eq!(run_in(&[click(0), shift_click(3)]), [0, 1, 3]);
        assert_eq!(run_in(&[click(0), shift_click(2)]), [0]);
    }

    #[test]
    fn set_mode_restores_invariants() {
        let mut selection = Selection::new(SelectionMode::Multiple);
        selection.apply(SelectionAction::SelectAll, ORDER);
        selection.set_mode(SelectionMode::Single);
        assert_eq!(
            selection.selected().iter().copied().collect::<Vec<_>>(),
            [0]
        );
        assert_eq!(selection.anchor(), Some(0));
        selection.set_mode(SelectionMode::None);
        assert!(selection.selected().is_empty());
        assert_eq!(selection.anchor(), None);
    }

    #[test]
    fn retain_drops_removed_keys_and_their_anchor() {
        let mut selection = Selection::new(SelectionMode::Multiple);
        selection.apply(click(1), ORDER);
        selection.apply(click(3), ORDER);
        selection.retain(|&key| key < 2);
        assert_eq!(
            selection.selected().iter().copied().collect::<Vec<_>>(),
            [1]
        );
        assert_eq!(selection.anchor(), None);
    }

    #[test]
    fn contiguous_matches_slice_apply_without_order_vec() {
        let actions = [
            click(1),
            SelectionAction::Click {
                key: 3,
                modifiers: Modifiers {
                    shift: true,
                    ..Modifiers::default()
                },
            },
            click(2),
            SelectionAction::SelectAll,
            SelectionAction::Clear,
            click(9),
        ];
        let mut sliced = Selection::new(SelectionMode::Multiple);
        let mut contiguous = Selection::new(SelectionMode::Multiple);
        for action in actions {
            sliced.apply(action, ORDER);
            contiguous.apply_contiguous(action, ORDER.len());
            assert_eq!(contiguous.selected(), sliced.selected());
            assert_eq!(contiguous.anchor(), sliced.anchor());
        }
    }
}
