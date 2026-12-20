# Upstream Audit — zickrian/isle

**Audit date:** 2026-12-20 · **Upstream revision audited:** tree `920330e` (`main`)
**Auditor:** Isle KDE architecture (RENOMERX) · **Status:** complete, code-freeze input for Milestone 0

This is the pre-code audit required by the Isle KDE charter. Every architectural
decision in `docs/architecture.md` cites findings here. Source of truth for the
material: upstream repository files fetched verbatim into `../upstream-audit/`
(README, LICENSE, Cargo.toml, docs/dbus-api.md, docs/product-spec.md,
docs/platforms.md, docs/install.md, CONTRIBUTING.md, SECURITY.md, full git tree).

---

## 1. What upstream is

**Isle** is “a notch-style island for GNOME and Windows”: a Dynamic-Island-style
notch docked at the top-centre of the screen, at rest showing the clock and live
activities, expanding on hover into a tabbed panel (Music + synced lyrics,
Notifications, Pomodoro timer, Reminders, Calendar, Clipboard/Shelf, App usage,
Devices, AI usage, System monitor) plus a voice/AI assistant and AI coding-agent
permission cards.

Two frontends share one backend:

| Frontend | Tech | Role |
|---|---|---|
| GNOME Shell extension | GJS (JavaScript), St/Clutter, GNOME Shell 46–51 | Draws the island **inside the shell**, owns animations, notifications, focus tracking |
| Windows app | Rust + Direct2D (isle-windows) | Same island drawn by the Windows compositor |

The Linux backend is a Rust daemon (`isled`) exposing a documented D-Bus API.

## 2. Repository inventory (584 files)

| Area | Contents | Notes |
|---|---|---|
| `crates/isle-core` | Platform-independent domain logic: `lrc.rs`, `track.rs`, `pomodoro.rs`, `todo.rs`, `calendar.rs`, `shelf.rs`, `clipboard.rs`, `reminders.rs`, `app_usage.rs`, `battery.rs`, `speech.rs`, `voice.rs`, `agents/` (hook rules + payloads), `release.rs` | **Unit tested; the prime reuse target** |
| `crates/isle-daemon` | `isled` (zbus D-Bus service). Modules: `media/` (MPRIS, art, lyrics, netease), `system/` (power/UPower, network/NM, bluetooth/BlueZ, camera, sleep), `assistant/` (25 modules: Claude/Codex/Grok/opencode/Pi/agy providers, agent loop, mic, keyring), `agents/` (Claude/Codex hooks), `share/` (phone HTTP server), `calendar.rs` + `eds.rs` (Evolution Data Server), `clipboard.rs`, `shelf.rs`, `usage.rs` (AI plan usage), `meeting.rs`, `updates.rs`, `caller.rs` (D-Bus caller ACL), `clock.rs`, `store.rs`, `login_env.rs` | Large; mostly desktop-agnostic except noted below |
| `crates/isle-shelf` | GTK 4 drag-and-drop helper window for the files tray (own D-Bus name `…isle.ShelfWindow`) | **GTK/GNOME-adjacent → replaced** |
| `crates/isle-whisper` | whisper.cpp speech recognition helper (Vulkan GPU/CPU) | Optional; keep out of v1 scope, roadmap |
| `crates/isle-windows` | Windows port | Irrelevant to KDE port |
| `gnome-extension/` | 202 files: `extension.js`, `prefs.js` (127 KB settings UI), `stylesheet.css` (115 KB), `src/` with `controller.js` (197 KB), `island.js`, `compact.js`, `expanded.js`, `peek.js`, `glass.js`, `spring.js`, `widgets.js`, `alerts.js`, `notifications.js`, `pages/*` (14 pages), `daemon.js` (D-Bus client), `wallClock.js`, `textSize.js`, `cava.js`, `call.js`, `voice.js`, GSettings schema (38 KB) | **Entire UI layer → replaced by Qt 6/QML** |
| `tests/extension` | `node --test` / `gjs -m` tests of GNOME-free JS parts | Reference for parity tests |
| `data/` | `isled.service` (systemd user), 2 D-Bus activation files, Inter variable font (OFL 1.1) | Reuse patterns |
| `scripts/` | `package.sh`, `package-system.sh`, `setup-voice.sh`, `isle-charge-limit`, `ci/smoke-test.sh`, `large-type.py`, `bot-mascots.py` | Packaging patterns |
| `packaging/` | AUR PKGBUILD, .deb/.rpm packaging (30 files) | Debian packaging reference |
| `docs/` | `product-spec.md` (100 KB, the UI/UX single source of truth), `dbus-api.md` (41 KB), `platforms.md`, `install.md` + images | **Contracts to port against** |
| CI | `.github/workflows/ci.yml`, `release.yml` (21 KB), `deny.toml` (cargo-deny) | Patterns to adapt |

