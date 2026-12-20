//! Pomodoro focus-timer state machine.
//!
//! Contract: upstream `Pomodoro1` — phases `idle|focus|short_break|long_break`,
//! `Skip` ends a phase early *without counting it* and without `PhaseFinished`;
//! `Stop` resets; `started_at_ms` is null while a phase waits to be started
//! (focus after a break without `auto_start_focus`).

use serde::{Deserialize, Serialize};

pub const PHASE_IDLE: &str = "idle";
pub const PHASE_FOCUS: &str = "focus";
pub const PHASE_SHORT_BREAK: &str = "short_break";
pub const PHASE_LONG_BREAK: &str = "long_break";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Idle,
    Focus,
    ShortBreak,
    LongBreak,
}

impl Phase {
    pub fn as_str(self) -> &'static str {
        match self {
            Phase::Idle => PHASE_IDLE,
            Phase::Focus => PHASE_FOCUS,
            Phase::ShortBreak => PHASE_SHORT_BREAK,
            Phase::LongBreak => PHASE_LONG_BREAK,
        }
    }
    pub fn from_str(s: &str) -> Option<Phase> {
        match s {
            PHASE_IDLE => Some(Phase::Idle),
            PHASE_FOCUS => Some(Phase::Focus),
            PHASE_SHORT_BREAK => Some(Phase::ShortBreak),
            PHASE_LONG_BREAK => Some(Phase::LongBreak),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub focus_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
    pub sessions_before_long_break: u32,
    pub auto_start_breaks: bool,
    pub auto_start_focus: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            focus_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
            sessions_before_long_break: 4,
            auto_start_breaks: true,
            auto_start_focus: false,
        }
    }
}

impl Config {
    /// Refuse nonsense configs (D-Bus: InvalidArgs).
    pub fn validate(&self) -> Result<(), String> {
        for (name, v) in [
            ("focus_minutes", self.focus_minutes),
            ("short_break_minutes", self.short_break_minutes),
            ("long_break_minutes", self.long_break_minutes),
            ("sessions_before_long_break", self.sessions_before_long_break),
        ] {
            if v == 0 || v > 180 {
                return Err(format!("{name} must be 1..=180"));
            }
        }
        if self.sessions_before_long_break > 12 {
            return Err("sessions_before_long_break must be 1..=12".into());
        }
        Ok(())
    }

    pub fn duration_ms(&self, phase: Phase) -> i64 {
        let m = match phase {
            Phase::Focus => self.focus_minutes,
            Phase::ShortBreak => self.short_break_minutes,
            Phase::LongBreak => self.long_break_minutes,
            Phase::Idle => 0,
        };
        m as i64 * 60_000
    }
}

/// JSON view served as `Pomodoro1.State`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StateView {
    pub phase: &'static str,
    pub running: bool,
    pub ends_at_ms: Option<i64>,
    pub started_at_ms: Option<i64>,
    pub remaining_ms: i64,
    pub duration_ms: i64,
    pub completed_sessions: u32,
    pub sessions_before_long_break: u32,
    pub today_sessions: u32,
    pub today_focus_ms: i64,
}

#[derive(Debug, Clone)]
pub struct Pomodoro {
    pub config: Config,
    phase: Phase,
    running: bool,
    /// When the current phase ends while running, or the remaining time while paused.
    ends_at_ms: Option<i64>,
    paused_remaining_ms: i64,
    started_at_ms: Option<i64>,
    completed_sessions: u32,
    today_sessions: u32,
    today_focus_ms: i64,
    today: String, // YYYY-MM-DD of the stats
}

impl Default for Pomodoro {
    fn default() -> Self {
        Pomodoro {
            config: Config::default(),
            phase: Phase::Idle,
            running: false,
            ends_at_ms: None,
            paused_remaining_ms: 0,
            started_at_ms: None,
            completed_sessions: 0,
            today_sessions: 0,
            today_focus_ms: 0,
            today: String::new(),
        }
    }
}

impl Pomodoro {
    fn day_of(now_ms: i64) -> String {
        chrono::DateTime::from_timestamp_millis(now_ms)
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_default()
    }

    fn roll_day(&mut self, now_ms: i64) {
        let day = Self::day_of(now_ms);
        if self.today != day {
            self.today = day;
            self.today_sessions = 0;
            self.today_focus_ms = 0;
        }
    }

    /// Start a focus session, or resume a paused phase.
    pub fn start(&mut self, now_ms: i64) {
        self.roll_day(now_ms);
        match self.phase {
            Phase::Idle => {
                self.begin(Phase::Focus, now_ms, true);
            }
            _ if !self.running => {
                // resume paused
                self.running = true;
                self.ends_at_ms = Some(now_ms + self.paused_remaining_ms.max(0));
                if self.started_at_ms.is_none() {
                    self.started_at_ms = Some(now_ms);
                }
            }
            _ => {}
        }
    }

