#!/usr/bin/env bash
# Isle KDE — end-to-end smoke check (Linux). Run after `cargo build` and a
# CMake build of shell/ when available. Exit 0 only when every check passes.
set -u
cd "$(dirname "$0")/.."
FAIL=0
LOG=$(mktemp)

step() { printf '\n== %s\n' "$*"; }
ok()   { printf '   OK  %s\n' "$*"; }
bad()  {
  printf '   FAIL %s\n' "$*"
  if [ -s "$LOG" ]; then
    printf '        --- last output ---\n'
    tail -8 "$LOG" | sed 's/^/        /'
  fi
  FAIL=1
}

step "Rust workspace"
if ! command -v cargo >/dev/null 2>&1; then
  bad "cargo not installed — install: sudo apt install rustc cargo pkg-config"
else
  if cargo build -p isle-daemon >"$LOG" 2>&1; then
    ok "isled builds"
  else
    bad "isled build"
  fi

  step "Unit tests (isle-core + daemon)"
  if cargo test >"$LOG" 2>&1; then
    ok "cargo test green"
  else
    bad "cargo test"
  fi

  step "isled CLI"
  BIN=./target/debug/isled
  "$BIN" --version >"$LOG" 2>&1 && ok "--version" || bad "--version"
  "$BIN" --doctor >"$LOG" 2>&1 && ok "--doctor exits 0 with capability report" || bad "--doctor"
fi

step "Frontend (optional in CI-less environments)"
if [ -x shell/build/island/isle-island ]; then
  if timeout 10 shell/build/island/isle-island --self-test >"$LOG" 2>&1; then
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

rm -f "$LOG"
exit $FAIL
