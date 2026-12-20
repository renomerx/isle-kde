# Changelog

All notable changes to Isle KDE are documented here.
Format: [Keep a Changelog](https://keepachangelog.com/); versioning: [SemVer](https://semver.org/).

## [Unreleased] — 0.1.0-alpha (Milestone M0–M3)

### Added
- **M0 — Upstream audit.** Complete audit of `zickrian/isle` (architecture,
  licensing, D-Bus contract, GNOME integrations, animation system, feature
  completeness) in `docs/upstream-audit.md`; port strategy decisions D1–D12.
- **M1 — Architecture & docs.** Repository architecture, adopted D-Bus API
  contract, verified feature-parity matrix, motion design spec, install and
  troubleshooting guides, configuration reference, roadmap.
- **M2 — Backend (`isle-core`).** Domain logic: LRC lyrics parser, track-title
  cleaner, Pomodoro state machine, task store, calendar store with
  natural-language time parsing, reminders, 6-slot shelf, clipboard history
  model, atomic JSON persistence with corrupt-file set-aside. Unit tested.
- **M3 — Backend (`isle-daemon` / `isled`).** D-Bus service
  `io.github.renomerx.isle.Daemon`: `Media1` (MPRIS arbitration + position
  sampling + LRCLIB lyrics + covers), `Pomodoro1`, `Todo1`, `Calendar1`
  (Isle-owned events), `Shelf1`, `Clipboard1`, `Reminders1`, `AppUsage1`,
  `System1` (UPower/NetworkManager/BlueZ/camera), `Notify1` (passive
  notification mirror via D-Bus monitoring — Plasma's daemon untouched),
  `Volume1`/`Brightness1` (event-driven PipeWire/PulseAudio + udev backlight),
  `Settings1`. Adapters with capability detection and diagnostics.
- **M4 — Frontend (`shell/`).** `isle-island`: Qt 6 Quick layer-shell notch
  (Compact / Peek / Expanded presentations), spring-physics motion per upstream
  contract (spring 155 / damping 18), glass surfaces (KWin blur-behind where
  available), pages (Home, Music, Lyrics, Notifications, Timer, Reminders,
  Clipboard, Shelf, Calendar, System, Devices), alert system, multi-monitor,
  fractional scaling, reduce-animations. `isle-settings`: live-preview
  settings app. Non-invasive `--demo` mode with simulated events.
- **M5 — Platform integration.** KWin script for focus timing / fullscreen
  hints (`kwin-script/`), KGlobalAccel page shortcuts, Klipper clipboard
  mirror, portal-based screen-share privacy detection.
- **M6 — Packaging & CI.** Reproducible CMake + Cargo builds, Debian `.deb`
  packaging (`packaging/debian`), safe user-level `scripts/install.sh` /
  `scripts/uninstall.sh`, systemd user service + D-Bus activation, GitHub
  Actions CI (build + tests + `.deb` artifact + dependency audit).

[Unreleased]: https://github.com/renomerx/isle-kde/compare/v0.0.0...HEAD
