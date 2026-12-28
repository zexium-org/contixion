use contixion_layout::LayoutRect;

use super::{equal_cell, fraction, turn_at};

const AREA: LayoutRect = LayoutRect {
    x: 10.0,
    y: 20.0,
    width: 100.0,
    height: 50.0,
};

#[test]
fn fraction_is_clamped_and_safe_for_empty_extent() {
    assert_eq!(fraction(60.0, 10.0, 100.0), 0.5);
    assert_eq!(fraction(-5.0, 10.0, 100.0), 0.0);
    assert_eq!(fraction(500.0, 10.0, 100.0), 1.0);
    assert_eq!(fraction(5.0, 0.0, 0.0), 0.0);
}

#[test]
fn equal_cell_splits_the_extent_and_rejects_the_outside() {
    assert_eq!(equal_cell(9.9, 10.0, 100.0, 4), None);
    assert_eq!(equal_cell(10.0, 10.0, 100.0, 4), Some(0));
    assert_eq!(equal_cell(34.9, 10.0, 100.0, 4), Some(0));
    assert_eq!(equal_cell(35.0, 10.0, 100.0, 4), Some(1));
    assert_eq!(equal_cell(109.9, 10.0, 100.0, 4), Some(3));
    assert_eq!(equal_cell(110.0, 10.0, 100.0, 4), None);
    assert_eq!(equal_cell(50.0, 10.0, 100.0, 0), None);
    assert_eq!(equal_cell(50.0, 10.0, 0.0, 4), None);
}

#[test]
fn turn_runs_clockwise_from_the_top() {
    let (cx, cy) = (AREA.x + 50.0, AREA.y + 25.0);
    assert!((turn_at(&AREA, cx, cy - 10.0)).abs() < 1e-6);
    assert!((turn_at(&AREA, cx + 10.0, cy) - 0.25).abs() < 1e-6);
    assert!((turn_at(&AREA, cx, cy + 10.0) - 0.5).abs() < 1e-6);
}
