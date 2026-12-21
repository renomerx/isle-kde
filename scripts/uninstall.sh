#!/usr/bin/env bash
# Isle KDE — clean removal: packages, user service, and (optionally) data.
#   ./scripts/uninstall.sh          # remove packages + service, keep settings
#   ./scripts/uninstall.sh --purge  # also wipe ~/.config/isle-kde + ~/.local/share/isle-kde
set -euo pipefail

echo "==> stopping user service"
systemctl --user disable --now isle-daemon.service 2>/dev/null || true

echo "==> removing packages"
sudo apt purge -y isle-kde isle-daemon 2>/dev/null \
  || sudo dpkg --purge isle-kde isle-daemon 2>/dev/null \
  || echo "   (packages were not installed via dpkg)"

if [ "${1:-}" = "--purge" ]; then
  echo "==> purging user data"
  rm -rf ~/.config/isle-kde ~/.local/share/isle-kde
  rm -f ~/.local/share/applications/isle-*.desktop \
        ~/.local/lib/systemd/user/isle-daemon.service \
        ~/.local/share/dbus-1/services/io.github.renomerx.isle.Daemon.service \
        ~/.local/bin/isled ~/.local/bin/isle-island ~/.local/bin/isle-settings
fi

echo "==> done. (source builds under ~/isle-kde can simply be deleted)"
