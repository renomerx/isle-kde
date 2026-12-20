//! Isle-owned calendar events with natural-language time parsing
//! (upstream `Calendar1`): `Dinner 8:00 pm`, `Standup 9:00-9:15`, `Gym at 7pm`;
//! no time → all day. Times are local wall-clock `HH:MM`.
//!
//! Parsing is word-based from the tail of the line: the rightmost time (or
//! time range) is consumed, the rest is the title. A bare hour is only a time
//! when it carries an am/pm suffix or a colon (`Apollo 13` keeps its digits).

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

pub const MAX_EVENT_TITLE: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub id: u64,
    pub title: String,
    /// `YYYY-MM-DD`
    pub date: String,
    /// `HH:MM` or None (all day)
    pub start: Option<String>,
    pub end: Option<String>,
}

/// Parsed result of one natural-language line: title + optional times.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedWhen {
    pub title: String,
    pub start: Option<String>,
    pub end: Option<String>,
}

/// Parse a line into title/start/end. Times normalise to 24-hour `HH:MM`.
/// Fails when no title is left.
pub fn parse_when(text: &str) -> Result<ParsedWhen> {
    let s = text.trim();
    if s.is_empty() {
        return Err(Error::InvalidArgs("no title left".into()));
    }
    let words: Vec<&str> = s.split_whitespace().collect();

    if let Some((used, start, end)) = try_range(&words) {
        let title = finalize_title(head_of(s, &words, used));
        if title.is_empty() {
            return Err(Error::InvalidArgs("no title left".into()));
        }
        return Ok(ParsedWhen { title, start: Some(start), end: Some(end) });
    }
    if let Some((used, start)) = try_single(&words) {
        let title = finalize_title(head_of(s, &words, used));
        if title.is_empty() {
            return Err(Error::InvalidArgs("no title left".into()));
        }
        return Ok(ParsedWhen { title, start: Some(start), end: None });
    }
    let title = finalize_title(s);
    if title.is_empty() {
        return Err(Error::InvalidArgs("no title left".into()));
    }
    Ok(ParsedWhen { title, start: None, end: None })
}

/// Byte offset of the head of `s` before the last `used` words (spaces kept
/// out), for title extraction that preserves inner spacing.
fn head_of<'a>(s: &'a str, words: &[&str], used: usize) -> &'a str {
    let used = used.min(words.len());
    if used == 0 {
        return s;
    }
    let tail_start = s.len() - words[words.len() - used..].iter().map(|w| w.len()).sum::<usize>()
        - (used - 1); // separating spaces between the used words
    // Walk back over the single space before the tail.
    let mut end = tail_start;
    while end > 0 && s.as_bytes()[end - 1] == b' ' {
        end -= 1;
    }
    &s[..end]
}

fn finalize_title(head: &str) -> String {
    let mut t = head.trim().to_string();
    let lower = t.to_lowercase();
    for tail in [" at", " on", " @"] {
        if lower.ends_with(tail) {
            t = t[..t.len() - tail.len()].trim().to_string();
            break;
        }
    }
    t.trim_matches(|c: char| c == ' ' || c == '-' || c == '–' || c == '—' || c == ',')
        .trim()
        .to_string()
}

fn is_ampm_word(w: &str) -> bool {
    matches!(w.to_lowercase().as_str(), "am" | "pm" | "a.m." | "p.m." | "a.m" | "p.m")
}

