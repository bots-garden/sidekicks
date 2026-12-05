# syntax=docker/dockerfile:1
# Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

# --- libraries stage: the zgui system libraries, from the workload's own distro --------------
# The .deb files apt would add to the sandbox template are unpacked into the overlay, so they
# match its release and the libraries already installed (the rust-toolchain kit does the same
# for gcc). The list is the one of scripts/setup-dev-env.sh, without what rust-toolchain-kit
# brings (gcc, libc6-dev).
FROM docker/sandbox-templates:shell AS libraries
USER root
RUN <<SCRIPT
set -eu
apt-get update
apt-get install -y --no-install-recommends --download-only \
  make pkg-config xz-utils \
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
