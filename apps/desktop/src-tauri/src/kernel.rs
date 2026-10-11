//! Desktop kernel state behind the native bridge (P1-041+). Pure Rust, testable
//! without a window. The UI receives projections only; it never sends geometry.

use crate::bridge::BridgeError;
use pattern_domain::{PatternProject, ToleranceProfile};
use pattern_view::{display_list, DisplayList, MAX_ZOOM, MIN_ZOOM};

pub struct KernelState {
    pub project: PatternProject,
    pub tolerance: ToleranceProfile,
}

impl KernelState {
    /// Phase 1 start-up document: the synthetic mock trouser base, clearly
    /// labelled `SYNTHETIC_NOT_FOR_PRODUCTION`, until `project.open` is wired.
    pub fn synthetic_demo() -> Self {
        Self {
            project: pattern_mtm::synthetic::mock_trouser_base(),
            tolerance: ToleranceProfile::synthetic_dev(),
        }
    }

    pub fn display_list(&self, zoom: f64) -> Result<DisplayList, BridgeError> {
        if !zoom.is_finite() || !(MIN_ZOOM..=MAX_ZOOM).contains(&zoom) {
            return Err(BridgeError::InvalidArgument("zoom".into()));
        }
        Ok(display_list(&self.project, &self.tolerance, zoom))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_the_demo_document_and_bounds_zoom() {
        let k = KernelState::synthetic_demo();
        let l = k.display_list(4.0).unwrap();
        assert!(l.synthetic && l.pieces.len() == 2);
        for bad in [f64::NAN, 0.0, 1e6, -1.0] {
            assert_eq!(
                k.display_list(bad),
                Err(BridgeError::InvalidArgument("zoom".into()))
            );
        }
    }
}
