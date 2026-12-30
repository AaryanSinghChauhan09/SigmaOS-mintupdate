---
name: sigmaos-debian-mint-parity
description: Debian trixie and Linux Mint parity rules for SigmaOS-mintupdate (system, Rust).
---

# SigmaOS-mintupdate — Debian & Linux Mint Parity Skill

Apply this skill when aligning `SigmaOS-mintupdate` (`Package Management & Distro Parity`) with Debian `trixie` and Linux Mint (`LMDE`/`Wilma`) engineering quality while preserving strict SigmaOS identity.

## 1. Domain Parity Benchmarks (Internal Reference Only)

- **Debian Benchmark:** Debian `trixie` `dpkg`, `apt` 3.0 EDSP, `deb822` `.sources` with `signed-by=`, `sbuild`, `piuparts`, `autopkgtest`, and `SOURCE_DATE_EPOCH`
- **Linux Mint Benchmark:** Arch `pacman`/`libalpm`, Mint `mintupdate`/`apt-mint`, Fedora `dnf5`/`rpm-ostree`, Gentoo `portage`/`USE` flags, and CachyOS `x86-64-v3` repo tuning
- **Contract:** `provides`: `sigmaos-mintupdate` · `depends_on`: none

## 2. Debian-Derived Engineering Practices

- **Debian Policy & `debhelper` sequencing:** keep build/install steps ordered and idempotent — configure → build → check → install → binary — so any stage can be re-run safely (inspired by `dh` sequencer guarantees).
- **`debian/rules`-style fail-fast:** validate inputs (package names, versions, paths, architectures) before any mutation; reject `..` traversal, absolute-path escapes, and malformed version strings up front.
- **Maintainer-script safety:** any install/remove/upgrade hook logic must be idempotent, tolerate re-entry, and never leave the system half-configured — model `postinst`/`prerm`/`postrm` failure semantics (`set -e`, explicit `exit 0` on missing state).
- **`dpkg` field semantics:** honor `Depends`/`Pre-Depends`/`Recommends`/`Suggests`/`Enhances` distinctions and `Provides`/`Replaces`/`Breaks`/`Conflicts`/`Essential` semantics when declaring component relationships in `COMPONENT.toml` `[contract]`.
- **Epoch & version discipline:** compare versions with epoch:upstream-revision semantics; never treat `1.0-1` and `1.0` as equal; reject non-debian-policy version strings.
- **`watch`/`uscan` upstream tracking:** record upstream project + version-check URL in the manifest/wiki so point-release parity sweeps are repeatable.
- **Quilt-style patch hygiene:** keep local changes as minimal, reviewable, revertible patches with clear rationale — never vendor silently diverged upstream code without attribution notes.
- **`lintian`-class static checks:** run the repo's linter/formatter/clippy-equivalent and treat warnings as release blockers, matching `lintian`'s zero-warning release gate (`--pedantic`-class strictness for release candidates).
- **Diversion & conffile awareness:** respect admin-edited config files (conffiles, diversions) — tools must merge/prompt rather than clobber local modifications.
- **Reproducible builds:** honor `SOURCE_DATE_EPOCH`; normalize timestamps, ownership, and file ordering in any generated artifact (debian `reproducible-builds` + `.buildinfo`/diffoscope conventions).
- **`debootstrap`/`mmdebstrap` bootstrap discipline:** any image/rootfs assembly must start from a pinned, signed base and verify checksums/signatures before layering components — never assemble from unverified tarballs.
- **Local archive hygiene (`apt-ftparchive`/`reprepro`/`dpkg-scanpackages`):** generated package indexes must be deterministic, sorted, and regenerated after every artifact change; never hand-edit `Packages`/`Release` indices.
- **`debconf` preseeding:** noninteractive installs must accept `DEBIAN_FRONTEND=noninteractive` + debconf-set-selections-style defaults; never block on interactive prompts in automation paths.
- **`ucf`/`dpkg-divert`/`dpkg-statoverride` semantics:** when a component ships files that may be admin-modified or shadowed, model the conffile/diversion/statoverride lifecycle explicitly instead of blind overwrite.
- **`deborphan`/`debfoster` dependency hygiene:** declared dependencies must be minimal and justified; document why each `depends_on` entry is required (Depends vs Recommends vs Suggests).
- **`apt-listchanges`/`apt-listbugs` upgrade-review discipline:** user-visible behavior changes must be summarized in `CHANGELOG.md`/`NEWS` before release, matching Debian's changelog-driven upgrade review flow.
- **`debdiff`/`dpkg-vendor` point-release review:** when tracking an upstream reference, diff point releases and record intentional deviations; silent drift is a defect.
- **`debhelper` compat-level pinning:** build/packaging glue must declare an explicit compat level and use only the `dh_*` sequence commands appropriate to it — no implicit latest-compat assumptions.

## 3. Packaging, FHS & Identity Rules

- Never use `apt-key` or floating `stable`; reject path traversal (`..`), enforce checksum/signature verification, and use atomic state updates.
- Follow Debian Policy / `usrmerge` FHS paths (`/usr/bin`, `/usr/lib`, `/etc/sigmaos`) and support `SOURCE_DATE_EPOCH` for reproducible builds.
- Use `deb822` `.sources` with `signed-by=` keyrings (never `apt-key`) and pin `trixie` (never floating `stable`).
- **Overlay `.deb` contract:** components that ship binaries must provide `debian/changelog` + `debian/copyright` (DEP-5) + `scripts/build-deb.sh` (`--output=DIR`, `--debug`; version from first `debian/changelog` stanza; payload under `/usr/bin` + `/usr/share/doc/<pkg>/`; `Depends: libc6` minimum) and register in `SigmaOS-pkgs-deb/tests/components.list` (canonical registry; also add the `fleet/` checkout + `for comp` loop in `publish-repo.yml` — `check-ci-sync.sh` guards drift). `Depends:` needs `libc6` plus real exec'd tool deps (audit `Command::new`/`Runner` targets; never bare-Depends Essential packages). Payload binaries MUST be `sigmaos-`-prefixed — never the upstream tool name (file-collision with real Debian packages; precedent: `sigmaos-devscripts` rename). Full contract: `sigmaos-pkgs-deb-maintenance` skill.
- **SigmaOS Identity Only:** Never emit external distro or upstream project names in shipped code, CLI `--help`/`--version`, UI, `README.md`, `STATUS.md`, or `wiki/Home.md` (internal parity docs/skills may reference benchmarks).
- Keep `COMPONENT.toml` and `tools-sigmaos.sh` synchronized with `SigmaOS/COMPONENTS.toml`.

## 4. Programming Principles → Concrete Checks

- **SRP/Modularity:** one module = one reason to change; split parsing, policy, and I/O into separate units.
- **Fail-fast:** return typed errors (`thiserror`/`Result`) at boundaries; never swallow errors or `unwrap()` in library paths.
- **Secure defaults & least privilege:** default-deny, minimal file modes (0600/0640), no world-writable state.
- **Atomic ops:** write temp-file + fsync + rename for state mutations; no partial writes on crash.
- **Race-free/deadlock-free:** avoid shared mutable state; document lock ordering where locks are unavoidable.
- **Defensive programming:** validate all external input; assume malformed data, missing files, and hostile paths.
- **Reproducibility:** deterministic output for identical input + `SOURCE_DATE_EPOCH`; no wall-clock or hashmap-order leakage.
- **SemVer discipline:** `COMPONENT.toml` version moves only on contract-visible change; document breaking changes.
