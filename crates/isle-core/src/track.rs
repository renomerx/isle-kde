//! Track-title cleanup.
//!
//! Contract: upstream `crates/isle-core/track.rs` behaviour — strip noise from
//! media titles ("Artist - Title (Official Video) [4K]") and split artist.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct TrackName {
    pub title: String,
    pub artist: Option<String>,
}

/// Junk parenthetical/bracketed segments commonly appended to media titles.
const JUNK: &[&str] = &[
    "official video",
    "official music video",
    "official audio",
    "official lyric video",
    "lyric video",
    "lyrics",
    "lyric",
    "audio",
    "video",
    "hd",
    "4k",
    "hq",
    "remastered",
    "visualizer",
    "music video",
    "full album",
    "live",
    "feat",
];

/// Clean one raw media title. `raw` may be "Artist - Title" or just a title.
pub fn clean_track(raw: &str) -> TrackName {
    let mut s = raw.trim().to_string();

    // Strip trailing " - Topic" style channel suffixes.
    if let Some(stripped) = s.strip_suffix(" - Topic") {
        s = stripped.trim().to_string();
    }

    // Split artist on the first " - " (only when both sides are plausible).
    let mut artist = None;
    if let Some((left, right)) = s.split_once(" - ") {
        let (l, r) = (left.trim(), right.trim());
        if !l.is_empty() && !r.is_empty() && l.len() <= 80 && r.len() <= 200 {
            artist = Some(l.to_string());
            s = r.to_string();
        }
    }

    // Strip "feat. X" tails inside the title.
    for sep in [" (feat. ", " ft. ", " feat. "] {
        if let Some(i) = s.to_lowercase().find(sep) {
            // Only strip when it opens a parenthesised tail or runs to the end.
            let cut = if s[..i].ends_with('(') { i - 1 } else { i };
            s = s[..cut].trim().to_string();
        }
    }

    // Strip junk parenthetical/bracketed segments, repeatedly.
    loop {
        let lower = s.to_lowercase();
        let mut cut_range: Option<(usize, usize)> = None;
        for (open, close) in [('(', ')'), ('[', ']')] {
            if let Some(start) = lower.rfind(open) {
                if let Some(end) = lower[start..].find(close) {
                    let inner = &lower[start + 1..start + end];
                    let is_junk = JUNK.iter().any(|j| inner.trim() == *j)
                        || inner.trim().starts_with("official")
                        || inner.trim().starts_with("prod. ")
                        || inner.trim() == "hq video";
                    if is_junk {
                        cut_range = Some((start, start + end + 1));
                        break;
                    }
                }
            }
        }
        match cut_range {
            Some((a, b)) => {
                s = format!("{}{}", &s[..a], &s[b..]).trim().to_string();
            }
            None => break,
        }
    }

    // Collapsed whitespace.
    s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s = s.trim_matches(|c: char| c == '-' || c == '—' || c == ' ').trim().to_string();

    TrackName { title: if s.is_empty() { raw.trim().to_string() } else { s }, artist }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_artist_and_title() {
        let t = clean_track("Adele - Hello");
        assert_eq!(t.artist.as_deref(), Some("Adele"));
        assert_eq!(t.title, "Hello");
    }

    #[test]
    fn strips_official_video_noise() {
        let t = clean_track("Daft Punk - Get Lucky (Official Video) [4K]");
        assert_eq!(t.title, "Get Lucky");
        assert_eq!(t.artist.as_deref(), Some("Daft Punk"));
    }

    #[test]
    fn keeps_real_parentheticals() {
        let t = clean_track("Song (Live at Wembley)");
        assert_eq!(t.title, "Song (Live at Wembley)");
    }

    #[test]
    fn strips_feat_tail() {
        let t = clean_track("Track (feat. Somebody)");
        assert_eq!(t.title, "Track");
    }

    #[test]
    fn topic_suffix_removed() {
        let t = clean_track("Artist - Song - Topic");
        assert_eq!(t.title, "Song");
    }

    #[test]
    fn no_split_without_dash() {
        let t = clean_track("Just A Title");
        assert!(t.artist.is_none());
        assert_eq!(t.title, "Just A Title");
    }
}
