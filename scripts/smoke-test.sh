#!/usr/bin/env bash
# Isle KDE — end-to-end smoke check (Linux). Run after `cargo build` and a
# CMake build of shell/ when available. Exit 0 only when every check passes.
set -u
cd "$(dirname "$0")/.."
FAIL=0

step() { printf '\n== %s\n' "$*"; }
ok()   { printf '   OK  %s\n' "$*"; }
bad()  { printf '   FAIL %s\n' "$*"; FAIL=1; }

step "Rust workspace"
if cargo build -p isle-daemon >/dev/null 2>&1; then
  ok "isled builds"
else
  bad "isled build"
fi

step "Unit tests (isle-core + daemon)"
if cargo test >/dev/null 2>&1; then
  ok "cargo test green"
else
  bad "cargo test"
fi

step "isled CLI"
BIN=./target/debug/isled
"$BIN" --version >/dev/null 2>&1 && ok "--version" || bad "--version"
"$BIN" --doctor >/dev/null 2>&1 && ok "--doctor exits 0 with capability report" || bad "--doctor"

step "Frontend (optional in CI-less environments)"
if [ -x shell/build/island/isle-island ]; then
  if timeout 10 shell/build/island/isle-island --self-test >/dev/null 2>&1; then
    ok "isle-island --self-test (demo, 3 s)"
  else
    bad "isle-island --self-test"
  fi
else
  echo "   SKIP isle-island not built (needs Qt 6 + KF6 + layer-shell-qt)"
fi

step "D-Bus contract sanity (documentation)"
grep -q "io.github.renomerx.isle.Daemon" docs/dbus-api.md && ok "bus name documented" || bad "docs/dbus-api.md"
grep -q "io.github.renomerx.isle.Daemon" data/dbus-1/services/io.github.renomerx.isle.Daemon.service && ok "activation service" || bad "activation service"

exit $FAIL
