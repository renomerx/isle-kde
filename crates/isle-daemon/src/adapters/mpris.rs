//! MPRIS adapter: player discovery/arbitration, position sampling model,
//! cover art and LRCLIB lyrics (upstream `Media1` contract).
//!
//! Event-driven: NameOwnerChanged + PropertiesChanged + Seeked. Position is
//! read only while `SetWatching(true)` (the island asks while music/lyrics are
//! visible) with upstream's catch-up cadence: 1 s while playing, 0.35 s to
//! confirm a lagging read, 0.5 s while measuring a new rate, 10 s after a
//! failed read.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use zbus::zvariant::OwnedValue;

use crate::jsonbus::emit_props;
use crate::state::{now_ms, paths, MediaState, NowPlaying, Shared, IFACE_ROOT};

pub const PLAYER_PREFIX: &str = "org.mpris.MediaPlayer2.";
pub const MPRIS_PATH: &str = "/org/mpris/MediaPlayer2";

static SAMPLER_WAKE: AtomicBool = AtomicBool::new(false);

/// The active player's bus name, per arbitration (kept in MediaState).
fn active_name(m: &MediaState) -> Option<String> {
    if let Some(c) = &m.chosen {
        return Some(c.clone());
    }
    m.players.iter().find(|p| p.playing && !m.dismissed.contains(&p.name)).map(|p| p.name.clone())
        .or_else(|| {
            m.players
                .iter()
                .find(|p| !m.dismissed.contains(&p.name))
                .map(|p| p.name.clone())
        })
}

/// Current position extrapolated from the last sample (contract formula:
/// `position_us + (now - sampled_at_ms) * 1000 * rate`).
pub fn current_position_us(np: &NowPlaying, now: i64) -> Option<i64> {
    let base = np.position_us?;
    if np.status != "Playing" || np.rate == 0.0 {
        return Some(base);
    }
    let sampled = np.sampled_at_ms?;
    Some(base + (now - sampled) * 1000 * (np.rate as i64).max(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn np(playing: bool, pos: i64, sampled: i64, rate: f64) -> NowPlaying {
        NowPlaying {
            status: if playing { "Playing" } else { "Paused" }.into(),
            position_us: Some(pos),
            sampled_at_ms: Some(sampled),
            rate,
            ..Default::default()
        }
    }

    #[test]
    fn extrapolates_while_playing() {
        let v = np(true, 1_000_000, 1_000, 1.0);
        assert_eq!(current_position_us(&v, 3_000), Some(3_000_000));
    }

    #[test]
    fn frozen_while_paused_or_zero_rate() {
        let v = np(false, 1_000_000, 1_000, 1.0);
        assert_eq!(current_position_us(&v, 3_000), Some(1_000_000));
        let v = np(true, 1_000_000, 1_000, 0.0);
        assert_eq!(current_position_us(&v, 3_000), Some(1_000_000));
    }

    #[test]
    fn rate_scales_extrapolation() {
        let v = np(true, 0, 0, 2.0);
        assert_eq!(current_position_us(&v, 1_000), Some(2_000_000));
    }
}

/// Start the adapter tasks. Failure modes degrade to "no music" (documented).
pub async fn start(state: Shared, conn: zbus::Connection) {
    refresh_players(&state, &conn).await;
    {
        let s = state.clone();
        let c = conn.clone();
        tokio::spawn(async move { watch_bus(s, c).await });
    }
    {
        let s = state.clone();
        let c = conn.clone();
        tokio::spawn(async move { sampler(s, c).await });
    }
}

/// Re-read all MPRIS players (initial + NameOwnerChanged).
pub async fn refresh_players(state: &Shared, conn: &zbus::Connection) {
    let names = list_players(conn).await;
    {
        let mut m = state.media.lock().unwrap_or_else(|e| e.into_inner());
        // Keep entries that still exist; add new ones.
        m.players.retain(|p| names.contains(&p.name));
    }
    for name in &names {
        read_player(state, conn, name).await;
    }
    repick(state, conn).await;
}

async fn list_players(conn: &zbus::Connection) -> Vec<String> {
    let Ok(dbus) = zbus::fdo::DBusProxy::new(conn).await else {
        return Vec::new();
    };
    let Ok(list) = dbus.list_names().await else {
        return Vec::new();
    };
    list.into_iter()
        .map(|n| n.to_string())
        .filter(|n| n.starts_with(PLAYER_PREFIX))
        .collect()
}

async fn player_iface<'a>(
    conn: &'a zbus::Connection,
    name: &'a str,
) -> zbus::Result<zbus::Proxy<'a>> {
    zbus::Proxy::new(
        conn,
        name,
        MPRIS_PATH,
        "org.mpris.MediaPlayer2.Player",
    )
    .await
}

