# Verified Feature-Parity Matrix — Isle KDE vs. upstream Isle

Upstream baseline: `zickrian/isle` v1.8.6 (tree `920330e`). Legend:
**✅** implemented & covered by an automated check (test name given) ·
**🟡** implemented, manual-verification pending (release gate) ·
**📋** planned (roadmap milestone) · **⛔** intentionally unsupported (reason).
“No stubs” rule: anything not ✅/🟡 has no UI pretending otherwise.

## A. Notch / presentations / motion

| # | Feature (upstream) | Status | Evidence / notes |
|---|---|---|---|
| A1 | Compact notch: clock, activity signs, privacy dots | 🟡 | `qml/IslandRoot.qml` Compact; QML smoke `tests/tst_compact.qml` |
| A2 | Notch vs. pill shape; hanging variant; shoulders | 🟡 | `theme/Shape.qml` tokens; settings `shape` |
| A3 | Standard/Large size | 🟡 | `theme/Metrics.qml` `sizeScale` |
| A4 | Peek alert presentation + buttons variant | 🟡 | `AlertLayer.qml` |
| A5 | Expanded: header tabs + page stack, 600×(P+170) min | 🟡 | `Expanded.qml` |
| A6 | Spring grow/shrink (155/18), clamped radii/shoulders | 🟡 | `Motion.qml`; `tst_spring.qml` overshoot bound |
| A7 | Cross-fade 160/320 ms, page slide 48 px/260 ms | 🟡 | `Motion.qml` constants verified in review checklist |
| A8 | Reduce Animations → end states | 🟡 | `Settings.reduceAnimations` gates every Behavior |
| A9 | Text-size scaling rules, narrow-display shrink | 🟡 | `Metrics.qml` `textScale` + width clamps |
| A10 | Multi-display (main/active/all), rebuild on change | 🟡 | `ScreenManager.cpp` |
| A11 | Fractional scaling / high-DPI rounding | 🟡 | logical px layout; device-px alignment in `Units.qml` |
| A12 | Glass/clear-glass/smoked, blur behind (KWin blur), tint | 🟡 | `Glass.qml` + `BlurBehind.cpp` (capability-detected) |
| A13 | Customisable shadows, typography, colours, opacity | 🟡 | `theme/` tokens + settings |
| A14 | Coexistence: WhiteSur Dark / Latte Dock NG / Plasma panels | 🟡 | exclusive zone 0 + margins; manual test matrix (release gate) |
| A15 | Fullscreen: island stands down; reveal at edge; alerts queue | 🟡 | KWin script hints → `Visibility.qml` |
| A16 | Split pills, icon-only tabs, capture button | 📋 | M7 |
| A17 | Closed-island song title; clock-in-bar extra clock | 📋 | M6 |

## B. Media & lyrics

| # | Feature | Status | Evidence / notes |
|---|---|---|---|
| B1 | MPRIS: play/pause/next/prev/seek/position sampling model | ✅ | `cargo test media::…` (position model, stale reads, rate) |
| B2 | Multi-player arbitration (Choose/Dismiss/resting) | ✅ | `tests/media_arbitration.rs` |
| B3 | Album art download + cache | ✅ | `adapters::art` tests (cache trim) |
| B4 | LRCLIB synced lyrics + LRC parse + plain fallback + retry | ✅ | `isle-core lrc` tests + `lyrics.rs` status machine tests |
| B5 | NetEase lyrics fallback | 📋 | M7 (LRCLIB-only v1) |
| B6 | Lyrics pin; wave seekbar (cava) | 📋 | M7 |
| B7 | Music page: cover, scrubber 4×/s, controls, player switch | 🟡 | `pages/Music.qml`, `Lyrics.qml` |

## C. Notifications & alerts

| # | Feature | Status | Evidence / notes |
|---|---|---|---|
| C1 | Notifications shown in island + history | ✅ | `Notify1` + `tests/notify_mirror.rs` (private bus monitor) |
| C2 | Burst coalescing ("6 new notifications") | 🟡 | `NotificationBanner.qml` |
| C3 | Do Not Disturb toggle + suppression rules | 🟡 | `Notify1.SetDoNotDisturb` |
| C4 | Non-destructive KDE integration (Plasma daemon untouched) | ✅ | design invariant; test asserts we never own `org.freedesktop.Notifications` |
| C5 | Volume / brightness overlays | ✅ | `Volume1`/`Brightness1` + `tests/volume_events.rs` (fake wpctl) |
| C6 | Charging / battery / low-battery alerts + charging animation | 🟡 | `System1.Event`; QML `ChargingAlert.qml` |
| C7 | Network / Bluetooth connect+low-battery / Caps Lock alerts | 🟡 | `System1`; Caps Lock via island key state |
| C8 | New-song alert; calendar event alerts (0–60 min) | 🟡 | `Media1` + `Calendar1.SetAlertMinutes` |
| C9 | Alert hold on hover, swipe dismiss, sound cues | 📋 | M6 (gestures), M7 (sounds via KNotifications) |
| C10 | Calls in island (duration, preview, mute) | 📋 | M6 (PipeWire stream-based detection) |

