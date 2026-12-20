//! Clipboard history model (upstream `Clipboard1`).
//!
//! The daemon feeds this store (Klipper mirror on KDE; upstream was fed by
//! GNOME Shell). Limits: 20 unpinned kept (oldest dropped), ≤ 10 pinned,
//! text ≤ 512 KiB, images ≤ 16 MiB / 40 Mpx (checked by the caller before
//! decode), files ≤ 1000 `file://` URIs.

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

pub const MAX_UNPINNED: usize = 20;
pub const MAX_PINNED: usize = 10;
pub const MAX_TEXT_BYTES: usize = 512 * 1024;
pub const MAX_FILES: usize = 1000;
pub const PREVIEW_CHARS: usize = 160;
pub const PREVIEW_FILES: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Text,
    Link,
    Image,
    Files,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClipItem {
    pub id: u64,
    pub kind: Kind,
    pub preview: String,
    /// Text content (text/link) or empty.
    pub text: Option<String>,
    /// File URIs (files) or empty.
    pub uris: Vec<String>,
    /// PNG path (image) or None.
    pub image: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub app_id: String,
    pub at_ms: i64,
    pub pinned: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Clipboard {
    /// Newest first.
    items: Vec<ClipItem>,
    next_id: u64,
}

fn is_link(text: &str) -> bool {
    let t = text.trim();
    (t.starts_with("http://") || t.starts_with("https://"))
        && t.split_whitespace().count() == 1
        && t.len() > "https://a".len()
}

fn text_preview(text: &str) -> String {
    text.chars().take(PREVIEW_CHARS).collect()
}

fn files_preview(uris: &[String]) -> String {
    uris
        .iter()
        .take(PREVIEW_FILES)
        .map(|u| crate::shelf::uri_name(u))
        .collect::<Vec<_>>()
        .join("\n")
}

impl Clipboard {
    fn dedupe_key(kind: Kind, text: &Option<String>, uris: &[String], image: &Option<String>) -> String {
        match kind {
            Kind::Text | Kind::Link => format!("t:{}", text.clone().unwrap_or_default()),
            Kind::Image => format!("i:{}", image.clone().unwrap_or_default()),
            Kind::Files => format!("f:{}", uris.join("\n")),
        }
    }

    fn insert(&mut self, mut item: ClipItem) -> u64 {
        // Same content re-copied: move to top, keep id + pin.
        let key = Self::dedupe_key(item.kind, &item.text, &item.uris, &item.image);
        if let Some(pos) = self.items.iter().position(|i| {
            Self::dedupe_key(i.kind, &i.text, &i.uris, &i.image) == key
        }) {
            let mut old = self.items.remove(pos);
            old.at_ms = item.at_ms;
            old.app_id = std::mem::take(&mut item.app_id);
            self.items.insert(0, old);
            return self.items[0].id;
        }
        self.next_id += 1;
        item.id = self.next_id;
        self.items.insert(0, item);
        self.trim();
        self.items[0].id
    }

    /// Beyond `MAX_UNPINNED` unpinned items, drop the oldest unpinned.
    fn trim(&mut self) {
        let unpinned = self.items.iter().filter(|i| !i.pinned).count();
        if unpinned > MAX_UNPINNED {
            let mut to_drop = unpinned - MAX_UNPINNED;
            let mut i = self.items.len();
            while to_drop > 0 && i > 0 {
                i -= 1;
                if !self.items[i].pinned {
                    self.items.remove(i);
                    to_drop -= 1;
                }
            }
        }
    }

    pub fn add_text(&mut self, text: &str, app_id: &str, now_ms: i64) -> Result<u64> {
        let t = text.trim();
        if t.is_empty() {
            return Err(Error::InvalidArgs("blank text".into()));
        }
        if text.len() > MAX_TEXT_BYTES {
            return Err(Error::LimitsExceeded(format!("text over {MAX_TEXT_BYTES} bytes")));
        }
        let kind = if is_link(text) { Kind::Link } else { Kind::Text };
        Ok(self.insert(ClipItem {
            id: 0,
            kind,
            preview: text_preview(text),
            text: Some(text.to_string()),
            uris: Vec::new(),
            image: None,
            width: None,
            height: None,
            app_id: app_id.to_string(),
            at_ms: now_ms,
            pinned: false,
        }))
    }

    /// The caller has already written the PNG to `path` and checked size/pixels.
    pub fn add_image(
        &mut self,
        path: &str,
        width: u32,
        height: u32,
        app_id: &str,
        now_ms: i64,
    ) -> Result<u64> {
        if width == 0 || height == 0 {
            return Err(Error::InvalidArgs("bad image".into()));
        }
        if (width as u64) * (height as u64) > 40_000_000 {
            return Err(Error::LimitsExceeded("image over 40 Mpx".into()));
        }
        Ok(self.insert(ClipItem {
            id: 0,
            kind: Kind::Image,
            preview: String::new(),
            text: None,
            uris: Vec::new(),
            image: Some(path.to_string()),
            width: Some(width),
            height: Some(height),
            app_id: app_id.to_string(),
            at_ms: now_ms,
            pinned: false,
        }))
    }

    pub fn add_files(&mut self, uris: &[String], app_id: &str, now_ms: i64) -> Result<u64> {
        if uris.is_empty() {
            return Err(Error::InvalidArgs("no files".into()));
        }
        if uris.len() > MAX_FILES {
            return Err(Error::LimitsExceeded(format!("over {MAX_FILES} files")));
        }
        if uris.iter().any(|u| !u.starts_with("file://")) {
            return Err(Error::InvalidArgs("only local files".into()));
        }
        Ok(self.insert(ClipItem {
            id: 0,
            kind: Kind::Files,
            preview: files_preview(uris),
            text: None,
            uris: uris.to_vec(),
            image: None,
            width: None,
            height: None,
            app_id: app_id.to_string(),
            at_ms: now_ms,
            pinned: false,
        }))
    }

    fn find_mut(&mut self, id: u64) -> Option<&mut ClipItem> {
        self.items.iter_mut().find(|i| i.id == id)
    }

    pub fn touch(&mut self, id: u64, now_ms: i64) -> Result<()> {
        let idx = self
            .items
            .iter()
            .position(|i| i.id == id)
            .ok_or_else(|| Error::InvalidArgs("unknown id".into()))?;
        let mut it = self.items.remove(idx);
        it.at_ms = now_ms;
        self.items.insert(0, it);
        Ok(())
    }

    pub fn set_pinned(&mut self, id: u64, pinned: bool) -> Result<()> {
        if pinned && self.items.iter().filter(|i| i.pinned).count() >= MAX_PINNED
            && !self.items.iter().any(|i| i.id == id && i.pinned)
        {
            return Err(Error::LimitsExceeded(format!("at most {MAX_PINNED} pinned")));
        }
        let it = self.find_mut(id).ok_or_else(|| Error::InvalidArgs("unknown id".into()))?;
        it.pinned = pinned;
        Ok(())
    }

    pub fn remove(&mut self, id: u64) -> Result<()> {
        let n = self.items.len();
        self.items.retain(|i| i.id != id);
        if self.items.len() == n {
            return Err(Error::InvalidArgs("unknown id".into()));
        }
        Ok(())
    }

    /// Remove every item that is not pinned.
    pub fn clear(&mut self) {
        self.items.retain(|i| i.pinned);
    }

    /// Ids whose whole text or file names contain `query`, case-insensitive,
    /// in list order. Images match nothing. Only ids, never the text.
    pub fn search(&self, query: &str) -> Vec<u64> {
        let q = query.to_lowercase();
        self.items
            .iter()
            .filter(|i| match i.kind {
                Kind::Text | Kind::Link => {
                    i.text.as_deref().unwrap_or("").to_lowercase().contains(&q)
                }
                Kind::Files => i
                    .uris
                    .iter()
                    .any(|u| crate::shelf::uri_name(u).to_lowercase().contains(&q)),
                Kind::Image => false,
            })
            .map(|i| i.id)
            .collect()
    }

    pub fn get_text(&self, id: u64) -> Result<String> {
        let it = self
            .items
            .iter()
            .find(|i| i.id == id)
            .ok_or_else(|| Error::InvalidArgs("unknown id".into()))?;
        Ok(match it.kind {
            Kind::Text | Kind::Link => it.text.clone().unwrap_or_default(),
            Kind::Files => it.uris.join("\n"),
            Kind::Image => it.image.clone().unwrap_or_default(),
        })
    }

    pub fn items(&self) -> &[ClipItem] {
        &self.items
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_and_link_kinds() {
        let mut c = Clipboard::default();
        c.add_text("hello world", "app", 1).unwrap();
        c.add_text("https://example.com/x", "app", 2).unwrap();
        assert_eq!(c.items()[0].kind, Kind::Link);
        assert_eq!(c.items()[1].kind, Kind::Text);
    }

    #[test]
    fn limits_text_blank() {
        let mut c = Clipboard::default();
        assert!(c.add_text("   ", "a", 0).is_err());
        assert!(c.add_text(&"x".repeat(MAX_TEXT_BYTES + 1), "a", 0).is_err());
    }

    #[test]
    fn dedupe_moves_to_top_keeps_id_and_pin() {
        let mut c = Clipboard::default();
        let a = c.add_text("one", "a", 1).unwrap();
        c.add_text("two", "a", 2).unwrap();
        c.set_pinned(a, true).unwrap();
        let again = c.add_text("one", "b", 3).unwrap();
        assert_eq!(again, a, "same content keeps its id");
        assert_eq!(c.items()[0].id, a);
        assert!(c.items()[0].pinned);
        assert_eq!(c.items()[0].app_id, "b");
        assert_eq!(c.items().len(), 2);
    }

    #[test]
    fn unpinned_trim_keeps_pinned() {
        let mut c = Clipboard::default();
        for i in 0..(MAX_UNPINNED + 5) {
            c.add_text(&format!("t{i}"), "a", i as i64).unwrap();
        }
        let pin_id = c.items()[0].id;
        c.set_pinned(pin_id, true).unwrap();
        c.add_text("extra", "a", 999).unwrap();
        assert!(c.items().iter().filter(|i| !i.pinned).count() <= MAX_UNPINNED);
        assert!(c.items().iter().any(|i| i.pinned));
    }

    #[test]
    fn pin_limit() {
        let mut c = Clipboard::default();
        let mut ids = Vec::new();
        for i in 0..(MAX_PINNED + 1) {
            ids.push(c.add_text(&format!("p{i}"), "a", i as i64).unwrap());
        }
        for id in &ids[..MAX_PINNED] {
            c.set_pinned(*id, true).unwrap();
        }
        assert!(matches!(
            c.set_pinned(ids[MAX_PINNED], true),
            Err(Error::LimitsExceeded(_))
        ));
    }

    #[test]
    fn files_and_search() {
        let mut c = Clipboard::default();
        let id = c
            .add_files(&["file:///home/u/Report.pdf".to_string()], "a", 1)
            .unwrap();
        assert!(c.add_files(&["https://x/y".to_string()], "a", 1).is_err());
        assert!(c.add_files(&[], "a", 1).is_err());
        assert_eq!(c.search("report"), vec![id]);
        assert_eq!(c.search("zzz"), Vec::<u64>::new());
    }

    #[test]
    fn clear_keeps_pinned_images_match_nothing() {
        let mut c = Clipboard::default();
        let t = c.add_text("keep", "a", 1).unwrap();
        c.add_text("drop", "a", 2).unwrap();
        c.set_pinned(t, true).unwrap();
        c.add_image("/tmp/x.png", 10, 10, "a", 3).unwrap();
        assert_eq!(c.search("x"), Vec::<u64>::new(), "images match nothing");
        c.clear();
        assert_eq!(c.items().len(), 1);
        assert_eq!(c.items()[0].id, t);
    }

    #[test]
    fn get_text_variants() {
        let mut c = Clipboard::default();
        let t = c.add_text("abc", "a", 1).unwrap();
        let f = c
            .add_files(&["file:///a/one.txt".to_string(), "file:///a/two.txt".to_string()], "a", 2)
            .unwrap();
        assert_eq!(c.get_text(t).unwrap(), "abc");
        assert_eq!(c.get_text(f).unwrap(), "file:///a/one.txt\nfile:///a/two.txt");
        assert!(c.get_text(999).is_err());
    }

    #[test]
    fn touch_reorders() {
        let mut c = Clipboard::default();
        let a = c.add_text("a", "x", 1).unwrap();
        c.add_text("b", "x", 2).unwrap();
        c.touch(a, 3).unwrap();
        assert_eq!(c.items()[0].id, a);
    }
}
