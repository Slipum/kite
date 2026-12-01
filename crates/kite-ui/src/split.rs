//! Width math for the draggable split between the request and response panes.
//!
//! Pure functions, so the rules are easy to test. They never panic, even when
//! the window is narrower than two minimum panes (a tiling window manager may
//! ignore the minimum window size).

/// Width of the draggable divider between the panes, in points.
pub const SPLITTER_WIDTH: f32 = 10.0;
/// Narrowest a pane may get while there is room for two.
pub const MIN_PANE_WIDTH: f32 = 220.0;

/// Narrowest the project sidebar may get.
pub const MIN_SIDEBAR_WIDTH: f32 = 200.0;
/// Widest the sidebar may get, as a share of the window width.
pub const MAX_SIDEBAR_SHARE: f32 = 0.4;
const DEFAULT_SIDEBAR_WIDTH: f32 = 260.0;

/// Widths of the two panes. They always add up to the usable width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Split {
    pub left: f32,
    pub right: f32,
}

/// Splits `usable` points of width. `ratio` is the wanted share of the left pane (0..1).
///
/// - Both panes keep at least [`MIN_PANE_WIDTH`].
/// - When `usable` is too small for two minimum panes, they share it equally.
/// - An invalid ratio (NaN, infinite) falls back to 0.5.
pub fn widths(usable: f32, ratio: f32) -> Split {
    let usable = usable.max(0.0);
    let ratio = if ratio.is_finite() { ratio } else { 0.5 };
    let left = if usable < 2.0 * MIN_PANE_WIDTH {
        usable / 2.0
    } else {
        (usable * ratio).clamp(MIN_PANE_WIDTH, usable - MIN_PANE_WIDTH)
    };
    let left = left.floor();
    Split {
        left,
        right: usable - left,
    }
}

/// The sidebar width to use for a window of `total` points: the wanted width,
/// kept between [`MIN_SIDEBAR_WIDTH`] and [`MAX_SIDEBAR_SHARE`] of the window,
/// and never more than half of it. Never panics.
pub fn sidebar_width(total: f32, wanted: f32) -> f32 {
    let total = total.max(0.0);
    let wanted = if wanted.is_finite() {
        wanted
    } else {
        DEFAULT_SIDEBAR_WIDTH
    };
    let max = (total * MAX_SIDEBAR_SHARE).max(MIN_SIDEBAR_WIDTH);
    wanted
        .clamp(MIN_SIDEBAR_WIDTH, max)
        .min(total / 2.0)
        .floor()
}

/// The new ratio after the divider moved by `delta` points.
/// `left` is the current width of the left pane.
pub fn dragged_ratio(usable: f32, left: f32, delta: f32) -> f32 {
    if usable <= 0.0 {
        return 0.5;
    }
    ((left + delta) / usable).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_adds_up(usable: f32, ratio: f32) {
        let split = widths(usable, ratio);
        assert!(
            (split.left + split.right - usable.max(0.0)).abs() < 1e-3,
            "{usable} {ratio}"
        );
    }

    #[test]
    fn default_ratio_gives_equal_halves() {
        assert_eq!(
            widths(1000.0, 0.5),
            Split {
                left: 500.0,
                right: 500.0
            }
        );
    }

    #[test]
    fn follows_the_ratio_inside_the_limits() {
        assert!((widths(1000.0, 0.3).left - 300.0).abs() < f32::EPSILON);
    }

    #[test]
    fn left_pane_keeps_its_minimum() {
        assert!((widths(1000.0, 0.05).left - MIN_PANE_WIDTH).abs() < f32::EPSILON);
    }

    #[test]
    fn right_pane_keeps_its_minimum() {
        assert!((widths(1000.0, 0.99).right - MIN_PANE_WIDTH).abs() < f32::EPSILON);
    }

    #[test]
    fn exactly_two_minimum_panes_fit() {
        let split = widths(2.0 * MIN_PANE_WIDTH, 0.9);
        assert_eq!((split.left, split.right), (MIN_PANE_WIDTH, MIN_PANE_WIDTH));
    }

    #[test]
    fn too_narrow_for_two_panes_splits_equally_without_panic() {
        assert_eq!(
            widths(300.0, 0.9),
            Split {
                left: 150.0,
                right: 150.0
            }
        );
    }

    #[test]
    fn zero_and_negative_width_give_zero_panes() {
        assert_eq!(
            widths(0.0, 0.5),
            Split {
                left: 0.0,
                right: 0.0
            }
        );
        assert_eq!(
            widths(-40.0, 0.5),
            Split {
                left: 0.0,
                right: 0.0
            }
        );
    }

    #[test]
    fn invalid_ratio_falls_back_to_the_middle() {
        assert!((widths(1000.0, f32::NAN).left - 500.0).abs() < f32::EPSILON);
        assert!((widths(1000.0, f32::INFINITY).left - 500.0).abs() < f32::EPSILON);
    }

    #[test]
    fn panes_always_add_up_to_the_usable_width() {
        for usable in [0.0, 100.0, 439.0, 440.0, 441.0, 777.7, 1500.0] {
            for ratio in [-1.0, 0.0, 0.25, 0.5, 0.75, 1.0, 3.0] {
                assert_adds_up(usable, ratio);
            }
        }
    }

    #[test]
    fn drag_moves_the_ratio_by_the_delta() {
        assert!((dragged_ratio(1000.0, 500.0, 100.0) - 0.6).abs() < f32::EPSILON);
        assert!((dragged_ratio(1000.0, 500.0, -100.0) - 0.4).abs() < f32::EPSILON);
    }

    #[test]
    fn drag_is_limited_to_the_whole_width() {
        assert!((dragged_ratio(1000.0, 500.0, 9999.0) - 1.0).abs() < f32::EPSILON);
        assert!((dragged_ratio(1000.0, 500.0, -9999.0) - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn drag_without_width_keeps_the_middle() {
        assert!((dragged_ratio(0.0, 0.0, 50.0) - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn sidebar_keeps_a_normal_width() {
        assert!((sidebar_width(1200.0, 260.0) - 260.0).abs() < f32::EPSILON);
    }

    #[test]
    fn sidebar_is_limited_to_its_minimum_and_maximum() {
        assert!((sidebar_width(1200.0, 50.0) - MIN_SIDEBAR_WIDTH).abs() < f32::EPSILON);
        assert!((sidebar_width(1000.0, 900.0) - 400.0).abs() < f32::EPSILON);
    }

    #[test]
    fn sidebar_never_takes_more_than_half_of_a_tiny_window() {
        assert!((sidebar_width(300.0, 260.0) - 150.0).abs() < f32::EPSILON);
        assert!((sidebar_width(-5.0, 260.0) - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn sidebar_with_an_invalid_wanted_width_uses_the_default() {
        assert!((sidebar_width(1200.0, f32::NAN) - 260.0).abs() < f32::EPSILON);
    }
}
