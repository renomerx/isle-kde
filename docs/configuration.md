# Configuration Reference (Isle KDE)

All configuration is XDG-compliant:

| Path | Purpose |
|---|---|
| `~/.config/isle-kde/settings.json` | All settings (schema below), atomic writes |
| `~/.local/share/isle-kde/` | Persistent state: `calendar.json`, `reminders.json`, `clipboard.json`, `clips/`, `shelf/`, `app-usage.json`, `notifications.json`, `todo.json` |
| `~/.cache/isle-kde/` | `art/`, `lyrics/` (trimmed caches) |
| `~/.local/state/isle-kde/` | Logs (`isled.log`) when not under journald |

Never edit `settings.json` while `isle-settings` is open (last writer wins);
the daemon and island reload on file change (inotify / QFileSystemWatcher).

## settings.json schema (v1)

```jsonc
{
  "schema": 1,
  "appearance": {
    "look": "glass",            // "black" | "glass" | "clear-glass"
    "smoke": 0.82,              // glass darkness 0..1
    "tint": "#1a1c22",
    "shape": "notch",           // "notch" | "pill"
    "size": "standard",         // "standard" | "large"
    "hang": 0,                  // px below bar edge (notch hanging)
    "shadow": { "enabled": true, "radius": 24, "opacity": 0.45 },
    "font": { "family": "", "scale": 1.0 },
    "accent": "#7aa2ff"
  },
  "clock": { "format": "24h", "seconds": "auto", "showDate": true, "showSong": false },
  "behavior": {
    "openOnHover": true, "hoverDelayMs": 120, "closeOnLeaveMs": 300,
    "switchTabsOnHover": false, "autoHide": "off",  // "off"|"always"|"maximized"
    "revealInFullscreen": false, "reduceAnimations": false
  },
  "displays": { "policy": "main" },  // "main" | "active" | "all"
  "pages": {
    "order": ["home","music","notifications","timer","reminders","clipboard","shelf","calendar","devices","system","apps"],
    "enabled": { "home": true, "music": true, "notifications": true, "timer": true,
                 "reminders": true, "clipboard": true, "shelf": true, "calendar": true,
                 "devices": true, "system": true, "apps": true },
    "homeCards": ["notifications","timer","reminders","calendar"],
    "shortcuts": { "calendar": "Meta+V", "clipboard": "" }
  },
  "alerts": {
    "notifications": true, "durationMs": 4000, "overFullscreen": false,
    "volume": true, "brightness": true, "charging": true, "network": true,
    "bluetooth": true, "capsLock": true, "newSong": true, "sounds": false,
    "calendarMinutes": 5
  },
  "media": { "lyrics": true, "lyricsNetease": false },
  "timer": { "focusMinutes": 25, "shortBreakMinutes": 5, "longBreakMinutes": 15,
             "sessionsBeforeLongBreak": 4, "autoStartBreaks": true, "autoStartFocus": false,
             "dndWhileFocusing": true },
  "clipboard": { "enabled": true, "hideWhileSharing": true, "excludedApps": ["keepassxc","org.keepassxc.keepassxc","1password","bitwarden"] },
  "systemMonitor": { "enabled": false, "intervalSeconds": 2,
                     "metrics": { "cpu": true, "ram": true, "gpu": true, "net": true } },
  "dnd": false,
  "demo": false
}
```

## Coexistence settings (Plasma)

Isle KDE never modifies Plasma configuration. Recommended setups:

- **Native Plasma panel (top):** island positions itself in the panel's free
  centre (`appearance.hang = 0`); it reads panel geometry visually via margins
  (`appearance.marginTopPx` auto-set by the island's drag-to-position).
- **Plasma panel (bottom) / no panel:** pill shape floating 8 px from the top.
- **Latte Dock NG / other docks:** set `behavior.autoHide = "maximized"` and
  `hang` as needed. WhiteSur Dark: `look: "glass"` reads best.
- **Fullscreen apps:** default stands down completely; `revealInFullscreen`
  brings it back at the top edge; `alerts.overFullscreen` shows alerts over a
  fullscreen app (off by default — upstream parity).

## Notifications policy (KDE)

Isle mirrors notifications passively and shows them in the island. Plasma's own
banners remain until you choose otherwise in
*System Settings → Notifications* (a deep-link button is provided in
`isle-settings → Notifications`). Isle's Do Not Disturb suppresses Isle's own
alerts and in-island banners; pair it with Plasma's DND for a silent desktop.
Isle never claims `org.freedesktop.Notifications`.