## 3. Licensing

- **Upstream license: GPL-3.0-or-later** (`LICENSE`, full GPLv3 text; README
  “License” section confirms “version 3 … or any later version”).
- Copyright © 2026 zickrian.
- Bundled/derived third-party assets (all with NOTICE files upstream): Inter
  typeface (SIL OFL 1.1); bloub avatar expressions © Jérémy Perret (MIT);
  open-bot-avatar outlines © Dominik Scholz (MIT); Hairline Icons (MIT);
  Lucide “calendar-days”/“astroid” shapes (ISC); AI vendor logos from Simple
  Icons (CC0, trademarks shown nominatively).

**Compliance plan for Isle KDE (implemented in `NOTICE`):**

1. Isle KDE is a derivative work of a GPL-3.0-or-later project → the whole
   distribution is licensed **GPL-3.0-or-later**. ✔ (`LICENSE`)
2. Upstream attribution preserved: `NOTICE` and README credit zickrian/isle as
   the originating project and link it; modified-file provenance is recorded in
   `docs/architecture.md` §1.
3. No upstream third-party *assets* (fonts, icons, mascots) are copied into
   Isle KDE; the UI draws original QML/vector artwork and uses the system font
   stack, avoiding OFL/MIT asset obligations entirely. Asset licenses listed in
   `NOTICE` remain for documentation of the upstream relationship.
4. D-Bus interface names, JSON shapes and behavioural specs were re-implemented
   from the **documented** API (`docs/dbus-api.md`) and product spec, in code
   written for Qt/KDE; namespace is re-rooted to
   `io.github.renomerx.isle.*` so no false affiliation with zickrian’s bus
   names exists. Shape compatibility is a deliberate interoperability choice.

## 4. Rust backend audit

**Workspace** (Cargo.toml): resolver 3, members `isle-assistant`, `isle-core`,
`isle-daemon`, `isle-shelf`, `isle-whisper`, `isle-windows`; default members the
first three. `version = 1.8.6`, `edition 2024`, `rust-version 1.88` (let chains),
license GPL-3.0-or-later, `publish = false`. Release profile: `lto=fat`,
`codegen-units=1`, `strip=true`, `opt-level="z"` except whisper (speed).

**Key dependencies:** `zbus 5` (tokio feature), `tokio 1`, `serde`/`serde_json`,
`jiff` (local time via system tzdb), `ureq 3` (rustls, json — LRCLIB/NetEase/
updates), `image 0.25` (png only), `inotify`, `dirs 7`, `anyhow`, `log`+
`env_logger`, `toml_edit` (Codex config surgery), `subtle` (constant-time token
compare), `qrcode`, `httparse`, `md5`, `x11rb`, `gdk4-x11`/`gtk4` (shelf only),
`futures-util`, `libc`.

**Rust-version note for Isle KDE:** Debian 13 (Trixie) ships `rustc 1.85.x`.
Isle KDE therefore targets **edition 2021, rust-version 1.85** (verified in the
build sandbox: rustc 1.85.1) and avoids 1.88-only syntax (let chains). This is
stricter than upstream and matches the “test against Debian 13’s actual
dependency versions” requirement.

