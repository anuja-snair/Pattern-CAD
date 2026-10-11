//! Viewport camera. Navigation limits here are UI policy, not tailoring values.

use pattern_geometry::{BoundingBox, V2};
use serde::{Deserialize, Serialize};

/// CSS pixels per millimetre at 100 % zoom (96 px per inch, 25.4 mm per inch):
/// at 100 % a 10 mm line is drawn 10 mm long on a nominal 96-dpi display.
pub const PX_PER_MM_AT_100: f64 = 96.0 / 25.4;
/// Navigation range: 1 % … 6400 %.
pub const MIN_ZOOM: f64 = 0.01;
pub const MAX_ZOOM: f64 = 64.0;
/// Largest model coordinate the camera may centre on (matches the tolerance
/// profile coordinate budget order of magnitude; prevents runaway pans).
pub const MAX_CENTRE_MM: f64 = 1.0e5;

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ViewError {
    #[error("viewport size must be positive and finite")]
    BadSize,
    #[error("non-finite input")]
    NonFinite,
    #[error("nothing to fit")]
    EmptyBounds,
}

/// Camera state. `zoom` = 1.0 is 100 %.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Viewport {
    pub centre_x_mm: f64,
    pub centre_y_mm: f64,
    pub zoom: f64,
    pub width_px: f64,
    pub height_px: f64,
}

/// Row-major 2×3 affine matrix `[a, b, c, d, e, f]` as used by the Canvas 2D
/// `setTransform(a, b, c, d, e, f)`: `x' = a·x + c·y + e`, `y' = b·x + d·y + f`.
pub type Affine = [f64; 6];

fn finite(vals: &[f64]) -> Result<(), ViewError> {
    if vals.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(ViewError::NonFinite)
    }
}

impl Viewport {
    pub fn new(width_px: f64, height_px: f64) -> Result<Self, ViewError> {
        finite(&[width_px, height_px])?;
        if width_px <= 0.0 || height_px <= 0.0 {
            return Err(ViewError::BadSize);
        }
        Ok(Self {
            centre_x_mm: 0.0,
            centre_y_mm: 0.0,
            zoom: 1.0,
            width_px,
            height_px,
        })
    }

    pub fn scale(&self) -> f64 {
        self.zoom * PX_PER_MM_AT_100
    }

    /// Model → screen matrix.
    pub fn matrix(&self) -> Affine {
        let s = self.scale();
        [
            s,
            0.0,
            0.0,
            -s,
            self.width_px / 2.0 - s * self.centre_x_mm,
            self.height_px / 2.0 + s * self.centre_y_mm,
        ]
    }

    pub fn to_screen(&self, p: V2) -> V2 {
        let m = self.matrix();
        V2::new(
            m[0] * p.x + m[2] * p.y + m[4],
            m[1] * p.x + m[3] * p.y + m[5],
        )
    }

    pub fn to_model(&self, q: V2) -> V2 {
        let s = self.scale();
        V2::new(
            self.centre_x_mm + (q.x - self.width_px / 2.0) / s,
            self.centre_y_mm - (q.y - self.height_px / 2.0) / s,
        )
    }

    fn clamp_centre(mut self) -> Self {
        self.centre_x_mm = self.centre_x_mm.clamp(-MAX_CENTRE_MM, MAX_CENTRE_MM);
        self.centre_y_mm = self.centre_y_mm.clamp(-MAX_CENTRE_MM, MAX_CENTRE_MM);
        self
    }

    /// Pan by a screen-space drag (content follows the pointer).
    pub fn pan_px(&self, dx_px: f64, dy_px: f64) -> Result<Self, ViewError> {
        finite(&[dx_px, dy_px])?;
        let s = self.scale();
        Ok(Self {
            centre_x_mm: self.centre_x_mm - dx_px / s,
            centre_y_mm: self.centre_y_mm + dy_px / s,
            ..*self
        }
        .clamp_centre())
    }

    /// Multiply zoom by `factor`, keeping the model point under `at_px` fixed.
    pub fn zoom_at(&self, factor: f64, at_px: V2) -> Result<Self, ViewError> {
        finite(&[factor, at_px.x, at_px.y])?;
        if factor <= 0.0 {
            return Err(ViewError::NonFinite);
        }
        let zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        let anchor = self.to_model(at_px);
        let next = Self { zoom, ..*self };
        let moved = next.to_model(at_px);
        Ok(Self {
            centre_x_mm: next.centre_x_mm + (anchor.x - moved.x),
            centre_y_mm: next.centre_y_mm + (anchor.y - moved.y),
            ..next
        }
        .clamp_centre())
    }

    /// Set an absolute zoom (e.g. 1.0, 4.0, 16.0) about the viewport centre.
    pub fn with_zoom(&self, zoom: f64) -> Result<Self, ViewError> {
        finite(&[zoom])?;
        Ok(Self {
            zoom: zoom.clamp(MIN_ZOOM, MAX_ZOOM),
            ..*self
        })
    }

    pub fn resized(&self, width_px: f64, height_px: f64) -> Result<Self, ViewError> {
        let fresh = Self::new(width_px, height_px)?;
        Ok(Self {
            width_px: fresh.width_px,
            height_px: fresh.height_px,
            ..*self
        })
    }

