//! Atomic JSON persistence with corrupt-file set-aside.
//!
//! Contract (product spec §7): state files survive reboots and power cuts
//! (tmp file + fsync + rename), and a corrupt file is moved aside — never
//! lost silently.

use serde::{de::DeserializeOwned, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Outcome of a load attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadStatus {
    Loaded,
    Created,
    /// The file existed but did not parse; it was moved to `<name>.corrupt-<ts>`.
    Recovered,
}

/// Write `value` to `path` atomically (tmp + fsync + rename + dir fsync).
pub fn save_json<T: Serialize>(path: &Path, value: &T) -> crate::Result<()> {
    let dir = path
        .parent()
        .ok_or_else(|| crate::Error::Io("no parent directory".into()))?;
    fs::create_dir_all(dir).map_err(|e| crate::Error::Io(e.to_string()))?;
    let tmp = path.with_extension("tmp");
    {
        let mut f = File::create(&tmp).map_err(|e| crate::Error::Io(e.to_string()))?;
        let data = serde_json::to_vec_pretty(value)
            .map_err(|e| crate::Error::Io(e.to_string()))?;
        f.write_all(&data).map_err(|e| crate::Error::Io(e.to_string()))?;
        f.sync_all().map_err(|e| crate::Error::Io(e.to_string()))?;
    }
    fs::rename(&tmp, path).map_err(|e| crate::Error::Io(e.to_string()))?;
    // Best-effort directory durability.
    if let Ok(d) = File::open(dir) {
        let _ = d.sync_all();
    }
    Ok(())
}

/// Load JSON from `path`, returning the value plus a status. A missing file
/// yields `T::default()` and `Created`; a corrupt file is set aside as
/// `<name>.corrupt-<timestamp>` and yields the default with `Recovered`.
pub fn load_json<T: DeserializeOwned + Default>(path: &Path) -> (T, LoadStatus) {
    match fs::read(path) {
        Err(_) => (T::default(), LoadStatus::Created),
        Ok(bytes) => match serde_json::from_slice::<T>(&bytes) {
            Ok(v) => (v, LoadStatus::Loaded),
            Err(_) => {
                let ts = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis())
                    .unwrap_or(0);
                let mut aside: PathBuf = path.as_os_str().to_os_string().into();
                aside.set_file_name(format!(
                    "{}.corrupt-{ts}",
                    path.file_name()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "data".into())
                ));
                let _ = fs::rename(path, &aside);
                (T::default(), LoadStatus::Recovered)
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Serialize, Deserialize, Default, PartialEq, Debug)]
    struct Sample {
        n: u32,
        s: String,
    }

    #[test]
    fn round_trip_atomic_save() {
        let dir = std::env::temp_dir().join(format!("isle-store-{}", std::process::id()));
        let path = dir.join("sample.json");
        let v = Sample { n: 7, s: "hi".into() };
        save_json(&path, &v).unwrap();
        let (got, status) = load_json::<Sample>(&path);
        assert_eq!(status, LoadStatus::Loaded);
        assert_eq!(got, v);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_file_creates_default() {
        let dir = std::env::temp_dir().join(format!("isle-store-missing-{}", std::process::id()));
        let (got, status) = load_json::<Sample>(&dir.join("nope.json"));
        assert_eq!(status, LoadStatus::Created);
        assert_eq!(got, Sample::default());
    }

    #[test]
    fn corrupt_file_is_set_aside_not_lost() {
        let dir = std::env::temp_dir().join(format!("isle-store-corrupt-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bad.json");
        fs::write(&path, b"{ this is not json").unwrap();
        let (got, status) = load_json::<Sample>(&path);
        assert_eq!(status, LoadStatus::Recovered);
        assert_eq!(got, Sample::default());
        assert!(!path.exists(), "corrupt file must be moved away");
        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains("corrupt"))
            .collect();
        assert_eq!(leftovers.len(), 1, "corrupt file must be preserved aside");
        let _ = fs::remove_dir_all(&dir);
    }
}
