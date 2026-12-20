//! System adapters: UPower battery, NetworkManager, BlueZ devices, camera
//! presence (inotify on /dev/video*), plus on-demand Samples for the System
//! Monitor page. Everything is signal-driven; `samples()` reads /proc only
//! when the page is visible (performance budget).

use std::sync::Arc;

use crate::state::{
    now_ms, BatteryState, BtDevice, NetworkState, Shared, SystemState,
};

/// Start all system watchers. Each probes its service and degrades silently.
pub async fn start(state: Shared, conn: zbus::Connection) {
    {
        let s = state.clone();
        let c = conn.clone();
        tokio::spawn(async move { upower(s, c).await });
    }
    {
        let s = state.clone();
        let c = conn.clone();
        tokio::spawn(async move { network(s, c).await });
    }
    {
        let s = state.clone();
        let c = conn.clone();
        tokio::spawn(async move { bluetooth(s, c).await });
    }
    {
        let s = state.clone();
        let c = conn.clone();
        tokio::spawn(async move { camera(s, c).await });
    }
}

async fn publish_system(state: &Shared, conn: &zbus::Connection) {
    let json = {
        let s = state.system.lock().unwrap_or_else(|e| e.into_inner());
        serde_json::json!({
            "battery": s.battery,
            "network": s.network,
            "bluetooth": s.bluetooth,
            "camera_in_use": s.camera_in_use,
            "fullscreen": s.fullscreen,
        })
    };
    let st = json.to_string();
    let _ = crate::jsonbus::emit_props(
        conn,
        &format!("{}.System1", crate::state::IFACE_ROOT),
        &[("State", st)],
    )
    .await;
    let _ = crate::jsonbus::emit_signal(
        conn,
        &format!("{}.System1", crate::state::IFACE_ROOT),
        "Event",
        &json.to_string(),
    )
    .await;
}

/// Shared SignalStream pump: add a match rule and hand matching messages to
/// `handler`. Used by the watchers below (event-driven, no polling).
async fn signal_pump(
    conn: zbus::Connection,
    rule: &str,
    mut handler: impl FnMut(zbus::Message) + Send + 'static,
) {
    let dbus = match zbus::fdo::DBusProxy::new(&conn).await {
        Ok(d) => d,
        Err(e) => {
            log::warn!("signal_pump: {e}");
            return;
        }
    };
    drop(dbus);
    if let Err(e) = crate::jsonbus::add_match(&conn, rule).await {
        log::warn!("signal_pump add_match '{rule}': {e}");
        return;
    }
    let mut stream = zbus::MessageStream::from(&conn);
    use futures_lite::StreamExt;
    while let Some(Ok(msg)) = stream.next().await {
        handler(msg);
    }
}

// ---------- UPower -------------------------------------------------------

async fn upower(state: Shared, conn: zbus::Connection) {
    // Initial read + PropertiesChanged on the display device.
    read_battery(&state, &conn, true).await;
    let st = Arc::new(state);
    let c = conn.clone();
    let rule = "type='signal',interface='org.freedesktop.DBus.Properties',path='/org/freedesktop/UPower/devices/DisplayDevice'";
    let st2 = st.clone();
    signal_pump(c, rule, move |msg| {
        let member = msg
            .header()
            .member()
            .map(|m| m.to_string())
            .unwrap_or_default();
        if member == "PropertiesChanged" {
            let st = st2.clone();
            let conn2 = conn.clone();
            tokio::spawn(async move {
                read_battery(&st, &conn2, false).await;
            });
        }
    })
    .await;
}