    /// Start `phase` right away (`idle` stops).
    pub fn start_phase(&mut self, phase: Phase, now_ms: i64) {
        self.roll_day(now_ms);
        if phase == Phase::Idle {
            self.stop();
            return;
        }
        self.begin(phase, now_ms, true);
    }

    fn begin(&mut self, phase: Phase, now_ms: i64, running: bool) {
        self.phase = phase;
        self.running = running;
        self.started_at_ms = if running { Some(now_ms) } else { None };
        let dur = self.config.duration_ms(phase);
        self.ends_at_ms = if running { Some(now_ms + dur) } else { None };
        self.paused_remaining_ms = dur;
    }

    pub fn pause(&mut self, now_ms: i64) {
        if self.running && self.phase != Phase::Idle {
            self.running = false;
            self.paused_remaining_ms = self
                .ends_at_ms
                .map(|e| (e - now_ms).max(0))
                .unwrap_or(self.paused_remaining_ms);
            self.ends_at_ms = None;
        }
    }

    /// Stop and reset to idle.
    pub fn stop(&mut self) {
        self.phase = Phase::Idle;
        self.running = false;
        self.ends_at_ms = None;
        self.started_at_ms = None;
        self.paused_remaining_ms = 0;
        self.completed_sessions = 0;
    }

    /// End the phase early without counting it (no `PhaseFinished`).
    pub fn skip(&mut self, now_ms: i64) -> Option<(Phase, Phase)> {
        self.roll_day(now_ms);
        let finished = self.phase;
        if finished == Phase::Idle || !self.running {
            return None;
        }
        let next = self.next_after(finished);
        self.enter(next, now_ms, /*counted=*/ false, /*auto_only=*/ true);
        Some((finished, next))
    }

    fn next_after(&self, finished: Phase) -> Phase {
        match finished {
            Phase::Focus => {
                let done = self.completed_sessions;
                if done > 0 && done % self.config.sessions_before_long_break == 0 {
                    Phase::LongBreak
                } else {
                    Phase::ShortBreak
                }
            }
            Phase::ShortBreak | Phase::LongBreak => Phase::Focus,
            Phase::Idle => Phase::Idle,
        }
    }

    /// Move to `next` honouring auto-start flags. When `auto_only` is true and
    /// the config does not auto-start that kind of phase, the phase *waits*
    /// (`started_at_ms: null`, not running) — upstream semantics.
    fn enter(&mut self, next: Phase, now_ms: i64, counted: bool, auto_only: bool) {
        if counted {
            self.completed_sessions += 1;
            if self.phase == Phase::Focus {
                self.today_sessions += 1;
                let started = self.started_at_ms.unwrap_or(now_ms);
                self.today_focus_ms += (now_ms - started).max(0);
            }
        }
        if next == Phase::Idle {
            self.stop();
            return;
        }
        let auto = match next {
            Phase::Focus => self.config.auto_start_focus,
            Phase::ShortBreak | Phase::LongBreak => self.config.auto_start_breaks,
            Phase::Idle => false,
        };
        if auto_only && !auto {
            // waits to be started
            self.phase = next;
            self.running = false;
            self.started_at_ms = None;
            self.ends_at_ms = None;
            self.paused_remaining_ms = self.config.duration_ms(next);
        } else {
            self.begin(next, now_ms, true);
        }
    }

    /// Advance the clock. Returns `(finished, next)` when a phase ran out
    /// (upstream `PhaseFinished` signal); `None` otherwise.
    pub fn tick(&mut self, now_ms: i64) -> Option<(Phase, Phase)> {
        self.roll_day(now_ms);
        if !self.running {
            return None;
        }
        if let Some(end) = self.ends_at_ms {
            if now_ms >= end {
                let finished = self.phase;
                let next = self.next_after(finished);
                self.enter(next, now_ms, /*counted=*/ true, /*auto_only=*/ true);
                return Some((finished, next));
            }
        }
        None
    }