/// Parse one time word: `8:00`, `08:00`, `19:30`, `7pm`, `7 pm` is handled by
/// joining before this call, `8:00pm`, `12am`. A bare hour (no colon, no
/// am/pm) is **not** a time (protects titles like "Apollo 13").
fn parse_time(tok: &str) -> Option<String> {
    let t = tok.trim().to_lowercase();
    let (t, ampm) = if let Some(x) = t.strip_suffix("am") {
        (x.trim(), Some(false))
    } else if let Some(x) = t.strip_suffix("pm") {
        (x.trim(), Some(true))
    } else if let Some(x) = t.strip_suffix("a.m.") {
        (x.trim(), Some(false))
    } else if let Some(x) = t.strip_suffix("p.m.") {
        (x.trim(), Some(true))
    } else if let Some(x) = t.strip_suffix("a.m") {
        (x.trim(), Some(false))
    } else if let Some(x) = t.strip_suffix("p.m") {
        (x.trim(), Some(true))
    } else {
        (t.as_str(), None)
    };
    let (h, m) = match t.split_once(':') {
        Some((h, m)) => {
            let h: u32 = h.trim().parse().ok()?;
            let m: u32 = m.trim().parse().ok()?;
            (h, m)
        }
        None => {
            if ampm.is_none() {
                return None; // bare digits without am/pm are not times
            }
            (t.trim().parse::<u32>().ok()?, 0)
        }
    };
    if m > 59 {
        return None;
    }
    let h = match (h, ampm) {
        (0..=23, None) => h,
        (1..=12, Some(false)) => {
            if h == 12 {
                0
            } else {
                h
            }
        }
        (1..=12, Some(true)) => {
            if h == 12 {
                12
            } else {
                h + 12
            }
        }
        _ => return None,
    };
    Some(format!("{h:02}:{m:02}"))
}

/// Consume a time at `words[i..]`, returning (words_used, "HH:MM"). Supports
/// a trailing am/pm as its own word ("8:00 pm" = 2 words).
fn consume_time(words: &[&str], i: usize) -> Option<(usize, String)> {
    if i >= words.len() {
        return None;
    }
    let w = words[i];
    if let Some(t) = parse_time(w) {
        return Some((1, t));
    }
    if i + 1 < words.len() && is_ampm_word(words[i + 1]) {
        if let Some(t) = parse_time(&format!("{w} {}", words[i + 1])) {
            return Some((2, t));
        }
    }
    None
}

/// Try "… T1-T2" in the last word, or "… T1 sep T2" with sep a dash/"to".
/// Returns (words_used_by_times_and_sep, start, end).
fn try_range(words: &[&str]) -> Option<(usize, String, String)> {
    let n = words.len();
    if n == 0 {
        return None;
    }
    // Form A: one word holding both times ("9:00-9:15", "7pm-8:30pm").
    let last = words[n - 1];
    for sep in ['-', '–', '—'] {
        if let Some(pos) = last.find(sep) {
            let (l, r) = (&last[..pos], &last[pos + sep.len_utf8()..]);
            if let (Some(a), Some(b)) = (parse_time(l), parse_time(r)) {
                return Some((1, a, b));
            }
        }
    }
    // Form B: T1 (…ampm) sep T2 (…ampm) as separate words.
    let mut end_i = n; // exclusive end of T2 block
    let t2_len;
    let t2;
    if n >= 2 && is_ampm_word(words[n - 1]) && parse_time(words[n - 2]).is_some() {
        t2 = parse_time(&format!("{} {}", words[n - 2], words[n - 1]))?;
        t2_len = 2;
    } else {
        t2 = parse_time(words[n - 1])?;
        t2_len = 1;
    }
    end_i -= t2_len;
    if end_i == 0 {
        return None;
    }
    let sep_w = words[end_i - 1];
    let is_sep = matches!(sep_w, "-" | "–" | "—" | "to");
    if !is_sep {
        return None;
    }
    let after_sep = end_i - 1;
    if after_sep == 0 {
        return None;
    }
    // T1 block ends at `after_sep`.
    let t1_len;
    let t1;
    if after_sep >= 2
        && is_ampm_word(words[after_sep - 1])
        && parse_time(words[after_sep - 2]).is_some()
    {
        t1 = parse_time(&format!("{} {}", words[after_sep - 2], words[after_sep - 1]))?;
        t1_len = 2;
    } else {
        t1 = parse_time(words[after_sep - 1])?;
        t1_len = 1;
    }
    if after_sep - t1_len == 0 && n <= 3 {
        // "9:00 - 9:15" alone leaves no title.
        return None;
    }
    Some((t1_len + 1 + t2_len, t1, t2))
}

