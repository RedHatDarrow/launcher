use std::time::{Duration, Instant};

use crate::config::AnimationConfig;

#[derive(Debug, Clone, Copy)]
pub struct AnimationProgress {
    pub backdrop: f32,
    /// Whether the configured delay has elapsed and the sheet may be shown.
    pub sheet_started: bool,
    /// Eased progress used for sheet scale.
    pub sheet: f32,
    /// Independently eased progress used for the final vertical settling motion.
    pub sheet_position: f32,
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

        let backdrop = config
            .curves
            .backdrop_fade
            .sample(progress_for(elapsed, Duration::from_millis(config.backdrop_fade_ms)))
            .clamp(0.0, 1.0);

        let sheet_delay = Duration::from_millis(config.sheet_delay_ms);
        let sheet_started = elapsed >= sheet_delay;
        let sheet_elapsed = elapsed.saturating_sub(sheet_delay);
        let sheet = config.curves.sheet_scale.sample(progress_for(
            sheet_elapsed,
            Duration::from_millis(config.sheet_growth_ms),
        ));

        let scale_progress = sheet.max(0.0);
        let growth = config.sheet_initial_scale
            + ((1.0 - config.sheet_initial_scale) * scale_progress);
        let settle_range = (1.0 - config.sheet_settle_start_scale).max(f32::EPSILON);
        let position_progress =
            ((growth - config.sheet_settle_start_scale) / settle_range).clamp(0.0, 1.0);
        let sheet_position = config.curves.sheet_position.sample(position_progress);

        AnimationProgress {
            backdrop,
            sheet_started,
            sheet,
            sheet_position,
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_duration_finishes_immediately() {
        assert_eq!(progress_for(Duration::ZERO, Duration::ZERO), 1.0);
    }

    #[test]
    fn backdrop_and_sheet_keep_independent_timing() {
        let mut config = crate::config::AppConfig::defaults();
        config.animation.backdrop_fade_ms = 250;
        config.animation.sheet_delay_ms = 250;
        config.animation.sheet_growth_ms = 500;

        let mut clock = AnimationClock::start();
        let started_at = clock.started_at;
        clock.advance(started_at + Duration::from_millis(250));
        let at_backdrop_end = clock.progress(&config.animation);

        assert_eq!(at_backdrop_end.backdrop, 1.0);
        assert!(at_backdrop_end.sheet_started);
        assert_eq!(at_backdrop_end.sheet, 0.0);

        clock.advance(started_at + Duration::from_millis(500));
        let during_sheet_growth = clock.progress(&config.animation);

        assert_eq!(during_sheet_growth.backdrop, 1.0);
        assert!(during_sheet_growth.sheet > 0.0);
        assert!(during_sheet_growth.sheet < 1.0);
    }

    #[test]
    fn sheet_remains_hidden_until_its_delay_has_elapsed() {
        let mut config = crate::config::AppConfig::defaults();
        config.animation.sheet_delay_ms = 250;
        let mut clock = AnimationClock::start();
        let started_at = clock.started_at;

        clock.advance(started_at + Duration::from_millis(249));
        assert!(!clock.progress(&config.animation).sheet_started);

        clock.advance(started_at + Duration::from_millis(250));
        assert!(clock.progress(&config.animation).sheet_started);
    }

    #[test]
    fn animation_curves_reach_their_final_positions() {
        let config = crate::config::AppConfig::defaults();
        let mut clock = AnimationClock::start();
        let finished_at = clock.started_at + Duration::from_secs(2);
        clock.advance(finished_at);
        let progress = clock.progress(&config.animation);

        assert_eq!(progress.backdrop, 1.0);
        assert_eq!(progress.sheet, 1.0);
        assert_eq!(progress.sheet_position, 1.0);
    }
}
