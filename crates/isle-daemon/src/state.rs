//! Shared daemon state. Everything the D-Bus interfaces and adapters touch
//! lives here behind fine-grained locks; JSON property strings are computed
//! on demand and broadcast with PropertiesChanged.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use isle_core::calendar::Calendar;
use isle_core::clipboard::Clipboard;
use isle_core::pomodoro::Pomodoro;
use isle_core::reminders::Reminders;
use isle_core::settings::Settings;
use isle_core::shelf::Shelf;
use isle_core::todo::Todo;
use serde::{Deserialize, Serialize};

pub const BUS_NAME: &str = "io.github.renomerx.isle.Daemon";
pub const OBJ_PATH: &str = "/io/github/renomerx/isle/Daemon";
pub const IFACE_ROOT: &str = "io.github.renomerx.isle";

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

pub fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// XDG directories used by Isle KDE.
pub struct Paths {
    pub data: PathBuf,
    pub cache: PathBuf,
    pub config: PathBuf,
}

impl Paths {
    pub fn resolve() -> Paths {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
        let xdg_data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local/share"));
        let xdg_cache = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".cache"));
        let xdg_config = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"));
        Paths {
            data: xdg_data.join("isle-kde"),
            cache: xdg_cache.join("isle-kde"),
            config: xdg_config.join("isle-kde"),
        }
    }

    pub fn settings_file(&self) -> PathBuf {
        self.config.join("settings.json")
    }
    pub fn data_file(&self, name: &str) -> PathBuf {
        self.data.join(name)
    }
    pub fn cache_dir(&self, name: &str) -> PathBuf {
        self.cache.join(name)
    }
}

static PATHS: OnceLock<Paths> = OnceLock::new();

pub fn paths() -> &'static Paths {
    PATHS.get_or_init(Paths::resolve)
}

