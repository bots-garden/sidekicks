#!/usr/bin/env bash
# install_qlty.sh — make qlty usable for the quality skill.
#
#   .claude/skills/quality/scripts/install_qlty.sh            # the latest qlty
#   QLTY_VERSION=0.674.0 .claude/skills/quality/scripts/install_qlty.sh
#
# What it does, each step only when needed:
#   1. qlty already on PATH, or in ~/.qlty/bin: say where, stop.
#   2. xz (the official installer needs it): apt-get install xz-utils on Debian/Ubuntu
#      (sudo when not root), brew install xz on macOS; else say what to install.
#   3. The official installer (https://qlty.sh), downloaded to a temporary file — read
#      it there if in doubt — then run with sh: it puts qlty in ~/.qlty/bin.
#   4. ~/.qlty/bin on PATH for every later shell: one guarded line in
#      /etc/sandbox-persistent.sh when that file exists (the sandbox's persistent
#      environment), else the line to add to your shell profile is printed.
#   5. `qlty --version` from the installed binary.
#
# Exit codes: 0 qlty is usable, 1 it could not be installed (the reason is printed).
set -euo pipefail

QLTY_BIN_DIR="${HOME}/.qlty/bin"
INSTALLER_URL="https://qlty.sh"
PERSISTENT_ENV="/etc/sandbox-persistent.sh"
# An `if`, not `[ … ] && …`: the file is sourced before every command, and a line that
# ends with a non-zero status would stop a `set -e` script that sources it.
PATH_LINE='if [ -d "$HOME/.qlty/bin" ]; then case ":$PATH:" in *":$HOME/.qlty/bin:"*) ;; *) export PATH="$HOME/.qlty/bin:$PATH" ;; esac; fi'

say() { printf 'install_qlty: %s\n' "$*" >&2; }
fail() { say "$*"; exit 1; }

# as_root runs a command as root: directly when we are, through sudo otherwise.
as_root() {
	if [[ "$(id -u)" == 0 ]]; then "$@"; else sudo "$@"; fi
}

ensure_xz() {
	command -v xz >/dev/null 2>&1 && return 0
	say "xz is missing (the qlty installer needs it) — installing it"
	case "$(uname -s)" in
	Linux)
		command -v apt-get >/dev/null 2>&1 || fail "xz is missing and apt-get is not available: install xz with your package manager, then run this again"
		as_root apt-get update -qq >/dev/null || fail "apt-get update failed"
		as_root apt-get install -y -qq xz-utils >/dev/null || fail "apt-get install xz-utils failed"
		;;
	Darwin)
		command -v brew >/dev/null 2>&1 || fail "xz is missing: install it (brew install xz), then run this again"
		brew install xz >/dev/null || fail "brew install xz failed"
		;;
	*)
		fail "xz is missing: install it, then run this again"
		;;
	esac
	command -v xz >/dev/null 2>&1 || fail "xz is still not on PATH after its installation"
}

run_installer() {
	command -v curl >/dev/null 2>&1 || fail "curl is required to download the qlty installer"
	local installer status=0
	installer="$(mktemp)"
	say "downloading the official installer from ${INSTALLER_URL}${QLTY_VERSION:+ (qlty ${QLTY_VERSION})}"
	if ! curl -fsSL -m 60 -o "${installer}" "${INSTALLER_URL}"; then
		rm -f "${installer}"
		fail "cannot download ${INSTALLER_URL} — is the network blocked? (a sandbox may need: sbx policy allow network qlty.sh,qlty-releases.s3.amazonaws.com)"
	fi
	sh "${installer}" </dev/null >&2 || status=$?
	rm -f "${installer}"
	[[ "${status}" == 0 ]] || fail "the qlty installer failed (exit ${status}, see its output above)"
}

persist_path() {
	if [[ -f "${PERSISTENT_ENV}" ]]; then
		if grep -qF "${PATH_LINE}" "${PERSISTENT_ENV}"; then
			return 0
		fi
		if printf '%s\n' "# qlty (quality skill): ~/.qlty/bin on PATH" "${PATH_LINE}" | as_root tee -a "${PERSISTENT_ENV}" >/dev/null; then
			say "~/.qlty/bin added to PATH in ${PERSISTENT_ENV} (every later shell)"
			return 0
		fi
	fi
	say "add qlty to your PATH for later shells, e.g. in ~/.bashrc or ~/.zshrc:"
	say "  ${PATH_LINE}"
}

main() {
	if command -v qlty >/dev/null 2>&1; then
		say "qlty already installed: $(command -v qlty)"
		exit 0
	fi
	if [[ -x "${QLTY_BIN_DIR}/qlty" ]]; then
		say "qlty already installed: ${QLTY_BIN_DIR}/qlty (not on PATH)"
		persist_path
		exit 0
	fi
	ensure_xz
	run_installer
	[[ -x "${QLTY_BIN_DIR}/qlty" ]] || fail "the installer ran but ${QLTY_BIN_DIR}/qlty is not there"
	persist_path
	say "installed: $("${QLTY_BIN_DIR}/qlty" --version --no-upgrade-check 2>/dev/null || "${QLTY_BIN_DIR}/qlty" --version)"
}

main "$@"
