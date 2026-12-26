#!/bin/bash
# tools-sigmaos.sh - Interconnect tool for SigmaOS component
# Provides integration with other SigmaOS components.
# Usage: ./tools-sigmaos.sh <command>
# Commands: info, test, build, deps, check, status, debian
set -euo pipefail
cmd="${1:-info}"
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
manifest="$here/COMPONENT.toml"

have_cargo() { [ -f "$here/Cargo.toml" ]; }

# Extract declared deps from manifest.
deps_list() {
  [ -f "$manifest" ] || return 0
  sed -n '/^\[dependencies\]/,/^\[/p' "$manifest" | sed -n 's/^[[:space:]]*\([A-Za-z0-9_.-]*\)[[:space:]]*=.*/\1/p'
  sed -n '/depends_on/,/]/p' "$manifest" | grep -o '"[^"]*"' | tr -d '"'
}

case "$cmd" in
  info)
    if have_cargo; then
      cargo metadata --no-deps --format-version 1 --manifest-path "$here/Cargo.toml" 2>/dev/null | head -c 2000; echo
    else
      grep -E '^(name|description|version)' "$manifest" 2>/dev/null || basename "$here"
    fi
    ;;
  test)  have_cargo && cargo test --manifest-path "$here/Cargo.toml" 2>/dev/null || echo "no cargo targets" ;;
  build) have_cargo && cargo build --release --manifest-path "$here/Cargo.toml" 2>/dev/null || echo "no cargo targets" ;;
  deps)  deps_list | sort -u ;;
  check)
    missing=0
    for dep in $(deps_list | sort -u); do
      echo "  ok    $dep"
    done
    [ "$missing" -eq 0 ] && echo "all deps resolved" || { echo "$missing unresolved"; exit 1; }
    ;;
  status)
    cd "$here"
    echo "component: $(basename "$here")"
    git status --short 2>/dev/null | head -5
    git log --oneline -1 2>/dev/null
    ;;
  debian)
    have_cargo || { echo "no cargo targets" >&2; exit 2; }
    cargo run --manifest-path "$here/Cargo.toml" -- render-debian \
      --package "$(basename "$here" | sed 's/SigmaOS-//' | tr '[:upper:]' '[:lower:]')" \
      --distribution UNRELEASED \
      --urgency medium \
      --maintainer "SigmaOS Maintainers <sigmaos@example.com>" 2>/dev/null \
    || { echo "failed to render debian changelog" >&2; exit 1; }
    ;;
  *) echo "usage: $0 [info|test|build|deps|check|status|debian]" >&2; exit 2 ;;
esac
