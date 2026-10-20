//! The game clock: turns real frame time into whole simulation steps.
//!
//! Simulation time advances only in sim-core's fixed steps, so a run does not depend on the
//! frame rate (decision §4, multi-rate clocks). Game speed scales real time into game time. A
//! frame runs at most `max_steps`; game time owed beyond that is dropped, not carried, so a
//! slow machine runs the city slower instead of falling ever further behind.

/// What one frame of the clock asked for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tick {
    /// Whole steps to run this frame.
    pub steps: usize,
    /// Game seconds owed this frame beyond `max_steps`, dropped.
    pub dropped: f64,
}

#[derive(Debug, Clone)]
pub struct Clock {
    step: f64,
    max_steps: usize,
    speed: f64,
    /// Game seconds owed but not yet a whole step.
    owed: f64,
}

impl Clock {
    /// A clock of fixed `step` seconds, running at most `max_steps` a frame, at speed 1.
    pub fn new(step: f64, max_steps: usize) -> Self {
        assert!(step > 0.0 && max_steps > 0, "a clock needs a positive step and frame budget");
        Clock { step, max_steps, speed: 1.0, owed: 0.0 }
    }

    pub fn speed(&self) -> f64 {
        self.speed
    }

    /// Sets game seconds per real second; 0 pauses.
    pub fn set_speed(&mut self, speed: f64) {
        assert!(speed >= 0.0 && speed.is_finite(), "speed {speed} is not a game speed");
        self.speed = speed;
    }

    /// The steps owed for a frame that took `real_dt` seconds.
    pub fn tick(&mut self, real_dt: f64) -> Tick {
        assert!(real_dt >= 0.0, "a frame cannot take negative time");
        self.owed += real_dt * self.speed;
        // The epsilon keeps a sum of frames that is a whole step from rounding down.
        let whole = ((self.owed + 1e-9) / self.step).floor() as usize;
        self.owed = (self.owed - whole as f64 * self.step).max(0.0);
        let steps = whole.min(self.max_steps);
        Tick { steps, dropped: (whole - steps) as f64 * self.step }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sixty_frames_a_second_run_twenty_steps_of_0_05_s() {
        let mut clock = Clock::new(0.05, 100);
        let steps: usize = (0..60).map(|_| clock.tick(1.0 / 60.0).steps).sum();
        assert_eq!(steps, 20);
    }

    #[test]
    fn speed_scales_game_time_and_zero_pauses() {
        let mut clock = Clock::new(0.05, 1000);
        clock.set_speed(10.0);
        assert_eq!(clock.tick(1.0).steps, 200);
        clock.set_speed(0.0);
        assert_eq!(clock.tick(1.0).steps, 0);
    }

    #[test]
    fn time_beyond_the_frame_budget_is_dropped_not_carried() {
        let mut clock = Clock::new(0.05, 100);
        clock.set_speed(10.0);
        let t = clock.tick(1.0);
        assert_eq!(t.steps, 100);
        assert!((t.dropped - 5.0).abs() < 1e-9, "dropped {}", t.dropped);
        assert_eq!(clock.tick(0.0).steps, 0);
    }
}
