# How to set up the development sandbox

This guide shows how to make a Docker sandbox ready to build, test and track Sidekicks: which network hosts to allow, which secret to set, and how to install the tools. It assumes you have the `sbx` command on your computer (the host) and a sandbox created from one of the `sbxenv.*.yaml` files.

The sandbox firewall blocks every host that is not allowed, so a missing rule shows up as an HTTP 403 in the middle of a build or an installation. Do the steps below once per sandbox.

## Steps

1. **Find the name of the sandbox.** Inside the sandbox, run `echo $SANDBOX_NAME`. Use that name wherever the commands below say `<sandbox-name>`.

2. **Allow the hosts the project needs.** On your host, run:

   ```bash
   sbx policy allow network --sandbox <sandbox-name> github.com,api.github.com,index.crates.io,static.crates.io,qlty.sh,qlty-releases.s3.amazonaws.com
   ```

   | Host | What needs it |
   | --- | --- |
   | `github.com` | `git` (clone, fetch, push) and the zgui crates, which are Git dependencies (`zgui`, `zgui-editor`, `zgui-terminal`) |
   | `api.github.com` | the `gh` command: issues, milestones, the Project, pull requests |
   | `index.crates.io`, `static.crates.io` | `cargo` downloading the other dependencies |
   | `qlty.sh`, `qlty-releases.s3.amazonaws.com` | the qlty installer and its binary (the quality gate) |

3. **Give the sandbox a GitHub token.** The sandbox never holds your credentials; its proxy adds the token to GitHub requests. On your host, run:

   ```bash
   sbx secret set github --sandbox <sandbox-name> -t "$(gh auth token)"
   ```

   The Project board needs the `project` scope. If `gh project list --owner bots-garden` says the scope is missing, run `gh auth refresh -s project` on your host first, then set the secret again.

4. **Install the tools.** Inside the sandbox, run `scripts/setup-dev-env.sh`. It installs the C toolchain, the system libraries zgui links, `cargo-deny`, `cargo-nextest` and qlty, and skips what is already there.

5. **Check.** Inside the sandbox, run `scripts/setup-dev-env.sh --check`. It prints nothing missing and exits with 0 when the sandbox is ready.

## On a Mac

The steps above are for the Docker sandbox. On a Mac, which runs the application itself, run `scripts/setup-dev-env.sh` straight on the machine:

1. **Command line tools.** zgui needs only the compiler and the linker of the Xcode command line tools. If the script says they are missing, run `xcode-select --install`, wait for the dialog to finish, then run the script again. No other system library is needed, and none of the firewall rules above applies.
2. **Rust.** `rustc --version` must answer; install a stable toolchain with `rustup` otherwise.
3. **The tools.** `scripts/setup-dev-env.sh` installs `cargo-deny`, `cargo-nextest` and qlty; `scripts/setup-dev-env.sh --check` only reports what is missing.
4. **If `cargo install` or `cargo build` cannot reach its registry.** Some company machines send every crates.io download through a registry of their own (`[source.crates-io] replace-with = …` in `~/.cargo/config.toml`). Such a registry needs the company network or VPN: connect to it, then run `cargo fetch` in a probe or the workspace to check. Do not remove the replacement; ask whoever set it up if the registry stays unreachable.

## Variants

- **With the `sidekicks-dev` kit, nothing to install.** Once the kit is published (`scripts/publish-dev-kit.sh`, see `sbx/kits/sidekicks-dev/README.md`), list it after the Rust kit in the `kits:` of your `sbxenv.yaml` (`docker.io/k33g/sidekicks-dev-kit:0.1.1`): it brings make, pkg-config, zgui's libraries, cargo-deny, cargo-nextest and qlty, and `scripts/setup-dev-env.sh --check` passes in a new sandbox without running the installer. The hosts of step 1 are still needed (cargo and qlty download at run time).
- **Several sandboxes.** Drop `--sandbox <sandbox-name>` from the `allow` command (or from the `secret set` command) to apply the rule to all of them.
- **The two Debian package repositories** (`deb.debian.org` and `dhi.io`) are reachable by default. If `apt-get update` fails with a 403, allow them the same way.
- **Updating the Rust toolchain** needs `static.rust-lang.org` and `sh.rustup.rs`.
- **Reading the documentation of the dependencies and of the original Go application** is optional and needs none of the hosts above. If you want it in the sandbox, allow `zgui.zortax.de` (zgui), `agentclientprotocol.com` and `docs.rs` (the protocol and the crates), and `git.rickub.com` and `rickub.com` (the Go version 1.7.0).
- **Another host is blocked.** A dependency added after this page was written may need one more host. A blocked request returns a 403 whose body says why; read it. `sbx policy log <sandbox-name>` lists the recent connections with the host and the reason, and `sbx policy ls <sandbox-name>` lists the active rules. If the message says the block comes from an organisation policy, it is not yours to change: ask whoever manages it.

## See also

- The sandbox definitions: `sbxenv.opus.yaml` and `sbxenv.sonnet.yaml`, at the root of the repository.
- The rules of the project for sandboxes: [`CLAUDE.md`](../../../.claude/CLAUDE.md), rule 7.
