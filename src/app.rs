use crate::{
    config::Config,
    timer::{Phase, Timer, TimerState},
};

pub struct App {
    pub timer: Timer,
    pub completed_pomodoros: u32,
    pub config: Config,
    pub tick_count: u64,
    should_quit: bool,
}

impl App {
    pub fn new(config: Config) -> Self {
        let timer = Timer::new(&config);
        Self {
            timer,
            completed_pomodoros: 0,
            config,
            tick_count: 0,
            should_quit: false,
        }
    }

    pub fn toggle_timer(&mut self) {
        self.timer.toggle();
    }

    pub fn reset(&mut self) {
        self.completed_pomodoros = 0;
        self.timer.reset_to_phase(Phase::Work, &self.config);
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    pub fn handle_tick(&mut self) {
        self.tick_count = self.tick_count.wrapping_add(1);
        let finished = self.timer.tick();
        if finished {
            self.advance_phase();
        }
    }

    fn advance_phase(&mut self) {
        match self.timer.phase {
            Phase::Work => {
                self.completed_pomodoros = self.completed_pomodoros.saturating_add(1);
                let next_phase = if self.completed_pomodoros % self.config.long_break_every == 0 {
                    Phase::LongBreak
                } else {
                    Phase::ShortBreak
                };
                self.timer.reset_to_phase(next_phase, &self.config);
                self.timer.set_running();
            }
            Phase::ShortBreak | Phase::LongBreak => {
                self.timer.reset_to_phase(Phase::Work, &self.config);
                self.timer.set_running();
            }
        }
    }

    pub fn toggle_or_start(&mut self) {
        if self.timer.state == TimerState::Stopped
            && self.timer.remaining_secs == self.timer.total_secs
        {
            self.timer.set_running();
            return;
        }
        self.toggle_timer();
    }
}
