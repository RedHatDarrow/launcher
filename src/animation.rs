use std::time::{Duration, Instant};

use crate::config::AnimationConfig;

#[derive(Debug, Clone, Copy)]
pub struct AnimationProgress {
    pub backdrop: f32,
    /// Eased progress from 0.0 to 1.0 for the configured sheet scale range.
    pub sheet: f32,
}

#[derive(Debug, Clone)]
pub struct AnimationClock {
    started_at: Instant,
    now: Instant,
}

impl AnimationClock {
    pub fn start() -> Self {
        let now = Instant::now();
        Self {
            started_at: now,
            now,
        }
    }

    pub fn advance(&mut self, now: Instant) {
        self.now = now.max(self.now);
    }

    pub fn progress(&self, config: &AnimationConfig) -> AnimationProgress {
        let elapsed = self.now.saturating_duration_since(self.started_at);

        let backdrop = ease(
            progress_for(elapsed, Duration::from_millis(config.backdrop_fade_ms)),
            &config.easing,
        );

        let sheet_elapsed = elapsed.saturating_sub(Duration::from_millis(config.sheet_delay_ms));
        let sheet = ease(
            progress_for(
                sheet_elapsed,
                Duration::from_millis(config.sheet_growth_ms),
            ),
            &config.easing,
        );

        AnimationProgress { backdrop, sheet }
    }

    pub fn is_running(&self, config: &AnimationConfig) -> bool {
        let backdrop_end = Duration::from_millis(config.backdrop_fade_ms);
        let sheet_end = Duration::from_millis(config.sheet_delay_ms)
            + Duration::from_millis(config.sheet_growth_ms);
        self.now.saturating_duration_since(self.started_at)
            < backdrop_end.max(sheet_end) + Duration::from_millis(40)
    }
}

fn progress_for(elapsed: Duration, duration: Duration) -> f32 {
    if duration.is_zero() {
        1.0
    } else {
        (elapsed.as_secs_f32() / duration.as_secs_f32()).clamp(0.0, 1.0)
    }
}

fn ease(value: f32, easing: &str) -> f32 {
    let value = value.clamp(0.0, 1.0);
    match easing {
        "linear" => value,
        "ease_out_quart" => 1.0 - (1.0 - value).powi(4),
        "ease_in_out_cubic" if value < 0.5 => 4.0 * value.powi(3),
        "ease_in_out_cubic" => 1.0 - (-2.0 * value + 2.0).powi(3) / 2.0,
        _ => 1.0 - (1.0 - value).powi(3),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_duration_finishes_immediately() {
        assert_eq!(progress_for(Duration::ZERO, Duration::ZERO), 1.0);
    }

    #[test]
    fn configured_easing_has_expected_endpoints() {
        for easing in ["linear", "ease_out_cubic", "ease_out_quart", "ease_in_out_cubic"] {
            assert_eq!(ease(0.0, easing), 0.0);
            assert_eq!(ease(1.0, easing), 1.0);
        }
    }
}
