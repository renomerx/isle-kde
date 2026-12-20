#!/usr/bin/env bash
# Isle KDE — source-install helper (dev builds). For packages use
# scripts/package-deb.sh or your distro's build.
set -euo pipefail
cd "$(dirname "$0")/.."

PREFIX="${PREFIX:-$HOME/.local}"
echo "==> building Rust daemon"
cargo build --release -p isle-daemon

if command -v cmake >/dev/null && pkg-config --exists Qt6Core 2>/dev/null; then
  echo "==> building Qt frontend"
  cmake -S shell -B shell/build -G Ninja -DCMAKE_BUILD_TYPE=Release
  cmake --build shell/build
else
  echo "!! Qt 6 not found — skipping frontend (daemon-only install)"
fi

echo "==> installing to $PREFIX"
install -Dm755 target/release/isled "$PREFIX/bin/isled"
[ -x shell/build/island/isle-island ] && install -Dm755 shell/build/island/isle-island "$PREFIX/bin/isle-island"
[ -x shell/build/settings/isle-settings ] && install -Dm755 shell/build/settings/isle-settings "$PREFIX/bin/isle-settings"
mkdir -p "$PREFIX/lib/systemd/user" "$PREFIX/share/dbus-1/services" "$PREFIX/share/applications" "$PREFIX/share/icons/hicolor/scalable/apps"
install -m644 data/systemd/user/isle-daemon.service "$PREFIX/lib/systemd/user/"
install -m644 data/dbus-1/services/io.github.renomerx.isle.Daemon.service "$PREFIX/share/dbus-1/services/"
install -m644 data/applications/*.desktop "$PREFIX/share/applications/"
install -m644 data/icons/hicolor/scalable/apps/isle-kde.svg "$PREFIX/share/icons/hicolor/scalable/apps/"
[ -d shell/island/qml ] && mkdir -p "$PREFIX/share/isle-kde" && cp -r shell/island/qml "$PREFIX/share/isle-kde/qml"
[ -d shell/settings/qml ] && cp -r shell/settings/qml "$PREFIX/share/isle-kde/settings-qml"

echo "==> enabling user service"
systemctl --user daemon-reload
systemctl --user enable --now isle-daemon.service || echo "!! enable failed — start manually after login"
echo "done. isle-island runs in your KWin Wayland session (autostart via .desktop)."