**Architecture of `isled`:** single tokio process; owns bus name
`io.github.zickrian.isle.Daemon`, all interfaces on one object path
`/io/github/zickrian/isle/Daemon`; state exposed as **read-only string
properties containing JSON**, `PropertiesChanged` on every change; timestamps
in ms since epoch; caller ACLs (`caller.rs`) gate “shell-only” methods
(clipboard reads, assistant control, agent resolve, phone share) to the GNOME
Shell extension’s unique name. Persistence in `~/.local/share/isle/*.json`
(atomic writes; corrupt files set aside), caches in `~/.cache/isle`.

### 4.1 D-Bus interface inventory (15 interfaces)

| Interface | Purpose | Desktop coupling |
|---|---|---|
| `Media1` | MPRIS active-player arbitration (choose/playing/last), position sampling model, LRCLIB+NetEase lyrics, covers, players list | none (MPRIS is freedesktop) |
| `Pomodoro1` | Focus timer state machine, phase signals | none |
| `Todo1` | Task list (≤500, 200-char titles) | none |
| `Calendar1` | Isle-own events (natural-language parse) **+ EDS desktop calendars** (add/edit/remove/meeting links/VALARMs) | EDS is **GNOME** (evolution-data-server) |
| `Shelf1` | 6-slot file shelf | none |
| `Share1` | Phone-to-shelf HTTP server, QR pairing | NetworkManager (freedesktop) |
| `Clipboard1` | Clipboard history store (text/link/image/files, pins, thumbs) — **the extension feeds it** | data source is GNOME Shell |
| `Reminders1` | Timed reminders | none |
| `AppUsage1` | Per-app screen time store — **the extension times focus** | focus tracking is GNOME Shell |
| `Assistant1` | Voice/AI agent (whisper + Claude/Codex/Grok/opencode/Pi/agy CLI wrappers), command-run cards | desktop actions run in the extension |
| `Usage1` | AI plan usage (Anthropic/OpenAI/Antigravity/opencode/Qwen) | none |
| `Agents1` | Claude Code/Codex permission hooks (install/remove hooks in their configs) | island presence = GNOME Shell |
| `Updates1` | GitHub release check | none |
| `System1` | Battery/network/Bluetooth list/camera-in-use + events | UPower/NM/BlueZ/inotify — all freedesktop |
| `ShelfWindow1` | (served by `isle-shelf`, not `isled`) DnD helper window | GTK 4 |

Full member-level spec: upstream `docs/dbus-api.md` (41 KB, 6 sections);
Isle KDE’s adopted contract: `docs/dbus-api.md`.

### 4.2 GNOME-specific integrations (the replace list)

