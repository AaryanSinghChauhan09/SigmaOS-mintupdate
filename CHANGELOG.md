# Changelog

## Unreleased

### Added

- add pinned-suite release-upgrade planner with pre-upgrade snapshot guard (2026-12-25, `a3c8768`)
- Add scripts/build-deb.sh overlay packaging (2026-12-24, `95d7399`)
- Implement update policy engine and file backend (2026-12-24, `7051db6`)

### Changed

- build-deb.sh: SIGMAOS_DEB_ARCH cross-arch support (arm64/armhf/riscv64) (2027-01-01, `962f589`)
- sync skills/ mirror with .agents canonical (2027-01-01, `b982da6`)
- normalize payload permissions for lintian (dirs 755, files 644, bin dirs 755) (2026-12-30, `725cb33`)
- regen supplementary skills — overlay .deb packaging contract (2026-12-30, `909f77c`)
- add 10-distro parity benchmarks (2026-12-24, `d45b1c4`)
- add Pop!_OS and Bodhi Linux parity benchmarks (2026-12-24, `7dc3547`)
- Track Cargo.lock for reproducible --locked overlay builds (2026-12-24, `2345f67`)
