//! Settings schema (v1) — the single shared JSON document at
//! `~/.config/isle-kde/settings.json` (see docs/configuration.md).
//!
//! `merge_json` implements `Settings1.Set` semantics: deep-merge partial JSON
//! onto the current settings, ignoring unknown keys (forward compatibility).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub look: String,        // "black" | "glass" | "clear-glass"
    pub smoke: f64,          // 0..1
    pub tint: String,
    pub shape: String,       // "notch" | "pill"
    pub size: String,        // "standard" | "large"
    pub hang: i32,
    pub margin_top_px: i32,
    pub shadow_enabled: bool,
    pub shadow_radius: f64,
    pub shadow_opacity: f64,
    pub font_family: String,
    pub font_scale: f64,
    pub accent: String,
}

impl Default for Appearance {
    fn default() -> Self {
        Appearance {
            look: "glass".into(),
            smoke: 0.82,
            tint: "#1a1c22".into(),
            shape: "notch".into(),
            size: "standard".into(),
            hang: 0,
            margin_top_px: 0,
            shadow_enabled: true,
            shadow_radius: 24.0,
            shadow_opacity: 0.45,
            font_family: String::new(),
            font_scale: 1.0,
            accent: "#7aa2ff".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Clock {
    pub format: String, // "24h" | "12h" | "system"
    pub seconds: String, // "auto" | "always" | "never"
    pub show_date: bool,
    pub show_song: bool,
}

impl Default for Clock {
    fn default() -> Self {
        Clock {
            format: "24h".into(),
            seconds: "auto".into(),
            show_date: true,
            show_song: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Behavior {
    pub open_on_hover: bool,
    pub hover_delay_ms: u32,
    pub close_on_leave_ms: u32,
    pub switch_tabs_on_hover: bool,
    pub auto_hide: String, // "off" | "always" | "maximized"
    pub reveal_in_fullscreen: bool,
    pub reduce_animations: bool,
}

impl Default for Behavior {
    fn default() -> Self {
        Behavior {
            open_on_hover: true,
            hover_delay_ms: 120,
            close_on_leave_ms: 300,
            switch_tabs_on_hover: false,
            auto_hide: "off".into(),
            reveal_in_fullscreen: false,
            reduce_animations: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pages {
    pub order: Vec<String>,
    pub enabled: std::collections::BTreeMap<String, bool>,
    pub home_cards: Vec<String>,
    pub shortcut_calendar: String,
    pub shortcut_clipboard: String,
}

impl Default for Pages {
    fn default() -> Self {
        let order = [
            "home", "music", "notifications", "timer", "reminders", "clipboard",
            "shelf", "calendar", "devices", "system", "apps",
        ];
        let mut enabled = std::collections::BTreeMap::new();
        for p in order {
            enabled.insert(p.to_string(), true);
        }
        Pages {
            order: order.iter().map(|s| s.to_string()).collect(),
            enabled,
            home_cards: ["notifications", "timer", "reminders", "calendar"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            shortcut_calendar: "Meta+V".into(),
            shortcut_clipboard: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub notifications: bool,
    pub duration_ms: u32,
    pub over_fullscreen: bool,
    pub volume: bool,
    pub brightness: bool,
    pub charging: bool,
    pub network: bool,
    pub bluetooth: bool,
    pub caps_lock: bool,
    pub new_song: bool,
    pub sounds: bool,
    pub calendar_minutes: i32, // 0..=60, -1 none
}

impl Default for Alerts {
    fn default() -> Self {
        Alerts {
            notifications: true,
            duration_ms: 4000,
            over_fullscreen: false,
            volume: true,
            brightness: true,
            charging: true,
            network: true,
            bluetooth: true,
            caps_lock: true,
            new_song: true,
            sounds: false,
            calendar_minutes: 5,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Media {
    pub lyrics: bool,
    pub lyrics_netease: bool,
    pub watching: bool,
}

impl Default for Media {
    fn default() -> Self {
        Media { lyrics: true, lyrics_netease: false, watching: false }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TimerCfg {
    pub focus_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
    pub sessions_before_long_break: u32,
    pub auto_start_breaks: bool,
    pub auto_start_focus: bool,
    pub dnd_while_focusing: bool,
}

impl Default for TimerCfg {
    fn default() -> Self {
        TimerCfg {
            focus_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
            sessions_before_long_break: 4,
            auto_start_breaks: true,
            auto_start_focus: false,
            dnd_while_focusing: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClipboardCfg {
    pub enabled: bool,
    pub hide_while_sharing: bool,
    pub excluded_apps: Vec<String>,
}

impl Default for ClipboardCfg {
    fn default() -> Self {
        ClipboardCfg {
            enabled: true,
            hide_while_sharing: true,
            excluded_apps: ["keepassxc", "org.keepassxc.keepassxc", "1password", "bitwarden"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SystemMonitorCfg {
    pub enabled: bool,
    pub interval_seconds: u32,
    pub cpu: bool,
    pub ram: bool,
    pub gpu: bool,
    pub net: bool,
}

impl Default for SystemMonitorCfg {
    fn default() -> Self {
        SystemMonitorCfg {
            enabled: false,
            interval_seconds: 2,
            cpu: true,
            ram: true,
            gpu: true,
            net: true,
        }
    }
}

/// The full settings document (schema v1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub schema: u32,
    pub appearance: Appearance,
    pub clock: Clock,
    pub behavior: Behavior,
    pub displays_policy: String, // "main" | "active" | "all"
    pub pages: Pages,
    pub alerts: Alerts,
    pub media: Media,
    pub timer: TimerCfg,
    pub clipboard: ClipboardCfg,
    pub system_monitor: SystemMonitorCfg,
    pub dnd: bool,
    pub demo: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            schema: 1,
            appearance: Appearance::default(),
            clock: Clock::default(),
            behavior: Behavior::default(),
            displays_policy: "main".into(),
            pages: Pages::default(),
            alerts: Alerts::default(),
            media: Media::default(),
            timer: TimerCfg::default(),
            clipboard: ClipboardCfg::default(),
            system_monitor: SystemMonitorCfg::default(),
            dnd: false,
            demo: false,
        }
    }
}

impl Settings {
    pub fn load(path: &std::path::Path) -> (Self, crate::store::LoadStatus) {
        crate::store::load_json::<Settings>(path)
    }

    pub fn save(&self, path: &std::path::Path) -> crate::Result<()> {
        crate::store::save_json(path, self)
    }

    /// Deep-merge `patch` (a JSON object) onto these settings. Returns true if
    /// anything changed. Unknown keys are ignored (no schema breakage).
    pub fn merge_json(&mut self, patch: &serde_json::Value) -> bool {
        let Ok(mut current) = serde_json::to_value(&*self) else {
            return false;
        };
        if deep_merge(&mut current, patch) {
            if let Ok(new) = serde_json::from_value::<Settings>(current) {
                if *self != new {
                    *self = new;
                    return true;
                }
            }
        }
        false
    }
}

/// Merge `patch` into `target`, returning whether anything changed.
fn deep_merge(target: &mut serde_json::Value, patch: &serde_json::Value) -> bool {
    match (target, patch) {
        (serde_json::Value::Object(t), serde_json::Value::Object(p)) => {
            let mut changed = false;
            for (k, v) in p {
                if let Some(tv) = t.get_mut(k) {
                    changed |= deep_merge(tv, v);
                }
                // unknown keys: ignored
            }
            changed
        }
        (t, p) if *t != *p => {
            *t = p.clone();
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_docs() {
        let s = Settings::default();
        assert_eq!(s.appearance.look, "glass");
        assert_eq!(s.behavior.hover_delay_ms, 120);
        assert_eq!(s.pages.order[0], "home");
        assert_eq!(s.alerts.duration_ms, 4000);
        assert_eq!(s.timer.focus_minutes, 25);
    }

    #[test]
    fn partial_deserialization_keeps_defaults() {
        let s: Settings =
            serde_json::from_str(r#"{"appearance":{"look":"black"}}"#).unwrap();
        assert_eq!(s.appearance.look, "black");
        assert_eq!(s.appearance.smoke, 0.82, "untouched fields keep defaults");
    }

    #[test]
    fn merge_json_applies_and_ignores_unknown() {
        let mut s = Settings::default();
        let patch = serde_json::json!({
            "appearance": {"shape": "pill"},
            "totally_unknown": 42,
            "behavior": {"reduce_animations": true}
        });
        assert!(s.merge_json(&patch));
        assert_eq!(s.appearance.shape, "pill");
        assert_eq!(s.behavior.reduce_animations, true);
        assert!(!s.merge_json(&patch), "no-op merge reports no change");
    }

    #[test]
    fn round_trip_save_load() {
        let dir = std::env::temp_dir().join(format!("isle-settings-{}", std::process::id()));
        let path = dir.join("settings.json");
        let mut s = Settings::default();
        s.dnd = true;
        s.save(&path).unwrap();
        let (got, status) = Settings::load(&path);
        assert_eq!(status, crate::store::LoadStatus::Loaded);
        assert!(got.dnd);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