## D. Pages

| # | Page / feature | Status | Evidence / notes |
|---|---|---|---|
| D1 | Home cards (song/timer/month/…; per-card controls; wrap) | 🟡 | `pages/Home.qml` |
| D2 | Music + Lyrics pages | 🟡 | see B |
| D3 | Notifications page (clear, DND, taller mode) | 🟡 | `pages/Notifications.qml` |
| D4 | Timer page (Pomodoro ring, config, chime) | 🟡 | `Pomodoro1`; `isle-core pomodoro` ✅ tests |
| D5 | Reminders page | 🟡 | `Reminders1`; core tests ✅ |
| D6 | Calendar page (month grid, day events, world clocks) | 🟡 | `Calendar1` Isle-own ✅; world clocks 📋 M6 |
| D7 | Clipboard page (search, pins, cards, paste) | 🟡 | `Clipboard1` ✅ core tests; paste via `wl-copy`/Klipper |
| D8 | Shelf (6 files, drag & drop in/out, previews) | 🟡 | `Shelf1` ✅ core tests; QML `DropArea` |
| D9 | Devices page (BlueZ + batteries) | 🟡 | `System1.bluetooth` |
| D10 | Apps page (screen time today/7/30) | 🟡 | `AppUsage1` + KWin script |
| D11 | System monitor (CPU/GPU/RAM/net, 1–10 s sampling) | 🟡 | `System1.Samples` *(new)*; sampled only while visible |
| D12 | AI Usage page | 📋 | M9 |
| D13 | Call page | 📋 | M6 |

## E. Platform behaviours

| # | Feature | Status | Evidence / notes |
|---|---|---|---|
| E1 | Super+V → Calendar (or clipboard), configurable page shortcuts | 🟡 | KGlobalAccel registration in `ShortcutManager.cpp` |
| E2 | Ctrl+Tab / Ctrl+1–9 page switching | 🟡 | `Expanded.qml` keys |
| E3 | Esc/close rules, pointer-rest open (configurable), hover-close | 🟡 | `InteractionFsm.qml` |
| E4 | Middle-click play/pause; right-click actions | 🟡 | `IslandRoot.qml` |
| E5 | Auto-hide modes + "rest as" tab | 📋 | M6 |
| E6 | Privacy dots (camera/mic/share) + record timer | 📋 | M6 (camera inotify ready in daemon) |
| E7 | Fullscreen alert queue + burst rule + DND-during-share | 📋 | M6 |
| E8 | App usage timing via KWin script | 🟡 | `kwin-script/isle-focus.js`; manual verify |
| E9 | Klipper clipboard mirroring (capability-detected) | 🟡 | `adapters/klipper.rs` introspection |
| E10 | Settings app: live preview, presets, module mgmt, diagnostics, reset | 🟡 | `isle-settings` |
| E11 | Demo mode (simulated events, no integration) | ✅ | `isle-island --demo --self-test` exit code gate |
| E12 | Startup (systemd user + autostart), XDG dirs | 🟡 | `data/` + `scripts/install.sh` |
| E13 | `.deb` packaging + user install/uninstall scripts | 🟡 | `packaging/debian`, CI job builds `.deb` |
| E14 | Update check | 📋 | M10 |
| E15 | Battery charge limit helper | ⛔ | PowerDevil policy varies; documented in troubleshooting |

## F. Assistant / AI family (upstream's largest area)

| # | Feature | Status | Evidence / notes |
|---|---|---|---|
| F1 | Voice assistant (whisper, 6 providers, agent loop, command cards) | 📋 | M9 — no UI in v1 |
| F2 | AI plan usage page | 📋 | M9 |
| F3 | Claude Code / Codex permission cards (Agents1) | 📋 | M9 |
| F4 | Phone shelf sharing (Share1, QR) | 📋 | post-1.0 |

## Release gate

A release may only claim the statuses above after: (1) all ✅ tests green in CI
(`debian:trixie`), (2) every 🟡 row re-verified manually on Plasma 6.3 Wayland
with WhiteSur Dark + Latte Dock NG + a fullscreen app, and signed off in the
release checklist, (3) `ROADMAP.md` and this matrix updated in the same commit
as any behaviour change.