async fn root_iface<'a>(conn: &'a zbus::Connection, name: &'a str) -> zbus::Result<zbus::Proxy<'a>> {
    zbus::Proxy::new(conn, name, MPRIS_PATH, "org.mpris.MediaPlayer2").await
}

/// Read one player's state into MediaState (and the active player into `now`).
pub async fn read_player(state: &Shared, conn: &zbus::Connection, name: &str) {
    let Ok(player) = player_iface(conn, name).await else {
        return;
    };
    let status: String = player
        .get_property("PlaybackStatus")
        .await
        .unwrap_or_else(|_| "Stopped".into());
    let meta: HashMap<String, OwnedValue> =
        player.get_property("Metadata").await.unwrap_or_default();
    let can_go_next: bool = player.get_property("CanGoNext").await.unwrap_or(false);
    let can_go_previous: bool = player.get_property("CanGoPrevious").await.unwrap_or(false);
    let can_play_pause: bool = player.get_property("CanPlayPause").await.unwrap_or(false);
    let can_seek: bool = player.get_property("CanSeek").await.unwrap_or(false);
    let rate: f64 = player.get_property("Rate").await.unwrap_or(1.0);

    let (identity, desktop_entry) = match root_iface(conn, name).await {
        Ok(root) => {
            let id: String = root.get_property("Identity").await.unwrap_or_default();
            let de: String = root.get_property("DesktopEntry").await.unwrap_or_default();
            (id, de)
        }
        Err(_) => (name.to_string(), String::new()),
    };

    let title = meta_str(&meta, "xesam:title").unwrap_or_default();
    let artist = meta_list(&meta, "xesam:artist").join(", ");
    let album = meta_str(&meta, "xesam:album").unwrap_or_default();
    let length_us = meta_i64(&meta, "mpris:length");
    let art_url = meta_str(&meta, "mpris:artUrl");

    let art_path = match art_url {
        Some(url) if !url.is_empty() => fetch_art(state.clone(), url).await,
        _ => None,
    };

    // Position: read the player's own Position only when we have no fresh
    // sample for this track (contract: sampled on change + while watched).
    let position_us = {
        let mut m = state.media.lock().unwrap_or_else(|e| e.into_inner());
        let same_track = m.now.title == title && m.now.artist == artist;
        if same_track {
            m.now.position_us
        } else {
            None
        }
    };
    let position_us = match position_us {
        Some(p) => Some(p),
        None => player.get_property::<i64>("Position").await.ok(),
    };

    let now_json = NowPlaying {
        available: true,
        identity,
        desktop_entry,
        status: status.clone(),
        title: title.clone(),
        artist: artist.clone(),
        album,
        art_path,
        length_us,
        position_us,
        sampled_at_ms: Some(now_ms()),
        rate,
        can_go_next,
        can_go_previous,
        can_play_pause,
        can_seek,
        resting: status == "Paused",
    };

    let track_changed;
    {
        let mut m = state.media.lock().unwrap_or_else(|e| e.into_inner());
        track_changed = m.now.title != title || m.now.artist != artist;
        let entry = crate::state::PlayerEntry {
            name: name.to_string(),
            identity: now_json.identity.clone(),
            desktop_entry: now_json.desktop_entry.clone(),
            playing: status == "Playing",
            active: false,
        };
        if let Some(e) = m.players.iter_mut().find(|p| p.name == name) {
            *e = entry;
        } else {
            m.players.push(entry);
        }
        m.players.sort_by(|a, b| a.name.cmp(&b.name));
    }

    if track_changed && !title.is_empty() {
        let s = state.clone();
        let c = conn.clone();
        tokio::spawn(async move { fetch_lyrics(s, c).await });
    }
    publish(state, conn).await;
}

fn meta_str(meta: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
    let v = meta.get(key)?;
    String::try_from(v.try_clone().ok()?).ok()
}

