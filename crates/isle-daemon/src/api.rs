//! All D-Bus interfaces served at `OBJ_PATH` (docs/dbus-api.md).
//! Member names are spelled explicitly on every `#[zbus(name = …)]` so the
//! wire contract cannot drift from the documentation.

use std::sync::MutexGuard;

use zbus::fdo::Result;

use crate::jsonbus::{
    check_frontend, emit_props, emit_signal, err_invalid, err_limits, err_unavailable, map_core,
};
use crate::state::{now_ms, paths, save_json, MediaState, NowPlaying, Shared, IFACE_ROOT};

fn j<T: serde::Serialize + ?Sized>(v: &T) -> String {
    serde_json::to_string(v).unwrap_or_else(|_| "{}".into())
}

fn lock<T>(m: &std::sync::Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// =========================== Media1 =====================================

pub struct Media1 {
    pub state: Shared,
    pub conn: zbus::Connection,
}

#[zbus::interface(name = "io.github.renomerx.isle.Media1")]
impl Media1 {
    #[zbus(name = "PlayPause")]
    async fn play_pause(&self) -> Result<()> {
        crate::adapters::mpris::control(&self.state, &self.conn, ControlOp::PlayPause).await
    }

    #[zbus(name = "Next")]
    async fn next(&self) -> Result<()> {
        crate::adapters::mpris::control(&self.state, &self.conn, ControlOp::Next).await
    }

    #[zbus(name = "Previous")]
    async fn previous(&self) -> Result<()> {
        crate::adapters::mpris::control(&self.state, &self.conn, ControlOp::Previous).await
    }

    #[zbus(name = "SetPosition")]
    async fn set_position(&self, position_us: i64) -> Result<()> {
        crate::adapters::mpris::seek(&self.state, &self.conn, position_us).await
    }

    #[zbus(name = "Raise")]
    async fn raise(&self) -> Result<()> {
        // Best-effort: MPRIS Raise on the active player; window activation is
        // compositor policy (documented: best effort).
        crate::adapters::mpris::raise(&self.state, &self.conn).await
    }

    #[zbus(name = "Choose")]
    async fn choose(&self, name: String) -> Result<()> {
        {
            let mut m = lock(&self.state.media);
            if m.players.iter().any(|p| p.name == name) {
                m.dismissed.retain(|d| *d != name);
                m.chosen = Some(name);
            } else {
                return Err(err_invalid("no such player"));
            }
        }
        crate::adapters::mpris::publish(&self.state, &self.conn).await;
        Ok(())
    }

    #[zbus(name = "Dismiss")]
    async fn dismiss(&self) -> Result<()> {
        {
            let mut m = lock(&self.state.media);
            if let Some(active) = m.players.iter().find(|p| p.active).map(|p| p.name.clone()) {
                m.dismissed.push(active);
            }
            m.chosen = None;
        }
        crate::adapters::mpris::repick(&self.state, &self.conn).await;
        Ok(())
    }

    #[zbus(name = "SetLyrics")]
    async fn set_lyrics(&self, enabled: bool) -> Result<()> {
        lock(&self.state.media).lyrics_enabled = enabled;
        Ok(())
    }

    #[zbus(name = "SetLyricsNetease")]
    async fn set_lyrics_netease(&self, _enabled: bool) -> Result<()> {
        // NetEase fallback is roadmap (M7) — accept and ignore, documented.
        Ok(())
    }

    #[zbus(name = "SetWatching")]
    async fn set_watching(&self, watching: bool) -> Result<()> {
        lock(&self.state.media).watching = watching;
        if watching {
            crate::adapters::mpris::wake_sampler(&self.conn).await;
        }
        Ok(())
    }

    #[zbus(property, name = "NowPlaying")]
    fn now_playing(&self) -> String {
        j(&lock(&self.state.media).now)
    }

    #[zbus(property, name = "Lyrics")]
    fn lyrics(&self) -> String {
        j(&lock(&self.state.media).lyrics)
    }

    #[zbus(property, name = "Players")]
    fn players(&self) -> String {
        j(&lock(&self.state.media).players)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum ControlOp {
    PlayPause,
    Next,
    Previous,
}

// =========================== Pomodoro1 ==================================

pub struct Pomodoro1 {
    pub state: Shared,
    pub conn: zbus::Connection,
}

#[zbus::interface(name = "io.github.renomerx.isle.Pomodoro1")]
impl Pomodoro1 {
    #[zbus(name = "Start")]
    async fn start(&self) -> Result<()> {
        lock(&self.state.pomodoro).start(now_ms());
        self.publish().await
    }

    #[zbus(name = "StartPhase")]
    async fn start_phase(&self, phase: String) -> Result<()> {
        let p = isle_core::pomodoro::Phase::from_str(&phase)
            .ok_or_else(|| err_invalid("phase must be idle|focus|short_break|long_break"))?;
        lock(&self.state.pomodoro).start_phase(p, now_ms());
        self.publish().await
    }

    #[zbus(name = "Pause")]
    async fn pause(&self) -> Result<()> {
        lock(&self.state.pomodoro).pause(now_ms());
        self.publish().await
    }

    #[zbus(name = "Stop")]
    async fn stop(&self) -> Result<()> {
        lock(&self.state.pomodoro).stop();
        self.publish().await
    }

    #[zbus(name = "Skip")]
    async fn skip(&self) -> Result<()> {
        lock(&self.state.pomodoro).skip(now_ms());
        self.publish().await
    }

    #[zbus(name = "SetConfig")]
    async fn set_config(&self, json: String) -> Result<()> {
        let cfg: isle_core::pomodoro::Config =
            serde_json::from_str(&json).map_err(|e| err_invalid(e.to_string()))?;
        cfg.validate().map_err(err_invalid)?;
        {
            let mut p = lock(&self.state.pomodoro);
            p.config = cfg.clone();
        }
        // keep settings.json in sync (single source of truth)
        {
            let mut s = lock(&self.state.settings);
            s.timer.focus_minutes = cfg.focus_minutes;
            s.timer.short_break_minutes = cfg.short_break_minutes;
            s.timer.long_break_minutes = cfg.long_break_minutes;
            s.timer.sessions_before_long_break = cfg.sessions_before_long_break;
            s.timer.auto_start_breaks = cfg.auto_start_breaks;
            s.timer.auto_start_focus = cfg.auto_start_focus;
            let _ = s.save(&paths().settings_file());
        }
        self.publish().await
    }

    #[zbus(property, name = "State")]
    fn state_prop(&self) -> String {
        j(&lock(&self.state.pomodoro).state(now_ms()))
    }

    #[zbus(property, name = "Config")]
    fn config_prop(&self) -> String {
        j(&lock(&self.state.pomodoro).config)
    }
}

impl Pomodoro1 {
    pub async fn publish(&self) -> Result<()> {
        let (state, config) = {
            let mut p = lock(&self.state.pomodoro);
            (j(&p.state(now_ms())), j(&p.config))
        };
        emit_props(
            &self.conn,
            &format!("{IFACE_ROOT}.Pomodoro1"),
            &[("State", state), ("Config", config)],
        )
        .await
        .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))
    }

    pub async fn emit_phase_finished(&self, finished: &str, next: &str) {
        let _ = emit_signal(
            &self.conn,
            &format!("{IFACE_ROOT}.Pomodoro1"),
            "PhaseFinished",
            &(finished, next),
        )
        .await;
    }
}

// =========================== Todo1 ======================================

pub struct Todo1 {
    pub state: Shared,
    pub conn: zbus::Connection,
}

#[zbus::interface(name = "io.github.renomerx.isle.Todo1")]
impl Todo1 {
    #[zbus(name = "Add")]
    async fn add(&self, text: String) -> Result<u64> {
        let id = lock(&self.state.todo)
            .add(&text, now_ms())
            .map_err(map_core)?;
        self.persist_publish().await;
        Ok(id)
    }

    #[zbus(name = "SetDone")]
    async fn set_done(&self, id: u64, done: bool) -> Result<()> {
        lock(&self.state.todo).set_done(id, done, now_ms()).map_err(map_core)?;
        self.persist_publish().await;
        Ok(())
    }

    #[zbus(name = "Rename")]
    async fn rename(&self, id: u64, title: String) -> Result<()> {
        lock(&self.state.todo).rename(id, &title).map_err(map_core)?;
        self.persist_publish().await;
        Ok(())
    }

    #[zbus(name = "Remove")]
    async fn remove(&self, id: u64) -> Result<()> {
        lock(&self.state.todo).remove(id).map_err(map_core)?;
        self.persist_publish().await;
        Ok(())
    }

    #[zbus(name = "ClearDone")]
    async fn clear_done(&self) -> Result<()> {
        lock(&self.state.todo).clear_done();
        self.persist_publish().await;
        Ok(())
    }

    #[zbus(property, name = "Items")]
    fn items(&self) -> String {
        j(&lock(&self.state.todo).items())
    }
}

impl Todo1 {
    async fn persist_publish(&self) {
        let items = {
            let t = lock(&self.state.todo);
            save_json("todo.json", &*t);
            j(t.items())
        };
        let _ = emit_props(&self.conn, &format!("{IFACE_ROOT}.Todo1"), &[("Items", items)]).await;
    }
}

// =========================== Calendar1 ==================================

pub struct Calendar1 {
    pub state: Shared,
    pub conn: zbus::Connection,
}

#[zbus::interface(name = "io.github.renomerx.isle.Calendar1")]
impl Calendar1 {
    #[zbus(name = "Add")]
    async fn add(&self, date: String, text: String) -> Result<u64> {
        let id = lock(&self.state.calendar).add(&date, &text).map_err(map_core)?;
        self.persist_publish().await;
        Ok(id)
    }

    #[zbus(name = "AddTo")]
    async fn add_to(&self, calendar: String, date: String, text: String) -> Result<String> {
        if calendar.is_empty() || calendar == "isle" {
            lock(&self.state.calendar).add(&date, &text).map_err(map_core)?;
            self.persist_publish().await;
            return Ok(String::new());
        }
        Err(err_unavailable("desktop calendars need Evolution Data Server (roadmap M6)"))
    }

    #[zbus(name = "AddDetails")]
    async fn add_details(
        &self,
        calendar: String,
        date: String,
        title: String,
        start: String,
        end: String,
    ) -> Result<String> {
        if calendar.is_empty() || calendar == "isle" {
            lock(&self.state.calendar)
                .add_details(&date, &title, &start, &end)
                .map_err(map_core)?;
            self.persist_publish().await;
            return Ok(String::new());
        }
        Err(err_unavailable("desktop calendars need Evolution Data Server (roadmap M6)"))
    }

    #[zbus(name = "Update")]
    async fn update(
        &self,
        id: u64,
        date: String,
        title: String,
        start: String,
        end: String,
    ) -> Result<()> {
        lock(&self.state.calendar)
            .update(id, &date, &title, &start, &end)
            .map_err(map_core)?;
        self.persist_publish().await;
        Ok(())
    }

    #[zbus(name = "Remove")]
    async fn remove(&self, id: u64) -> Result<()> {
        lock(&self.state.calendar).remove(id).map_err(map_core)?;
        self.persist_publish().await;
        Ok(())
    }

    #[zbus(name = "Parse")]
    async fn parse(&self, text: String) -> Result<String> {
        let p = isle_core::calendar::parse_when(&text).map_err(map_core)?;
        Ok(j(&serde_json::json!({
            "title": p.title, "start": p.start, "end": p.end
        })))
    }

    #[zbus(name = "SetAlertMinutes")]
    async fn set_alert_minutes(&self, minutes: i32) -> Result<()> {
        if !(-1..=1440).contains(&minutes) {
            return Err(err_invalid("minutes must be -1..=1440"));
        }
        let mut s = lock(&self.state.settings);
        s.alerts.calendar_minutes = minutes;
        let _ = s.save(&paths().settings_file());
        Ok(())
    }

    #[zbus(name = "Calendars")]
    async fn calendars(&self) -> Result<String> {
        Err(err_unavailable("desktop calendars need Evolution Data Server (roadmap M6)"))
    }

    #[zbus(name = "Colors")]
    async fn colors(&self) -> Result<String> {
        Ok("{}".into())
    }

    #[zbus(name = "MeetingLink")]
    async fn meeting_link(&self, _source_uid: String, _event_uid: String) -> Result<String> {
        Ok(String::new())
    }

    #[zbus(name = "RemoveDesktop")]
    async fn remove_desktop(&self, _s: String, _e: String) -> Result<()> {
        Err(err_unavailable("desktop calendars need Evolution Data Server (roadmap M6)"))
    }

    #[zbus(name = "EditDesktop")]
    async fn edit_desktop(&self, _s: String, _e: String, _t: String, _d: String, _a: String, _b: String) -> Result<()> {
        Err(err_unavailable("desktop calendars need Evolution Data Server (roadmap M6)"))
    }

    #[zbus(property, name = "Events")]
    fn events(&self) -> String {
        let today = crate::state::today();
        j(&lock(&self.state.calendar).events(&today))
    }
}

impl Calendar1 {
    async fn persist_publish(&self) {
        let evs = {
            let mut c = lock(&self.state.calendar);
            save_json("calendar.json", &*c);
            let today = crate::state::today();
            c.events(&today)
        };
        let _ =
            emit_props(&self.conn, &format!("{IFACE_ROOT}.Calendar1"), &[("Events", j(&evs))])
                .await;
    }
}

// =========================== Shelf1 =====================================

pub struct Shelf1 {
    pub state: Shared,
    pub conn: zbus::Connection,
}

#[zbus::interface(name = "io.github.renomerx.isle.Shelf1")]
impl Shelf1 {
    #[zbus(name = "Add")]
    async fn add(&self, uris: Vec<String>) -> Result<()> {
        lock(&self.state.shelf).add(&uris, now_ms()).map_err(map_core)?;
        self.persist_publish().await;
        Ok(())
    }

    #[zbus(name = "Remove")]
    async fn remove(&self, uri: String) -> Result<()> {
        lock(&self.state.shelf).remove(&uri).map_err(map_core)?;
        self.persist_publish().await;
        Ok(())
    }

    #[zbus(name = "Clear")]
    async fn clear(&self) -> Result<()> {
        lock(&self.state.shelf).clear();
        self.persist_publish().await;
        Ok(())
    }

    #[zbus(name = "Refresh")]
    async fn refresh(&self) -> Result<()> {
        // Drop vanished files after returning (network mounts: 2 s grace is
        // approximated by a background check — see docs/dbus-api.md).
        let state = self.state.clone();
        let conn = self.conn.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            {
                let mut sh = lock(&state.shelf);
                sh.refresh(|uri| {
                    let p = uri.strip_prefix("file://").unwrap_or(uri);
                    std::path::Path::new(p).exists()
                });
                save_json("shelf.json", &*sh);
            }
            let items = j(lock(&state.shelf).items());
            let _ = emit_props(&conn, &format!("{IFACE_ROOT}.Shelf1"), &[("Items", items)]).await;
        });
        Ok(())
    }

    #[zbus(property, name = "Items")]
    fn items(&self) -> String {
        j(&lock(&self.state.shelf).items())
    }
}