    /// Fit `bounds` with `margin_px` on every side.
    pub fn fit(&self, bounds: &BoundingBox, margin_px: f64) -> Result<Self, ViewError> {
        finite(&[
            bounds.min.x,
            bounds.min.y,
            bounds.max.x,
            bounds.max.y,
            margin_px,
        ])?;
        let (w, h) = (bounds.max.x - bounds.min.x, bounds.max.y - bounds.min.y);
        if w < 0.0 || h < 0.0 {
            return Err(ViewError::EmptyBounds);
        }
        let avail_w = (self.width_px - 2.0 * margin_px).max(1.0);
        let avail_h = (self.height_px - 2.0 * margin_px).max(1.0);
        let zoom = if w == 0.0 && h == 0.0 {
            self.zoom
        } else {
            let sx = if w > 0.0 { avail_w / w } else { f64::INFINITY };
            let sy = if h > 0.0 { avail_h / h } else { f64::INFINITY };
            sx.min(sy) / PX_PER_MM_AT_100
        };
        Ok(Self {
            centre_x_mm: (bounds.min.x + bounds.max.x) / 2.0,
            centre_y_mm: (bounds.min.y + bounds.max.y) / 2.0,
            zoom: zoom.clamp(MIN_ZOOM, MAX_ZOOM),
            ..*self
        }
        .clamp_centre())
    }

    /// Model-space rectangle currently visible.
    pub fn visible_bounds(&self) -> BoundingBox {
        let a = self.to_model(V2::new(0.0, self.height_px));
        let b = self.to_model(V2::new(self.width_px, 0.0));
        BoundingBox { min: a, max: b }
    }

    /// Screen pixels → millimetres at the current zoom.
    pub fn px_to_mm(&self, px: f64) -> f64 {
        px / self.scale()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: V2, b: V2) -> bool {
        (a - b).norm() < 1e-9
    }

    #[test]
    fn round_trip_and_orientation() {
        let v = Viewport::new(800.0, 600.0).unwrap();
        let c = v.to_screen(V2::new(0.0, 0.0));
        assert!(close(c, V2::new(400.0, 300.0)));
        // y up in model is up on screen (smaller y).
        assert!(v.to_screen(V2::new(0.0, 10.0)).y < 300.0);
        let p = V2::new(123.4, -56.7);
        assert!(close(v.to_model(v.to_screen(p)), p));
    }

    #[test]
    fn hundred_percent_is_physical_size() {
        let v = Viewport::new(800.0, 600.0).unwrap();
        let a = v.to_screen(V2::new(0.0, 0.0));
        let b = v.to_screen(V2::new(25.4, 0.0));
        assert!(((b.x - a.x) - 96.0).abs() < 1e-9);
    }

    #[test]
    fn zoom_keeps_point_under_cursor_at_100_400_1600() {
        let mut v = Viewport::new(1000.0, 700.0).unwrap();
        let cursor = V2::new(731.0, 212.0);
        let under = v.to_model(cursor);
        for target in [1.0, 4.0, 16.0] {
            v = v.zoom_at(target / v.zoom, cursor).unwrap();
            assert!((v.zoom - target).abs() < 1e-12);
            assert!(close(v.to_model(cursor), under));
        }
    }

    #[test]
    #[allow(clippy::float_cmp)] // clamping yields the exact limit constants
    fn clamps_and_rejects_bad_input() {
        let v = Viewport::new(100.0, 100.0).unwrap();
        assert_eq!(v.zoom_at(1e9, V2::ZERO).unwrap().zoom, MAX_ZOOM);
        assert_eq!(v.zoom_at(1e-9, V2::ZERO).unwrap().zoom, MIN_ZOOM);
        assert!(v.zoom_at(f64::NAN, V2::ZERO).is_err());
        assert!(v.pan_px(f64::INFINITY, 0.0).is_err());
        assert!(Viewport::new(0.0, 10.0).is_err());
        let far = v.with_zoom(MIN_ZOOM).unwrap().pan_px(-1e12, 0.0).unwrap();
        assert_eq!(far.centre_x_mm, MAX_CENTRE_MM);
    }

    #[test]
    fn fit_contains_bounds() {
        let v = Viewport::new(800.0, 600.0).unwrap();
        let bb = BoundingBox {
            min: V2::new(-100.0, 0.0),
            max: V2::new(500.0, 1100.0),
        };
        let f = v.fit(&bb, 20.0).unwrap();
        let vis = f.visible_bounds();
        assert!(
            vis.min.x <= -100.0 && vis.min.y <= 0.0 && vis.max.x >= 500.0 && vis.max.y >= 1100.0
        );
        let lo = f.to_screen(bb.min);
        let hi = f.to_screen(bb.max);
        assert!((lo.y - 580.0).abs() < 1e-9 && (hi.y - 20.0).abs() < 1e-9);
    }

    #[test]
    fn pan_follows_pointer() {
        let v = Viewport::new(800.0, 600.0).unwrap().with_zoom(4.0).unwrap();
        let p = V2::new(10.0, 20.0);
        let before = v.to_screen(p);
        let after = v.pan_px(15.0, -7.0).unwrap().to_screen(p);
        assert!(close(after, V2::new(before.x + 15.0, before.y - 7.0)));
    }
}
