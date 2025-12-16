use crate::config::Config;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Work,
    ShortBreak,
    LongBreak,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerState {
    Running,
    Paused,
    Stopped,
}

#[derive(Debug, Clone)]
pub struct Timer {
    pub phase: Phase,
    pub state: TimerState,
    pub remaining_secs: u64,
    pub total_secs: u64,
}

impl Timer {
    pub fn new(config: &Config) -> Self {
        let total_secs = config.work_duration_secs;
        Self {
            phase: Phase::Work,
            state: TimerState::Stopped,
            remaining_secs: total_secs,
            total_secs,
        }
    }

    pub fn toggle(&mut self) {
        self.state = match self.state {
            TimerState::Running => TimerState::Paused,
            TimerState::Paused | TimerState::Stopped => TimerState::Running,
        };
    }

    pub fn reset_to_phase(&mut self, phase: Phase, config: &Config) {
        self.phase = phase;
        self.total_secs = match phase {
            Phase::Work => config.work_duration_secs,
            Phase::ShortBreak => config.short_break_secs,
            Phase::LongBreak => config.long_break_secs,
        };
        self.remaining_secs = self.total_secs;
        self.state = TimerState::Stopped;
    }

    pub fn set_running(&mut self) {
        self.state = TimerState::Running;
    }

    /// Returns true when the timer hits zero on this tick.
    pub fn tick(&mut self) -> bool {
        if self.state != TimerState::Running {
            return false;
        }

        if self.remaining_secs == 0 {
            self.state = TimerState::Stopped;
            return true;
        }

        self.remaining_secs = self.remaining_secs.saturating_sub(1);
        if self.remaining_secs == 0 {
            self.state = TimerState::Stopped;
            return true;
        }

        false
    }

    pub fn progress(&self) -> f64 {
        if self.total_secs == 0 {
            return 0.0;
        }

        let completed = self.total_secs.saturating_sub(self.remaining_secs) as f64;
        (completed / self.total_secs as f64).clamp(0.0, 1.0)
    }
}
