# SigmaOS-SigmaOS-mintupdate Component Wiki

Mint-inspired update policy and backend-reported update lifecycle; no repository or package operations

## Overview

SigmaOS-SigmaOS-mintupdate is a SigmaOS component. It follows the fleet-wide engineering principles: single responsibility, fail-fast errors, secure defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See COMPONENT.toml for the machine-readable contract (provides, depends_on, maturity). See AGENTS.md for agent/contributor rules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Roadmap

**Next milestone:** Maintained

## Debian / Mint track

- `.deb` published in `trixie-sigmaos` run [`53015641196`](https://github.com/AaryanSinghChauhan09/SigmaOS-pkgs-deb/actions/runs/53015641196) (2026-12-31): the expanded archive contains 101 binary packages across amd64 and arm64. The workflow apt-installed every built package before deployment, and the served `InRelease` and `Release.gpg` verified with `gpg --verify` against `sigmaos-archive-keyring`. A pinned-Debian-snapshot co-install of the full published set remains open; see the central [Fleet Status](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Fleet-Status).
- Installed-system verification on clean trixie: apt install sigmaos-mintupdate

## Maintenance & R&D (Debian-like stability)

- Track Debian stable releases and backport safe semantics.
- Maintain a compatibility matrix: every option vs. Debian reference behavior.
- Regression watch: run differential tests on every Debian point release in CI.

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub
