# Isle KDE Architecture

**Status:** living document for milestone M1 · **Audience:** contributors ·
Provenance of design decisions: `docs/upstream-audit.md` (D1–D12).

## 1. Module map

```
isle-kde/
├── crates/isle-core          # platform-independent domain logic (Rust, unit-tested)
│   ├── lrc.rs                #   synced-lyrics parser (LRC), offset, plain fallback
│   ├── track.rs              #   track-title cleanup ("Artist - Title (Official Video)")
│   ├── pomodoro.rs           #   focus/break state machine + config
│   ├── todo.rs               #   task store (≤500, 200-char titles, midnight clear)
│   ├── calendar.rs           #   Isle-owned events + natural-language time parse
│   ├── reminders.rs          #   timed reminders (≤50, ≤1 week)
│   ├── shelf.rs              #   6-slot file shelf model
│   ├── clipboard.rs          #   history model (text/link/image/files, pins, previews)
│   ├── store.rs              #   atomic JSON persistence, corrupt-file set-aside
│   └── settings.rs           #   settings schema + defaults + migration
├── crates/isle-daemon        # `isled` — D-Bus service (zbus 5, tokio)
│   ├── main.rs               #   single-instance, bus name, object export, supervision
│   ├── api/                  #   zbus interfaces: Media1, Pomodoro1, Todo1, Calendar1,
│   │                         #   Shelf1, Clipboard1, Reminders1, AppUsage1, System1,
│   │                         #   Notify1, Volume1, Brightness1, Settings1
│   ├── adapters/             #   platform adapters (all capability-detected):
│   │   ├── mpris.rs          #   MPRIS player arbitration + position sampling model
│   │   ├── lyrics.rs         #   LRCLIB client + cache (~/.cache/isle-kde/lyrics)
│   │   ├── art.rs            #   cover download + cache
│   │   ├── power.rs          #   UPower battery/AC (signals only)
│   │   ├── network.rs        #   NetworkManager state (signals only)
│   │   ├── bluetooth.rs      #   BlueZ devices + battery (ObjectManager)
│   │   ├── audio.rs          #   PipeWire/PulseAudio via wpctl/pactl SUBSCRIBE streams
│   │   ├── backlight.rs      #   udev netlink + sysfs backlight (PowerDevil optional)
│   │   ├── notify_mirror.rs  #   BecomeMonitor of org.freedesktop.Notifications (passive)
│   │   ├── klipper.rs        #   Klipper D-Bus clipboard mirror (introspected)
│   │   ├── camera.rs         #   camera-in-use via inotify on /dev/video*
│   │   ├── portal.rs         #   xdg-desktop-portal ScreenCast state (privacy)
│   │   └── kwin.rs           #   bridge to kwin-script (focus timing, fullscreen)
│   ├── demo.rs               #   simulated event source (demo mode)
│   └── report.rs             #   `isled --report|--doctor|--version`
├── shell/                    # Qt 6.8 / QML (CMake)
│   ├── island/               # `isle-island` — the notch (layer-shell-qt)
│   │   ├── src/              #   C++: layershell glue, backend bridge (QDBus),
│   │   │                     #   settings store, spring config, blur-behind (KWayland
│   │   │                     #   optional), demo driver, multi-screen manager
│   │   └── qml/              #   theme/ (tokens, motion), components/ (Glass, Spring
│   │                         #   wrappers, Shadow, Capsule), pages/ (Home, Music,
│   │                         #   Lyrics, Notifications, Timer, Reminders, Clipboard,
│   │                         #   Shelf, Calendar, System, Devices, Apps)
│   └── settings/             # `isle-settings` — settings app (live preview)
├── kwin-script/              # optional KWin script (focus + fullscreen hints)
├── data/                     # systemd user unit, D-Bus activation, desktop files, icons
├── scripts/                  # install.sh, uninstall.sh, package-deb.sh
├── packaging/debian/         # .deb packaging for Debian 13+
└── .github/workflows/        # CI: build + test + package + dependency audit
```

## 2. Process & data flow

- **isled** (Rust) owns `io.github.renomerx.isle.Daemon` on the session bus and
  serves every interface on `/io/github/renomerx/isle/Daemon`. State is exposed
  as read-only string properties holding JSON, `PropertiesChanged` on every
  change (identical protocol shape to upstream's documented contract — see
  `docs/dbus-api.md`).
- **isle-island** and **isle-settings** are D-Bus *clients*; there is no
  in-process backend, so a crash of the UI never takes down data collection and
  vice versa. The island reconnects automatically when `isled` appears
  (watch `NameOwnerChanged`).
