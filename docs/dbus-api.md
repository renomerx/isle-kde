# isled D-Bus API (Isle KDE)

`isled` owns `io.github.renomerx.isle.Daemon` on the session bus and serves every
interface at `/io/github/renomerx/isle/Daemon`. State is exposed as read-only
string properties holding JSON, with `PropertiesChanged` emitted on every change.
Timestamps are milliseconds since the Unix epoch; durations are milliseconds
unless the name says `_us` (microseconds).

This contract is **shape-compatible** with the Isle upstream D-Bus API
(`zickrian/isle` `docs/dbus-api.md`), re-rooted under the `io.github.renomerx.isle`
namespace (upstream audit D2). Members marked *(new)* are Isle KDE additions
required by the KDE platform (they replace GNOME-Shell-owned state).

**Caller ACLs.** Methods that read what the user copied (`Clipboard1.GetText`,
`Clipboard1.Search`) or mutate shell-owned state accept only Isle KDE frontends
(`isle-island`, `isle-settings`, matched by connection credentials); any other
caller gets `org.freedesktop.DBus.Error.AccessDenied`.

**CLI:** `isled --version`, `isled --doctor` (capability report), `isled --report`
(bug report text), `isled --demo` (simulate without adapters). A second `isled`
exits at once leaving the running one alone.

## io.github.renomerx.isle.Media1

The active MPRIS player: the one picked with `Choose` while it runs, else the one
playing, else the one that played last (a paused song before a browser's media
that rests). Another player starting to play ends the pick. A player put away
with `Dismiss` is left out until it plays again.

| Member | Signature | |
|---|---|---|
| `PlayPause()`, `Next()`, `Previous()` | | Control the active player. |
| `SetPosition(x position_us)` | | Seek to an absolute position. |
| `Raise()` | | Bring the player's window to the front (KWin: activate its window; best-effort). |
| `Choose(s name)` | | Show and control the player `name` (from `Players`). |
| `Dismiss()` | | Put the active player away until it plays again. |
| `SetLyrics(b enabled)` | | Look lyrics up online (LRCLIB), or not; off, `Lyrics` says `off`. |
| `SetWatching(b watching)` | | While on, read the active player at once and then every second it plays (0.35 s to confirm a lagging read, 0.5 s while a new speed is measured, 10 s after a failed read). Off, no timer at all. |
| `NowPlaying` | `s` | `{available, identity, desktop_entry, status, title, artist, album, art_path, length_us, position_us, sampled_at_ms, rate, can_go_next, can_go_previous, can_play_pause, can_seek, resting}` |
| `Lyrics` | `s` | `{track, status, lines: [{time_ms, text}]}`; `status`: `none|loading|synced|plain|instrumental|not_found|error|unavailable|off` |
| `Players` | `s` | `[{name, identity, desktop_entry, playing, active}]`, sorted by name; empty unless two or more players run. |

Position model follows upstream exactly (sampling, `Seeked`, stale-read rules,
rate measurement, `resting`). Covers cached in `~/.cache/isle-kde/art` (500
newest, trimmed).

## io.github.renomerx.isle.Pomodoro1

| Member | Signature | |
|---|---|---|
| `Start()`, `StartPhase(s phase)`, `Pause()`, `Stop()`, `Skip()` | | `StartPhase`: `focus|short_break|long_break`; `idle` stops. |
| `SetConfig(s json)` | | Replace the configuration. |
| `State` | `s` | `{phase, running, ends_at_ms, started_at_ms, remaining_ms, duration_ms, completed_sessions, sessions_before_long_break, today_sessions, today_focus_ms}` |
| `Config` | `s` | `{focus_minutes, short_break_minutes, long_break_minutes, sessions_before_long_break, auto_start_breaks, auto_start_focus}` |
| `PhaseFinished(s finished, s next)` | signal | A phase ran out (not for `Skip`/`Stop`). |

## io.github.renomerx.isle.Todo1

| Member | Signature | |
|---|---|---|
| `Add(s text) → t id` | | Blank refused; > 200 chars or a 501st task: `LimitsExceeded`. |
| `SetDone(t id, b done)`, `Rename(t id, s title)`, `Remove(t id)`, `ClearDone()` | | Finished tasks cleared at midnight. |
| `Items` | `s` | `[{id, title, done, done_at_ms}]` |