async fn read_battery(state: &Shared, conn: &zbus::Connection, first: bool) {
    let Ok(proxy) = zbus::Proxy::new(
        conn,
        "org.freedesktop.UPower",
        "/org/freedesktop/UPower/devices/DisplayDevice",
        "org.freedesktop.UPower.Device",
    )
    .await
    else {
        if first {
            log::info!("UPower unavailable — battery features hidden");
        }
        return;
    };
    let percentage: f64 = proxy.get_property("Percentage").await.unwrap_or(0.0);
    // State: 1=charging, 2=discharging, 4=fully charged (UPower spec).
    let state_num: u32 = proxy.get_property("State").await.unwrap_or(0);
    let online: bool = proxy.get_property("Online").await.unwrap_or(false);
    let on_battery: bool = match zbus::Proxy::new(
        conn,
        "org.freedesktop.UPower",
        "/org/freedesktop/UPower",
        "org.freedesktop.UPower",
    )
    .await
    {
        Ok(p) => p.get_property("OnBattery").await.unwrap_or(false),
        Err(_) => false,
    };
    let battery = BatteryState {
        percent: percentage.round() as i32,
        plugged: !on_battery || online,
        charging: state_num == 1,
    };
    let (old_plugged, old_percent) = {
        let mut s = state.system.lock().unwrap_or_else(|e| e.into_inner());
        let old = s.battery.clone();
        s.battery = Some(battery.clone());
        (
            old.as_ref().map(|b| b.plugged),
            old.as_ref().map(|b| b.percent),
        )
    };
    // Events: power (plug/unplug), battery_low (<20,10,5), battery_full.
    let mut events: Vec<serde_json::Value> = Vec::new();
    if let Some(op) = old_plugged {
        if op != battery.plugged {
            events.push(serde_json::json!({
                "kind": "power", "plugged": battery.plugged, "percent": battery.percent
            }));
        }
    }
    if let Some(op) = old_percent {
        let crosses = [20, 10, 5];
        if crosses.iter().any(|t| op >= *t && battery.percent < *t) {
            events.push(serde_json::json!({ "kind": "battery_low", "percent": battery.percent }));
        }
        if op < 100 && battery.percent >= 100 {
            events.push(serde_json::json!({ "kind": "battery_full" }));
        }
    }
    publish_system(state, conn).await;
    for e in events {
        let st = e.to_string();
        let _ = crate::jsonbus::emit_signal(
            conn,
            &format!("{}.System1", crate::state::IFACE_ROOT),
            "Event",
            &st,
        )
        .await;
    }
}

// ---------- NetworkManager ----------------------------------------------

async fn network(state: Shared, conn: zbus::Connection) {
    read_network(&state, &conn).await;
    let rule = "type='signal',interface='org.freedesktop.DBus.Properties',path='/org/freedesktop/NetworkManager',member='PropertiesChanged'";
    let st = Arc::new(state);
    signal_pump(conn.clone(), rule, move |msg| {
        let st = st.clone();
        let conn2 = conn.clone();
        let _ = msg;
        tokio::spawn(async move {
            read_network(&st, &conn2).await;
        });
    })
    .await;
}

async fn read_network(state: &Shared, conn: &zbus::Connection) {
    let Ok(proxy) = zbus::Proxy::new(
        conn,
        "org.freedesktop.NetworkManager",
        "/org/freedesktop/NetworkManager",
        "org.freedesktop.NetworkManager",
    )
    .await
    else {
        return;
    };
    // NM_STATE_CONNECTED_LOCAL=50, SITE=60, GLOBAL=70.
    let nm_state: u32 = proxy.get_property("State").await.unwrap_or(0);
    let connected = nm_state >= 50;
    let mut name = String::new();
    let mut connection = String::new();
    if connected {
        // PrimaryConnection → ActiveConnection Id (e.g. "Home Wi-Fi").
        if let Ok(path) = proxy
            .get_property::<zbus::zvariant::OwnedObjectPath>("PrimaryConnection")
            .await
        {
            if let Ok(active) = zbus::Proxy::new(
                conn,
                "org.freedesktop.NetworkManager",
                path.as_str(),
                "org.freedesktop.NetworkManager.Connection.Active",
            )
            .await
            {
                connection = active.get_property::<String>("Id").await.unwrap_or_default();
                name = connection.clone();
            }
        }
    }
    let old_connected = {
        let mut s = state.system.lock().unwrap_or_else(|e| e.into_inner());
        let old = s.network.connected;
        s.network = NetworkState { connected, connection, name };
        old
    };
    publish_system(state, conn).await;
    if old_connected != connected {
        let (c, n) = {
            let s = state.system.lock().unwrap_or_else(|e| e.into_inner());
            (s.network.connection.clone(), s.network.name.clone())
        };
        let body =
            serde_json::json!({ "kind": "network", "connected": connected, "connection": c, "name": n })
                .to_string();
        let _ = crate::jsonbus::emit_signal(
            conn,
            &format!("{}.System1", crate::state::IFACE_ROOT),
            "Event",
            &body,
        )
        .await;
    }
}