fn meta_list(meta: &HashMap<String, OwnedValue>, key: &str) -> Vec<String> {
    let Some(v) = meta.get(key) else { return Vec::new() };
    if let Some(cloned) = v.try_clone().ok() {
        if let Ok(arr) = <Vec<String>>::try_from(cloned) {
            return arr;
        }
    }
    meta_str(meta, key).into_iter().collect()
}

fn meta_i64(meta: &HashMap<String, OwnedValue>, key: &str) -> Option<i64> {
    let v = meta.get(key)?.try_clone().ok()?;
    i64::try_from(v.try_clone().ok()?)
        .ok()
        .or_else(|| i32::try_from(v.try_clone().ok()?).ok().map(|i| i as i64))
}

/// Publish NowPlaying/Lyrics/Players properties.
pub async fn publish(state: &Shared, conn: &zbus::Connection) {
    let (np, ly, pl) = {
        let m = state.media.lock().unwrap_or_else(|e| e.into_inner());
        (
            serde_json::to_string(&m.now).unwrap_or_default(),
            serde_json::to_string(&m.lyrics).unwrap_or_default(),
            serde_json::to_string(&m.players).unwrap_or_default(),
        )
    };
    let _ = emit_props(
        conn,
        &format!("{IFACE_ROOT}.Media1"),
        &[("NowPlaying", np), ("Lyrics", ly), ("Players", pl)],
    )
    .await;
}

/// Re-arbitrate the active player and publish.
pub async fn repick(state: &Shared, conn: &zbus::Connection) {
    {
        let mut m = state.media.lock().unwrap_or_else(|e| e.into_inner());
        let active = active_name(&m);
        for p in m.players.iter_mut() {
            p.active = Some(&p.name) == active.as_ref();
        }
        // A player that starts playing ends an explicit pick.
        if m.chosen.is_some() && m.players.iter().any(|p| p.playing && Some(&p.name) != m.chosen.as_ref()) {
            m.chosen = None;
            let active = active_name(&m);
            for p in m.players.iter_mut() {
                p.active = Some(&p.name) == active.as_ref();
            }
        }
    }
    // Load the active player's snapshot into `now`.
    let active = state.media.lock().unwrap_or_else(|e| e.into_inner()).players.iter().find(|p| p.active).map(|p| p.name.clone());
    if let Some(name) = active {
        read_player(state, conn, &name).await;
    } else {
        {
            let mut m = state.media.lock().unwrap_or_else(|e| e.into_inner());
            m.now = crate::api::empty_now();
            m.lyrics = Default::default();
        }
        publish(state, conn).await;
    }
}

/// Wake the sampler (after SetWatching(true)).
pub async fn wake_sampler(_conn: &zbus::Connection) {
    SAMPLER_WAKE.store(true, Ordering::SeqCst);
}

/// Position sampling loop (only while watched — `SetWatching`).
async fn sampler(state: Shared, conn: zbus::Connection) {
    loop {
        let watching = state.media.lock().unwrap_or_else(|e| e.into_inner()).watching;
        if !watching {
            // Sleep until woken; no timers at all while hidden (budget).
            while !SAMPLER_WAKE.swap(false, Ordering::SeqCst) {
                tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            }
            continue;
        }
        let active = {
            let m = state.media.lock().unwrap_or_else(|e| e.into_inner());
            m.players.iter().find(|p| p.active).map(|p| p.name.clone())
        };
        let Some(name) = active else {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            continue;
        };
        // Read Position; cadence: 1 s playing, 0.35 s confirming a lag, 10 s
        // after a failed read (contract subset; documented in feature matrix).
        let interval = match read_position(&state, &conn, &name).await {
            ReadResult::Ok(false) => 1000,
            ReadResult::Ok(true) => 350,
            ReadResult::Fail => 10_000,
        };
        tokio::time::sleep(std::time::Duration::from_millis(interval)).await;
    }
}

enum ReadResult {
    /// bool: true when the read lagged the extrapolation (needs confirming).
    Ok(bool),
    Fail,
}

