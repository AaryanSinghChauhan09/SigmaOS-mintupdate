# SigmaOS-mintupdate

Update policy and backend-reported update lifecycle for SigmaOS.

## Status & Verification
- **Maturity:** Beta (`cargo test`: 4 unit + 10 CLI integration tests passing; `clippy -D warnings` and `fmt` clean).
- **Provides:** `sigmaos-mintupdate`
- **Next Milestone:** Real package-manager backends (`apt`/`pacman` reporters) and persistent policy file.