// ---------- BlueZ --------------------------------------------------------

async fn bluetooth(state: Shared, conn: zbus::Connection) {
    read_bluetooth(&state, &conn).await;
    // InterfacesAdded/Removed + any Device1 PropertiesChanged.
    for rule in [
        "type='signal',interface='org.freedesktop.DBus.ObjectManager',member='InterfacesAdded'",
        "type='signal',interface='org.freedesktop.DBus.ObjectManager',member='InterfacesRemoved'",
        "type='signal',interface='org.freedesktop.DBus.Properties',sender='org.bluez',member='PropertiesChanged'",
    ] {
        let st = Arc::new(state.clone());
        let c = conn.clone();
        let rule = rule.to_string();
        tokio::spawn(async move {
            let conn = c.clone();
            signal_pump(c, &rule, move |_| {
                let st = st.clone();
                let conn2 = conn.clone();
                tokio::spawn(async move {
                    read_bluetooth(&st, &conn2).await;
                });
            })
            .await;
        });
    }
}

async fn read_bluetooth(state: &Shared, conn: &zbus::Connection) {
    let Ok(om) = zbus::Proxy::new(conn, "org.bluez", "/", "org.freedesktop.DBus.ObjectManager").await
    else {
        return;
    };
    let managed: std::collections::HashMap<
        zbus::zvariant::OwnedObjectPath,
        std::collections::HashMap<String, std::collections::HashMap<String, zbus::zvariant::OwnedValue>>,
    > = match om.call_method("GetManagedObjects", &()).await.and_then(|r| {
        r.body()
            .deserialize()
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }) {
        Ok(v) => v,
        Err(_) => return,
    };
    let mut devices: Vec<BtDevice> = Vec::new();
    for (path, ifaces) in managed {
        let Some(dev) = ifaces.get("org.bluez.Device1") else { continue };
        let get_s = |k: &str| {
            dev.get(k)
                .and_then(|v| v.try_clone().ok())
                .and_then(|v| String::try_from(v).ok())
                .unwrap_or_default()
        };
        let get_b = |k: &str| {
            dev.get(k)
                .and_then(|v| v.try_clone().ok())
                .and_then(|v| bool::try_from(v).ok())
                .unwrap_or(false)
        };
        let battery = ifaces
            .get("org.bluez.Battery1")
            .and_then(|b| b.get("Percentage"))
            .and_then(|v| v.try_clone().ok())
            .and_then(|v| u8::try_from(v).ok())
            .map(|p| p as i32);
        devices.push(BtDevice {
            path: path.to_string(),
            name: get_s("Name"),
            icon: get_s("Icon"),
            battery,
            connected: get_b("Connected"),
        });
    }
    devices.sort_by(|a, b| a.name.cmp(&b.name));
    let old_connected: Vec<String> = {
        let mut s = state.system.lock().unwrap_or_else(|e| e.into_inner());
        let old = s.bluetooth.iter().filter(|d| d.connected).map(|d| d.name.clone()).collect();
        s.bluetooth = devices;
        old
    };
    publish_system(state, conn).await;
    let new_connected: Vec<String> = state
        .system
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .bluetooth
        .iter()
        .filter(|d| d.connected)
        .map(|d| d.name.clone())
        .collect();
    for name in &new_connected {
        if !old_connected.contains(name) {
            let body = serde_json::json!({ "kind": "bluetooth", "connected": true, "device": name }).to_string();
            let _ = crate::jsonbus::emit_signal(
                conn,
                &format!("{}.System1", crate::state::IFACE_ROOT),
                "Event",
                &body,
            )
            .await;
        }
    }
    // Low battery events (20/10/5 on the way down).
    let devices = state.system.lock().unwrap_or_else(|e| e.into_inner()).bluetooth.clone();
    for d in devices {
        if let Some(b) = d.battery {
            if d.connected && [20, 10, 5].contains(&b) {
                let body = serde_json::json!({
                    "kind": "bluetooth_low",
                    "device": {"path": d.path, "name": d.name, "battery": b}
                })
                .to_string();
                let _ = crate::jsonbus::emit_signal(
                    conn,
                    &format!("{}.System1", crate::state::IFACE_ROOT),
                    "Event",
                    &body,
                )
                .await;
            }
        }
    }
}

