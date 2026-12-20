//! Passive notification mirror (upstream parity C1/C4 on KDE).
//!
//! KDE Plasma's notification daemon keeps owning `org.freedesktop.Notifications`
//! — Isle never claims it (non-destructive invariant). We instead become a
//! D-Bus **monitor** (`org.freedesktop.DBus.Monitoring.BecomeMonitor`) and
//! observe `Notify` calls and notification signals, maintaining the Isle
//! history (`Notify1`) and emitting `Incoming` for live banners.
//!
//! Capability detection: if BecomeMonitor is refused, notification features
//! degrade to empty + diagnostics (documented).

use futures_lite::StreamExt;

use crate::state::{now_ms, Note, Shared, IFACE_ROOT};

const NOTIFY_DEST: &str = "org.freedesktop.Notifications";
const NOTIFY_PATH: &str = "/org/freedesktop/Notifications";
const NOTIFY_IFACE: &str = "org.freedesktop.Notifications";

pub async fn start(state: Shared, conn: zbus::Connection) {
    let rules = [
        format!("type='method_call',interface='{NOTIFY_IFACE}',member='Notify',path='{NOTIFY_PATH}'"),
        format!("type='signal',interface='{NOTIFY_IFACE}',member='NotificationClosed'"),
        format!("type='signal',interface='{NOTIFY_IFACE}',member='ActionInvoked'"),
    ];
    let body = (rules.to_vec(), 0u32);
    let res = conn
        .call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus.Monitoring"),
            "BecomeMonitor",
            &body,
        )
        .await;
    if let Err(e) = res {
        log::warn!("BecomeMonitor refused — notification mirror disabled: {e}");
        return;
    }
    log::info!("notification mirror active (passive monitor)");

    let mut stream = zbus::MessageStream::from(&conn);
    while let Some(Ok(msg)) = stream.next().await {
        let hdr = msg.header();
        let member = hdr.member().map(|m| m.as_str()).unwrap_or("");
        match member {
            "Notify" => {
                // org.freedesktop.Notifications.Notify signature:
                // (susssasa{sv}i) → u (id)
                let Ok((app, replaces, icon, summary, body, actions, _hints, _timeout)): zbus::Result<(
                    String,
                    u32,
                    String,
                    String,
                    String,
                    Vec<String>,
                    std::collections::HashMap<String, zbus::zvariant::OwnedValue>,
                    i32,
                )> = msg.body().deserialize()
                else {
                    continue;
                };
                on_notify(
                    &state,
                    &conn,
                    app,
                    replaces,
                    icon,
                    summary,
                    body,
                    actions,
                )
                .await;
            }
            "NotificationClosed" => {
                let Ok((id, _reason)): zbus::Result<(u32, u32)> = msg.body().deserialize() else {
                    continue;
                };
                on_closed(&state, &conn, id).await;
            }
            _ => {}
        }
    }
}

async fn on_notify(
    state: &Shared,
    conn: &zbus::Connection,
    app: String,
    replaces: u32,
    icon: String,
    summary: String,
    body: String,
    actions: Vec<String>,
) {
    let id = {
        let mut n = state.notify.lock().unwrap_or_else(|e| e.into_inner());
        let mut id = None;
        if replaces != 0 {
            if let Some(existing) = n.mirror_ids.iter().find(|(mid, _)| *mid == replaces) {
                let our_id = existing.1;
                if let Some(item) = n.items.iter_mut().find(|i| i.id == our_id) {
                    item.summary = summary.clone();
                    item.body = body.clone();
                    item.app_icon = icon.clone();
                    item.actions = actions.clone();
                    item.at_ms = now_ms();
                    item.read = false;
                }
                id = Some(our_id);
            }
        }
        let id = id.unwrap_or_else(|| {
            n.next_id += 1;
            let our_id = n.next_id;
            n.items.push_front(Note {
                id: our_id,
                app: app.clone(),
                app_icon: icon.clone(),
                summary: summary.clone(),
                body: body.clone(),
                actions: actions.clone(),
                at_ms: now_ms(),
                read: false,
                resident: false,
            });
            while n.items.len() > crate::state::NotifyState::MAX {
                n.items.pop_back();
            }
            n.mirror_ids.push((replaces.max(1), our_id));
            if n.mirror_ids.len() > crate::state::NotifyState::MAX {
                n.mirror_ids.remove(0);
            }
            our_id
        });
        crate::state::save_json("notifications.json", &*n);
        id
    };

    // Live banner via Notify1.Incoming (unless DND).
    let dnd = {
        let s = state.settings.lock().unwrap_or_else(|e| e.into_inner());
        s.dnd
    };
    let payload = serde_json::json!({
        "id": id, "app": app, "app_icon": icon, "summary": summary,
        "body": body, "actions": actions, "at_ms": now_ms()
    });
    if !dnd {
        let _ = crate::jsonbus::emit_signal(
            conn,
            &format!("{IFACE_ROOT}.Notify1"),
            "Incoming",
            &payload.to_string(),
        )
        .await;
    }
    let items = {
        let n = state.notify.lock().unwrap_or_else(|e| e.into_inner());
        serde_json::to_string(&n.items).unwrap_or_default()
    };
    let _ = crate::jsonbus::emit_props(
        conn,
        &format!("{IFACE_ROOT}.Notify1"),
        &[("Items", items)],
    )
    .await;
}

async fn on_closed(state: &Shared, conn: &zbus::Connection, mirror_id: u32) {
    let our = {
        let mut n = state.notify.lock().unwrap_or_else(|e| e.into_inner());
        let our = n.mirror_ids.iter().find(|(m, _)| *m == mirror_id).map(|(_, o)| *o);
        if let Some(o) = our {
            n.mirror_ids.retain(|(m, _)| *m != mirror_id);
        }
        our
    };
    if let Some(id) = our {
        let _ = crate::jsonbus::emit_signal(
            conn,
            &format!("{IFACE_ROOT}.Notify1"),
            "Closed",
            &(id, "closed"),
        )
        .await;
    }
}