impl Shelf1 {
    async fn persist_publish(&self) {
        let items = {
            let s = lock(&self.state.shelf);
            save_json("shelf.json", &*s);
            j(s.items())
        };
        let _ = emit_props(&self.conn, &format!("{IFACE_ROOT}.Shelf1"), &[("Items", items)]).await;
    }
}

// =========================== Clipboard1 =================================

pub struct Clipboard1 {
    pub state: Shared,
    pub conn: zbus::Connection,
}

#[zbus::interface(name = "io.github.renomerx.isle.Clipboard1")]
impl Clipboard1 {
    #[zbus(name = "AddText")]
    async fn add_text(&self, text: String, app_id: String) -> Result<u64> {
        let id = lock(&self.state.clipboard)
            .add_text(&text, &app_id, now_ms())
            .map_err(map_core)?;
        self.persist_publish().await;
        Ok(id)
    }

    #[zbus(name = "AddImage")]
    async fn add_image(&self, png: Vec<u8>, app_id: String) -> Result<u64> {
        if png.len() > 16 * 1024 * 1024 {
            return Err(err_limits("image over 16 MiB"));
        }
        // PNG header check: width/height before decode (contract).
        let (w, h) = png_size(&png).ok_or_else(|| err_invalid("not a PNG"))?;
        if (w as u64) * (h as u64) > 40_000_000 {
            return Err(err_limits("image over 40 Mpx"));
        }
        let hash = {
            use std::hash::{Hash, Hasher};
            let mut hs = std::collections::hash_map::DefaultHasher::new();
            png.hash(&mut hs);
            hs.finish()
        };
        let dir = paths().data.join("clips");
        std::fs::create_dir_all(&dir).map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
        let path = dir.join(format!("{hash:x}.png"));
        std::fs::write(&path, &png).map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
        let id = lock(&self.state.clipboard)
            .add_image(&path.to_string_lossy(), w, h, &app_id, now_ms())
            .map_err(map_core)?;
        self.persist_publish().await;
        Ok(id)
    }