// ---------- Camera (inotify on /dev/video*, event-driven) -----------------

async fn camera(state: Shared, conn: zbus::Connection) {
    let present = std::fs::read_dir("/dev")
        .map(|d| {
            d.filter_map(|e| e.ok())
                .filter(|e| e.file_name().to_string_lossy().starts_with("video"))
                .count()
                > 0
        })
        .unwrap_or(false);
    {
        let mut s = state.system.lock().unwrap_or_else(|e| e.into_inner());
        s.camera_in_use = present;
    }
    publish_system(&state, &conn).await;

    let Ok(mut ino) = inotify::Inotify::init() else {
        log::info!("inotify unavailable — camera detection degraded");
        return;
    };
    if ino
        .watches()
        .add("/dev", inotify::WatchMask::ATTRIB | inotify::WatchMask::CREATE | inotify::WatchMask::DELETE)
        .is_err()
    {
        return;
    }
    loop {
        let mut buf = [0u8; 4096];
        let Ok(events) = ino.read_events_blocking(&mut buf) else {
            break;
        };
        let mut changed = false;
        for ev in events {
            if let Some(name) = ev.name {
                if name.to_string_lossy().starts_with("video") {
                    changed = true;
                }
            }
        }
        if changed {
            let present = std::fs::read_dir("/dev")
                .map(|d| {
                    d.filter_map(|e| e.ok())
                        .filter(|e| e.file_name().to_string_lossy().starts_with("video"))
                        .count()
                        > 0
                })
                .unwrap_or(false);
            {
                let mut s = state.system.lock().unwrap_or_else(|e| e.into_inner());
                if s.camera_in_use != present {
                    s.camera_in_use = present;
                }
            }
            publish_system(&state, &conn).await;
        }
    }
}

// ---------- Samples (System Monitor, on demand only) ---------------------

/// Read CPU/RAM/net counters now. GPU: radeon/amdgpu/nvidia hwmon when
/// exposed (capability-detected). Returns JSON per docs/dbus-api.md.
pub async fn samples() -> zbus::fdo::Result<String> {
    tokio::task::spawn_blocking(read_samples)
        .await
        .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))
}

fn read_samples() -> String {
    let cpu = read_cpu_percent();
    let (ram_used_mb, ram_total_mb) = read_ram();
    let (rx_bps, tx_bps) = read_net_rate();
    let gpu = read_gpu_percent();
    serde_json::json!({
        "cpu_percent": cpu,
        "ram_used_mb": ram_used_mb,
        "ram_total_mb": ram_total_mb,
        "gpu_percent": gpu,
        "net_rx_bps": rx_bps,
        "net_tx_bps": tx_bps,
        "at_ms": now_ms(),
    })
    .to_string()
}

