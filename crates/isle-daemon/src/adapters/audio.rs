//! Volume adapter: PipeWire/PulseAudio via `pactl`, **event-driven** through
//! `pactl subscribe` (no polling). Capability: `pactl` on PATH (PipeWire's
//! pipewire-pulse and PulseAudio both provide it). Without it, volume features
//! hide (Volume1.State.available = false).

use std::process::Stdio;
use std::sync::OnceLock;

use tokio::io::{AsyncBufReadExt, BufReader};

use crate::state::{Shared, VolumeState};

static HAVE_PACTL: OnceLock<bool> = OnceLock::new();

pub fn have_pactl() -> bool {
    *HAVE_PACTL.get_or_init(|| {
        std::process::Command::new("pactl")
            .arg("info")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    })
}

pub async fn start(state: Shared, conn: zbus::Connection) {
    if !have_pactl() {
        log::info!("pactl unavailable — volume features hidden");
        let mut v = state.volume.lock().unwrap_or_else(|e| e.into_inner());
        *v = VolumeState { available: false, ..Default::default() };
        drop(v);
        publish(&state, &conn).await;
        return;
    }
    read_state(&state, &conn).await;
    // `pactl subscribe` prints events like: Event 'change' on sink #0
    loop {
        let child = tokio::process::Command::new("pactl")
            .arg("subscribe")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let Ok(mut child) = child else {
            log::warn!("pactl subscribe failed to start");
            return;
        };
        let Some(stdout) = child.stdout.take() else { return };
        let mut lines = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if line.contains("on sink") || line.contains("on server") {
                read_state(&state, &conn).await;
            }
        }
        // subscribe ended (sound server restart): retry after a pause.
        log::info!("pactl subscribe ended; retrying in 3 s");
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    }
}

async fn read_state(state: &Shared, conn: &zbus::Connection) {
    let out = tokio::process::Command::new("pactl")
        .args(["get-sink-volume", "@DEFAULT_SINK@"])
        .output()
        .await;
    let mute = tokio::process::Command::new("pactl")
        .args(["get-sink-mute", "@DEFAULT_SINK@"])
        .output()
        .await;
    let info = tokio::process::Command::new("pactl")
        .args(["get-default-sink"])
        .output()
        .await;
    let volume_txt = out.ok().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    let mute_txt = mute.ok().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    let sink = info
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    // "Volume: front-left: 30000  46% ..."
    let percent = volume_txt
        .split_whitespace()
        .find_map(|w| w.strip_suffix('%'))
        .and_then(|p| p.parse::<i32>().ok())
        .unwrap_or(0);
    let muted = mute_txt.to_lowercase().contains("yes");
    {
        let mut v = state.volume.lock().unwrap_or_else(|e| e.into_inner());
        *v = VolumeState { available: true, percent, muted, sink_name: sink };
    }
    publish(state, conn).await;
}

pub async fn publish(state: &Shared, conn: &zbus::Connection) {
    let st = {
        let v = state.volume.lock().unwrap_or_else(|e| e.into_inner());
        serde_json::to_string(&*v).unwrap_or_default()
    };
    let _ = crate::jsonbus::emit_props(
        conn,
        &format!("{}.Volume1", crate::state::IFACE_ROOT),
        &[("State", st.clone())],
    )
    .await;
    let _ = crate::jsonbus::emit_signal(
        conn,
        &format!("{}.Volume1", crate::state::IFACE_ROOT),
        "Changed",
        &st,
    )
    .await;
}

pub async fn set_percent(percent: i32) -> zbus::fdo::Result<()> {
    if !have_pactl() {
        return Err(crate::jsonbus::err_unavailable("pactl not available"));
    }
    let pct = percent.clamp(0, 150);
    let st = tokio::process::Command::new("pactl")
        .args(["set-sink-volume", "@DEFAULT_SINK@", &format!("{pct}%")])
        .status()
        .await
        .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
    if st.success() {
        Ok(())
    } else {
        Err(zbus::fdo::Error::Failed("pactl set-sink-volume failed".into()))
    }
}

pub async fn set_muted(muted: bool) -> zbus::fdo::Result<()> {
    if !have_pactl() {
        return Err(crate::jsonbus::err_unavailable("pactl not available"));
    }
    let st = tokio::process::Command::new("pactl")
        .args(["set-sink-mute", "@DEFAULT_SINK@", if muted { "1" } else { "0" }])
        .status()
        .await
        .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
    if st.success() {
        Ok(())
    } else {
        Err(zbus::fdo::Error::Failed("pactl set-sink-mute failed".into()))
    }
}