    #[zbus(name = "AddFiles")]
    async fn add_files(&self, uris: Vec<String>, app_id: String) -> Result<u64> {
        let id = lock(&self.state.clipboard)
            .add_files(&uris, &app_id, now_ms())
            .map_err(map_core)?;
        self.persist_publish().await;
        Ok(id)
    }

    #[zbus(name = "GetText")]
    async fn get_text(
        &self,
        #[zbus(header)] hdr: zbus::message::Header<'_>,
        id: u64,
    ) -> Result<String> {
        self.acl(&hdr).await?;
        // Move to top, as copied again.
        lock(&self.state.clipboard).touch(id, now_ms()).map_err(map_core)?;
        let text = lock(&self.state.clipboard).get_text(id).map_err(map_core)?;
        self.persist_publish().await;
        Ok(text)
    }

    #[zbus(name = "Search")]
    async fn search(
        &self,
        #[zbus(header)] hdr: zbus::message::Header<'_>,
        query: String,
    ) -> Result<Vec<u64>> {
        self.acl(&hdr).await?;
        Ok(lock(&self.state.clipboard).search(&query))
    }

    #[zbus(name = "Touch")]
    async fn touch(&self, id: u64) -> Result<()> {
        lock(&self.state.clipboard).touch(id, now_ms()).map_err(map_core)?;
        self.persist_publish().await;
        Ok(())
    }

