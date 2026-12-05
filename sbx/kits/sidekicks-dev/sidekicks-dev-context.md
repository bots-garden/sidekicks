## Sidekicks development

The zgui system libraries (fontconfig, freetype, xkbcommon, Wayland, X11, Vulkan, EGL, udev), `make`, `pkg-config`, `cargo-deny`, `cargo-nextest` and `qlty` are installed by the kit: `scripts/setup-dev-env.sh --check` should pass without installing anything. Run `make check` before saying a change is done, `make verify` before merging. No window can open in the sandbox: test the interface with the headless zgui testkits.
