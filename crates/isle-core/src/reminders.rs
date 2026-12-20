//! Timed reminders (upstream `Reminders1`): ≤ 50 waiting, due ≤ 1 week out,
//! text ≤ 200 chars.

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

pub const MAX_REMINDERS: usize = 50;
pub const MAX_TEXT: usize = 200;
pub const MAX_DELAY_MS: i64 = 7 * 24 * 60 * 60 * 1000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reminder {
    pub id: u64,
    pub text: String,
    pub due_ms: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Reminders {
    items: Vec<Reminder>,
    next_id: u64,
}

impl Reminders {
    pub fn add(&mut self, delay_ms: i64, text: &str, now_ms: i64) -> Result<u64> {
        let text = text.trim();
        if text.is_empty() {
            return Err(Error::InvalidArgs("blank text".into()));
        }
        if text.chars().count() > MAX_TEXT {
            return Err(Error::LimitsExceeded(format!("text over {MAX_TEXT} characters")));
        }
        if !(0..=MAX_DELAY_MS).contains(&delay_ms) {
            return Err(Error::InvalidArgs("delay must be 0..=1 week".into()));
        }
        if self.items.len() >= MAX_REMINDERS {
            return Err(Error::LimitsExceeded(format!("over {MAX_REMINDERS} waiting")));
        }
        self.next_id += 1;
        let id = self.next_id;
        self.items.push(Reminder { id, text: text.to_string(), due_ms: now_ms + delay_ms });
        self.items.sort_by_key(|r| r.due_ms);
        Ok(id)
    }

    pub fn dismiss(&mut self, id: u64) -> Result<()> {
        let n = self.items.len();
        self.items.retain(|r| r.id != id);
        if self.items.len() == n {
            return Err(Error::InvalidArgs("unknown id".into()));
        }
        Ok(())
    }

    /// Items due at or before `now_ms` (caller shows and dismisses them).
    pub fn due(&self, now_ms: i64) -> Vec<&Reminder> {
        self.items.iter().filter(|r| r.due_ms <= now_ms).collect()
    }

    /// Soonest-first listing (D-Bus `Items`).
    pub fn items(&self) -> &[Reminder] {
        &self.items
    }

    /// Next deadline after `now_ms`, for sleep-until scheduling.
    pub fn next_due(&self, now_ms: i64) -> Option<i64> {
        self.items.iter().map(|r| r.due_ms).filter(|d| *d > now_ms).min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_sorted_and_limits() {
        let mut r = Reminders::default();
        let a = r.add(10_000, "later", 0).unwrap();
        let b = r.add(1_000, "sooner", 0).unwrap();
        assert_eq!(r.items()[0].id, b);
        assert_eq!(r.items()[1].id, a);
        assert!(r.add(-1, "x", 0).is_err());
        assert!(r.add(MAX_DELAY_MS + 1, "x", 0).is_err());
        assert!(r.add(0, &"y".repeat(201), 0).is_err());
    }

    #[test]
    fn fifty_limit() {
        let mut r = Reminders::default();
        for _ in 0..MAX_REMINDERS {
            r.add(1000, "t", 0).unwrap();
        }
        assert!(matches!(r.add(1000, "t", 0), Err(Error::LimitsExceeded(_))));
    }

    #[test]
    fn due_and_next() {
        let mut r = Reminders::default();
        r.add(1_000, "a", 0).unwrap();
        r.add(5_000, "b", 0).unwrap();
        assert_eq!(r.due(2_000).len(), 1);
        assert_eq!(r.next_due(2_000), Some(5_000));
    }

    #[test]
    fn dismiss() {
        let mut r = Reminders::default();
        let id = r.add(1, "x", 0).unwrap();
        r.dismiss(id).unwrap();
        assert!(r.items().is_empty());
        assert!(r.dismiss(42).is_err());
    }
}