    #[zbus(name = "SetPinned")]
    async fn set_pinned(&self, id: u64, pinned: bool) -> Result<()> {
        lock(&self.state.clipboard).set_pinned(id, pinned).map_err(map_core)?;
        self.persist_publish().await;
        Ok(())
    }

    #[zbus(name = "Remove")]
    async fn remove(&self, id: u64) -> Result<()> {
        lock(&self.state.clipboard).remove(id).map_err(map_core)?;
        self.persist_publish().await;
        Ok(())
    }

    #[zbus(name = "Clear")]
    async fn clear(&self) -> Result<()> {
        lock(&self.state.clipboard).clear();
        self.persist_publish().await;
        Ok(())
    }

    #[zbus(property, name = "Items")]
    fn items(&self) -> String {
        j(&lock(&self.state.clipboard).items())
    }
}

impl Clipboard1 {
    async fn acl(&self, hdr: &zbus::message::Header<'_>) -> Result<()> {
        let sender = hdr
            .sender()
            .ok_or_else(|| zbus::fdo::Error::AccessDenied("no sender".into()))?;
        check_frontend(&self.conn, sender.as_str()).await
    }

    async fn persist_publish(&self) {
        let items = {
            let c = lock(&self.state.clipboard);
            save_json("clipboard.json", &*c);
            j(c.items())
        };
        let _ =
            emit_props(&self.conn, &format!("{IFACE_ROOT}.Clipboard1"), &[("Items", items)]).await;
    }
}

