use serde::Deserialize;

/// A CSS-compatible cubic Bézier timing curve: [x1, y1, x2, y2].
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(transparent)]
pub struct CubicBezier(pub [f32; 4]);

impl CubicBezier {
    /// Maps normalized time (x) to normalized animation progress (y).
    ///
    /// The x component is inverted with binary search because the Bézier
    /// timing curve is defined as y for a given x, not y for a given t.
    pub fn sample(self, progress: f32) -> f32 {
        let progress = progress.clamp(0.0, 1.0);
        if progress == 0.0 || progress == 1.0 {
            return progress;
        }

        let [x1, y1, x2, y2] = self.0;
        let mut lower = 0.0;
        let mut upper = 1.0;

        for _ in 0..20 {
            let t = (lower + upper) * 0.5;
            if Self::component(t, x1, x2) < progress {
                lower = t;
            } else {
                upper = t;
            }
        }

        Self::component((lower + upper) * 0.5, y1, y2)
    }

    pub fn validate(self, name: &str) -> Result<(), String> {
        let [x1, y1, x2, y2] = self.0;
        if !self.0.iter().all(|value| value.is_finite()) {
            return Err(format!("{name} must contain only finite numbers"));
        }
        if !(0.0..=1.0).contains(&x1) || !(0.0..=1.0).contains(&x2) {
            return Err(format!("{name} x1 and x2 must be between 0.0 and 1.0"));
        }
        if !(-2.0..=2.0).contains(&y1) || !(-2.0..=2.0).contains(&y2) {
            return Err(format!("{name} y1 and y2 must be between -2.0 and 2.0"));
        }

        Ok(())
    }

    fn component(t: f32, p1: f32, p2: f32) -> f32 {
        let inverse = 1.0 - t;
        3.0 * inverse * inverse * t * p1
            + 3.0 * inverse * t * t * p2
            + t * t * t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_curve_returns_linear_progress() {
        let curve = CubicBezier([0.0, 0.0, 1.0, 1.0]);
        for progress in [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0] {
            assert!((curve.sample(progress) - progress).abs() < 0.0001);
        }
    }

    #[test]
    fn custom_curve_has_exact_endpoints_and_expected_midpoint() {
        let curve = CubicBezier([0.85, 0.09, 0.15, 0.91]);
        assert_eq!(curve.sample(0.0), 0.0);
        assert!((curve.sample(0.5) - 0.5).abs() < 0.0001);
        assert_eq!(curve.sample(1.0), 1.0);
    }

    #[test]
    fn y_control_points_can_overshoot() {
        let curve = CubicBezier([0.34, 1.56, 0.64, 1.0]);
        assert!(curve.sample(0.5) > 1.0);
        assert!(curve.validate("test curve").is_ok());
    }

    #[test]
    fn x_control_points_must_be_in_the_unit_interval() {
        let curve = CubicBezier([1.1, 0.0, 0.5, 1.0]);
        assert!(curve.validate("test curve").is_err());
    }
}
