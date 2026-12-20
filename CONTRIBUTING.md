# Contributing to Isle KDE

Thanks for helping. Isle KDE is a community-maintained, KDE-first desktop
companion. By participating you agree to the Code of Conduct (be kind; the
short version: treat others as you'd like to be treated).

## Ground rules

1. **Honesty over demos.** No placeholder features, fake integrations or
   undocumented APIs. Anything not real stays out of the tree and on
   `ROADMAP.md`. Keep `docs/feature-matrix.md` truthful — it is verified.
2. **Respect the performance budget** (`docs/motion-design.md` §4): event-driven
   only, no idle polling, animate only while a spring moves.
3. **Non-destructive system integration.** Never replace or disable Plasma
   components (notification daemon, panels, klipper). Probe capabilities,
   degrade gracefully, surface diagnostics.
4. **Licences.** GPL-3.0-or-later. Preserve `NOTICE` and upstream attribution.
   No copied third-party assets without a licence record.
5. **Debian 13 is the reference.** Test against Trixie's real versions
   (Qt 6.8, Plasma 6.3, rustc 1.85, CMake 3.31) — not against newest upstreams.

## Building & testing

```sh
cargo test --manifest-path Cargo.toml          # backend unit + integration tests
cmake -S shell -B build -G Ninja && cmake --build build   # frontend
```

- Rust: `cargo fmt`, `cargo clippy -- -D warnings`, MSRV 1.85, edition 2021.
- QML: `qmllint` (qt6-declarative-dev-tools) on changed files; keep components
  under `shell/island/qml/components` reusable; no inline JS blobs > 10 lines.
- C++: Qt-style naming matching surrounding code; RAII; no raw `new`.

## Commits & PRs

- Conventional-ish subjects: `core: …`, `daemon: …`, `shell: …`, `docs: …`,
  `packaging: …`, `ci: …`.
- Update `CHANGELOG.md` and the feature matrix in the same PR as behaviour
  changes. PRs that add features must add tests where the layer supports them
  (Rust: always; QML: smoke test entries in `shell/island/tests`).

## Reporting bugs

Use the issue template; attach `isled --report` output (versions, capability
diagnostics, recent logs — never your data). Security issues: see `SECURITY.md`
contact, do not file public issues.

## Porting help wanted

The highest-value contributions: KWin-script edge cases on Plasma 6.3.x,
PipeWire device routing UI, EDS/Akonadi calendar adapter, translations
(KF6 i18n infrastructure is in place), and performance audits.
