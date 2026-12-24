# SigmaOS-mintupdate — Status

Update policy engine and backend-reported update lifecycle. The engine
classifies updates reported by a pluggable `UpdateBackend` and decides per
item: `apply`, `notify`, or `hold`. It performs no repository or package
operations itself.

## Implemented

- `UpdateClass` (`security|bugfix|feature|major`), `Channel`
  (`stable|current`), `Decision` (`apply|notify|hold`).
- `UpdatePolicy`: channel, `auto_security`, `auto_minor`, held package set.
  Major releases are never auto-applied; held packages always `Hold`.
- `UpdateBackend` trait + `FileBackend` (JSON updates fixture for CI/tests).
- `UpdateEngine::check()` — validate, sort, decide, produce `UpdateReport`
  with per-decision counts.
- CLI `sigmaos_mintupdate`: `policy show [--json]`,
  `check --updates-file PATH [--channel|--auto-security|--auto-minor|--hold|--json]`.

## Verification

- `cargo test` — 4 unit + 10 integration tests pass (AAA, incl. malformed
  JSON, missing file, invalid item, unknown flag failure paths).
- `cargo clippy --all-targets --all-features -- -D warnings` clean.
- `cargo fmt --all -- --check` clean.

## Next milestone

Real backends that report from apt/pacman/dnf metadata, and a persistent
policy file (`--policy PATH`) for holds and channel selection.
