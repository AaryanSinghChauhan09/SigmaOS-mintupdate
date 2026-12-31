#!/usr/bin/env bash
# build-deb.sh — build sigmaos_mintupdate and pack a Debian binary .deb
# for the SigmaOS trixie-sigmaos overlay: cargo produces the binary,
# dpkg-deb packs it.
#
# Usage: build-deb.sh [--debug] [--output=DIR]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

PROFILE="release"
OUT="${ROOT}/dist"
while [[ $# -gt 0 ]]; do
    case "$1" in
        --debug) PROFILE="debug" ;;
        --output=*) OUT="${1#--output=}" ;;
        --output) shift; OUT="${1:?--output requires an argument}" ;;
        -h|--help) echo "usage: build-deb.sh [--debug] [--output=DIR]"; exit 0 ;;
        *) echo "build-deb: unknown option: $1" >&2; exit 2 ;;
    esac
    shift
done

if [[ -n "${SIGMAOS_DEB_VERSION:-}" ]]; then
    VERSION="$SIGMAOS_DEB_VERSION"
else
    BASE="$(awk -F'"' '/^version = /{print $2; exit}' Cargo.toml)"
    [[ -n "$BASE" ]] || { echo "build-deb: no version in Cargo.toml" >&2; exit 1; }
    VERSION="${BASE}-1"
fi

if [[ -n "${SIGMAOS_DEB_ARCH:-}" ]]; then
    ARCH="$SIGMAOS_DEB_ARCH"
else
    ARCH="$(dpkg --print-architecture 2>/dev/null || uname -m)"
fi

# Cross-arch builds: SIGMAOS_DEB_ARCH=<deb arch> selects the Rust
# target triple, linker, and binary subdir. Requires the matching
# rustup target and <arch>-linux-gnu-gcc linker in the environment.
TARGET_SUBDIR=""
STRIP="strip"
case "${SIGMAOS_DEB_ARCH:-}" in
    arm64)   export CARGO_BUILD_TARGET=aarch64-unknown-linux-gnu
             export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER="${CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER:-aarch64-linux-gnu-gcc}"
             STRIP="aarch64-linux-gnu-strip" ;;
    armhf)   export CARGO_BUILD_TARGET=armv7-unknown-linux-gnueabihf
             export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER="${CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER:-arm-linux-gnueabihf-gcc}"
             STRIP="arm-linux-gnueabihf-strip" ;;
    riscv64) export CARGO_BUILD_TARGET=riscv64gc-unknown-linux-gnu
             export CARGO_TARGET_RISCV64GC_UNKNOWN_LINUX_GNU_LINKER="${CARGO_TARGET_RISCV64GC_UNKNOWN_LINUX_GNU_LINKER:-riscv64-linux-gnu-gcc}"
             STRIP="riscv64-linux-gnu-strip" ;;
esac
[[ -n "${CARGO_BUILD_TARGET:-}" ]] && TARGET_SUBDIR="${CARGO_BUILD_TARGET}/"

cargo build --locked --profile "$PROFILE"

STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
mkdir -p "${STAGE}/DEBIAN" \
         "${STAGE}/usr/bin" \
         "${STAGE}/usr/share/doc/sigmaos-mintupdate"
install -m 755 "target/${TARGET_SUBDIR}${PROFILE}/sigmaos_mintupdate" \
        "${STAGE}/usr/bin/sigmaos_mintupdate"

cat > "${STAGE}/usr/share/doc/sigmaos-mintupdate/copyright" <<'COPYEOF'
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: sigmaos-mintupdate
Upstream-Contact: SigmaOS Contributors <sigmaos@users.noreply.github.com>
Source: https://github.com/AaryanSinghChauhan09/SigmaOS-mintupdate

Files: *
Copyright: 2026 SigmaOS Contributors
License: GPL-3.0-or-later
License-Reference: /usr/share/common-licenses/GPL-3
COPYEOF

{
    printf '%s (%s) trixie-sigmaos; urgency=medium\n\n' "sigmaos-mintupdate" "$VERSION"
    printf '  * Initial SigmaOS overlay packaging.\n\n'
    printf ' -- SigmaOS Contributors <sigmaos@users.noreply.github.com>  %s\n' \
        "$(date -u '+%a, %d %b %Y %H:%M:%S %z')"
} | gzip -9n > "${STAGE}/usr/share/doc/sigmaos-mintupdate/changelog.Debian.gz"

# Strip ELF payloads — Debian ships stripped binaries (lintian
# unstripped-binary-or-object).
for f in "${STAGE}"/usr/bin/* "${STAGE}"/usr/sbin/* "${STAGE}"/usr/lib/*; do
    [ -f "$f" ] || continue
    if [ "$(head -c 4 "$f" 2>/dev/null | od -An -tx1 | tr -d ' \n')" = "7f454c46" ]; then
        "${STRIP}" --strip-unneeded "$f"
    fi
done

cat > "${STAGE}/DEBIAN/control" <<EOF
Package: sigmaos-mintupdate
Version: ${VERSION}
Architecture: ${ARCH}
Maintainer: SigmaOS Contributors <sigmaos@users.noreply.github.com>
Section: utils
Priority: optional
Depends: libc6
Description: Update policy engine and backend-reported update lifecycle
 sigmaos-mintupdate classifies updates reported by pluggable backends
 and decides per item: apply, notify, or hold. No package operations.
EOF


# Minimal manpages — clears lintian no-manual-page. One page per shipped
# binary, section derived from the FHS directory (bin→1, sbin→8).
PKG_DESC="$(sed -n 's/^Description: //p' "${STAGE}/DEBIAN/control" | head -1)"
for _bindir in usr/bin usr/local/bin usr/sbin usr/local/sbin; do
    [ -d "${STAGE}/${_bindir}" ] || continue
    case "$_bindir" in *sbin*) _mansec=8 ;; *) _mansec=1 ;; esac
    mkdir -p "${STAGE}/usr/share/man/man${_mansec}"
    for _bin in "${STAGE}/${_bindir}"/*; do
        [ -f "$_bin" ] || continue
        _bname="$(basename "$_bin")"
        {
            printf '.TH %s %s\n' "$(echo "$_bname" | tr 'a-z' 'A-Z')" "$_mansec"
            printf '.SH NAME\n%s \\- %s\n' "$_bname" "$PKG_DESC"
            printf '.SH SYNOPSIS\n.B %s\n.RI [ options ]\n' "$_bname"
            printf '.SH DESCRIPTION\n%s\n' "$PKG_DESC"
        } | gzip -9n > "${STAGE}/usr/share/man/man${_mansec}/${_bname}.${_mansec}.gz"
    done
done
mkdir -p "$OUT"
DEB="${OUT}/sigmaos-mintupdate_${VERSION}_${ARCH}.deb"
# Normalize permissions for lintian (non-standard-dir/file-perm warnings).
find "$STAGE" -type d -exec chmod 0755 {} +
find "$STAGE" -type f -exec chmod 0644 {} +
for _bindir in "$STAGE"/usr/bin "$STAGE"/usr/sbin "$STAGE"/usr/libexec "$STAGE"/usr/local/bin; do
    [ -d "$_bindir" ] && find "$_bindir" -type f -exec chmod 0755 {} +
done
dpkg-deb --build -Zxz --root-owner-group "$STAGE" "$DEB" >/dev/null
echo "$DEB"
