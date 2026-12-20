# Isle KDE Roadmap

Milestones follow the charter order: architecture → functional prototype →
native system integrations → upstream feature parity → animation refinement →
performance optimisation → packaging → stable release validation.
Status markers: ✅ done · 🚧 in progress · 📋 planned · ⛔ explicitly out of scope (documented).

## M0 — Upstream audit ✅
- Audit `zickrian/isle`: architecture, licensing, Rust backend, D-Bus
  interfaces, dependencies, GNOME integrations, frontend, animation system,
  feature completeness → `docs/upstream-audit.md`. Port strategy D1–D12.

## M1 — Architecture, contracts, repository ✅
- Modular repository (backend / KDE adapters / QML / config / assets / tests /
  packaging). Adopted D-Bus contract, feature matrix, motion spec, install,
  troubleshooting, configuration docs.

## M2 — Domain core (`isle-core`) ✅
- LRC parser, track cleaner, Pomodoro, tasks, calendar (+ NL time parse),
  reminders, shelf, clipboard model, atomic persistence. Unit tests green on
  Debian 13 rustc (1.85).

## M3 — Functional prototype backend (`isled`) ✅
- D-Bus service with real adapters: MPRIS+lyrics+art, UPower, NetworkManager,
  BlueZ, PipeWire/PulseAudio (subscribe), backlight (udev netlink), passive
  notification mirror, Klipper clipboard mirror, settings store, demo
  simulator. Unit-tested (67 tests); `isled --version/--doctor` smoke green.

## M4 — Functional prototype frontend (`isle-island`, `isle-settings`) 🚧
- Layer-shell notch: Compact / Peek / Expanded presentations, spring motion,
  glass, alerts, pages (Home, Music, Lyrics, Notifications, Timer, Reminders,
  Clipboard, Shelf, Calendar, System, Devices, Apps), settings app with live
  preview, demo mode. **Source complete** (LayerShellQt API-verified); the
  Qt 6.8/KF6 compile runs in the `debian:trixie` CI job (no Qt in the dev
  sandbox) — marker flips to ✅ once CI is green.

## M5 — Native system integrations 🚧
- KWin script (focus timing, fullscreen hints) with kpackagetool6 install,
  KGlobalAccel shortcuts, portal screen-share privacy, screen-lock handling
  (logind `LockedHint`), multi-display policies.

## M6 — Upstream feature parity 📋
- Remaining matrix rows: calls detection, world clocks, record timer/privacy
  dots, Home-card customisation, alert taxonomy completeness, per-page
  shortcuts, notification burst coalescing, App-usage 7/30-day reports,
  EDS desktop calendar adapter (optional capability).

## M7 — Animation refinement 📋
- Frame-clamped corner/shoulder springs, per-frame outline clamp, cross-fade
  timing audit against `docs/motion-design.md`, cover-change choreography,
  ring sweeps, seekbar wave (optional cava), reduce-animations audit,
  per-monitor fractional-scale rounding audit.

## M8 — Performance optimisation 📋
- Idle wake-up audit (target: ≤ 1/min), zero-poll verification, memory budget
  (< 60 MB RSS for isled+island typical), battery efficiency pass, animation
  frame-clock gating, startup latency budget.

## M9 — AI family (assistant, agents, usage) 📋
- Voice assistant (whisper.cpp helper), provider wrappers (Claude Code, Codex,
  Grok, opencode, Pi, Antigravity) reusing upstream's documented provider
  protocol; Claude Code/Codex permission hooks (`Agents1`); AI plan usage
  (`Usage1`); secure credential storage via KWallet/libsecret.

## M10 — Packaging & stable release 🚧
- `.deb` + user-level scripts, systemd user service + D-Bus activation, GitHub
  Actions (build, test, package, dependency audit `cargo-deny`/`cargo-audit`,
  regression smoke), signed release artifacts,1.0 validation checklist
  against the matrix.

## Explicitly out of scope (records of unsupported features)
| Feature | Status | Why / where documented |
|---|---|---|
| Destructively replacing Plasma's notification daemon | ⛔ never | Charter; `docs/feature-matrix.md` §Notifications |
| GNOME Shell extension compatibility | ⛔ never | Port targets Plasma |
| Windows backend (`isle-windows`) | ⛔ never | Upstream-only |
| NetEase lyrics fallback | 📋 M7+ | LRCLIB-only in v1 (matrix) |
| Phone shelf sharing (HTTP/QR) | 📋 post-1.0 | Large security surface; matrix row |
| AI assistant + AI agents | 📋 M9 | Honest gap until then (matrix) |
| Water reminders | ⛔ never | Removed upstream too |
