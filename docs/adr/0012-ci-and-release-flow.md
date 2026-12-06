# ADR 0012 — CI and release flow

- **Status**: accepted (2026-12-06) — the owner chose option A, all local on the Mac
- **Issue**: [#117](https://github.com/bots-garden/sidekicks/issues/117)

## Context

The Go version had no hosted CI. Everything ran on the owner's Mac through seven scripts (`local-ci-00-common.sh` … `local-ci-06-promote.sh`, 588 lines), two untracked settings files (`.release.env`, `.ci.cd.token.env`), the helpers `tag-step.sh` and `new.{branch,feature,fix}.sh`, and the Makefile targets `release-check`, `release-package`, `release-build`. Much of that weight came from the previous host, which accepted release uploads only from a CI job's token: files went through a temporary branch, and a draft had to be created, filled, published and promoted in four separate steps.

The port lives on GitHub, where `gh release create --draft`, `gh release upload` and GitHub Actions exist. Until 1.0.0 only macOS is built and checked (decided 2026-12-04/05); packages are unsigned before 1.0.0, signed and notarized for 1.0.0 (#95), with the owner's Developer ID certificate and notarization profile in the Mac's keychain.

What the owner runs: the checks on every change (dozens a day), a release a few times a year.

## Options

| | A. All local, with `gh` (chosen) | B. Hybrid (proposed first) | C. All in Actions |
| --- | --- | --- | --- |
| Checks | `make ci PR=<n>` on the Mac: `make verify`, reported as the `ci/macos` status of the pull request | `make check` in Actions on every pull request and on `main` (#31), `make verify` locally | Actions |
| macOS package | built and signed on the Mac | built and signed on the Mac | built and signed in Actions |
| Release | `gh release create/upload` from the Mac | `make release` on the Mac (one command) | tag push triggers a workflow |
| Apple credentials | stay in the keychain | stay in the keychain | as repository secrets (certificate `.p12`, app-specific password or API key) |
| Cost | none | macOS runner minutes for checks only (10× Linux minutes on paid plans) | runner minutes for builds too, and the secrets to maintain |
| Risk | a forgotten check before merging, closed by the `ci/macos` status the merge waits for | low: the gate cannot be skipped on a pull request; signing never leaves the Mac | credentials outside the Mac; a signing failure in CI is harder to debug |
| Asks of the owner | running `make ci` for each pull request | the token `workflow` scope once; nothing per release beyond `make release` | putting Apple credentials in GitHub |

## Decision

**A. All local, with `gh`** (the owner, 2026-12-06): no GitHub Actions. The Go project had no hosted CI either, and the checks run where the application runs, on macOS.

The pull requests are merged from the development sandbox (Linux), so the Mac check is tied to them with a **commit status**: `make ci PR=<n>` (`scripts/ci-mac.sh`) checks the pull request's commit out in a CI worktree kept at a fixed place (the owner's working copy is never touched; the build cache stays between runs), posts `ci/macos` = `pending`, runs `make verify`, then posts `success` or `failure`. **A pull request is merged only once its last commit has `ci/macos` = `success`** (CLAUDE.md). Rejected with it: a watcher loop on the Mac checking every new pull request (possible later, on top of the same script), and checks unrelated to the pull requests (a macOS-only problem would be seen after the merge).

Releases stay on the Mac, in **one command**:

```bash
make release TAG=v0.2.0            # checks, notes, tag, build, draft release with the packages
make release TAG=v0.2.0 PUBLISH=1  # the same, published (prerelease before 1.0.0, release from 1.0.0)
make release TAG=v9.9.9 DRY_RUN=1  # rehearsal: everything but the tag and the release
```

`make release` = `make verify` → the version of `[workspace.package]` must equal `TAG` → `docs/release-notes/<TAG>.md` and `.fr.md` must exist → build the packages (unsigned before 1.0.0, signed and notarized from 1.0.0) → `SHA256SUMS` → `git tag -a` + push → `gh release create <TAG> --draft --notes-file docs/release-notes/<TAG>.md` with the packages → with `PUBLISH=1`, `gh release edit --draft=false` (and `--prerelease` before 1.0.0) and the milestone closed. No settings file: the repository comes from `gh`, the tag from the argument, the version from the manifest.

## What becomes of the Go local CI

| Go file or target | Fate | Why |
| --- | --- | --- |
| `local-ci-00-common.sh` | dropped | shared settings for the other scripts; `make release` needs none |
| `local-ci-01-check.sh` | becomes `make ci` (#31), and the first step of `make release` (`make verify`) | the same gate, now reported to the pull request |
| `local-ci-02-build.sh` | kept as the build step of `make release` (#95, #99) | packages and signing stay on the Mac |
| `local-ci-03-create-draft.sh`, `-04-upload.sh` | merged: one `gh release create --draft … <files>` | GitHub accepts uploads from the owner's token |
| `local-ci-05-publish.sh`, `-06-promote.sh` | merged: `PUBLISH=1` (`gh release edit`) | no separate promotion step is needed on GitHub |
| `.release.env`, `.ci.cd.token.env` | dropped | `gh` knows the repository and holds the token |
| `tag-step.sh` | dropped | the tag is made by `make release` |
| `new.branch.sh`, `new.feature.sh`, `new.fix.sh` | dropped | branches are named after their issue (`<n>-<slug>`, CLAUDE.md) |
| `release-check`, `release-package`, `release-build` targets | replaced by `make release` | one entry point |
| `scripts/check-linux.sh` | dropped until #121 | macOS only before 1.0.0 |

## Consequences

- #31 is the CI part: `make ci` and the `ci/macos` status (the GitHub Actions workflow first written for option B is dropped; no `workflow` token scope is needed).
- #99 (release automation) implements `make release` as above; #95 adds signing and notarization to its build step for 1.0.0.
- v0.1.0 was released by hand with the same steps (no packages); v0.2.0 can use `make release` once #99 is done, or the same manual steps.
