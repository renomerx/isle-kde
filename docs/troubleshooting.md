# Troubleshooting Isle KDE

First stop — the diagnostics page (**isle-settings → Diagnostics**) or:

```sh
isled --doctor     # what works: adapters, capabilities, KWin script, services
isled --report     # bug-report text (versions + capability log, no personal data)
```

## The island does not appear

1. Are you on **KWin Wayland**? `echo $XDG_SESSION_TYPE` must print `wayland`
   (`qdbus6 org.kde.KWin /KWin supportInformation | grep -i compositor` to
   confirm KWin). On X11 the island refuses to start (by design).
2. Is the daemon up? `systemctl --user status isle-kde` · `isled --doctor`.
3. Is another layer-shell app sitting on top-centre? (e.g. another notch
   utility). Isle avoids Plasma panels but cannot avoid a second island —
   disable the other one.
4. Fractional scale oddity: set `displays.policy = "main"` and restart
   `isle-island` to rebuild surfaces.

## Notifications don't show in the island

The passive monitor may have been denied by the bus: check Diagnostics →
"Notification mirror". Run `dbus-monitor --session "interface='org.freedesktop.Notifications'"`
to confirm traffic exists. Remember: Isle mirrors; it does not replace Plasma's
banners. To silence Plasma banners, toggle them in *System Settings →
Notifications* (deep-link in `isle-settings → Notifications`).

## Clipboard history stays empty

Klipper is required for capture (Plasma's clipboard component).
Diagnostics → "Clipboard (Klipper)" shows the introspection result. Enable
clipboard history in *System Settings → Clipboard*, or start `klipper`.
Without Klipper, pasting from Isle's clipboard page still works for items
added by Isle itself (e.g. screenshots copied via the shelf).

## Volume/brightness alerts missing

Volume needs `wpctl` (PipeWire) or `pactl` on PATH (Diag: "Audio"). Brightness
needs `/sys/class/backlight/*` (laptops; external monitors via DDC are out of
scope in v1). Both features are hidden when unavailable — never broken.

## Screen time page says "enable focus timing"

Install the KWin script: `~/.local/bin/isle-kde-kwin-script install`, then
`qdbus6 org.kde.KWin /KWin reconfigure`. If `kpackagetool6` is missing, install
`kpackagetool6` (package `kpackage-dev`/`kde-cli-tools` depending on distro).

## The island overlaps my panel / dock

Isle never resizes Plasma panels. Set `appearance.hang` and margins in
`isle-settings → Appearance`, or use pill shape with `hang = 8`. With Latte
Dock NG, use `behavior.autoHide = "maximized"`.

## Animations stutter with blur enabled

Your KWin blur effect may be disabled or costly on weak GPUs. Set
`appearance.look = "black"` or `shadow.enabled = false`; check
`Appearance → Performance`. Also honour *Reduce Animations* (System Settings →
Accessibility) — Isle follows it.

## Everything is blank in --demo

Demo mode deliberately loads **no** system integration; the simulated stream
drives all pages. Use `isle-island` without `--demo` for real data.

## Known limitations (v0.1, honest list)

- AI assistant / AI agents / phone sharing: not in v1 (ROADMAP M9).
- NetEase lyric fallback, cava wave, calls, world clocks, record timer: roadmap.
- Desktop-calendar writes need Evolution Data Server; Akonadi is roadmap.
- Auto-hide modes and "rest as" edge tab: roadmap M6.
- Plasma banner suppression is manual (by design — non-destructive).

Still stuck? Open an issue with your `isled --report` output attached.
