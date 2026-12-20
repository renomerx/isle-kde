//! Klipper clipboard mirror (KDE's clipboard component).
//!
//! Capability-detected: introspect `org.kde.klipper` /klipper and use what
//! exists (API surface varies across Plasma versions). Without Klipper,
//! Clipboard1 still stores items added directly (assistant/shelf sources) and
//! the clipboard page degrades to add-only (documented). No polling: refresh
//! happens when the clipboard page asks (`Clipboard1.Items` triggers
//! `refresh()` once per open) or on Klipper signals when it offers them.

use crate::state::Shared;

pub struct KlipperApi {
    pub available: bool,
    pub has_get_contents: bool,
    pub has_set_contents: bool,
}

pub async fn probe(conn: &zbus::Connection) -> KlipperApi {
    let Ok(proxy) = zbus::Proxy::new(conn, "org.kde.klipper", "/klipper", "org.kde.klipper").await
    else {
        return KlipperApi { available: false, has_get_contents: false, has_set_contents: false };
    };
    // Introspect the interface to see which methods exist this Plasma ships.
    let xml: String = proxy
        .call_method("org.freedesktop.DBus.Introspectable.Introspect", &())
        .await
        .ok()
        .and_then(|r| r.body().deserialize().ok())
        .unwrap_or_default();
    let api = KlipperApi {
        available: !xml.is_empty(),
        has_get_contents: xml.contains("GetClipboardContents"),
        has_set_contents: xml.contains("SetClipboardContents"),
    };
    if api.available {
        log::info!(
            "klipper: available (get={}, set={})",
            api.has_get_contents,
            api.has_set_contents
        );
    } else {
        log::info!("klipper: not available — clipboard capture disabled");
    }
    api
}

/// Pull Klipper's current clipboard text into our history (dedupe keeps ids).
pub async fn refresh(state: &Shared, conn: &zbus::Connection, app_id: &str) {
    let api = probe(conn).await;
    if !api.has_get_contents {
        return;
    }
    let Ok(proxy) = zbus::Proxy::new(conn, "org.kde.klipper", "/klipper", "org.kde.klipper").await
    else {
        return;
    };
    let Ok(resp) = proxy.call_method("GetClipboardContents", &()).await else {
        return;
    };
    let Ok(text): zbus::Result<String> = resp.body().deserialize() else {
        return;
    };
    if text.is_empty() {
        return;
    }
    let app_id = app_id.to_string();
    let excluded = {
        let s = state.settings.lock().unwrap_or_else(|e| e.into_inner());
        s.clipboard.excluded_apps.contains(&app_id)
    };
    if excluded {
        return;
    }
    let mut c = state.clipboard.lock().unwrap_or_else(|e| e.into_inner());
    if let Err(e) = c.add_text(&text, &app_id, crate::state::now_ms()) {
        log::debug!("klipper mirror add: {e}");
    }
    crate::state::save_json("clipboard.json", &*c);
}

/// Push text back to Klipper (paste from the clipboard page).
pub async fn set_contents(conn: &zbus::Connection, text: &str) -> zbus::fdo::Result<()> {
    let api = probe(conn).await;
    if !api.has_set_contents {
        // Fallback: wl-copy when available (sets the Wayland selection).
        let st = tokio::process::Command::new("wl-copy")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        if let Ok(mut child) = st {
            use tokio::io::AsyncWriteExt;
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(text.as_bytes()).await;
            }
            let _ = child.wait().await;
            return Ok(());
        }
        return Err(crate::jsonbus::err_unavailable(
            "no clipboard component (Klipper/wl-copy) available",
        ));
    }
    let proxy = zbus::Proxy::new(conn, "org.kde.klipper", "/klipper", "org.kde.klipper")
        .await
        .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
    proxy
        .call_method("SetClipboardContents", &(text))
        .await
        .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
    Ok(())
}
