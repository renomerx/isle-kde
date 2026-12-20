//! LRC synced-lyrics parsing.
//!
//! Contract: upstream `Media1.Lyrics` — `lines: [{time_ms, text}]`, `time_ms`
//! of `-1` for plain (unsynced) lines; `[offset:…]` shifts every timestamp.

use serde::Serialize;

/// One lyric line. `time_ms == -1` means unsynced (plain) text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LyricLine {
    pub time_ms: i64,
    pub text: String,
}

/// A parsed LRC document.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct LrcDoc {
    /// True when at least one timed line exists.
    pub synced: bool,
    pub lines: Vec<LyricLine>,
}

/// Parse LRC content. Multiple timestamps on one tag line expand to one entry
/// per timestamp. Lines without timestamps become plain lines (`time_ms: -1`)
/// only when no timestamped line exists at all (else they are metadata tags
/// such as `[ar:Artist]` and are dropped).
pub fn parse_lrc(content: &str) -> LrcDoc {
    let mut offset_ms: i64 = 0;
    let mut timed: Vec<LyricLine> = Vec::new();
    let mut plain: Vec<String> = Vec::new();

    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        // Collect leading [..] timestamp/tag groups.
        let mut times: Vec<i64> = Vec::new();
        let mut rest = line;
        let mut consumed_any = false;
        loop {
            if !rest.starts_with('[') {
                break;
            }
            let Some(close) = rest.find(']') else { break };
            let tag = &rest[1..close];
            rest = &rest[close + 1..];
            consumed_any = true;
            if let Some(t) = parse_timestamp(tag) {
                times.push(t);
            } else if let Some(off) = tag
                .strip_prefix("offset:")
                .and_then(|v| v.trim().parse::<i64>().ok())
            {
                offset_ms = off;
            }
            // other tags ([ar:], [ti:], …) are metadata: ignored
        }
        if times.is_empty() {
            if !consumed_any {
                plain.push(line.to_string());
            }
            // consumed tags but no timestamps ⇒ metadata tag line: dropped
        } else {
            for t in times {
                timed.push(LyricLine { time_ms: t, text: rest.trim().to_string() });
            }
        }
    }

    if timed.is_empty() {
        // Plain lyrics: each line is unsynced.
        return LrcDoc {
            synced: false,
            lines: plain
                .into_iter()
                .map(|text| LyricLine { time_ms: -1, text })
                .collect(),
        };
    }

    for l in &mut timed {
        l.time_ms += offset_ms;
        if l.time_ms < 0 {
            l.time_ms = 0;
        }
    }
    timed.sort_by_key(|l| l.time_ms);
    LrcDoc { synced: true, lines: timed }
}

/// Parse `[mm:ss.xx]` / `[mm:ss.xxx]` / `[m:ss]` inner text (no brackets).
fn parse_timestamp(tag: &str) -> Option<i64> {
    let tag = tag.trim();
    // Must look like digits : digits [. digits] — rejects `ar:…`, `offset:…`.
    let (mins, rest) = tag.split_once(':')?;
    let mins: i64 = mins.trim().parse().ok()?;
    let (secs, frac_ms) = match rest.split_once('.') {
        Some((s, f)) => {
            // Fraction of a second, up to 3 digits, scaled to milliseconds:
            // ".5" = 500 ms, ".50" = 500 ms, ".234" = 234 ms.
            let frac = {
                let mut ms = 0i64;
                let mut place = 100;
                for c in f.trim().chars().take(3) {
                    let d = c.to_digit(10)? as i64;
                    ms += d * place;
                    place /= 10;
                }
                ms
            };
            (s, frac)
        }
        None => (rest, 0),
    };
    let secs: i64 = secs.trim().parse().ok()?;
    if !(0..60).contains(&secs) {
        return None;
    }
    Some(mins * 60_000 + secs * 1000 + frac_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_basic_synced_lines() {
        let doc = parse_lrc("[00:12.50]hello\n[00:15]world");
        assert!(doc.synced);
        assert_eq!(doc.lines[0], LyricLine { time_ms: 12_500, text: "hello".into() });
        assert_eq!(doc.lines[1], LyricLine { time_ms: 15_000, text: "world".into() });
    }

    #[test]
    fn fractional_seconds_three_digits() {
        let doc = parse_lrc("[00:01.234]tick");
        assert_eq!(doc.lines[0].time_ms, 1_234);
    }

    #[test]
    fn multiple_timestamps_expand() {
        let doc = parse_lrc("[00:01.00][00:05.00]chorus");
        assert_eq!(doc.lines.len(), 2);
        assert_eq!(doc.lines[1].time_ms, 5_000);
        assert_eq!(doc.lines[0].text, "chorus");
    }

    #[test]
    fn offset_shifts_all_lines_and_clamps() {
        let doc = parse_lrc("[offset:-2000]\n[00:01.00]a\n[00:03.00]b");
        assert_eq!(doc.lines[0].time_ms, 0, "clamped to zero");
        assert_eq!(doc.lines[1].time_ms, 1_000);
    }

    #[test]
    fn metadata_tags_dropped_in_synced_doc() {
        let doc = parse_lrc("[ar:Artist]\n[ti:Title]\n[00:01.00]only");
        assert_eq!(doc.lines.len(), 1);
    }

    #[test]
    fn plain_lyrics_when_no_timestamps() {
        let doc = parse_lrc("just some\nplain words");
        assert!(!doc.synced);
        assert_eq!(doc.lines.len(), 2);
        assert_eq!(doc.lines[0].time_ms, -1);
    }

    #[test]
    fn out_of_range_seconds_rejected() {
        assert!(parse_timestamp("1:75.00").is_none());
        assert!(parse_timestamp("ar:Nope").is_none());
    }

    #[test]
    fn lines_sorted_after_offset() {
        let doc = parse_lrc("[offset:500]\n[00:02.00]b\n[00:01.00]a");
        assert_eq!(doc.lines[0].text, "a");
    }
}
