# Isle KDE

**A notch-style island for KDE Plasma.** A native Qt 6/QML port of
[Isle](https://github.com/zickrian/isle) — music with synced lyrics, notifications,
focus timer, reminders, calendar, clipboard shelf, file shelf, device batteries,
screen time and system monitor, living in a beautifully animated notch at the
top of your screen under **KWin Wayland**.

Developed under the **RENOMERX** identity · License **GPL-3.0-or-later**
(see `NOTICE` for upstream attribution) · Targets **Debian 13 Trixie,
KDE Plasma 6.3+, Qt 6.8+**.

```
┌─────────────── isled (Rust, zbus) ───────────────┐
│ MPRIS · lyrics · timer · tasks · calendar · shelf│
│ clipboard · notifications (passive mirror)       │
│ UPower · NetworkManager · BlueZ · PipeWire · udev│
│            exposed on the session D-Bus          │
└───────────────────────┬──────────────────────────┘
        ┌───────────────┴────────────────┐
  isle-island (Qt 6/QML,           isle-settings (Qt Quick,
  wlr-layer-shell via              live appearance preview,
  layer-shell-qt) — draws          module management)
  the island & its motion
```

## Quick install (Debian 13 Trixie · KWin Wayland)

Grab the `.deb` packages from the [latest release](https://github.com/renomerx/isle-kde/releases/latest) — no compiler needed:

```bash
sudo apt install ./isle-daemon_*.deb ./isle-kde_*.deb
systemctl --user enable --now isle-daemon
isle-island            # add --demo for a safe preview with simulated events
```

Every capability is optional and degrades loudly — run `isled --doctor` for the
per-capability status. Build-from-source instructions are in `docs/install.md`.

## Why Isle KDE

- **Native, not a plasmoid.** A standalone layer-shell surface: coexists with
  Plasma panels, Latte Dock NG, WhiteSur Dark and fullscreen apps instead of
  fighting them. No panel required.
- **The motion is the product.** One spring (stiffness 155, damping 18) drives
  growth; corners clamp per frame; content cross-fades 160/320 ms; pages slide
  48 px in 260 ms — the exact motion contract from Isle's product spec,
  honouring *Reduce Animations*.
- **Glass that behaves.** Translucent surfaces with KWin blur-behind
  (`org_kde_kwin_blur`), tints, smoked-glass opacity, customisable shadows and
  typography — degrade gracefully to flat translucency without KWin blur.
- **Event-driven to the core.** Zero polling while idle: D-Bus signals,
  `pactl subscribe`, udev netlink, inotify. MPRIS position is read only while
  the music page is on screen. Animations run only while a spring moves.
- **Privacy-first.** All processing is local. The notification integration is
  a *passive* D-Bus monitor — KDE's notification daemon is never replaced or
  disabled. Optional features detect their capabilities and say so honestly.

## Feature highlights (v0.1)

| Area | Status |
|---|---|
| Notch: clock, live activities, spring expand, notch/pill shapes | ✅ |
| Music: MPRIS players, artwork, scrubber, LRCLIB synced lyrics | ✅ |
| Notifications mirrored into the island + history + Do Not Disturb | ✅ |
| Volume / brightness / charging / network / Bluetooth / Caps Lock alerts | ✅ |
| Pomodoro timer, reminders, calendar (Isle-owned events) | ✅ |
| Clipboard history (via Klipper mirror), 6-slot file shelf with drag & drop | ✅ |
| System monitor (CPU / RAM / GPU when exposed / net rates) | ✅ |
| Device batteries (BlueZ), app usage (via KWin script) | ✅ |
| Multi-monitor, fractional scaling, high-DPI, reduce-animations | ✅ |
| Settings app with live preview, presets, diagnostics, reset | ✅ |
| Demo mode (`isle-island --demo`) — simulated events, zero integration | ✅ |
| Voice/AI assistant, AI agent cards, phone sharing | ⛔ roadmap (see `ROADMAP.md`) |

The **verified feature-parity matrix** (every upstream feature, row by row,
with evidence status) lives in [`docs/feature-matrix.md`](docs/feature-matrix.md).

## Building

Reference platform: Debian 13 (Trixie). Dependencies:

```sh
sudo apt install build-essential cmake ninja-build pkg-config \
  rustc cargo qt6-base-dev qt6-declarative-dev qml6-module-qtquick* \
  libkf6coreaddons-dev libkf6config-dev libkf6i18n-dev \
  libkf6windowsystem-dev libkf6notifications-dev libkf6iconthemes-dev \
  liblayer-shell-qt-dev layer-shell-qt libkwayland-dev \
  qml6-module-org-kde-desktop qml6-module-qtqml-workerscript
```

```sh
cmake -S shell -B build -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build build
cargo build --release --manifest-path Cargo.toml   # isled
cargo test  --manifest-path Cargo.toml             # unit + integration tests
```

See [`docs/install.md`](docs/install.md) for user-level install, the `.deb`
route, autostart and uninstall.

## Running

```sh
isled &                  # backend daemon (or: systemctl --user enable --now isle-kde)
isle-island              # the island (Wayland/KWin required)
isle-island --demo       # demo mode: simulated events, no system integration
isle-settings            # settings app
```

## Documentation

| Document | Contents |
|---|---|
| [`docs/upstream-audit.md`](docs/upstream-audit.md) | Audit of upstream Isle (architecture, licensing, contracts) |
| [`docs/architecture.md`](docs/architecture.md) | Isle KDE architecture & module map |
| [`docs/dbus-api.md`](docs/dbus-api.md) | The D-Bus contract `isled` serves |
| [`docs/feature-matrix.md`](docs/feature-matrix.md) | Verified upstream feature parity |
| [`docs/motion-design.md`](docs/motion-design.md) | Motion & visual system specification |
| [`docs/configuration.md`](docs/configuration.md) | Settings reference (XDG paths) |
| [`docs/install.md`](docs/install.md) · [`docs/troubleshooting.md`](docs/troubleshooting.md) | Install / fix |
| [`ROADMAP.md`](ROADMAP.md) · [`CHANGELOG.md`](CHANGELOG.md) | Where we are, where we go |

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md). Bug reports, ideas and PRs welcome —
please keep the feature matrix honest and the performance budget respected.

## License & attribution

Copyright © 2026 RENOMERX / Isle KDE contributors.

Isle KDE is free software under the GNU General Public License v3 or later.
It is a derivative work of [Isle](https://github.com/zickrian/isle)
(© 2026 zickrian, GPL-3.0-or-later), reimplemented natively for KDE Plasma;
see `NOTICE` for the full attribution and provenance record.