    pub fn state(&mut self, now_ms: i64) -> StateView {
        self.roll_day(now_ms);
        let duration_ms = self.config.duration_ms(self.phase);
        let remaining_ms = if self.phase == Phase::Idle {
            0
        } else if self.running {
            self.ends_at_ms.map(|e| (e - now_ms).max(0)).unwrap_or(0)
        } else {
            self.paused_remaining_ms.max(0)
        };
        StateView {
            phase: self.phase.as_str(),
            running: self.running,
            ends_at_ms: self.ends_at_ms,
            started_at_ms: self.started_at_ms,
            remaining_ms,
            duration_ms,
            completed_sessions: self.completed_sessions,
            sessions_before_long_break: self.config.sessions_before_long_break,
            today_sessions: self.today_sessions,
            today_focus_ms: self.today_focus_ms,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: i64 = 1_700_000_000_000;

    #[test]
    fn start_focus_runs_full_duration() {
        let mut p = Pomodoro::default();
        p.start(T0);
        let s = p.state(T0);
        assert_eq!(s.phase, PHASE_FOCUS);
        assert!(s.running);
        assert_eq!(s.remaining_ms, 25 * 60_000);
        assert_eq!(s.started_at_ms, Some(T0));
    }

    #[test]
    fn pause_and_resume_keeps_remaining() {
        let mut p = Pomodoro::default();
        p.start(T0);
        p.tick(T0 + 5_000);
        p.pause(T0 + 5_000);
        let s = p.state(T0 + 9_999_999);
        assert_eq!(s.remaining_ms, 25 * 60_000 - 5_000);
        assert!(!s.running);
        p.start(T0 + 60_000);
        let s = p.state(T0 + 60_000);
        assert!(s.running);
        assert_eq!(s.remaining_ms, 25 * 60_000 - 5_000);
    }

    #[test]
    fn focus_finishes_to_break_and_counts() {
        let mut p = Pomodoro::default();
        p.config.auto_start_breaks = true;
        p.start(T0);
        let fin = p.tick(T0 + 25 * 60_000);
        assert_eq!(fin, Some((Phase::Focus, Phase::ShortBreak)));
        let s = p.state(T0 + 25 * 60_000);
        assert_eq!(s.phase, PHASE_SHORT_BREAK);
        assert_eq!(s.completed_sessions, 1);
        assert_eq!(s.today_sessions, 1);
        assert_eq!(s.today_focus_ms, 25 * 60_000);
    }

    #[test]
    fn break_to_focus_waits_without_auto_start_focus() {
        let mut p = Pomodoro::default();
        p.config.auto_start_breaks = true;
        p.config.auto_start_focus = false;
        p.start(T0);
        p.tick(T0 + 25 * 60_000); // -> short break running
        let fin = p.tick(T0 + 25 * 60_000 + 5 * 60_000); // break over
        assert_eq!(fin, Some((Phase::ShortBreak, Phase::Focus)));
        let s = p.state(T0 + 25 * 60_000 + 5 * 60_000);
        assert_eq!(s.phase, PHASE_FOCUS);
        assert!(!s.running, "waits to be started");
        assert_eq!(s.started_at_ms, None, "upstream: null while waiting");
    }

    #[test]
    fn long_break_after_configured_sessions() {
        let mut p = Pomodoro::default();
        p.config.sessions_before_long_break = 2;
        p.config.auto_start_breaks = true;
        p.config.auto_start_focus = true;
        p.start(T0);
        let mut now = T0;
        // focus1 -> short break -> focus2 -> long break
        now += 25 * 60_000;
        p.tick(now); // f1 done -> short
        now += 5 * 60_000;
        p.tick(now); // sb done -> focus
        now += 25 * 60_000;
        let fin = p.tick(now);
        assert_eq!(fin, Some((Phase::Focus, Phase::LongBreak)));
    }

    #[test]
    fn skip_does_not_count() {
        let mut p = Pomodoro::default();
        p.start(T0);
        let r = p.skip(T0 + 1000);
        assert_eq!(r, Some((Phase::Focus, Phase::ShortBreak)));
        let s = p.state(T0 + 1000);
        assert_eq!(s.completed_sessions, 0, "skip must not count the session");
        assert_eq!(s.today_sessions, 0);
    }

    #[test]
    fn stop_resets() {
        let mut p = Pomodoro::default();
        p.start(T0);
        p.stop();
        let s = p.state(T0 + 5000);
        assert_eq!(s.phase, PHASE_IDLE);
        assert_eq!(s.completed_sessions, 0);
    }

    #[test]
    fn today_stats_roll_at_midnight() {
        let mut p = Pomodoro::default();
        p.start(T0);
        p.tick(T0 + 25 * 60_000);
        assert_eq!(p.state(T0).today_sessions, 1);
        // jump a day ahead
        let tomorrow = T0 + 26 * 60 * 60 * 1000;
        let s = p.state(tomorrow);
        assert_eq!(s.today_sessions, 0);
    }

    #[test]
    fn config_validation() {
        let mut c = Config::default();
        assert!(c.validate().is_ok());
        c.focus_minutes = 0;
        assert!(c.validate().is_err());
    }
}