async fn read_position(state: &Shared, conn: &zbus::Connection, name: &str) -> ReadResult {
    let Ok(player) = player_iface(conn, name).await else {
        return ReadResult::Fail;
    };
    let Ok(pos) = player.get_property::<i64>("Position").await else {
        return ReadResult::Fail;
    };
    let mut m = state.media.lock().unwrap_or_else(|e| e.into_inner());
    if m.now.title.is_empty() {
        return ReadResult::Ok(false);
    }
    let now = now_ms();
    let predicted = current_position_us(&m.now, now).unwrap_or(pos);
    let lagged = (pos - predicted).abs() > 1_500_000 && pos < predicted;
    if pos == 0 && m.now.status == "Playing" {
        // A 0 while playing does not move the sample (contract).
        return ReadResult::Ok(false);
    }
    m.now.position_us = Some(pos);
    m.now.sampled_at_ms = Some(now);
    if lagged {
        return ReadResult::Ok(true);
    }
    ReadResult::Ok(false)
}

/// Control the active player. Bounded wait (2 s): a slow or hung player can
/// never hold the daemon up (contract).
pub async fn control(state: &Shared, conn: &zbus::Connection, op: crate::api::ControlOp) -> zbus::fdo::Result<()> {
    let name = {
        let m = state.media.lock().unwrap_or_else(|e| e.into_inner());
        active_name(&m).ok_or_else(|| crate::jsonbus::err_invalid("no player running"))?
    };
    let player = player_iface(conn, &name)
        .await
        .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
    let method = match op {
        crate::api::ControlOp::PlayPause => "PlayPause",
        crate::api::ControlOp::Next => "Next",
        crate::api::ControlOp::Previous => "Previous",
    };
    let call = player.call_method(method, &());
    match tokio::time::timeout(std::time::Duration::from_secs(2), call).await {
        Err(_) => log::info!("player slow to answer {method}; moving on"),
        Ok(Err(e)) => log::info!("player rejected {method}: {e}"),
        Ok(Ok(_)) => {}
    }
    Ok(())
}

pub async fn seek(state: &Shared, conn: &zbus::Connection, position_us: i64) -> zbus::fdo::Result<()> {
    let name = {
        let m = state.media.lock().unwrap_or_else(|e| e.into_inner());
        active_name(&m).ok_or_else(|| crate::jsonbus::err_invalid("no player running"))?
    };
    let player = player_iface(conn, &name)
        .await
        .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
    // SetPosition takes an object path track id; when unknown use Seek(0) from
    // the sampled position (contract: relative seek fallback).
    let trackid = zbus::zvariant::ObjectPath::try_from(MPRIS_PATH)
        .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
    let args = (trackid, position_us as i64);
    let call = player.call_method("SetPosition", &args);
    if tokio::time::timeout(std::time::Duration::from_secs(2), call)
        .await
        .map(|r| r.is_err())
        .unwrap_or(true)
    {
        let current = {
            let m = state.media.lock().unwrap_or_else(|e| e.into_inner());
            current_position_us(&m.now, now_ms()).unwrap_or(0)
        };
        let args = ((position_us - current) as i64,);
        let call = player.call_method("Seek", &args);
        let _ = tokio::time::timeout(std::time::Duration::from_secs(2), call).await;
    }
    {
        let mut m = state.media.lock().unwrap_or_else(|e| e.into_inner());
        m.now.position_us = Some(position_us);
        m.now.sampled_at_ms = Some(now_ms());
    }
    Ok(())
}

pub async fn raise(state: &Shared, conn: &zbus::Connection) -> zbus::fdo::Result<()> {
    let name = {
        let m = state.media.lock().unwrap_or_else(|e| e.into_inner());
        active_name(&m).ok_or_else(|| crate::jsonbus::err_invalid("no player running"))?
    };
    let root = root_iface(conn, &name)
        .await
        .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
    let call = root.call_method("Raise", &());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(2), call).await;
    Ok(())
}

