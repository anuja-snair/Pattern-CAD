//! Canonical millimetre units (FND-040, MOI §4.2).
//!
//! * [`Mm`] is the only persisted length type. It is always finite and never
//!   negative zero (normalised to `0.0`) so serialization is byte-stable.
//! * [`Point2`] / [`Vector2`] are model-space millimetre coordinates.
//! * Conversion from any other unit happens only through [`boundary`], which is
//!   intended for import/export/UI-entry edges. There is deliberately no pixel
//!   unit anywhere in the domain: viewport projection lives in the UI layer and
//!   its output is never persisted.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, Neg, Sub};

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum UnitError {
    #[error("length must be finite, got {0}")]
    NonFinite(f64),
}

/// A finite length in millimetres.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct Mm(f64);

impl Mm {
    pub const ZERO: Mm = Mm(0.0);

    pub fn new(value: f64) -> Result<Self, UnitError> {
        if !value.is_finite() {
            return Err(UnitError::NonFinite(value));
        }
        // Normalise -0.0 so that canonical JSON never contains "-0.0".
        Ok(Mm(if value == 0.0 { 0.0 } else { value }))
    }

    pub fn get(self) -> f64 {
        self.0
    }

    pub fn abs(self) -> Mm {
        Mm(self.0.abs())
    }
}

impl TryFrom<f64> for Mm {
    type Error = UnitError;
    fn try_from(value: f64) -> Result<Self, Self::Error> {
        Mm::new(value)
    }
}

impl From<Mm> for f64 {
    fn from(value: Mm) -> f64 {
        value.0
    }
}

impl fmt::Display for Mm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} mm", self.0)
    }
}

/// A point in model space, in millimetres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point2 {
    pub x_mm: Mm,
    pub y_mm: Mm,
}

impl Point2 {
    pub fn new(x_mm: f64, y_mm: f64) -> Result<Self, UnitError> {
        Ok(Self {
            x_mm: Mm::new(x_mm)?,
            y_mm: Mm::new(y_mm)?,
        })
    }

    pub fn x(&self) -> f64 {
        self.x_mm.get()
    }

    pub fn y(&self) -> f64 {
        self.y_mm.get()
    }

    /// Translate by a vector. Fails only if the result overflows to non-finite.
    pub fn translate(&self, v: Vector2) -> Result<Point2, UnitError> {
        Point2::new(self.x() + v.dx(), self.y() + v.dy())
    }

    pub fn vector_to(&self, other: &Point2) -> Vector2 {
        // Differences of finite values can overflow only for |v| > f64::MAX/2,
        // which validation bounds (see geometry budgets) exclude.
        Vector2 {
            dx_mm: Mm(other.x() - self.x()),
            dy_mm: Mm(other.y() - self.y()),
        }
    }

    pub fn distance(&self, other: &Point2) -> Mm {
        Mm(self.vector_to(other).length())
    }
}

/// A displacement in model space, in millimetres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vector2 {
    pub dx_mm: Mm,
    pub dy_mm: Mm,
}

impl Vector2 {
    pub fn new(dx_mm: f64, dy_mm: f64) -> Result<Self, UnitError> {
        Ok(Self {
            dx_mm: Mm::new(dx_mm)?,
            dy_mm: Mm::new(dy_mm)?,
        })
    }

    pub fn dx(&self) -> f64 {
        self.dx_mm.get()
    }

    pub fn dy(&self) -> f64 {
        self.dy_mm.get()
    }

    /// Euclidean length. Uses `sqrt` (IEEE-754 correctly rounded) rather than
    /// libm `hypot`, whose last-bit results can differ between platforms.
    pub fn length(&self) -> f64 {
        (self.dx() * self.dx() + self.dy() * self.dy()).sqrt()
    }

    pub fn dot(&self, o: &Vector2) -> f64 {
        self.dx() * o.dx() + self.dy() * o.dy()
    }

    pub fn cross(&self, o: &Vector2) -> f64 {
        self.dx() * o.dy() - self.dy() * o.dx()
    }
}

impl Add for Mm {
    type Output = Mm;
    fn add(self, rhs: Mm) -> Mm {
        Mm(self.0 + rhs.0)
    }
}

impl Sub for Mm {
    type Output = Mm;
    fn sub(self, rhs: Mm) -> Mm {
        Mm(self.0 - rhs.0)
    }
}

impl Neg for Mm {
    type Output = Mm;
    fn neg(self) -> Mm {
        Mm::new(-self.0).unwrap_or(Mm::ZERO)
    }
}

/// Explicit unit-conversion boundary. The only place non-millimetre lengths
/// may enter or leave the domain (import/export adapters, numeric UI entry).
pub mod boundary {
    use super::{Mm, UnitError};
    use serde::{Deserialize, Serialize};

    /// Length units accepted at system boundaries. Pixels are intentionally absent.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum LengthUnit {
        Millimetre,
        Centimetre,
        Metre,
        Inch,
    }

    impl LengthUnit {
        /// Exact millimetres per unit (international inch = 25.4 mm by definition).
        pub const fn mm_per_unit(self) -> f64 {
            match self {
                LengthUnit::Millimetre => 1.0,
                LengthUnit::Centimetre => 10.0,
                LengthUnit::Metre => 1000.0,
                LengthUnit::Inch => 25.4,
            }
        }
    }

    /// Convert a boundary value into canonical millimetres.
    pub fn to_canonical(value: f64, unit: LengthUnit) -> Result<Mm, UnitError> {
        Mm::new(value * unit.mm_per_unit())
    }

    /// Convert canonical millimetres to a boundary unit for display/export only.
    pub fn from_canonical(value: Mm, unit: LengthUnit) -> f64 {
        value.get() / unit.mm_per_unit()
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // exact conversions are asserted deliberately
mod tests {
    use super::boundary::*;
    use super::*;

    #[test]
    fn rejects_non_finite() {
        assert!(Mm::new(f64::NAN).is_err());
        assert!(Mm::new(f64::INFINITY).is_err());
        assert!(Point2::new(0.0, f64::NEG_INFINITY).is_err());
    }

    #[test]
    fn negative_zero_is_normalised() {
        let z = Mm::new(-0.0).unwrap();
        assert_eq!(serde_json::to_string(&z).unwrap(), "0.0");
    }

    #[test]
    fn point_json_shape_is_x_mm_y_mm() {
        let p = Point2::new(12.5, -3.0).unwrap();
        assert_eq!(
            serde_json::to_string(&p).unwrap(),
            r#"{"x_mm":12.5,"y_mm":-3.0}"#
        );
        assert!(serde_json::from_str::<Point2>(r#"{"x_mm":1,"y_mm":2,"x_px":3}"#).is_err());
    }

    #[test]
    fn boundary_conversions_are_exact_for_defined_units() {
        assert_eq!(to_canonical(1.0, LengthUnit::Inch).unwrap().get(), 25.4);
        assert_eq!(
            to_canonical(2.5, LengthUnit::Centimetre).unwrap().get(),
            25.0
        );
        assert_eq!(
            from_canonical(Mm::new(254.0).unwrap(), LengthUnit::Inch),
            10.0
        );
        assert!(to_canonical(f64::MAX, LengthUnit::Metre).is_err());
    }

    #[test]
    fn distance_is_euclidean() {
        let a = Point2::new(0.0, 0.0).unwrap();
        let b = Point2::new(3.0, 4.0).unwrap();
        assert_eq!(a.distance(&b).get(), 5.0);
    }
}
