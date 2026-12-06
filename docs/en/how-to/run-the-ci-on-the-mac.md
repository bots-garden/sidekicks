# How to run the CI on the Mac

The checks of Sidekicks run on the owner's Mac, not in a hosted service (ADR 0012). A pull request is merged only once its commit carries the status `ci/macos` = `success`; this guide shows how to give it that status.

It assumes a Mac with the development tools installed (`scripts/setup-dev-env.sh --check` reports nothing missing) and the GitHub CLI logged in (`gh auth status`).

## Check a pull request

From the repository's folder:

```bash
make ci PR=42
```

The command:

1. finds the last commit of pull request 42 and fetches it;
2. checks it out in the CI worktree, `~/Library/Caches/sidekicks-ci/worktree` (your working copy is not touched, whatever its state);
3. marks the commit `ci/macos` = *pending* on GitHub;
4. runs `make verify` (the gate, then qlty);
5. marks the commit *success* or *failure*, and ends with the same result.

The pull request's page shows the status next to its last commit. The first run builds everything; the next ones reuse the CI worktree's build cache.

## Check a branch without a pull request

```bash
make ci BRANCH=59-code-blocks
```

## When it fails

Read the output above the last line: it is the output of `make verify`. Fix the branch (or ask for the fix), push it, and run `make ci PR=42` again: a new commit needs its own status.

## Variants

- To keep the CI worktree somewhere else (another disk, more room): `SIDEKICKS_CI_DIR=/Volumes/Work/sidekicks-ci make ci PR=42`.
- To start from a clean build cache: delete the CI worktree folder, then run `git worktree prune` in the repository.

## See also

- [The Makefile targets](../reference/make-targets.md): what `ci` and `verify` run.
- [How to run the tests](run-the-tests.md): the checks one at a time.