| Upstream mechanism | GNOME API used | Isle KDE replacement |
|---|---|---|
| Island drawing/animation | GNOME Shell St/Clutter in-panel actor | **Qt Quick + layer-shell-qt** (KWin `zwlr_layer_shell_v1`) standalone surface |
| Top-bar shaping/colouring | Shell panel mutation | Not applicable — Plasma panel untouched; island is an independent layer-shell surface coexisting with panels (docs/configuration.md §coexistence) |
| Notification banners + history | Shell `MessageTray`, extension-owned | **Passive D-Bus monitoring** of `org.freedesktop.Notifications` (`BecomeMonitor`), history owned by daemon (`Notify1`), Plasma daemon untouched |
| Volume/brightness overlays | Shell quick-settings state | daemon adapters: PipeWire/PulseAudio via `wpctl`/`pactl` **subscribe streams** (event-driven); backlight via **udev netlink** + sysfs (PowerDevil optional) |
| Battery/charging alerts | Shell powerd/UPower | UPower D-Bus (same as upstream) |
| Network/Bluetooth alerts | Shell NM/BlueZ proxies | NetworkManager/BlueZ D-Bus (same as upstream) |
| Caps Lock | Shell `modifiers` | XKB state via `xkbcommon`/Qt `KeyboardModifier` on the island surface |
| App focus timing (screen time) | Shell `focus-app`/window tracker | **KWin script** (`kwin-script/isle-focus.js`, `callDBus` → `AppUsage1.ReportFocus`), KWin ≥6 scripting API |
| Fullscreen detection / reveal | Shell window-agnostic `Meta` | KWin script reports `fullScreenChanged` counts → daemon `System1.FullscreenHint` + layer-shell `on-demand` keyboard/`exclusion` policy |
| Calendar (desktop events) | EDS over D-Bus | EDS adapter **retained as optional capability** (works on any DE where evolution-data-server runs); Akonadi adapter = roadmap |
| Clipboard watch | Shell clipboard APIs | **Klipper D-Bus** (`org.kde.klipper`) mirror with introspection-based capability detection; fallback: add-only history + `wl-copy` for set |
| Calls detection | Shell audio events (Sound events/raop) | PipeWire/PulseAudio source-stream monitor (new recording/call streams) + portal-backed window hints (roadmap: `x-dg-paste`/tealdeer) — v1: stream-based detection |
| Screen-share privacy (hide clip contents) | Shell `screencast` state | `org.freedesktop.portal.Desktop` ScreenCast session state via its `Session` properties (capability-detected) |
| Voice assistant desktop actions | GJS in-shell | **Out of v1 scope** (feature matrix row: `Assistant — not in v1`); CLI provider crates (`isle-assistant`) design reused in Milestone 7+ |
| Shelf DnD helper | GTK 4 window (`isle-shelf`) | Qt Quick drop area **inside the layer-shell island** + `xdg-desktop-portal` FileChooser for pickers; `Shell1`/`ShelfWindow1` Qt replacement |
| Window mgmt for AI agent (tiles, raise) | Shell window ops | Roadmap: KWin script `org.kde.kwin` helper |
| GSettings schema | `org.gnome.shell.extensions.isle` | JSON settings at `~/.config/isle-kde/settings.json` (shared by daemon + both Qt apps; atomic writes; documented in `docs/configuration.md`) |
| Shortcuts (Super+V etc.) | Shell keybindings | KGlobalAccel via `org.kde.kglobalaccel` registered actions + settings app binding UI |

### 4.3 Frontend implementation & animation system (upstream)

- The GNOME extension is hand-drawn Clutter: `island.js` (61 KB) owns the
  presentations (Compact / Peek / Peek-with-buttons / Expanded per
  `product-spec.md` §2), `spring.js` the physics, `glass.js`+`shader.js` the
  translucent look, `widgets.js`/`pages/*` the 14 pages, `alerts.js` the alert
  taxonomy, `stylesheet.css` 115 KB of tokens.
- **Motion contract** (product-spec §Motion — quoted for implementation):
  - One spring for size grow/shrink: **stiffness 155, damping 18, mass 1**
    (≈3.5 % overshoot, peak 0.37 s, settled 0.57 s ≈ `cubic-bezier(.34,1.32,.5,1)`
    over 0.62 s).
  - Corner radius & shoulders: same speed, **no overshoot** (critically damped),
    clamped per frame so corners never exceed the body.
  - Content cross-fade: out 160 ms, in 320 ms after 120 ms delay (no scaling).
  - Page slide 48 px + fade, 260 ms ease-out.
  - New song: cover/title fade out 160 ms → resize → fade in 320 ms after 200 ms.
  - Alert rings sweep 1 s starting 350 ms in.
  - “Reduce animations” → jump to end state.
- **Performance budget** (product-spec §8 — binding on Isle KDE): idle ≈ one
  wake-up/minute (clock only), no polling; animate only while a spring moves;
  tick only the visible page (scrubber 4×/s, timer 1×/s); MPRIS position read
  only while music/lyrics visible (1 s cadence with the upstream catch-up
  rules); isled event-driven (D-Bus signals, inotify on camera, netlink udev);
  share server dormant when off.

### 4.4 Feature completeness (upstream v1.8.6)