- Persistence: `~/.local/share/isle-kde/*.json`, written atomically
  (tmp + rename + fsync), corrupt files moved to `*.corrupt-<ts>` — never
  silently dropped. Caches: `~/.cache/isle-kde/{art,lyrics}`.
- Configuration: `~/.config/isle-kde/settings.json` — written by
  `isle-settings` (and `island` for last-page memory), watched by `isled`
  (inotify) and the island (QFileSystemWatcher). All writes atomic.

## 3. KDE platform adapters — capability matrix

Every adapter probes its service at startup and on demand; failures are
non-fatal and visible in `isle-settings → Diagnostics` and `isled --doctor`.

| Capability | Primary | Probe | Degradation |
|---|---|---|---|
| Music | MPRIS (`org.mpris.MediaPlayer2.*`) | NameOwnerChanged | Music page hidden |
| Battery/AC | UPower | service presence | Alerts hidden |
| Network | NetworkManager | service presence | `network: unknown` |
| Bluetooth | BlueZ ObjectManager | service presence | Devices page shows "BlueZ unavailable" |
| Volume | `wpctl` (PipeWire) else `pactl` | binary + `subscribe` stream | Volume alerts hidden |
| Brightness | sysfs backlight + udev netlink; PowerDevil hint | `/sys/class/backlight` | Brightness alerts hidden |
| Notifications | passive D-Bus monitor (`BecomeMonitor`) | monitor grant | History empty + diagnostics |
| Clipboard | Klipper (`org.kde.klipper`) | introspection | add-only history |
| Focus timing / fullscreen | KWin script | `kpackagetool6` + kwin probe | Apps page hidden |
| Screen-share privacy | xdg-desktop-portal ScreenCast | portal presence | privacy mode unavailable |
| Blur-behind | KWin `org_kde_kwin_blur` (KWayland, compile-optional) | bind at runtime | flat translucency |
| Desktop calendars | Evolution Data Server (optional) | service presence | Isle-owned calendar only |

## 4. Presentation architecture (frontend)

- One layer-shell surface per screen (`QScreen`), anchored
  `top|left|right`, layer = `Top`, exclusive zone = 0 (Isle never steals panel
  space; it is sized and positioned around Plasma panels per
  `docs/configuration.md` §coexistence).
- `IslandRoot` (QML) is a pure state machine over presentations:
  `Compact | Peek | PeekButtons | Expanded`, driven by hover/click/alerts —
  never two at once (upstream product-spec §2 invariant).
- Geometry (width/height/radii/shoulders) flows through one `SpringAnimation`
  (spring 155 / damping 18) except radii/shoulders (critically damped 24.9);
  all constants live in `theme/Motion.qml` — single source of truth.
- Content layers (`Glass`, page stack, alert layer) cross-fade per the motion
  contract; pages slide ±48 px. `Settings.reduceAnimations` short-circuits all
  behaviours to end states.
- Multi-monitor: `ScreenManager` instantiates a `IslandRoot` per `QScreen`,
  honours `settings.displays = main | active | all`, and rebuilds on screen
  geometry/scale changes (fractional scaling: layout in logical px, paint at
  device ratio, align to rounded device pixels).

## 5. Security & privacy posture

- Local processing only in v1; no network endpoints except LRCLIB lyrics
  (user-toggleable) and update checks (opt-in, off by default).
- D-Bus method surface follows upstream's ACL model: methods that read user
  data (clipboard contents, settings writes) accept only well-known clients
  (`isle-island`, `isle-settings` — matched by `GetConnectionUnixProcessID` +
  executable path check); others get `AccessDenied`.
- Secrets (future AI providers): KWallet via `org.freedesktop.secrets`
  fallback chain — never plain files (M9).
- `isled` never runs commands in v1 (assistant is out of scope), so the
  Run/Deny command-card attack surface does not exist yet.

## 6. Testing strategy

| Layer | Tooling | Gate |
|---|---|---|
| isle-core | `cargo test` (unit, property-ish edge tables) | CI + local |
| isle-daemon | `cargo test` + integration tests on a private `dbus-daemon` session (zbus names, JSON shapes, signal ordering) | CI |
| QML | `qmllint`, `qmltestrunner` smoke (`shell/island/tests`), headless `--demo --self-test` screenshot grab | CI (trixie container) |
| C++ | compile `-Wall -Wextra` clean; small unit tests where logic is non-QML | CI |
| Packaging | `dpkg-deb --build` + install into a temp root; `lintian` best-effort | CI |
| Regression | feature-matrix re-verification checklist per release | release gate |
