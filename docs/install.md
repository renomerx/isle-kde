# Installing Isle KDE

Reference platform: **Debian 13 Trixie (KDE Plasma 6.3+, KWin Wayland)**.
Other Plasma 6.x distributions should work (see compatibility notes at the end).

## Option A — user-level install (no root)

```sh
git clone https://github.com/renomerx/isle-kde.git
cd isle-kde
./scripts/install.sh
```

The script builds (or reuses `build/` + `target/release/`), installs into
`~/.local/bin` (binaries) and `~/.local/share/isle-kde` (data), registers the
systemd **user** service and D-Bus activation, and offers to install the KWin
focus script. It never touches system directories, Plasma config, or the
notification daemon. Re-running updates in place; settings are preserved.

Start now:

```sh
systemctl --user enable --now isle-kde        # daemon
~/.local/bin/isle-island &                    # or log out/in (autostart entry)
```

## Option B — .deb package

```sh
./scripts/package-deb.sh          # produces isle-kde_<ver>_amd64.deb
sudo apt install ./isle-kde_*.deb
systemctl --user enable --now isle-kde
```

Removal: `sudo apt remove isle-kde` (user data in `~/.local/share/isle-kde`
is kept; delete by hand or via `isle-kde-uninstall --purge`).

## Dependencies

Build: `build-essential cmake ninja-build pkg-config rustc cargo` (1.85+),
`qt6-base-dev qt6-declarative-dev libkf6coreaddons-dev libkf6config-dev
libkf6i18n-dev libkf6windowsystem-dev libkf6notifications-dev
libkf6iconthemes-dev liblayer-shell-qt-dev libkwayland-dev
qml6-module-qtquick* qml6-module-org-kde-desktop`.
Runtime: `layer-shell-qt`, Qt 6.8 QML modules, KWin (Wayland), PipeWire or
PulseAudio (`wpctl`/`pactl`), optional: Klipper (clipboard mirror), BlueZ,
NetworkManager, evolution-data-server (desktop calendars).

## KWin focus script (screen time + fullscreen hints) — optional

```sh
~/.local/bin/isle-kde-kwin-script install     # offered by install.sh
```

Installs a user-level KWin script (`kpackagetool6`), enables it, and asks KWin
to reconfigure. Uninstall with the same script's `remove`. Without it, the Apps
page shows an enable-prompt and fullscreen detection degrades to
"always visible" — everything else works.

## Uninstalling

```sh
./scripts/uninstall.sh            # or: ~/.local/bin/isle-kde-uninstall
# --purge also deletes ~/.local/share/isle-kde and ~/.cache/isle-kde
```

Removes binaries, services, D-Bus activation, the KWin script and caches.
Your tasks, events, clipboard history and shelf stay unless `--purge`.

## Compatibility notes

| Distro / DE | Expected state |
|---|---|
| Debian 13 + Plasma 6.3 + KWin Wayland | reference platform, CI-tested |
| KUbuntu 25.10+, Fedora 42+ (Plasma 6.x) | should work; file issues for gaps |
| Plasma on X11 | layer-shell unavailable → island refuses to start with a clear message (use X11 roadmap item) |
| GNOME/other DEs | not a target; `isled` runs but the island needs a wlr-layer-shell compositor |
