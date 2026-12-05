# The `sidekicks-dev` kit

A mixin kit for Docker sbx sandboxes (issue #116): what `make check` and the zgui build need on top of `rust-toolchain-kit`. Same format and publishing as the kits of `bots-garden/mini-me-kit`.

| Brings | Version |
| --- | --- |
| `make`, `pkg-config`, `xz-utils` | the sandbox template's Ubuntu |
| zgui libraries: fontconfig, freetype, xkbcommon (+x11), Wayland, X11 (xcb, cursor, xi, xrandr), Vulkan loader, EGL, udev, OpenSSL (headers and libraries) | the sandbox template's Ubuntu |
| `cargo-deny` | 0.22.3 |
| `cargo-nextest` | 0.9.152 |
| `qlty` | 0.675.0 |

The minimal set zgui needs to build is smaller (`make`, `pkg-config`, `libxkbcommon-dev`, `libfontconfig-dev`): see ADR 0002, decision 6. The kit brings the full list of `scripts/setup-dev-env.sh` so that `--check` passes in a sandbox made from it.

Build and push (from the repository root, after `docker login`): `scripts/publish-dev-kit.sh` (`DOCKER_HUB_NAMESPACE`, `TAG` and `SIGN=1` change its defaults). Use it with the Rust kit in an `sbxenv.yaml`:

```yaml
kits:
  - docker.io/k33g/rust-toolchain-kit:0.2.4
  - docker.io/k33g/sidekicks-dev-kit:0.1.0
```
