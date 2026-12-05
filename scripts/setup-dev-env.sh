#!/usr/bin/env bash
# Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE
#
# setup-dev-env.sh — install what the quality gate and the zgui build need, each step only when
# it is missing. Debian/Ubuntu (the development sandbox) and macOS are supported.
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
# On macOS there is no system library to install: the Xcode command line tools (compiler and
# linker) are all zgui needs, and the script only checks for them (`xcode-select --install` opens
# a dialog, so it cannot be done here). Steps 3 and 4 are the same everywhere.
# Run it once per machine or sandbox; it is idempotent.
set -euo pipefail

CHECK=0
[ "${1:-}" = "--check" ] && CHECK=1

ROOT="$(cd "$(dirname "$0")/.." && pwd)"

# `cargo install` puts its binaries here; a fresh shell does not always have the folder on PATH.
export PATH="$HOME/.cargo/bin:$HOME/.qlty/bin:$PATH"
missing=0
OS="$(uname -s)"

say() { printf 'setup-dev-env: %s\n' "$*" >&2; }

# A failed download is rarely the script's fault: say what to look at, and stop.
install_failed() {
  say "$1 failed. If the output above mentions a registry, a source replacement or a timeout,"
  say "look at ~/.cargo/config.toml ([source.crates-io] replace-with) and at the company network or"
  say "VPN it needs; in the development sandbox look at the firewall hosts in"
  say "docs/en/how-to/set-up-the-development-sandbox.md. Do not bypass a registry your organisation set."
  exit 1
}

APT_PACKAGES=(
  build-essential pkg-config xz-utils
  libfontconfig-dev libfreetype-dev
  libxkbcommon-dev libxkbcommon-x11-dev
  libwayland-dev
  libx11-dev libx11-xcb-dev libxcb1-dev libxcursor-dev libxi-dev libxrandr-dev
  libvulkan-dev libegl-dev
  libudev-dev libssl-dev
)

# Whether what a package brings is there although dpkg does not know the package: the
# sidekicks-dev sbx kit (sbx/kits/sidekicks-dev) unpacks the .deb files into the sandbox without
# registering them. A library counts when its pkg-config module is found, a tool when its
# command is.
provided() {
  local module=""
  case "$1" in
    build-essential) command -v cc >/dev/null 2>&1 && command -v make >/dev/null 2>&1; return ;;
    pkg-config) command -v pkg-config >/dev/null 2>&1; return ;;
    xz-utils) command -v xz >/dev/null 2>&1; return ;;
    libfontconfig-dev) module=fontconfig ;;
    libfreetype-dev) module=freetype2 ;;
    libxkbcommon-dev) module=xkbcommon ;;
    libxkbcommon-x11-dev) module=xkbcommon-x11 ;;
    libwayland-dev) module=wayland-client ;;
    libx11-dev) module=x11 ;;
    libx11-xcb-dev) module=x11-xcb ;;
    libxcb1-dev) module=xcb ;;
    libxcursor-dev) module=xcursor ;;
    libxi-dev) module=xi ;;
    libxrandr-dev) module=xrandr ;;
    libvulkan-dev) module=vulkan ;;
    libegl-dev) module=egl ;;
    libudev-dev) module=libudev ;;
    libssl-dev) module=openssl ;;
    *) return 1 ;;
  esac
  command -v pkg-config >/dev/null 2>&1 && pkg-config --exists "$module"
}

apt_missing=()
if [ "$OS" = "Darwin" ]; then
  if ! xcode-select -p >/dev/null 2>&1; then
    missing=1
    say "Xcode command line tools missing: run 'xcode-select --install', then run this script again"
    # Without a compiler and a linker nothing below can work: stop here, in both modes.
    exit 1
  fi
elif command -v dpkg >/dev/null 2>&1; then
  for pkg in "${APT_PACKAGES[@]}"; do
    dpkg -s "$pkg" >/dev/null 2>&1 || provided "$pkg" || apt_missing+=("$pkg")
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
      cargo install --locked "$tool" || install_failed "cargo install $tool"
    fi
  fi
done

if ! command -v qlty >/dev/null 2>&1 && [ ! -x "$HOME/.qlty/bin/qlty" ]; then
  missing=1
  say "qlty missing"
  if [ "$CHECK" -eq 0 ]; then
    bash "$ROOT/.claude/skills/quality/scripts/install_qlty.sh" || install_failed "the qlty installer"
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