/// Try a single trailing time ("Dinner 8:00 pm", "Gym at 7pm").
/// Returns (words_used, "HH:MM").
fn try_single(words: &[&str]) -> Option<(usize, String)> {
    let n = words.len();
    if n == 0 {
        return None;
    }
    // "… 8:00 pm" (time word + ampm word)
    if n >= 2 && is_ampm_word(words[n - 1]) {
        if let Some(t) = parse_time(&format!("{} {}", words[n - 2], words[n - 1])) {
            return Some((2, t)); // empty head ⇒ parse_when errors "no title left"
        }
    }
    // "… 7pm" / "… 19:30"
    if let Some(t) = parse_time(words[n - 1]) {
        return Some((1, t));
    }
    None
}

/// Validate `YYYY-MM-DD` and return it, or fail.
pub fn valid_date(date: &str) -> Result<String> {
    chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .map(|d| d.format("%Y-%m-%d").to_string())
        .map_err(|_| Error::InvalidArgs("date must be YYYY-MM-DD and exist".into()))
}

fn valid_hhmm(t: &str) -> Result<String> {
    let parts: Vec<&str> = t.split(':').collect();
    if parts.len() != 2 {
        return Err(Error::InvalidArgs("time must be HH:MM".into()));
    }
    let (h, m): (u32, u32) = (
        parts[0].parse().map_err(|_| Error::InvalidArgs("time must be HH:MM".into()))?,
        parts[1].parse().map_err(|_| Error::InvalidArgs("time must be HH:MM".into()))?,
    );
    if h > 23 || m > 59 || parts[0].len() != 2 || parts[1].len() != 2 {
        return Err(Error::InvalidArgs("time must be HH:MM".into()));
    }
    Ok(t.to_string())
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Calendar {
    events: Vec<Event>,
    next_id: u64,
}

impl Calendar {
    pub fn add(&mut self, date: &str, text: &str) -> Result<u64> {
        let date = valid_date(date)?;
        let p = parse_when(text)?;
        self.push(p.title, date, p.start, p.end)
    }

    pub fn add_details(
        &mut self,
        date: &str,
        title: &str,
        start: &str,
        end: &str,
    ) -> Result<u64> {
        let date = valid_date(date)?;
        let title = title.trim();
        if title.is_empty() || title.chars().count() > MAX_EVENT_TITLE {
            return Err(Error::InvalidArgs("title missing or too long".into()));
        }
        let start = match start {
            "" => None,
            s => Some(valid_hhmm(s)?),
        };
        let end = match end {
            "" => None,
            s => Some(valid_hhmm(s)?),
        };
        if let (Some(s), Some(e)) = (&start, &end) {
            if e <= s {
                return Err(Error::InvalidArgs("end must be after start".into()));
            }
        }
        self.push(title.to_string(), date, start, end)
    }

    fn push(
        &mut self,
        title: String,
        date: String,
        start: Option<String>,
        end: Option<String>,
    ) -> Result<u64> {
        self.next_id += 1;
        let id = self.next_id;
        self.events.push(Event { id, title, date, start, end });
        Ok(id)
    }

    pub fn update(&mut self, id: u64, date: &str, title: &str, start: &str, end: &str) -> Result<()> {
        self.remove(id)?;
        let new_id = self.add_details(date, title, start, end)?;
        if let Some(e) = self.events.iter_mut().find(|e| e.id == new_id) {
            e.id = id;
        }
        Ok(())
    }

    pub fn remove(&mut self, id: u64) -> Result<()> {
        let n = self.events.len();
        self.events.retain(|e| e.id != id);
        if self.events.len() == n {
            return Err(Error::InvalidArgs("no such event".into()));
        }
        Ok(())
    }

    /// Events sorted by day and time; events over 400 days before `today`
    /// (`YYYY-MM-DD`) are forgotten.
    pub fn events(&mut self, today: &str) -> Vec<Event> {
        if let Ok(today) = chrono::NaiveDate::parse_from_str(today, "%Y-%m-%d") {
            self.events.retain(|e| {
                chrono::NaiveDate::parse_from_str(&e.date, "%Y-%m-%d")
                    .map(|d| (today - d).num_days() <= 400)
                    .unwrap_or(true)
            });
        }
        let mut out = self.events.clone();
        out.sort_by(|a, b| {
            (&a.date, a.start.clone().unwrap_or_default(), a.id).cmp(&(
                &b.date,
                b.start.clone().unwrap_or_default(),
                b.id,
            ))
        });
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pm_time() {
        let p = parse_when("Dinner 8:00 pm").unwrap();
        assert_eq!(p.title, "Dinner");
        assert_eq!(p.start.as_deref(), Some("20:00"));
        assert_eq!(p.end, None);
    }

    #[test]
    fn parses_range_attached() {
        let p = parse_when("Standup 9:00-9:15").unwrap();
        assert_eq!(p.title, "Standup");
        assert_eq!(p.start.as_deref(), Some("09:00"));
        assert_eq!(p.end.as_deref(), Some("09:15"));
    }

    #[test]
    fn parses_range_spaced() {
        let p = parse_when("Meeting 9:00 - 9:15").unwrap();
        assert_eq!(p.title, "Meeting");
        assert_eq!(p.start.as_deref(), Some("09:00"));
        assert_eq!(p.end.as_deref(), Some("09:15"));
    }

    #[test]
    fn parses_range_with_ampm_words() {
        let p = parse_when("Party 8:00 pm - 10:30 pm").unwrap();
        assert_eq!(p.title, "Party");
        assert_eq!(p.start.as_deref(), Some("20:00"));
        assert_eq!(p.end.as_deref(), Some("22:30"));
    }

    #[test]
    fn parses_at_hour() {
        let p = parse_when("Gym at 7pm").unwrap();
        assert_eq!(p.title, "Gym");
        assert_eq!(p.start.as_deref(), Some("19:00"));
    }

    #[test]
    fn no_time_all_day() {
        let p = parse_when("Birthday").unwrap();
        assert_eq!(p.start, None);
        assert_eq!(p.title, "Birthday");
    }

    #[test]
    fn noon_and_midnight() {
        assert_eq!(parse_when("Lunch 12pm").unwrap().start.as_deref(), Some("12:00"));
        assert_eq!(parse_when("Snack 12am").unwrap().start.as_deref(), Some("00:00"));
    }

    #[test]
    fn keeps_bare_digits_without_ampm() {
        let p = parse_when("Watch Apollo 13").unwrap();
        assert_eq!(p.title, "Watch Apollo 13");
        assert_eq!(p.start, None);
    }

    #[test]
    fn no_title_fails() {
        assert!(parse_when("8:00 pm").is_err());
    }

    #[test]
    fn add_validate_update() {
        let mut c = Calendar::default();
        let id = c.add("2026-12-25", "Christmas").unwrap();
        assert!(c.add("2026-02-30", "Bad day").is_err(), "date must exist");
        let id2 = c.add_details("2026-12-20", "Call", "10:00", "10:30").unwrap();
        assert!(c.add_details("2026-12-20", "Call", "10:00", "").is_ok());
        assert!(c.add_details("2026-12-20", "Bad", "10:00", "09:00").is_err());
        assert!(c.add_details("2026-12-20", "", "10:00", "").is_err());
        assert!(c.add_details("2026-12-20", "X", "9:00", "").is_err(), "HH:MM required");
        c.update(id2, "2026-12-20", "Call moved", "11:00", "").unwrap();
        let evs = c.events("2026-12-20");
        assert_eq!(evs.len(), 3);
        let moved = evs.iter().find(|e| e.id == id2).unwrap();
        assert_eq!(moved.title, "Call moved");
        assert_eq!(moved.start.as_deref(), Some("11:00"));
        assert_eq!(evs.iter().find(|e| e.id == id).unwrap().title, "Christmas");
    }

    #[test]
    fn events_sorted_and_aged() {
        let mut c = Calendar::default();
        c.add("2026-12-21", "B later").unwrap();
        c.add("2026-12-20", "A soon").unwrap();
        let evs = c.events("2026-12-20");
        assert_eq!(evs[0].title, "A soon");
        let evs = c.events("2028-04-03");
        assert!(evs.is_empty());
    }
}