fn png_size(png: &[u8]) -> Option<(u32, u32)> {
    if png.len() < 24 || &png[..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let w = u32::from_be_bytes([png[16], png[17], png[18], png[19]]);
    let h = u32::from_be_bytes([png[20], png[21], png[22], png[23]]);
    Some((w, h))
}

// =========================== Reminders1 =================================

pub struct Reminders1 {
    pub state: Shared,
    pub conn: zbus::Connection,
}

#[zbus::interface(name = "io.github.renomerx.isle.Reminders1")]
impl Reminders1 {
    #[zbus(name = "Add")]
    async fn add(&self, delay_ms: i64, text: String) -> Result<u64> {
        let id = lock(&self.state.reminders)
            .add(delay_ms, &text, now_ms())
            .map_err(map_core)?;
        self.persist_publish().await;
        Ok(id)
    }

    #[zbus(name = "Dismiss")]
    async fn dismiss(&self, id: u64) -> Result<()> {
        lock(&self.state.reminders).dismiss(id).map_err(map_core)?;
        self.persist_publish().await;
        Ok(())
    }

    #[zbus(property, name = "Items")]
    fn items(&self) -> String {
        j(&lock(&self.state.reminders).items())
    }
}

impl Reminders1 {
    async fn persist_publish(&self) {
        let items = {
            let r = lock(&self.state.reminders);
            save_json("reminders.json", &*r);
            j(r.items())
        };
        let _ =
            emit_props(&self.conn, &format!("{IFACE_ROOT}.Reminders1"), &[("Items", items)]).await;
    }

    /// Emit `Due` for a reminder the scheduler fired (kept until Dismiss).
    pub async fn emit_due(&self, id: u64, text: &str) {
        let _ = emit_signal(
            &self.conn,
            &format!("{IFACE_ROOT}.Reminders1"),
            "Due",
            &(id, text),
        )
        .await;
    }
}

// =========================== AppUsage1 ==================================

pub struct AppUsage1 {
    pub state: Shared,
    pub conn: zbus::Connection,
}

#[zbus::interface(name = "io.github.renomerx.isle.AppUsage1")]
impl AppUsage1 {
    #[zbus(name = "Report")]
    async fn report(&self, stretches: Vec<(String, String, i64, i64)>) -> Result<()> {
        if stretches.len() > 1000 {
            return Err(err_limits("at most 1000 stretches per call"));
        }
        let mut u = lock(&self.state.app_usage);
        for (app_id, name, start_ms, ms) in stretches {
            u.stretches.push(crate::state::UsageStretch { app_id, name, start_ms, ms });
        }
        if u.stretches.len() > crate::state::AppUsageStore::MAX_STRETCHES {
            let drop = u.stretches.len() - crate::state::AppUsageStore::MAX_STRETCHES;
            u.stretches.drain(0..drop);
        }
        save_json("app-usage.json", &*u);
        Ok(())
    }

    #[zbus(name = "ReportFocus")]
    async fn report_focus(&self, app_id: String, name: String, start_ms: i64, ms: i64) -> Result<()> {
        self.report(vec![(app_id, name, start_ms, ms)]).await
    }

    #[zbus(name = "Items")]
    async fn items(&self, range: String) -> Result<String> {
        let days = match range.as_str() {
            "today" => 1,
            "week" => 7,
            "month" => 30,
            _ => return Err(err_invalid("range must be today|week|month")),
        };
        let now = chrono::Local::now().date_naive();
        let mut per_app: std::collections::BTreeMap<String, (String, i64)> = Default::default();
        let mut per_day: std::collections::BTreeMap<String, i64> = Default::default();
        let mut total = 0i64;
        {
            let u = lock(&self.state.app_usage);
            for s in &u.stretches {
                let Some(day) = chrono::DateTime::from_timestamp_millis(s.start_ms) else {
                    continue;
                };
                let day = day.with_timezone(&chrono::Local).date_naive();
                let age = (now - day).num_days();
                if age < 0 || age >= days {
                    continue;
                }
                total += s.ms;
                *per_day.entry(day.format("%Y-%m-%d").to_string()).or_default() += s.ms;
                let e = per_app.entry(s.app_id.clone()).or_insert((s.name.clone(), 0));
                e.1 += s.ms;
            }
        }
        let apps: Vec<_> = per_app
            .into_iter()
            .map(|(app_id, (name, ms))| {
                serde_json::json!({
                    "app_id": app_id, "name": name, "ms": ms,
                    "share": if total > 0 { ms as f64 / total as f64 } else { 0.0 }
                })
            })
            .collect();
        Ok(j(&serde_json::json!({
            "apps": apps,
            "days": per_day,
            "total_ms": total
        })))
    }

    #[zbus(name = "Clear")]
    async fn clear(&self) -> Result<()> {
        let mut u = lock(&self.state.app_usage);
        u.stretches.clear();
        save_json("app-usage.json", &*u);
        Ok(())
    }
}

// =========================== System1 ====================================

pub struct System1 {
    pub state: Shared,
    pub conn: zbus::Connection,
}

#[zbus::interface(name = "io.github.renomerx.isle.System1")]
impl System1 {
    #[zbus(property, name = "State")]
    fn state_prop(&self) -> String {
        let s = lock(&self.state.system);
        j(&serde_json::json!({
            "battery": s.battery,
            "network": s.network,
            "bluetooth": s.bluetooth,
            "camera_in_use": s.camera_in_use,
            "fullscreen": s.fullscreen,
        }))
    }

    #[zbus(name = "SetFullscreenHint")]
    async fn set_fullscreen_hint(&self, fullscreen: bool) -> Result<()> {
        lock(&self.state.system).fullscreen = fullscreen;
        self.publish().await
    }

    /// On-demand system samples (System Monitor page) — sampled only while
    /// visible, never polled (performance budget).
    #[zbus(name = "Samples")]
    async fn samples(&self) -> Result<String> {
        crate::adapters::sysmon::samples().await
    }
}

impl System1 {
    pub async fn publish(&self) -> Result<()> {
        let st = self.state_prop();
        emit_props(&self.conn, &format!("{IFACE_ROOT}.System1"), &[("State", st)])
            .await
            .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))
    }

    /// Emit `Event` with a JSON body (`{kind: …}` per docs/dbus-api.md).
    pub async fn emit_event(&self, json: serde_json::Value) {
        let _ =
            emit_signal(&self.conn, &format!("{IFACE_ROOT}.System1"), "Event", &j(&json)).await;
    }
}

