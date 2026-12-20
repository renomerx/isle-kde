#!/usr/bin/env bash
# Isle KDE — build Debian packages from debian/ (the repo IS the Debian source).
# Run on Debian 13 (Trixie) or its CI container.
set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v dpkg-buildpackage >/dev/null; then
  echo "error: dpkg-buildpackage not found (install devscripts debhelper)" >&2
  exit 1
fi
if [ ! -f debian/control ]; then
  echo "error: debian/control missing" >&2
  exit 1
fi

dpkg-buildpackage -us -uc -b
mkdir -p dist
mv -f ../isle-kde_*.deb ../isle-daemon_*.deb dist/ 2>/dev/null || mv -f ../*.deb dist/
echo "packages in dist/:"
ls -la dist/
