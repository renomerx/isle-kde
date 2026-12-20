//! `isled` — the Isle KDE D-Bus daemon.
//!
//! Owns `io.github.renomerx.isle.Daemon` on the session bus and serves the
//! documented interfaces at `/io/github/renomerx/isle/Daemon`
//! (docs/dbus-api.md). Single instance; event-driven; `--demo` runs the
//! simulated source instead of the system adapters.

mod adapters;
mod api;
mod demo;
mod jsonbus;
mod state;

use std::sync::Arc;

use state::{now_ms, paths, AppState, Shared, BUS_NAME, IFACE_ROOT, OBJ_PATH};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("isled (isle-kde) {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info"),
    )
    .init();

    if args.iter().any(|a| a == "--doctor") {
        run_blocking(doctor(false));
        return;
    }
    if args.iter().any(|a| a == "--report") {
        run_blocking(doctor(true));
        return;
    }
    let demo = args.iter().any(|a| a == "--demo");

    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    rt.block_on(async move { run(demo).await });
}

fn run_blocking(fut: impl std::future::Future<Output = ()>) {
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    rt.block_on(fut);
}

async fn run(demo: bool) {
    let conn = match zbus::Connection::session().await {
        Ok(c) => c,
        Err(e) => {
            eprintln!("isled: cannot reach the session bus: {e}");
            std::process::exit(1);
        }
    };

    // Single instance: take the well-known name or exit leaving the running
    // one alone (contract).
    let reply = match zbus::fdo::DBusProxy::new(&conn).await {
        Ok(_dbus) => {
            // Raw RequestName (flags 0): reply 1=PrimaryOwner 2=InQueue
            // 3=Exists 4=AlreadyOwner.
            let raw: zbus::Result<u32> = conn
                .call_method(
                    Some("org.freedesktop.DBus"),
                    "/org/freedesktop/DBus",
                    Some("org.freedesktop.DBus"),
                    "RequestName",
                    &(BUS_NAME, 0u32),
                )
                .await
                .and_then(|r| r.body().deserialize().map_err(|e| zbus::Error::Failure(e.to_string())));
            match raw {
                Ok(code) if code == 1 || code == 4 => Ok(()),
                Ok(code) if code == 3 || code == 2 => {
                    eprintln!("isled: already running");
                    std::process::exit(0);
                }
                Ok(code) => Err(format!("unexpected RequestName reply {code}")),
                Err(e) => Err(e.to_string()),
            }
        }
        Err(e) => Err(e.to_string()),
    };
    if let Err(e) = reply {
        eprintln!("isled: cannot own {BUS_NAME}: {e}");
        std::process::exit(1);
    }

    let state: Shared = Arc::new(AppState::new(demo));
    let _ = std::fs::create_dir_all(&paths().data);
    let _ = std::fs::create_dir_all(&paths().cache);

    // Register all interfaces on one object path.
    let srv = conn.object_server();
    srv.at(OBJ_PATH, api::Media1 { state: state.clone(), conn: conn.clone() })
        .await
        .expect("register Media1");
    srv.at(OBJ_PATH, api::Pomodoro1 { state: state.clone(), conn: conn.clone() })
        .await
        .expect("register Pomodoro1");
    srv.at(OBJ_PATH, api::Todo1 { state: state.clone(), conn: conn.clone() })
        .await
        .expect("register Todo1");
    srv.at(OBJ_PATH, api::Calendar1 { state: state.clone(), conn: conn.clone() })
        .await
        .expect("register Calendar1");
    srv.at(OBJ_PATH, api::Shelf1 { state: state.clone(), conn: conn.clone() })
        .await
        .expect("register Shelf1");
    srv.at(OBJ_PATH, api::Clipboard1 { state: state.clone(), conn: conn.clone() })
        .await
        .expect("register Clipboard1");
    srv.at(OBJ_PATH, api::Reminders1 { state: state.clone(), conn: conn.clone() })
        .await
        .expect("register Reminders1");
    srv.at(OBJ_PATH, api::AppUsage1 { state: state.clone(), conn: conn.clone() })
        .await
        .expect("register AppUsage1");
    srv.at(OBJ_PATH, api::System1 { state: state.clone(), conn: conn.clone() })
        .await
        .expect("register System1");
    srv.at(OBJ_PATH, api::Notify1 { state: state.clone(), conn: conn.clone() })
        .await
        .expect("register Notify1");
    srv.at(OBJ_PATH, api::Volume1 { state: state.clone(), conn: conn.clone() })
        .await
        .expect("register Volume1");
    srv.at(OBJ_PATH, api::Brightness1 { state: state.clone(), conn: conn.clone() })
        .await
        .expect("register Brightness1");
    srv.at(OBJ_PATH, api::Settings1 { state: state.clone(), conn: conn.clone() })
        .await
        .expect("register Settings1");

    log::info!("isled {} up on {BUS_NAME} (demo={demo})", env!("CARGO_PKG_VERSION"));

    if demo {
        let s = state.clone();
        let c = conn.clone();
        tokio::spawn(async move { demo::run(s, c).await });
    } else {
        adapters::mpris::start(state.clone(), conn.clone()).await;
        adapters::sysmon::start(state.clone(), conn.clone()).await;
        adapters::audio::start(state.clone(), conn.clone()).await;
        adapters::backlight::start(state.clone(), conn.clone()).await;
        adapters::notify_mirror::start(state.clone(), conn.clone()).await;
    }

    // Scheduler: pomodoro phases, due reminders, midnight rollover. Sleeps
    // until the next real deadline — no periodic polling (budget).
    {
        let s = state.clone();
        let c = conn.clone();
        tokio::spawn(async move { scheduler(s, c).await });
    }

    // Wait for Ctrl-C.
    let _ = tokio::signal::ctrl_c().await;
    log::info!("isled: shutting down");
}