// =========================== Notify1 ====================================

pub struct Notify1 {
    pub state: Shared,
    pub conn: zbus::Connection,
}

#[zbus::interface(name = "io.github.renomerx.isle.Notify1")]
impl Notify1 {
    #[zbus(property, name = "Items")]
    fn items(&self) -> String {
        j(&lock(&self.state.notify).items)
    }

    #[zbus(property, name = "DndState")]
    fn dnd_state(&self) -> bool {
        lock(&self.state.notify).dnd || lock(&self.state.settings).dnd
    }

    #[zbus(name = "Dismiss")]
    async fn dismiss(&self, id: u64) -> Result<()> {
        {
            let mut n = lock(&self.state.notify);
            n.items.retain(|i| i.id != id);
            save_json("notifications.json", &*n);
        }
        self.publish_items().await;
        Ok(())
    }

    #[zbus(name = "Clear")]
    async fn clear(&self) -> Result<()> {
        {
            let mut n = lock(&self.state.notify);
            n.items.clear();
            save_json("notifications.json", &*n);
        }
        self.publish_items().await;
        Ok(())
    }

    #[zbus(name = "MarkAllRead")]
    async fn mark_all_read(&self) -> Result<()> {
        {
            let mut n = lock(&self.state.notify);
            for i in n.items.iter_mut() {
                i.read = true;
            }
            save_json("notifications.json", &*n);
        }
        self.publish_items().await;
        Ok(())
    }