## io.github.renomerx.isle.Calendar1

Isle's own calendar events, kept in `~/.local/share/isle-kde/calendar.json`.
Local wall-clock times. *(Desktop-calendar writes via Evolution Data Server are
a capability-detected adapter — the EDS methods below exist but fail with
`Unavailable` when no EDS runs; see feature matrix.)*

| Member | Signature | |
|---|---|---|
| `Add(s date, s text) → t id` | | `YYYY-MM-DD` + a line like `Dinner 8:00 pm`, `Standup 9:00-9:15`, `Gym at 7pm`; no time → all day. `InvalidArgs` on bad date or no title. |
| `Parse(s text) → s` | | How `Add` reads text: `{title, start, end}` (`HH:MM` or null). |
| `Update(t id, s date, s title, s start, s end)` | | Change an Isle-owned event; `start`/`end` `HH:MM` or `""`. |
| `Remove(t id)` | | |
| `Events` | `s` | `[{id, title, date, start, end}]` by day and time; events over 400 days old forgotten. |
| `SetAlertMinutes(i minutes)` | | VALARM minutes before a timed event; `0` at start; `-1` none (default). |
| `Calendars() → s`, `Colors() → s`, `MeetingLink(s, s)`, `AddTo`, `AddDetails`, `RemoveDesktop`, `EditDesktop` | | EDS-backed members (upstream shapes). Fail `Unavailable` without EDS. |

## io.github.renomerx.isle.Shelf1

| Member | Signature | |
|---|---|---|
| `Add(as uris)` | | Local `file://` URIs; holds 6 files (more: `LimitsExceeded`). |
| `Remove(s uri)`, `Clear()`, `Refresh()` | | `Refresh` drops vanished files (network files: 2 s grace). |
| `Items` | `s` | `[{uri, name, added_at_ms}]`, newest first. |

## io.github.renomerx.isle.Clipboard1

History fed by the Klipper mirror *(new source design for KDE — upstream was
fed by GNOME Shell)*. Images in `~/.local/share/isle-kde/clips`.

| Member | Signature | |
|---|---|---|
| `AddText(s text, s app_id) → t id` | | ≤ 512 KiB, not blank; lone URL is a `link`. |
| `AddImage(ay png, s app_id) → t id` | | ≤ 16 MiB, ≤ 40 Mpx. |
| `AddFiles(as uris, s app_id) → t id` | | `file://` only, ≤ 1000. |
| `GetText(t id) → s`, `Search(s query) → at ids` | | Frontend-only. |
| `Touch(t id)`, `SetPinned(t id, b)`, `Remove(t id)`, `Clear()` | | ≤ 10 pinned; `Clear` keeps pinned. |
| `Items` | `s` | `[{id, kind, preview, uris, image, thumb, thumb_width, thumb_height, width, height, app_id, at_ms, pinned}]` |

Beyond 20 unpinned items the oldest are dropped. Same content re-copied moves to
the top and keeps its id.

## io.github.renomerx.isle.Reminders1

| Member | Signature | |
|---|---|---|
| `Add(x delay_ms, s text) → t id` | | ≤ 1 week ahead; ≤ 50 waiting; text ≤ 200 chars. |
| `Dismiss(t id)` | | |
| `Items` | `s` | `[{id, text, due_ms}]`, soonest first (`due_ms` = absolute epoch ms). |
| `Due(t id, s text)` | signal | Fired when a reminder comes due; the reminder stays in `Items` until `Dismiss`. |

## io.github.renomerx.isle.AppUsage1

| Member | Signature | |
|---|---|---|
| `Report(a(ssxx) stretches)` | | Timed stretches `(app_id, name, start_ms, ms)` from the KWin focus script. ≤ 1000 per call. |
| `ReportFocus(s app_id, s name, x start_ms, x ms)` | *(new)* | Single-stretch shorthand used by the KWin script (`callDBus`). |
| `Items(s range) → s` | | `range` = `today|week|month`: `{"apps": [{app_id, name, ms, share}], "days": {date: ms}, "total_ms": …}`. |
| `Clear()` | | Reset history (settings). |