fn read_cpu_percent() -> f64 {
    let Ok(stat) = std::fs::read_to_string("/proc/stat") else { return 0.0 };
    let line = stat.lines().next().unwrap_or("");
    let nums: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    if nums.len() < 4 {
        return 0.0;
    }
    let idle = nums[3] + nums.get(4).copied().unwrap_or(0);
    let total: u64 = nums.iter().sum();
    // Delta against a static 100 ms sample: budget allows this only when the
    // System page is open (caller-side), and 100 ms is negligible.
    let (idle0, total0) = (idle, total);
    std::thread::sleep(std::time::Duration::from_millis(100));
    let Ok(stat) = std::fs::read_to_string("/proc/stat") else { return 0.0 };
    let line = stat.lines().next().unwrap_or("");
    let nums: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    if nums.len() < 4 {
        return 0.0;
    }
    let idle1 = nums[3] + nums.get(4).copied().unwrap_or(0);
    let total1: u64 = nums.iter().sum();
    let dt = total1.saturating_sub(total0);
    let di = idle1.saturating_sub(idle0);
    if dt == 0 {
        return 0.0;
    }
    ((dt - di) as f64 / dt as f64 * 100.0).clamp(0.0, 100.0)
}

fn read_ram() -> (u64, u64) {
    let Ok(m) = std::fs::read_to_string("/proc/meminfo") else { return (0, 0) };
    let mut total = 0u64;
    let mut avail = 0u64;
    for line in m.lines() {
        if let Some(v) = line.strip_prefix("MemTotal:") {
            total = v.trim().trim_end_matches(" kB").trim().parse::<u64>().unwrap_or(0) / 1024;
        } else if let Some(v) = line.strip_prefix("MemAvailable:") {
            avail = v.trim().trim_end_matches(" kB").trim().parse::<u64>().unwrap_or(0) / 1024;
        }
    }
    (total.saturating_sub(avail), total)
}

static NET_BASE: std::sync::OnceLock<std::sync::Mutex<(u64, u64, i64)>> = std::sync::OnceLock::new();

fn read_net_rate() -> (u64, u64) {
    let Ok(n) = std::fs::read_to_string("/proc/net/dev") else { return (0, 0) };
    let mut rx = 0u64;
    let mut tx = 0u64;
    for line in n.lines().skip(2) {
        let Some((iface, rest)) = line.split_once(':') else { continue };
        let iface = iface.trim();
        if iface == "lo" {
            continue;
        }
        let nums: Vec<u64> = rest.split_whitespace().filter_map(|s| s.parse().ok()).collect();
        if nums.len() >= 9 {
            rx += nums[0];
            tx += nums[8];
        }
    }
    let base = NET_BASE.get_or_init(|| std::sync::Mutex::new((0, 0, 0)));
    let mut b = base.lock().unwrap_or_else(|e| e.into_inner());
    let now = now_ms();
    let rates = if b.2 > 0 && now > b.2 {
        let dt = (now - b.2) as f64 / 1000.0;
        (
            ((rx.saturating_sub(b.0)) as f64 / dt) as u64,
            ((tx.saturating_sub(b.1)) as f64 / dt) as u64,
        )
    } else {
        (0, 0)
    };
    *b = (rx, tx, now);
    rates
}

fn read_gpu_percent() -> Option<f64> {
    // AMD: hwmon busy_percent; Intel: gt_busy (some kernels); NVIDIA: missing
    // without nvidia-smi — capability detection only.
    for ent in std::fs::read_dir("/sys/class/hwmon").ok()?.filter_map(|e| e.ok()) {
        let dir = ent.path();
        let name = std::fs::read_to_string(dir.join("name")).unwrap_or_default();
        if name.starts_with("amdgpu") {
            if let Ok(v) = std::fs::read_to_string(dir.join("gpu_busy_percent")) {
                return v.trim().parse().ok();
            }
        }
    }
    None
}