    #[zbus(name = "SetDoNotDisturb")]
    async fn set_do_not_disturb(&self, on: bool) -> Result<()> {
        {
            let mut s = lock(&self.state.settings);
            s.dnd = on;
            let _ = s.save(&paths().settings_file());
        }
        let d = self.dnd_state();
        emit_props(&self.conn, &format!("{IFACE_ROOT}.Notify1"), &[("DndState", j(&d))])
            .await
            .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))
    }
}

impl Notify1 {
    pub async fn publish_items(&self) {
        let items = j(&lock(&self.state.notify).items);
        let _ = emit_props(&self.conn, &format!("{IFACE_ROOT}.Notify1"), &[("Items", items)]).await;
    }

    /// Incoming live banner (`Incoming` signal, JSON body).
    pub async fn emit_incoming(&self, note: &serde_json::Value) {
        let _ = emit_signal(&self.conn, &format!("{IFACE_ROOT}.Notify1"), "Incoming", &j(note))
            .await;
    }

    pub async fn emit_closed(&self, id: u64, reason: &str) {
        let _ = emit_signal(
            &self.conn,
            &format!("{IFACE_ROOT}.Notify1"),
            "Closed",
            &(id, reason),
        )
        .await;
    }
}

// =========================== Volume1 / Brightness1 ======================

pub struct Volume1 {
    pub state: Shared,
    pub conn: zbus::Connection,
}