Implemented upstream (audit target for parity matrix): clock/activities notch,
spring expand, Home cards, Music (MPRIS multi-player, art, seek, rate-measure),
synced lyrics (LRCLIB + optional NetEase, pin), notifications + DND + burst
coalescing, volume/brightness/charging/network/BT/CapsLock/low-battery/new-song
alerts, calls (duration, preview, mute), Pomodoro (config, ring, chime),
reminders, calendar (own + EDS, meeting links, VALARMs), clipboard history
(kinds, pins, search, thumbs), shelf (6 files, DnD, phone share w/ QR),
devices (BlueZ batteries), app usage (30 days, 7-day view), system monitor
(CPU/GPU/RAM/net, 1–10 s sampling), world clocks, privacy dots + record timer,
AI assistant (6 providers, agent loop, command cards w/ Run/Deny),
AI plan usage, Claude Code/Codex agent permission cards, updates check,
settings (6 tabs, live preview), multi-display, fractional scaling,
reduce-animations, text-size scaling rules.

## 5. Isle KDE port strategy (decisions D1–D12)

| # | Decision |
|---|---|
| D1 | **Reimplement against documented contracts**, in code written for Qt/KDE; vendored upstream source limited to none; domain logic in `isle-core` follows upstream’s documented behaviour with its own tests (clean-room against docs, not against upstream code) |
| D2 | Bus root `io.github.renomerx.isle.*`, path `/io/github/renomerx/isle/Daemon`; JSON-property protocol kept identical in shape |
| D3 | Frontend: `isle-island` (Qt 6.8 Quick, layer-shell-qt top-centre surface per screen) + `isle-settings` (Qt Quick Controls, KDE desktop style) — **no plasmoids/panels required** |
| D4 | Spring physics: `SpringAnimation { spring: 155; damping: 18 }` (mass 1 ⇒ exact upstream oscillator; ζ≈0.72 ⇒ ≈3.8 % overshoot, matches ≈3.5 %), critically damped variant `damping: 24.9` for radii/shoulders |
| D5 | Glass: translucent fill + **KWin blur-behind** (`org_kde_kwin_blur` via KWayland::Client, optional at build time); fallback flat translucency; tints, opacity, shadows QML-configurable |
| D6 | Notifications: passive `BecomeMonitor` mirror; never claims `org.freedesktop.Notifications`; DND governs Isle alerts + documents Plasma banner toggle deep-link |
| D7 | Audio/backlight/network/battery/BT: event-driven adapters (`pactl`/`wpctl` subscribe, udev netlink, NM/UPower/BlueZ signals) with capability detection + diagnostics |
| D8 | Screen time + fullscreen hints: optional **KWin script** (kpackagetool6, user-level), `callDBus` bridge; feature degrades to hidden with diagnostics |
| D9 | Settings: `~/.config/isle-kde/settings.json`, atomic, watched via inotify/QFileSystemWatcher; one-click reset; demo mode flag |
| D10 | Demo mode: `isle-island --demo` with simulated event source; zero system integration — first-run default |
| D11 | Assistant/AI, phone share, NetEase lyrics, cava wave: **explicitly out of v1** (feature matrix, roadmap M7–M9) — no stubs pretending otherwise |
| D12 | Debian 13 is the reference platform (Qt 6.8, Plasma 6.3, KWin Wayland, rustc 1.85, cmake 3.31); CI builds in `debian:trixie` |

## 6. Risks

1. **Layer-shell + Plasma coexistence** (panels, latte, fullscreen): mitigated by
   per-output exclusive-zone policy, `visibilityRules` design and CI/manual test
   matrix (WhiteSur Dark, Latte Dock NG).
2. **Klipper API surface** is under-documented: introspect at runtime; degrade
   to add-only history (D7).
3. **KWin script API drift** across Plasma 6.x: pin documented API subset,
   probe at runtime (`kwin --version`), diagnostics page shows script status.
4. **Fractional scaling** on layer-shell: sizes computed in logical px;
   `Screen.devicePixelRatio` drives rounded-device-pixel alignment.
5. **GPL compliance**: keep NOTICE, mark modified files, ship license texts.

## 7. Verdict

Upstream is a mature, well-documented (product spec + D-Bus API + platform
docs), GPL-3.0-or-later Rust + GNOME-Shell codebase with a clean seam: the
daemon’s contract is desktop-agnostic except for six listed integration points,
all of which have native KDE replacements. The port is feasible with full
feature parity as the target, staged honestly in `ROADMAP.md`, with v1 covering
everything except the AI/assistant family, phone sharing and EDS write paths.
