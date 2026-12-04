#!/usr/bin/env bash
# setup-dev-env.sh — install what the quality gate and the zgui build need in a Debian/Ubuntu
# sandbox, each step only when it is missing.
#
#   scripts/setup-dev-env.sh           install what is missing
#   scripts/setup-dev-env.sh --check   only report what is missing (exit 1 when something is)
#
# Why a script and not the sbxenv.*.yaml files: an sbxenv file selects the agent, the kits (the
# toolchains: Rust, Go, qlty…), the workspaces and the environment; it has no step that runs
# commands. The kits give rustc/cargo, rustfmt, clippy and qlty; this script adds the rest:
#   1. a C toolchain and pkg-config (every host build, and cargo test, needs a linker),
#   2. the system libraries zgui links (fontconfig, xkbcommon, Wayland, X11, Vulkan loader…),
#   3. cargo-deny and cargo-nextest (the `make check` gate),
#   4. qlty, through the quality skill's own installer.
# Run it once per sandbox; it is idempotent.
set -euo pipefail

CHECK=0
[ "${1:-}" = "--check" ] && CHECK=1

ROOT="$(cd "$(dirname "$0")/.." && pwd)"

# `cargo install` puts its binaries here; a fresh shell does not always have the folder on PATH.
export PATH="$HOME/.cargo/bin:$HOME/.qlty/bin:$PATH"
missing=0

say() { printf 'setup-dev-env: %s\n' "$*" >&2; }

APT_PACKAGES=(
  build-essential pkg-config xz-utils
  libfontconfig-dev libfreetype-dev
  libxkbcommon-dev libxkbcommon-x11-dev
  libwayland-dev
  libx11-dev libx11-xcb-dev libxcb1-dev libxcursor-dev libxi-dev libxrandr-dev
  libvulkan-dev libegl-dev
  libudev-dev libssl-dev
)

apt_missing=()
if command -v dpkg >/dev/null 2>&1; then
  for pkg in "${APT_PACKAGES[@]}"; do
    dpkg -s "$pkg" >/dev/null 2>&1 || apt_missing+=("$pkg")
  done
else
  say "not a Debian/Ubuntu system: install the equivalents of: ${APT_PACKAGES[*]}"
fi

if [ "${#apt_missing[@]}" -gt 0 ]; then
  missing=1
  say "system packages missing: ${apt_missing[*]}"
  if [ "$CHECK" -eq 0 ]; then
    SUDO=""
    [ "$(id -u)" -ne 0 ] && SUDO="sudo"
    $SUDO apt-get update -qq
    $SUDO apt-get install -y -qq "${apt_missing[@]}"
  fi
fi

for tool in cargo-deny cargo-nextest; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    missing=1
    say "$tool missing"
    if [ "$CHECK" -eq 0 ]; then
      command -v cargo >/dev/null 2>&1 || { say "cargo not found: add the rust-toolchain-kit to the sbxenv file"; exit 1; }
      cargo install --locked "$tool"
    fi
  fi
done

if ! command -v qlty >/dev/null 2>&1 && [ ! -x "$HOME/.qlty/bin/qlty" ]; then
  missing=1
  say "qlty missing"
  if [ "$CHECK" -eq 0 ]; then
    bash "$ROOT/.claude/skills/quality/scripts/install_qlty.sh"
  fi
fi

# component name -> the cargo subcommand that proves it is installed
for pair in rustfmt:fmt clippy:clippy; do
  component="${pair%%:*}"
  subcommand="${pair##*:}"
  if command -v cargo >/dev/null 2>&1 && ! cargo "$subcommand" --version >/dev/null 2>&1; then
    missing=1
    say "$component missing: install it with the toolchain (rustup component add $component)"
  fi
done

if [ "$missing" -eq 0 ]; then
  say "everything is in place"
elif [ "$CHECK" -eq 1 ]; then
  exit 1
else
  say "done — run it again with --check to confirm"
fi