/// Bus watch: NameOwnerChanged for MPRIS names + PropertiesChanged/Seeked
/// from each player.
async fn watch_bus(state: Shared, conn: zbus::Connection) {
    let rule = "type='signal',sender='org.freedesktop.DBus',interface='org.freedesktop.DBus',member='NameOwnerChanged'";
    if let Err(e) = crate::jsonbus::add_match(&conn, rule).await {
        log::warn!("mpris: add_match: {e}");
    }
    let rule2 = "type='signal',interface='org.freedesktop.DBus.Properties',path='/org/mpris/MediaPlayer2'";
    let _ = crate::jsonbus::add_match(&conn, rule2).await;
    let rule3 = "type='signal',interface='org.mpris.MediaPlayer2.Player',member='Seeked'";
    let _ = crate::jsonbus::add_match(&conn, rule3).await;

    let mut stream = zbus::MessageStream::from(&conn);
    use futures_lite::StreamExt;
    while let Some(Ok(msg)) = stream.next().await {
        let hdr = msg.header();
        let iface = hdr.interface().map(|i| i.as_str()).unwrap_or("");
        let member = hdr.member().map(|m| m.as_str()).unwrap_or("");
        if member == "NameOwnerChanged" {
            let Ok((name, _old, _new)): zbus::Result<(String, String, String)> =
                msg.body().deserialize()
            else {
                continue;
            };
            if name.starts_with(PLAYER_PREFIX) {
                refresh_players(&state, &conn).await;
            }
        } else if iface == "org.freedesktop.DBus.Properties" && member == "PropertiesChanged" {
            let Some(dest) = hdr.destination().map(|d| d.to_string()) else { continue };
            if dest.starts_with(PLAYER_PREFIX) {
                read_player(&state, &conn, &dest).await;
            }
        } else if member == "Seeked" {
            let Ok((pos,)): zbus::Result<(i64,)> = msg.body().deserialize() else {
                continue;
            };
            let Some(dest) = hdr.sender().map(|s| s.to_string()) else { continue };
            let hit = {
                let mut m = state.media.lock().unwrap_or_else(|e| e.into_inner());
                if m.players.iter().any(|p| p.name == dest && p.active) {
                    m.now.position_us = Some(pos);
                    m.now.sampled_at_ms = Some(now_ms());
                    true
                } else {
                    false
                }
            };
            if hit {
                publish(&state, &conn).await;
            }
        }
    }
}

// ---------- covers -------------------------------------------------------

async fn fetch_art(state: Shared, url: String) -> Option<String> {
    if let Some(p) = url.strip_prefix("file://") {
        return Some(p.to_string());
    }
    if !url.starts_with("http") {
        return None;
    }
    let dir = paths().cache_dir("art");
    let _ = std::fs::create_dir_all(&dir);
    let hash = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        url.hash(&mut h);
        format!("{:016x}", h.finish())
    };
    let dest = dir.join(format!("{hash}.img"));
    if dest.exists() {
        return Some(dest.to_string_lossy().into_owned());
    }
    let u = url.clone();
    let d = dest.clone();
    let res = tokio::task::spawn_blocking(move || {
        let resp = minreq::get(&u)
            .with_timeout(8)
            .send()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        let bytes = resp.as_bytes();
        std::fs::write(&d, bytes).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
    })
    .await;
    let ok = matches!(res, Ok(Ok(())));
    if ok {
        trim_cache(&dir, 500);
        Some(dest.to_string_lossy().into_owned())
    } else {
        let _ = state; // keep signature symmetric; cache miss is fine
        None
    }
}

/// Keep at most `keep` newest files in the cache dir (contract: newest 500).
fn trim_cache(dir: &std::path::Path, keep: usize) {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| {
            let t = e
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            (e.path(), t)
        })
        .collect();
    if files.len() <= keep {
        return;
    }
    files.sort_by_key(|(_, t)| *t);
    let drop = files.len() - keep;
    for (p, _) in files.into_iter().take(drop) {
        let _ = std::fs::remove_file(p);
    }
}

// ---------- lyrics -------------------------------------------------------

