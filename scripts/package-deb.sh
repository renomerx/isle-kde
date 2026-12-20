#!/usr/bin/env bash
# Isle KDE — build Debian packages from packaging/debian/.
# Run on Debian 13 (Trixie) or its CI container.
set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v dpkg-buildpackage >/dev/null; then
  echo "error: dpkg-buildpackage not found (install devscripts debhelper)" >&2
  exit 1
fi

dpkg-buildpackage -us -uc -b
mkdir -p dist
mv ../isle-kde_*.deb ../isle-daemon_*.deb dist/ 2>/dev/null || \
  mv ../*.deb dist/
echo "packages in dist/:"
ls -la dist/