async fn scheduler(state: Shared, conn: zbus::Connection) {
    loop {
        let deadline = jsonbus::next_deadline(&state);
        tokio::select! {
            _ = jsonbus::deadline_sleep(deadline) => {}
            _ = tokio::signal::ctrl_c() => return,
        }
        let now = now_ms();

        // Pomodoro tick.
        let finished = {
            let mut p = state.pomodoro.lock().unwrap_or_else(|e| e.into_inner());
            p.tick(now)
        };
        if let Some((finished, next)) = finished {
            let _ = jsonbus::emit_signal(
                &conn,
                &format!("{IFACE_ROOT}.Pomodoro1"),
                "PhaseFinished",
                &(finished.as_str(), next.as_str()),
            )
            .await;
            let (st, cfg) = {
                let mut p = state.pomodoro.lock().unwrap_or_else(|e| e.into_inner());
                (
                    serde_json::to_string(&p.state(now)).unwrap_or_default(),
                    serde_json::to_string(&p.config).unwrap_or_default(),
                )
            };
            let _ = jsonbus::emit_props(
                &conn,
                &format!("{IFACE_ROOT}.Pomodoro1"),
                &[("State", st), ("Config", cfg)],
            )
            .await;
        }

        // Due reminders → Due signal (the island shows each as an alert).
        let due: Vec<(u64, String)> = {
            let r = state.reminders.lock().unwrap_or_else(|e| e.into_inner());
            r.due(now).into_iter().map(|x| (x.id, x.text.clone())).collect()
        };
        for (id, text) in due {
            let _ = jsonbus::emit_signal(
                &conn,
                &format!("{IFACE_ROOT}.Reminders1"),
                "Due",
                &(id, text),
            )
            .await;
        }

        // Midnight: todo clear of finished tasks.
        let todo_changed = {
            let mut t = state.todo.lock().unwrap_or_else(|e| e.into_inner());
            let before = t.items().len();
            t.roll_day(&state::today());
            if t.items().len() != before {
                state::save_json("todo.json", &*t);
                Some(serde_json::to_string(t.items()).unwrap_or_default())
            } else {
                None
            }
        };
        if let Some(items) = todo_changed {
            let _ = jsonbus::emit_props(
                &conn,
                &format!("{IFACE_ROOT}.Todo1"),
                &[("Items", items)],
            )
            .await;
        }
    }
}

/// `isled --doctor` / `--report`: capability report, no personal data.
async fn doctor(full: bool) {
    println!("isle-kde isled {}", env!("CARGO_PKG_VERSION"));
    println!("date: {}", chrono::Local::now().to_rfc3339());
    if full {
        println!(
            "desktop: {} / session: {}",
            std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "?".into()),
            std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "?".into())
        );
        println!("isled-data: {}", paths().data.display());
        println!("settings: {}", paths().settings_file().display());
    }
    let conn = zbus::Connection::session().await.ok();
    match &conn {
        None => println!("session-bus: FAIL (cannot connect)"),
        Some(c) => {
            let dbus = zbus::fdo::DBusProxy::new(c).await.ok();
            let names = match &dbus {
                Some(d) => d.list_names().await.unwrap_or_default(),
                None => Vec::new(),
            };
            let has = |n: &str| names.iter().any(|x| x.as_str() == n || x.as_str().starts_with(n));
            println!("session-bus: ok");
            println!(
                "upower: {}",
                if has("org.freedesktop.UPower") { "ok" } else { "missing (battery hidden)" }
            );
            println!(
                "networkmanager: {}",
                if has("org.freedesktop.NetworkManager") { "ok" } else { "missing (network hidden)" }
            );
            println!(
                "bluez: {}",
                if has("org.bluez") { "ok" } else { "missing (devices hidden)" }
            );
            println!(
                "notification-daemon: {}",
                if has("org.freedesktop.Notifications") {
                    "ok (mirrored passively)"
                } else {
                    "missing (history empty)"
                }
            );
            println!(
                "klipper: {}",
                if has("org.kde.klipper") { "ok" } else { "missing (clipboard add-only)" }
            );
            println!(
                "evolution-data-server: {}",
                if has("org.gnome.evolution.dataserver") {
                    "ok (desktop calendars; adapter roadmap M6)"
                } else {
                    "missing (Isle calendar only)"
                }
            );
            if has(BUS_NAME) {
                println!("isled: running on {BUS_NAME}");
            }
        }
    }
    println!(
        "pactl: {}",
        if adapters::audio::have_pactl() { "ok" } else { "missing (volume hidden)" }
    );
    println!(
        "backlight: {}",
        match adapters::backlight::find_backlight() {
            Some(b) => {
                let name = b.dir.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
                format!("ok ({name})")
            }
            None => "missing (brightness hidden)".into(),
        }
    );
    let kwin = std::process::Command::new("kpackagetool6")
        .args(["--type", "KWin/Script", "--show", "isle-focus"])
        .output();
    println!(
        "kwin-focus-script: {}",
        match kwin {
            Ok(o) if o.status.success() => "installed",
            _ => "not installed (screen-time page prompts to enable)",
        }
    );
    println!(
        "wl-copy: {}",
        if std::process::Command::new("wl-copy")
            .arg("--help")
            .output()
            .is_ok()
        {
            "ok"
        } else {
            "missing (paste falls back to Klipper)"
        }
    );
    if full {
        println!("features: demo={} adapters={}", state::AppState::new(false).demo, "live");
    }
}
