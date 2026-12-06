# syntax=docker/dockerfile:1
# Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

# --- libraries stage: the C toolchain and the zgui system libraries, from Debian trixie -------
# The sandboxes of the `claude` agent start from Docker Hardened Images' Debian 13 (trixie), which
# has no gcc, no xz and none of these libraries. The .deb files are taken from plain Debian trixie
# (the same release) and unpacked into the overlay. They are downloaded from an image that has
# none of them, so the overlay always carries them: a kit that only fills what its build image
# lacks (as rust-toolchain-kit does for gcc, from Ubuntu's `shell` template, which has gcc)
# brings nothing to a sandbox whose template lacks more. The list is the one of
# scripts/setup-dev-env.sh, build-essential reduced to what Rust needs (gcc, libc6-dev, make).
FROM debian:trixie-slim AS libraries
RUN <<SCRIPT
set -eu
apt-get update
apt-get install -y --no-install-recommends --download-only \
  gcc libc6-dev make pkg-config xz-utils \
  libfontconfig-dev libfreetype-dev \
  libxkbcommon-dev libxkbcommon-x11-dev \
  libwayland-dev \
  libx11-dev libx11-xcb-dev libxcb1-dev libxcursor-dev libxi-dev libxrandr-dev \
  libvulkan-dev libegl-dev \
  libudev-dev libssl-dev
mkdir -p /out
for deb in /var/cache/apt/archives/*.deb; do
  [ -e "${deb}" ] || continue
  dpkg-deb -x "${deb}" /out
done
# Set by update-alternatives in a real install, which unpacking skips: rustc links through `cc`.
ln -sf gcc /out/usr/bin/cc
rm -rf /out/usr/share/doc /out/usr/share/man /out/usr/share/info /out/usr/share/locale
SCRIPT

# --- tools stage: cargo-deny, cargo-nextest and qlty, released binaries at pinned versions ---
FROM debian:trixie-slim AS tools
ARG TARGETARCH
ARG CARGO_DENY_VERSION=0.22.3
ARG CARGO_NEXTEST_VERSION=0.9.152
ARG QLTY_VERSION=0.675.0
RUN <<SCRIPT
set -eu
apt-get update
apt-get install -y --no-install-recommends curl ca-certificates xz-utils
rm -rf /var/lib/apt/lists/*
case "${TARGETARCH}" in
  amd64) arch=x86_64 ;;
  arm64) arch=aarch64 ;;
  *) echo "unsupported architecture ${TARGETARCH}" >&2; exit 1 ;;
esac
mkdir -p /out/usr/local/bin /work
cd /work
curl -fsSL "https://github.com/EmbarkStudios/cargo-deny/releases/download/${CARGO_DENY_VERSION}/cargo-deny-${CARGO_DENY_VERSION}-${arch}-unknown-linux-musl.tar.gz" | tar xz
mv "cargo-deny-${CARGO_DENY_VERSION}-${arch}-unknown-linux-musl/cargo-deny" /out/usr/local/bin/
curl -fsSL "https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-${CARGO_NEXTEST_VERSION}/cargo-nextest-${CARGO_NEXTEST_VERSION}-${arch}-unknown-linux-gnu.tar.gz" | tar xz
mv cargo-nextest /out/usr/local/bin/
curl -fsSL "https://github.com/qltysh/qlty/releases/download/v${QLTY_VERSION}/qlty-${arch}-unknown-linux-gnu.tar.xz" | tar xJ
mv "qlty-${arch}-unknown-linux-gnu/qlty" /out/usr/local/bin/
chmod 0755 /out/usr/local/bin/*
SCRIPT

# --- overlay: only the libraries and the three tools land ------------------------------------
FROM scratch
COPY --from=libraries /out/ /
COPY --from=tools /out/ /