// ---------- Media -------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize)]
pub struct NowPlaying {
    pub available: bool,
    pub identity: String,
    pub desktop_entry: String,
    pub status: String, // Playing | Paused | Stopped
    pub title: String,
    pub artist: String,
    pub album: String,
    pub art_path: Option<String>,
    pub length_us: Option<i64>,
    pub position_us: Option<i64>,
    pub sampled_at_ms: Option<i64>,
    pub rate: f64,
    pub can_go_next: bool,
    pub can_go_previous: bool,
    pub can_play_pause: bool,
    pub can_seek: bool,
    pub resting: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlayerEntry {
    pub name: String,
    pub identity: String,
    pub desktop_entry: String,
    pub playing: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct LyricLineJson {
    pub time_ms: i64,
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct LyricsState {
    pub track: String,
    pub status: String, // none|loading|synced|plain|instrumental|not_found|error|unavailable|off
    pub lines: Vec<LyricLineJson>,
}

/// Media domain state (owned by the MPRIS adapter + Media1).
#[derive(Default)]
pub struct MediaState {
    pub now: NowPlaying,
    pub lyrics: LyricsState,
    pub players: Vec<PlayerEntry>,
    pub watching: bool,
    pub lyrics_enabled: bool,
    pub chosen: Option<String>,
    pub dismissed: Vec<String>,
    /// Player name → last played sample time (arbitration).
    pub last_played: Vec<(String, i64)>,
}

// ---------- System ------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize)]
pub struct BatteryState {
    pub percent: i32,
    pub plugged: bool,
    pub charging: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct NetworkState {
    pub connected: bool,
    pub connection: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct BtDevice {
    pub path: String,
    pub name: String,
    pub icon: String,
    pub battery: Option<i32>,
    pub connected: bool,
}

#[derive(Default)]
pub struct SystemState {
    pub battery: Option<BatteryState>,
    pub network: NetworkState,
    pub bluetooth: Vec<BtDevice>,
    pub camera_in_use: bool,
    pub fullscreen: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct VolumeState {
    pub available: bool,
    pub percent: i32,
    pub muted: bool,
    pub sink_name: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct BrightnessState {
    pub available: bool,
    pub percent: i32,
    pub device: String,
}

// ---------- Notifications ----------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: u64,
    pub app: String,
    pub app_icon: String,
    pub summary: String,
    pub body: String,
    pub actions: Vec<String>,
    pub at_ms: i64,
    pub read: bool,
    pub resident: bool,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NotifyState {
    pub items: VecDeque<Note>,
    pub dnd: bool,
    pub next_id: u64,
    /// live notification ids mirrored from org.freedesktop.Notifications
    pub mirror_ids: Vec<(u32, u64)>,
}

impl NotifyState {
    pub const MAX: usize = 200;
}

// ---------- App usage ---------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageStretch {
    pub app_id: String,
    pub name: String,
    pub start_ms: i64,
    pub ms: i64,
}

#[derive(Default, Serialize, Deserialize)]
pub struct AppUsageStore {
    pub stretches: Vec<UsageStretch>,
}

impl AppUsageStore {
    pub const MAX_STRETCHES: usize = 20_000;
}

// ---------- Aggregate ---------------------------------------------------

pub struct AppState {
    pub settings: Mutex<Settings>,
    pub pomodoro: Mutex<Pomodoro>,
    pub todo: Mutex<Todo>,
    pub calendar: Mutex<Calendar>,
    pub shelf: Mutex<Shelf>,
    pub clipboard: Mutex<Clipboard>,
    pub reminders: Mutex<Reminders>,
    pub media: Mutex<MediaState>,
    pub system: Mutex<SystemState>,
    pub volume: Mutex<VolumeState>,
    pub brightness: Mutex<BrightnessState>,
    pub notify: Mutex<NotifyState>,
    pub app_usage: Mutex<AppUsageStore>,
    pub demo: bool,
}

impl AppState {
    pub fn new(demo: bool) -> AppState {
        let (mut settings, status) = Settings::load(&paths().settings_file());
        if status != isle_core::store::LoadStatus::Loaded {
            let _ = settings.save(&paths().settings_file());
        }
        let mut pomodoro = Pomodoro::default();
        pomodoro.config = isle_core::pomodoro::Config {
            focus_minutes: settings.timer.focus_minutes,
            short_break_minutes: settings.timer.short_break_minutes,
            long_break_minutes: settings.timer.long_break_minutes,
            sessions_before_long_break: settings.timer.sessions_before_long_break,
            auto_start_breaks: settings.timer.auto_start_breaks,
            auto_start_focus: settings.timer.auto_start_focus,
        };
        AppState {
            settings: Mutex::new(settings),
            pomodoro: Mutex::new(pomodoro),
            todo: Mutex::new(isle_core::store::load_json(&paths().data_file("todo.json")).0),
            calendar: Mutex::new(isle_core::store::load_json(&paths().data_file("calendar.json")).0),
            shelf: Mutex::new(isle_core::store::load_json(&paths().data_file("shelf.json")).0),
            clipboard: Mutex::new(isle_core::store::load_json(&paths().data_file("clipboard.json")).0),
            reminders: Mutex::new(isle_core::store::load_json(&paths().data_file("reminders.json")).0),
            media: Mutex::new(MediaState::default()),
            system: Mutex::new(SystemState::default()),
            volume: Mutex::new(VolumeState::default()),
            brightness: Mutex::new(BrightnessState::default()),
            notify: Mutex::new(isle_core::store::load_json(&paths().data_file("notifications.json")).0),
            app_usage: Mutex::new(isle_core::store::load_json(&paths().data_file("app-usage.json")).0),
            demo,
        }
    }
}

pub type Shared = Arc<AppState>;

pub fn save_json<T: serde::Serialize>(name: &str, value: &T) {
    if let Err(e) = isle_core::store::save_json(&paths().data_file(name), value) {
        log::warn!("save {name}: {e}");
    }
}
