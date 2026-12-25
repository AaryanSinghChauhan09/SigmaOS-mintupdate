# SigmaOS-mintupdate

Update policy and backend-reported update lifecycle for SigmaOS (no direct repository or package operations).

- **Tests:** 4 unit + 10 CLI integration tests (AAA, failure paths); `cargo clippy -- -D warnings` & `cargo fmt --check` clean.
- **Safety:** `#![forbid(unsafe_code)]`, `GPL-3.0-or-later`.
- **Next Milestone:** Real package-manager backends (`apt`/`pacman` reporters) and persistent policy file.