#[zbus::interface(name = "io.github.renomerx.isle.Volume1")]
impl Volume1 {
    #[zbus(property, name = "State")]
    fn state_prop(&self) -> String {
        j(&*lock(&self.state.volume))
    }

    #[zbus(name = "SetPercent")]
    async fn set_percent(&self, percent: i32) -> Result<()> {
        crate::adapters::audio::set_percent(percent).await
    }

    #[zbus(name = "SetMuted")]
    async fn set_muted(&self, muted: bool) -> Result<()> {
        crate::adapters::audio::set_muted(muted).await
    }

    #[zbus(name = "SetOutput")]
    async fn set_output(&self, _name: String) -> Result<()> {
        Err(err_unavailable("output switching lands with the Devices page (M6)"))
    }
}

impl Volume1 {
    pub async fn publish(&self) {
        let st = j(&*lock(&self.state.volume));
        let _ =
            emit_props(&self.conn, &format!("{IFACE_ROOT}.Volume1"), &[("State", st.clone())])
                .await;
        let _ = emit_signal(&self.conn, &format!("{IFACE_ROOT}.Volume1"), "Changed", &st).await;
    }
}

pub struct Brightness1 {
    pub state: Shared,
    pub conn: zbus::Connection,
}

#[zbus::interface(name = "io.github.renomerx.isle.Brightness1")]
impl Brightness1 {
    #[zbus(property, name = "State")]
    fn state_prop(&self) -> String {
        j(&*lock(&self.state.brightness))
    }

    #[zbus(name = "SetPercent")]
    async fn set_percent(&self, percent: i32) -> Result<()> {
        crate::adapters::backlight::set_percent(&self.state, &self.conn, percent).await
    }
}

impl Brightness1 {
    pub async fn publish(&self) {
        let st = j(&*lock(&self.state.brightness));
        let _ = emit_props(
            &self.conn,
            &format!("{IFACE_ROOT}.Brightness1"),
            &[("State", st.clone())],
        )
        .await;
        let _ = emit_signal(&self.conn, &format!("{IFACE_ROOT}.Brightness1"), "Changed", &st).await;
    }
}

// =========================== Settings1 ==================================

pub struct Settings1 {
    pub state: Shared,
    pub conn: zbus::Connection,
}

#[zbus::interface(name = "io.github.renomerx.isle.Settings1")]
impl Settings1 {
    #[zbus(name = "Get")]
    async fn get(&self) -> Result<String> {
        Ok(j(&*lock(&self.state.settings)))
    }

    #[zbus(name = "Set")]
    async fn set(
        &self,
        #[zbus(header)] hdr: zbus::message::Header<'_>,
        json: String,
    ) -> Result<()> {
        let sender = hdr
            .sender()
            .ok_or_else(|| zbus::fdo::Error::AccessDenied("no sender".into()))?;
        check_frontend(&self.conn, sender.as_str()).await?;
        let patch: serde_json::Value =
            serde_json::from_str(&json).map_err(|e| err_invalid(e.to_string()))?;
        let changed = {
            let mut s = lock(&self.state.settings);
            let changed = s.merge_json(&patch);
            if changed {
                let _ = s.save(&paths().settings_file());
            }
            changed
        };
        if changed {
            let full = j(&*lock(&self.state.settings));
            let _ = emit_signal(&self.conn, &format!("{IFACE_ROOT}.Settings1"), "Changed", &full)
                .await;
            crate::adapters::apply_settings(&self.state, &self.conn).await;
        }
        Ok(())
    }

    #[zbus(name = "Reset")]
    async fn reset(&self) -> Result<()> {
        {
            let mut s = lock(&self.state.settings);
            *s = isle_core::settings::Settings::default();
            let _ = s.save(&paths().settings_file());
        }
        let full = j(&*lock(&self.state.settings));
        let _ = emit_signal(&self.conn, &format!("{IFACE_ROOT}.Settings1"), "Changed", &full).await;
        crate::adapters::apply_settings(&self.state, &self.conn).await;
        Ok(())
    }
}

// =========================== helper used by adapters ====================

pub fn media_json(m: &MediaState) -> (String, String, String) {
    (j(&m.now), j(&m.lyrics), j(&m.players))
}

pub fn empty_now() -> NowPlaying {
    NowPlaying { available: false, rate: 1.0, status: "Stopped".into(), ..Default::default() }
}
