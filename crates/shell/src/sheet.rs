//! Moving, resizing and snapping Settings. Plain geometry, in units of the interface.
use crate::layout::MARGIN;
use crate::views::bar;
use smooth_core::{rect, Rect};

/// Smaller than this and the list of pages or the rows no longer fit.
const MIN: (f32, f32) = (700.0, 540.0);
/// How far inside the panel its border can be taken hold of.
const BORDER: f32 = 8.0;
/// How close to the side of the screen the pointer has to be to snap.
const SNAP: f32 = 16.0;

/// Which sides of the panel are being resized.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Edges {
    pub left: bool,
    pub top: bool,
    pub right: bool,
    pub bottom: bool,
}

pub fn edges(r: Rect, x: f32, y: f32) -> Option<Edges> {
    if !r.contains(x, y) {
        return None;
    }
    let e = Edges { left: x - r.x <= BORDER, top: y - r.y <= BORDER, right: r.right() - x <= BORDER, bottom: r.bottom() - y <= BORDER };
    (e != Edges::default()).then_some(e)
}

/// The smallest and the largest the panel can be on a screen.
fn limits(screen: (f32, f32)) -> ((f32, f32), (f32, f32)) {
    let max = ((screen.0 - MARGIN * 2.0).max(1.0), (screen.1 - MARGIN * 2.0).max(1.0));
    ((MIN.0.min(max.0), MIN.1.min(max.1)), max)
}

/// A panel kept wholly on the screen, whatever the screen has become since.
pub fn fitted(screen: (f32, f32), r: Rect) -> Rect {
    let (min, max) = limits(screen);
    let (w, h) = (r.w.max(min.0).min(max.0), r.h.max(min.1).min(max.1));
    let x = r.x.min(screen.0 - MARGIN - w).max(MARGIN);
    let y = r.y.min(screen.1 - MARGIN - h).max(MARGIN);
    rect(x.round(), y.round(), w.round(), h.round())
}

/// `start` with the taken sides moved by (`dx`, `dy`); the other sides stay put.
pub fn resized(screen: (f32, f32), start: Rect, e: Edges, dx: f32, dy: f32) -> Rect {
    let (min, _) = limits(screen);
    let (mut x0, mut y0, mut x1, mut y1) = (start.x, start.y, start.right(), start.bottom());
    if e.left {
        x0 = (x0 + dx).min(x1 - min.0).max(MARGIN);
    }
    if e.right {
        x1 = (x1 + dx).max(x0 + min.0).min(screen.0 - MARGIN);
    }
    if e.top {
        y0 = (y0 + dy).min(y1 - min.1).max(MARGIN);
    }
    if e.bottom {
        y1 = (y1 + dy).max(y0 + min.1).min(screen.1 - MARGIN);
    }
    fitted(screen, rect(x0, y0, x1 - x0, y1 - y0))
}

/// Where the panel snaps to with the pointer at (`x`, `y`): a side gives a half, a corner
/// a quarter and the top the whole screen, all of it clear of the bar.
pub fn snapped(screen: (f32, f32), bar_below: bool, x: f32, y: f32) -> Option<Rect> {
    let strip = bar::PILL_H + MARGIN * 2.0;
    let area = rect(MARGIN, if bar_below { MARGIN } else { strip }, screen.0 - MARGIN * 2.0, screen.1 - strip - MARGIN);
    let (left, right) = (x <= area.x + SNAP, x >= area.right() - SNAP);
    if !left && !right {
        return (y <= area.y + BORDER).then(|| fitted(screen, area));
    }
    let (top, bottom) = (y <= area.y + area.h * 0.2, y >= area.bottom() - area.h * 0.2);
    let (min, _) = limits(screen);
    let w = ((area.w - MARGIN) / 2.0).max(min.0);
    let h = if top || bottom { ((area.h - MARGIN) / 2.0).max(min.1) } else { area.h };
    let at_x = if right { area.right() - w } else { area.x };
    let at_y = if bottom { area.bottom() - h } else { area.y };
    Some(fitted(screen, rect(at_x, at_y, w, h)))
}

#[cfg(test)]
mod tests {
    use super::*;
    const SCREEN: (f32, f32) = (1920.0, 1080.0);

    #[test]
    fn only_the_border_resizes() {
        let r = rect(100.0, 100.0, 880.0, 620.0);
        assert_eq!(edges(r, 500.0, 300.0), None);
        assert_eq!(edges(r, 103.0, 300.0), Some(Edges { left: true, ..Default::default() }));
        assert_eq!(edges(r, 978.0, 718.0), Some(Edges { right: true, bottom: true, ..Default::default() }));
    }

    #[test]
    fn resizing_keeps_the_other_side_and_the_least_size() {
        let r = rect(100.0, 100.0, 880.0, 620.0);
        let left = Edges { left: true, ..Default::default() };
        let small = resized(SCREEN, r, left, 5000.0, 0.0);
        assert_eq!((small.w, small.right()), (MIN.0, r.right()));
        assert_eq!(resized(SCREEN, r, left, -5000.0, 0.0).x, MARGIN);
    }

    #[test]
    fn sides_give_halves_and_corners_give_quarters() {
        assert_eq!(snapped(SCREEN, true, 900.0, 500.0), None);
        let half = snapped(SCREEN, true, 0.0, 500.0).unwrap();
        let quarter = snapped(SCREEN, true, 1919.0, 1000.0).unwrap();
        let full = snapped(SCREEN, true, 900.0, 0.0).unwrap();
        assert!(half.w < full.w && half.h == full.h);
        assert!(quarter.h < full.h && quarter.right() == full.right() && quarter.bottom() == full.bottom());
    }

    #[test]
    fn a_tiny_screen_does_not_panic() {
        let r = fitted((400.0, 300.0), rect(900.0, 900.0, 880.0, 620.0));
        assert_eq!(r, rect(MARGIN, MARGIN, 384.0, 284.0));
    }
}
