# Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE
#
# Single entry point for the project's commands. `make help` lists them.
# The scripts are run through bash, so a file synchronisation that drops their executable bit
# does not break the targets.

CARGO ?= cargo

.PHONY: help build run check verify ci test test-rust test-scripts lint fmt fmt-check clippy deny lint-headers lint-docs quality

help: ## List the available targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  %-14s %s\n", $$1, $$2}'

# ---------------------------------------------------------------- build

build: ## Build every crate of the workspace
	@$(CARGO) build --workspace

run: ## Run the application
	@$(CARGO) run -p sidekicks

# ---------------------------------------------------------------- gate

check: lint test ## The quality gate: formatting, clippy, licence headers, cargo-deny, then all the tests

verify: check quality ## Before merging: the gate, then the qlty measurement

ci: ## On the Mac: make verify for PR=<n> or BRANCH=<name>, reported to GitHub as the ci/macos status
	@bash scripts/ci-mac.sh "$(or $(PR),$(BRANCH))"

quality: ## qlty: lint issues, smells, metrics; report in .quality/, fails when .quality/gate.json is not met
	@python3 .claude/skills/quality/scripts/quality_report.py --workspace . --no-install

# ---------------------------------------------------------------- tests

test: test-rust test-scripts ## Run all the tests (no real agent, no network)

test-rust: ## Unit, integration and doc tests of every crate
	@$(CARGO) test --workspace

test-scripts: ## Tests of the shell tooling
	@bash scripts/check-license-headers_test.sh
	@bash scripts/setup-dev-env_test.sh
	@bash scripts/check-docs_test.sh
	@bash scripts/ci-mac_test.sh

# ---------------------------------------------------------------- lint

lint: fmt-check clippy lint-headers lint-docs deny ## Run every linter

fmt: ## Format the code
	@$(CARGO) fmt --all

fmt-check: ## Fail when the code is not formatted
	@$(CARGO) fmt --all --check

clippy: ## Clippy on every crate and target, warnings denied
	@$(CARGO) clippy --workspace --all-targets -- -D warnings

lint-headers: ## Check the licence header of every source file
	@bash scripts/check-license-headers.sh

lint-docs: ## English and French docs in step: same pages per quadrant, no cross-language link, every page indexed
	@bash scripts/check-docs.sh

deny: ## cargo-deny: advisories, licences, duplicate versions, sources
	@$(CARGO) deny check
