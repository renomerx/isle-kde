//! File shelf (upstream `Shelf1`): six `file://` slots, newest first,
//! re-adding moves to the front.

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

pub const MAX_FILES: usize = 6;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShelfItem {
    pub uri: String,
    pub name: String,
    pub added_at_ms: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Shelf {
    items: Vec<ShelfItem>,
}

impl Shelf {
    /// Add local `file://` URIs. URIs already present move to the front.
    /// Files that do not fit are refused with `LimitsExceeded`; non-file URIs
    /// are skipped and reported with `InvalidArgs` once the rest are added.
    pub fn add(&mut self, uris: &[String], now_ms: i64) -> Result<()> {
        let mut invalid: Vec<String> = Vec::new();
        let mut overflow = false;
        for uri in uris {
            if !uri.starts_with("file://") {
                invalid.push(uri.clone());
                continue;
            }
            if self.items.iter().any(|i| i.uri == *uri) {
                self.move_to_front(uri, now_ms);
                continue;
            }
            if self.items.len() >= MAX_FILES {
                overflow = true;
                continue;
            }
            self.items.push(ShelfItem {
                uri: uri.clone(),
                name: uri_name(uri),
                added_at_ms: now_ms,
            });
        }
        self.items.sort_by_key(|i| std::cmp::Reverse(i.added_at_ms));
        if overflow {
            return Err(Error::LimitsExceeded(format!("shelf holds {MAX_FILES} files")));
        }
        if !invalid.is_empty() {
            return Err(Error::InvalidArgs(format!(
                "not local files: {}",
                invalid.join(", ")
            )));
        }
        Ok(())
    }

    fn move_to_front(&mut self, uri: &str, now_ms: i64) {
        if let Some(i) = self.items.iter_mut().find(|i| i.uri == uri) {
            i.added_at_ms = now_ms;
        }
        self.items.sort_by_key(|i| std::cmp::Reverse(i.added_at_ms));
    }

    pub fn remove(&mut self, uri: &str) -> Result<()> {
        let n = self.items.len();
        self.items.retain(|i| i.uri != uri);
        if self.items.len() == n {
            return Err(Error::InvalidArgs("not on the shelf".into()));
        }
        Ok(())
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Drop items whose files no longer exist. `exists` is supplied by the
    /// caller (daemon checks paths with a 2 s grace for network mounts).
    pub fn refresh(&mut self, exists: impl Fn(&str) -> bool) {
        self.items.retain(|i| exists(&i.uri));
    }

    pub fn items(&self) -> &[ShelfItem] {
        &self.items
    }
}

/// Last path segment of a file URI, percent-decoded best-effort.
pub fn uri_name(uri: &str) -> String {
    let path = uri.strip_prefix("file://").unwrap_or(uri);
    let last = path.rsplit('/').next().unwrap_or(path);
    let mut out = String::with_capacity(last.len());
    let bytes = last.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&last[i + 1..i + 3], 16) {
                out.push(v as char);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    if out.is_empty() {
        "/".to_string()
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(n: &str) -> String {
        format!("file:///home/user/{n}")
    }

    #[test]
    fn add_six_then_overflow() {
        let mut s = Shelf::default();
        for i in 0..6 {
            s.add(&[u(&format!("f{i}"))], i).unwrap();
        }
        assert!(matches!(s.add(&[u("f6")], 6), Err(Error::LimitsExceeded(_))));
        assert_eq!(s.items().len(), 6);
    }

    #[test]
    fn re_add_moves_to_front() {
        let mut s = Shelf::default();
        s.add(&[u("a")], 1).unwrap();
        s.add(&[u("b")], 2).unwrap();
        s.add(&[u("a")], 3).unwrap();
        assert_eq!(s.items()[0].name, "a");
        assert_eq!(s.items().len(), 2);
    }

    #[test]
    fn non_file_rejected_but_others_added() {
        let mut s = Shelf::default();
        let r = s.add(&[u("ok"), "https://x/y".to_string()], 1);
        assert!(matches!(r, Err(Error::InvalidArgs(_))));
        assert_eq!(s.items().len(), 1);
    }

    #[test]
    fn remove_clear_refresh() {
        let mut s = Shelf::default();
        s.add(&[u("a"), u("b")], 1).unwrap();
        s.remove(&u("a")).unwrap();
        assert!(s.remove(&u("a")).is_err());
        s.refresh(|uri| uri.ends_with("b"));
        assert_eq!(s.items().len(), 1);
        s.clear();
        assert!(s.items().is_empty());
    }

    #[test]
    fn uri_name_decodes_percent() {
        assert_eq!(uri_name("file:///home/u/My%20Song.mp3"), "My Song.mp3");
    }
}
