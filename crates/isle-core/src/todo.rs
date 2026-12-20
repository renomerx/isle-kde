//! Task list (upstream `Todo1`): ≤ 500 tasks, titles ≤ 200 chars, done tasks
//! cleared at midnight.

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

pub const MAX_TASKS: usize = 500;
pub const MAX_TITLE: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub done: bool,
    pub done_at_ms: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Todo {
    items: Vec<Task>,
    next_id: u64,
    #[serde(default)]
    cleared_day: String,
}

impl Todo {
    pub fn add(&mut self, text: &str, now_ms: i64) -> Result<u64> {
        let title = text.trim();
        if title.is_empty() {
            return Err(Error::InvalidArgs("blank title".into()));
        }
        if title.chars().count() > MAX_TITLE {
            return Err(Error::LimitsExceeded(format!("title over {MAX_TITLE} characters")));
        }
        if self.items.len() >= MAX_TASKS {
            return Err(Error::LimitsExceeded(format!("over {MAX_TASKS} tasks")));
        }
        self.next_id += 1;
        let id = self.next_id;
        self.items.push(Task {
            id,
            title: title.to_string(),
            done: false,
            done_at_ms: Some(now_ms).filter(|_| false), // not done yet
        });
        Ok(id)
    }

    fn find(&mut self, id: u64) -> Option<&mut Task> {
        self.items.iter_mut().find(|t| t.id == id)
    }

    pub fn set_done(&mut self, id: u64, done: bool, now_ms: i64) -> Result<()> {
        let t = self.find(id).ok_or_else(|| Error::InvalidArgs("unknown id".into()))?;
        t.done = done;
        t.done_at_ms = if done { Some(now_ms) } else { None };
        Ok(())
    }

    pub fn rename(&mut self, id: u64, title: &str) -> Result<()> {
        let title = title.trim();
        if title.is_empty() {
            return Err(Error::InvalidArgs("blank title".into()));
        }
        if title.chars().count() > MAX_TITLE {
            return Err(Error::LimitsExceeded(format!("title over {MAX_TITLE} characters")));
        }
        let t = self.find(id).ok_or_else(|| Error::InvalidArgs("unknown id".into()))?;
        t.title = title.to_string();
        Ok(())
    }

    pub fn remove(&mut self, id: u64) -> Result<()> {
        let n = self.items.len();
        self.items.retain(|t| t.id != id);
        if self.items.len() == n {
            return Err(Error::InvalidArgs("unknown id".into()));
        }
        Ok(())
    }

    pub fn clear_done(&mut self) {
        self.items.retain(|t| !t.done);
    }

    /// Drop tasks that were done on an earlier day (midnight clear). The first
    /// roll ever only stamps the day (in-memory state may hold tasks finished
    /// today); later day changes clear finished tasks.
    pub fn roll_day(&mut self, today: &str) {
        if self.cleared_day.is_empty() {
            self.cleared_day = today.to_string();
            return;
        }
        if self.cleared_day != today {
            self.cleared_day = today.to_string();
            self.items.retain(|t| !t.done);
        }
    }

    pub fn items(&self) -> &[Task] {
        &self.items
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_limits() {
        let mut td = Todo::default();
        assert!(td.add("", 0).is_err());
        assert!(td.add(&"x".repeat(201), 0).is_err());
        let id = td.add("  hello  ", 5).unwrap();
        assert_eq!(td.items()[0].title, "hello");
        assert!(!td.items()[0].done);
        assert_eq!(td.items()[0].id, id);
    }

    #[test]
    fn five_hundred_limit() {
        let mut td = Todo::default();
        for i in 0..MAX_TASKS {
            td.add(&format!("t{i}"), 0).unwrap();
        }
        assert!(matches!(td.add("one more", 0), Err(Error::LimitsExceeded(_))));
    }

    #[test]
    fn done_rename_remove() {
        let mut td = Todo::default();
        let id = td.add("a", 1).unwrap();
        td.set_done(id, true, 2).unwrap();
        assert_eq!(td.items()[0].done_at_ms, Some(2));
        td.rename(id, "b").unwrap();
        assert_eq!(td.items()[0].title, "b");
        td.remove(id).unwrap();
        assert!(td.items().is_empty());
        assert!(td.remove(999).is_err());
    }

    #[test]
    fn midnight_clears_done_only() {
        let mut td = Todo::default();
        let a = td.add("keep", 0).unwrap();
        let b = td.add("drop", 0).unwrap();
        td.set_done(b, true, 1).unwrap();
        td.roll_day("2026-12-20");
        assert_eq!(td.items().len(), 2); // first roll just stamps the day
        td.roll_day("2026-12-21");
        assert_eq!(td.items().len(), 1);
        assert_eq!(td.items()[0].id, a);
    }

    #[test]
    fn clear_done_keeps_open() {
        let mut td = Todo::default();
        td.add("open", 0).unwrap();
        let b = td.add("done", 0).unwrap();
        td.set_done(b, true, 1).unwrap();
        td.clear_done();
        assert_eq!(td.items().len(), 1);
    }
}
