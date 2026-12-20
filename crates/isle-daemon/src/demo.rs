//! Demo mode: a non-invasive simulated event source (Milestone M4/E11).
//!
//! With `isled --demo`, no system adapters run: music, lyrics, notifications,
//! volume, battery and network are simulated on the same channels real
//! adapters use. Nothing outside Isle is touched — before enabling real
//! integrations, this is the safe default showcase.

use crate::jsonbus::{emit_props, emit_signal};
use crate::state::{BatteryState, LyricsState, NetworkState, Note, NowPlaying, Shared, IFACE_ROOT};

const SONGS: &[(&str, &str, &str)] = &[
    ("Midnight Compiler", "The Kernel Panics", "Runtime"),
    ("Segfault Lullaby", "Null Pointers", "Heap of Love"),
    ("Wayland Waltz", "Compositor Choir", "Layer Shell"),
];

pub async fn run(state: Shared, conn: zbus::Connection) {
    log::info!("demo mode: simulated events only — no system integration");
    let mut tick: u64 = 0;
    loop {
        tick += 1;
        simulate(&state, &conn, tick).await;
        tokio::time::sleep(std::time::Duration::from_secs(4)).await;
    }
}

async fn simulate(state: &Shared, conn: &zbus::Connection, tick: u64) {
    let idx = ((tick - 1) / 3) as usize % SONGS.len();
    let (title, artist, album) = SONGS[idx];
    let new_track = tick % 3 == 1;

    {
        let mut m = state.media.lock().unwrap_or_else(|e| e.into_inner());
        let pos = ((tick % 3) * 4 * 1000_000) as i64;
        m.now = NowPlaying {
            available: true,
            identity: "Demo Player (simulated)".into(),
            desktop_entry: "isle-demo".into(),
            status: "Playing".into(),
            title: title.into(),
            artist: artist.into(),
            album: album.into(),
            art_path: None,
            length_us: Some(212 * 1_000_000),
            position_us: Some(pos),
            sampled_at_ms: Some(crate::state::now_ms()),
            rate: 1.0,
            can_go_next: true,
            can_go_previous: true,
            can_play_pause: true,
            can_seek: true,
            resting: false,
        };
        if new_track {
            m.lyrics = LyricsState {
                track: title.into(),
                status: "synced".into(),
                lines: vec![
                    crate::state::LyricLineJson { time_ms: 0, text: format!("♪ {title}") },
                    crate::state::LyricLineJson { time_ms: 4_000, text: format!("by {artist}") },
                    crate::state::LyricLineJson { time_ms: 9_000, text: "simulated in demo mode".into() },
                    crate::state::LyricLineJson { time_ms: 15_000, text: "♪ …".into() },
                ],
            };
        }
        m.players = vec![crate::state::PlayerEntry {
            name: "demo".into(),
            identity: "Demo Player (simulated)".into(),
            desktop_entry: "isle-demo".into(),
            playing: true,
            active: true,
        }];
    }
    let (np, ly, pl) = crate::api::media_json(&state.media.lock().unwrap_or_else(|e| e.into_inner()));
    let _ = emit_props(
        conn,
        &format!("{IFACE_ROOT}.Media1"),
        &[("NowPlaying", np), ("Lyrics", ly), ("Players", pl)],
    )
    .await;

    if tick % 5 == 2 {
        let note = Note {
            id: tick,
            app: "demo".into(),
            app_icon: "dialog-information".into(),
            summary: "Simulated notification".into(),
            body: format!("Demo event #{tick} — real mode shows your apps' notifications."),
            actions: vec![],
            at_ms: crate::state::now_ms(),
            read: false,
            resident: false,
        };
        {
            let mut n = state.notify.lock().unwrap_or_else(|e| e.into_inner());
            n.items.push_front(note.clone());
            while n.items.len() > crate::state::NotifyState::MAX {
                n.items.pop_back();
            }
        }
        let json = serde_json::to_value(&note).unwrap_or_default().to_string();
        let _ = emit_signal(conn, &format!("{IFACE_ROOT}.Notify1"), "Incoming", &json).await;
        let items = {
            let n = state.notify.lock().unwrap_or_else(|e| e.into_inner());
            serde_json::to_string(&n.items).unwrap_or_default()
        };
        let _ = emit_props(conn, &format!("{IFACE_ROOT}.Notify1"), &[("Items", items)]).await;
    }

    {
        let mut v = state.volume.lock().unwrap_or_else(|e| e.into_inner());
        v.available = true;
        v.percent = 30 + ((tick * 7) % 50) as i32;
        v.muted = false;
        v.sink_name = "demo-sink".into();
    }
    let st = {
        let v = state.volume.lock().unwrap_or_else(|e| e.into_inner());
        serde_json::to_string(&*v).unwrap_or_default()
    };
    let _ = emit_props(conn, &format!("{IFACE_ROOT}.Volume1"), &[("State", st.clone())]).await;
    let _ = emit_signal(conn, &format!("{IFACE_ROOT}.Volume1"), "Changed", &st).await;

    {
        let mut s = state.system.lock().unwrap_or_else(|e| e.into_inner());
        s.battery = Some(BatteryState {
            percent: 40 + ((tick * 3) % 55) as i32,
            plugged: tick % 7 < 3,
            charging: tick % 7 < 3,
        });
        s.network = NetworkState {
            connected: true,
            connection: "Demo Network (simulated)".into(),
            name: "Demo Network (simulated)".into(),
        };
        s.bluetooth = vec![crate::state::BtDevice {
            path: "/demo/headphones".into(),
            name: "Demo Buds".into(),
            icon: "audio-headphones".into(),
            battery: Some(72),
            connected: true,
        }];
    }
    let sys = {
        let s = state.system.lock().unwrap_or_else(|e| e.into_inner());
        serde_json::json!({
            "battery": s.battery, "network": s.network, "bluetooth": s.bluetooth,
            "camera_in_use": s.camera_in_use, "fullscreen": s.fullscreen,
        })
        .to_string()
    };
    let _ = emit_props(conn, &format!("{IFACE_ROOT}.System1"), &[("State", sys.clone())]).await;
    let _ = emit_signal(conn, &format!("{IFACE_ROOT}.System1"), "Event", &sys).await;

    {
        let mut b = state.brightness.lock().unwrap_or_else(|e| e.into_inner());
        b.available = true;
        b.percent = 55;
        b.device = "demo-backlight".into();
    }
    let bs = {
        let b = state.brightness.lock().unwrap_or_else(|e| e.into_inner());
        serde_json::to_string(&*b).unwrap_or_default()
    };
    let _ = emit_props(conn, &format!("{IFACE_ROOT}.Brightness1"), &[("State", bs.clone())]).await;
    let _ = emit_signal(conn, &format!("{IFACE_ROOT}.Brightness1"), "Changed", &bs).await;
}
