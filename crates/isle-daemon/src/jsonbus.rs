//! D-Bus plumbing: PropertiesChanged emission and caller ACLs.

use zbus::zvariant::Value;

use crate::state::{now_ms, OBJ_PATH, Shared};

/// Emit org.freedesktop.DBus.Properties.PropertiesChanged for `iface`.
pub async fn emit_props(
    conn: &zbus::Connection,
    iface: &str,
    changed: &[(&str, String)],
) -> zbus::Result<()> {
    let map: std::collections::HashMap<String, Value> = changed
        .iter()
        .map(|(k, v)| (k.to_string(), Value::new(v.clone())))
        .collect();
    conn.emit_signal(
        None::<&str>,
        OBJ_PATH,
        "org.freedesktop.DBus.Properties",
        "PropertiesChanged",
        &(iface, map, Vec::<String>::new()),
    )
    .await
}

/// Emit a custom signal on `iface`.
pub async fn emit_signal<S: serde::Serialize + zbus::zvariant::DynamicType>(
    conn: &zbus::Connection,
    iface: &str,
    name: &str,
    body: &S,
) -> zbus::Result<()> {
    conn.emit_signal(None::<&str>, OBJ_PATH, iface, name, body).await
}

/// Error strings preserving upstream's vocabulary: `LimitsExceeded`,
/// `Unavailable`, `InvalidArgs` (the latter is org.freedesktop.InvalidArgs).
pub fn err_limits(msg: impl Into<String>) -> zbus::fdo::Error {
    zbus::fdo::Error::Failed(format!("LimitsExceeded: {}", msg.into()))
}

pub fn err_unavailable(msg: impl Into<String>) -> zbus::fdo::Error {
    zbus::fdo::Error::Failed(format!("Unavailable: {}", msg.into()))
}

pub fn err_invalid(msg: impl Into<String>) -> zbus::fdo::Error {
    zbus::fdo::Error::InvalidArgs(msg.into())
}

pub fn map_core(e: isle_core::Error) -> zbus::fdo::Error {
    match e {
        isle_core::Error::LimitsExceeded(m) => err_limits(m),
        isle_core::Error::InvalidArgs(m) => err_invalid(m),
        isle_core::Error::Io(m) => zbus::fdo::Error::Failed(format!("Io: {m}")),
    }
}

/// Add a D-Bus match rule (org.freedesktop.DBus.AddMatch) — direct call so we
/// do not depend on proxy convenience wrappers.
pub async fn add_match(conn: &zbus::Connection, rule: &str) -> zbus::Result<()> {
    conn.call_method(
        Some("org.freedesktop.DBus"),
        "/org/freedesktop/DBus",
        Some("org.freedesktop.DBus"),
        "AddMatch",
        &(rule),
    )
    .await?;
    Ok(())
}

/// ACL: methods that read what the user copied accept only Isle KDE
/// frontends. Match: the connection's executable lives under `isle-`
/// (isle-island / isle-settings) or is our own daemon.
pub async fn check_frontend(conn: &zbus::Connection, sender: &str) -> Result<(), zbus::fdo::Error> {
    let dbus = zbus::fdo::DBusProxy::new(conn)
        .await
        .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
    let busname = zbus::names::BusName::try_from(sender)
        .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
    let pid: u32 = dbus
        .get_connection_unix_process_id(busname)
        .await
        .map_err(|_| zbus::fdo::Error::AccessDenied("unknown caller".into()))?;
    let exe = std::fs::read_link(format!("/proc/{pid}/exe"))
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ok = exe.ends_with("isle-island")
        || exe.ends_with("isle-settings")
        || exe.ends_with("isled")
        || exe.contains("isle-kde");
    if ok {
        Ok(())
    } else {
        log::warn!("ACL denied for {exe} ({pid})");
        Err(zbus::fdo::Error::AccessDenied("Isle KDE frontends only".into()))
    }
}

/// Sleep-until helper for deadline scheduling (pomodoro, reminders, midnight).
pub fn deadline_sleep(deadline_ms: Option<i64>) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>> {
    let now = now_ms();
    let dur = deadline_ms
        .map(|d| (d - now).max(0) as u64)
        .unwrap_or(60 * 60 * 1000); // 1 h sanity cap
    Box::pin(async move {
        tokio::time::sleep(std::time::Duration::from_millis(dur.min(3_600_000))).await;
    })
}

/// Next scheduling deadline across pomodoro + reminders + midnight.
pub fn next_deadline(state: &Shared) -> Option<i64> {
    let now = now_ms();
    let mut candidates: Vec<i64> = Vec::new();
    if let Ok(mut p) = state.pomodoro.lock() {
        let s = p.state(now);
        if s.running {
            if let Some(end) = s.ends_at_ms {
                candidates.push(end);
            }
        }
    }
    if let Ok(r) = state.reminders.lock() {
        if let Some(d) = r.next_due(now) {
            candidates.push(d);
        }
    }
    // next local midnight
    let local = chrono::Local::now();
    if let Some(next) = local.date_naive().succ_opt() {
        if let Some(mid) = next.and_hms_opt(0, 0, 0) {
            candidates.push(mid.and_local_timezone(chrono::Local).single()?.timestamp_millis());
        }
    }
    candidates.into_iter().min()
}