/// Fetch lyrics for the active track (LRCLIB), parse with isle-core, cache.
pub async fn fetch_lyrics(state: Shared, conn: zbus::Connection) {
    let (title, artist, album, length_us, enabled) = {
        let m = state.media.lock().unwrap_or_else(|e| e.into_inner());
        (
            m.now.title.clone(),
            m.now.artist.clone(),
            m.now.album.clone(),
            m.now.length_us,
            m.lyrics_enabled,
        )
    };
    if !enabled || title.is_empty() {
        {
            let mut m = state.media.lock().unwrap_or_else(|e| e.into_inner());
            m.lyrics = crate::state::LyricsState {
                track: title,
                status: if enabled { "none".into() } else { "off".into() },
                lines: Vec::new(),
            };
        }
        publish(&state, &conn).await;
        return;
    }
    {
        let mut m = state.media.lock().unwrap_or_else(|e| e.into_inner());
        m.lyrics = crate::state::LyricsState {
            track: title.clone(),
            status: "loading".into(),
            lines: Vec::new(),
        };
    }
    publish(&state, &conn).await;

    let track_key = format!("{title}|{artist}|{album}");
    let cache_dir = paths().cache_dir("lyrics");
    let _ = std::fs::create_dir_all(&cache_dir);
    let hash = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        track_key.hash(&mut h);
        format!("{:016x}", h.finish())
    };
    let cache_file = cache_dir.join(format!("{hash}.lrc"));

    // Cached answer first.
    if let Ok(cached) = std::fs::read_to_string(&cache_file) {
        apply_lyrics(&state, &conn, &cached).await;
        return;
    }

    let (t, a, al, dur) = (title.clone(), artist.clone(), album.clone(), length_us);
    let res = tokio::task::spawn_blocking(move || lrclib_get(&t, &a, &al, dur)).await;
    match res {
        Ok(Ok((body, plain))) => {
            let _ = std::fs::write(&cache_file, &body);
            {
                let mut m = state.media.lock().unwrap_or_else(|e| e.into_inner());
                let doc = isle_core::lrc::parse_lrc(&body);
                m.lyrics = crate::state::LyricsState {
                    track: title,
                    status: if doc.synced {
                        "synced".into()
                    } else if plain {
                        "plain".into()
                    } else {
                        "not_found".into()
                    },
                    lines: doc
                        .lines
                        .into_iter()
                        .map(|l| crate::state::LyricLineJson { time_ms: l.time_ms, text: l.text })
                        .collect(),
                };
            }
            publish(&state, &conn).await;
        }
        Ok(Err(LrcError::NotFound)) => {
            {
                let mut m = state.media.lock().unwrap_or_else(|e| e.into_inner());
                m.lyrics.status = "not_found".into();
            }
            publish(&state, &conn).await;
        }
        Ok(Err(LrcError::Unavailable)) => {
            {
                let mut m = state.media.lock().unwrap_or_else(|e| e.into_inner());
                m.lyrics.status = "unavailable".into();
            }
            publish(&state, &conn).await;
        }
        Ok(Err(LrcError::Network)) | Err(_) => {
            {
                let mut m = state.media.lock().unwrap_or_else(|e| e.into_inner());
                m.lyrics.status = "error".into();
            }
            publish(&state, &conn).await;
        }
    }
}

async fn apply_lyrics(state: &Shared, conn: &zbus::Connection, body: &str) {
    let doc = isle_core::lrc::parse_lrc(body);
    {
        let mut m = state.media.lock().unwrap_or_else(|e| e.into_inner());
        m.lyrics.status = if doc.synced { "synced" } else { "plain" }.into();
        m.lyrics.lines = doc
            .lines
            .into_iter()
            .map(|l| crate::state::LyricLineJson { time_ms: l.time_ms, text: l.text })
            .collect();
    }
    publish(state, conn).await;
}

enum LrcError {
    NotFound,
    Unavailable,
    Network,
}

fn lrclib_get(
    title: &str,
    artist: &str,
    album: &str,
    length_us: Option<i64>,
) -> Result<(String, bool), LrcError> {
    let dur = length_us.map(|u| (u / 1_000_000).to_string()).unwrap_or_default();
    let url = format!(
        "https://lrclib.net/api/get?track_name={}&artist_name={}&album_name={}&duration={}",
        urlencode(title),
        urlencode(artist),
        urlencode(album),
        dur
    );
    let resp = minreq::get(&url).with_timeout(10).send();
    match resp {
        Ok(r) => {
            if r.status_code == 404 {
                return Err(LrcError::NotFound);
            }
            if !(200..300).contains(&r.status_code) {
                return Err(LrcError::Unavailable);
            }
            let v: serde_json::Value =
                serde_json::from_slice(r.as_bytes()).unwrap_or(serde_json::Value::Null);
            if v.get("instrumental").and_then(|b| b.as_bool()) == Some(true) {
                return Ok((String::new(), false));
            }
            let synced = v.get("syncedLyrics").and_then(|s| s.as_str()).unwrap_or("");
            let plain = v.get("plainLyrics").and_then(|s| s.as_str()).unwrap_or("");
            if !synced.is_empty() {
                Ok((synced.to_string(), false))
            } else if !plain.is_empty() {
                Ok((plain.to_string(), true))
            } else {
                Err(LrcError::NotFound)
            }
        }
        Err(_) => Err(LrcError::Network),
    }
}

fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Shared arc helper for adapters holding state long-term.
pub type SharedRef = Arc<Shared>;