Kept 30 days in `~/.local/share/isle-kde/app-usage.json`. Focus timing requires
the KWin script; without it the Apps page shows an enable-prompt.

## io.github.renomerx.isle.System1

| Member | Signature | |
|---|---|---|
| `State` | `s` | `{battery: {percent, plugged, charging} or null, network: {connected, connection, name}, bluetooth: [{path, name, icon, battery}], camera_in_use, fullscreen}` |
| `Samples() → s` | | On-demand readings for the System page only (no background polling): `{cpu_percent, ram_used_mb, ram_total_mb, gpu_percent, net_rx_bps, net_tx_bps, at_ms}`. |
| `Event(s json)` | signal | `{kind:"power"|"battery_low"|"battery_full"|"network"|"bluetooth"|"bluetooth_low", …}` per upstream shapes. |

## io.github.renomerx.isle.Notify1 *(new — KDE notification mirror)*

Passive mirror of `org.freedesktop.Notifications` traffic (D-Bus monitoring;
Plasma's notification daemon is **never** replaced). History in
`~/.local/share/isle-kde/notifications.json` (newest 200).

| Member | Signature | |
|---|---|---|
| `Items` | `s` | `[{id, app, app_icon, summary, body, actions, at_ms, read, resident}]`, newest first. |
| `Dismiss(t id)`, `Clear()`, `MarkAllRead()` | | |
| `SetDoNotDisturb(b on)`, `DndState` → `b` | | DND suppresses Isle alerts and banners-in-island; Plasma banner policy is the user's (settings deep-link). |
| `Incoming(s json)` | signal | `{id, app, app_icon, summary, body, actions, at_ms}` — live banner in the island. |
| `Closed(t id, s reason)` | signal | |

## io.github.renomerx.isle.Volume1 *(new)* · Brightness1 *(new)*

| Member | Signature | |
|---|---|---|
| `Volume1.State` | `s` | `{available, percent, muted, sink_name}` (output switching lands with Devices page, M6) |
| `Volume1.SetPercent(i)`, `SetMuted(b)`, `SetOutput(s name)` | | Event-driven via `pactl subscribe`; `SetOutput` fails `Unavailable` until M6. |
| `Volume1.Changed` | signal `s` | State JSON. |
| `Brightness1.State` | `s` | `{available, percent, device}` |
| `Brightness1.SetPercent(i)` | | udev netlink + sysfs; DDC/CI monitors out of scope v1. |
| `Brightness1.Changed` | signal `s` | |

## io.github.renomerx.isle.Settings1 *(new)*

| Member | Signature | |
|---|---|---|
| `Get() → s`, `Set(s json)` | | Whole-settings JSON (schema in `docs/configuration.md`); merge-on-set. |
| `Reset()` | | One-click reset to defaults. |
| `Changed(s json)` | signal | After any write (settings app or file watch). |

## Not served in v1 (documented, no stubs)

`Assistant1`, `Usage1`, `Agents1`, `Share1`, `Updates1`, `ShelfWindow1`
(Qt island hosts its own drop surface instead) — see `ROADMAP.md` M9 and the
feature matrix. Calling them returns `org.freedesktop.DBus.Error.UnknownMethod`
with a pointer to the roadmap.

## Error names (wire-level wording)

Logical failures below are carried on the wire as follows (names as they
actually appear on D-Bus):

| Logical | Wire error name | Message |
|---|---|---|
| `LimitsExceeded` | `org.freedesktop.DBus.Error.Failed` | `LimitsExceeded: …` |
| `Unavailable` | `org.freedesktop.DBus.Error.Failed` | `Unavailable: …` |
| `InvalidArgs` | `org.freedesktop.DBus.Error.InvalidArgs` | detail text |
| ACL rejection (non-approved caller) | `org.freedesktop.DBus.Error.AccessDenied` | — |
| interface/member not in v1 | `org.freedesktop.DBus.Error.UnknownMethod` | pointer to roadmap |
