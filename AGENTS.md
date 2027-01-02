# AGENTS.md

- Read `.agents/skills/` maintenance skill before changing code, manifests, tests, or documentation.
- Enforce `#![forbid(unsafe_code)]`, `GPL-3.0-or-later`, SigmaOS identity only, single `main` branch, and zero hardcoded secrets.
- Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test` before committing.
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.

## Debian / Mint Track (Stability & Packaging)

- [ ] Signed .deb publish into trixie-sigmaos via SigmaOS-pkgs-deb/scripts/publish-deb.sh
- [ ] Installed-system verification on clean trixie: apt install sigmaos-mintupdate
- [ ] Output byte-identical to Debian reference implementation on trixie

Maintenance & R&D (Debian-like stability):

- Track Debian stable releases and backport safe semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every flag/option vs. Debian reference behavior.
- Regression watch: run differential tests on every Debian point release in CI; record results in wiki/Regression-matrix.md.

## Repository Skill

- Read `.agents/skills/sigmaos-mintupdate-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
