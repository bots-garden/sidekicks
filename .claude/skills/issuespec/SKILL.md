---
name: issuespec
description: Create, organise and follow the work of this project on GitHub — issues, labels, milestones (releases), epics (parent issues with sub-issues), the GitHub Project board and releases — with the `gh` CLI. Everything is written in English, even when the user describes the work in French. Use whenever the user asks to create, file, write, plan, triage, label, organise or break down tickets/issues/backlog, group them into milestones or epics, comment on or close an issue, update the board or the roadmap, or says "ticket", "issue", "epic", "milestone", "roadmap", "backlog". Also use before implementing anything, to find or create the ticket the work belongs to.
---

# IssueSpec — project tracking on GitHub

The backlog of this project (the Rust port of Sidekicks) lives on GitHub, in
`bots-garden/sidekicks`: **issues, labels, milestones, epics, a GitHub Project and releases**.
There are no ticket files in the repository (the old Go project kept YAML files in
`.tickets/`; this one does not). To create or change a ticket you run `gh`.

## 1. Rules that matter most

1. **English only.** Titles, bodies, comments, labels, milestone names — everything. If the
   user describes the work in French (or any other language), translate it: the issue is
   created in English. Do not paste the French request.
2. **No work without a ticket.** The minimum workflow is: *create a ticket → implement from
   that ticket → follow `methodical-dev`*. Before coding, find the ticket (`gh issue list
   --search`) or create it. Reference it in branch names, commits (`Refs #N`) and the pull
   request (`Closes #N`).
3. **Look before you write.** Read the existing labels, milestones and epics, and search for a
   duplicate, before creating anything: `gh label list`, `gh api repos/{owner}/{repo}/milestones`,
   `gh issue list --label epic`.
4. **Use what exists.** Labels, milestones and epics have fixed vocabularies (§3). Do not
   invent a new label or milestone to fit one issue; propose it to the user.
5. **Creating things on GitHub is outward-facing and not cleanly reversible** (issues notify
   people and are indexed). For one or two issues, create them. For a batch, a new milestone
   or a new epic, show the plan first and wait for the user's go.
6. **Never close, reopen, delete or transfer an issue you did not work on** without being asked.
7. **Write bodies with a file or heredoc** (`--body-file -`), never inline with shell
   interpolation of untrusted text.

`{owner}/{repo}` is `bots-garden/sidekicks`; `gh` resolves it from the git remote, and inside
the sandbox the proxy injects the credentials (`gh auth status` saying "not logged in" is
expected).

## 2. The model

| Concept | GitHub object | Meaning |
| --- | --- | --- |
| **Issue** | issue | One deliverable unit of work. |
| **Task** | checklist in the body (`- [ ]`) | A step inside an issue. If a step deserves its own discussion, labels or milestone, make it an issue and link it. |
| **Epic** | issue labelled `epic`, title `Epic: <theme>` | A theme spanning many issues. Its issues are attached as **sub-issues**. No date. |
| **Milestone** | milestone, title `vX.Y.Z · Name` | *When* it ships: a release of the application. |
| **Release issue** | issue labelled `release`, `Publish version X.Y.Z` | The checklist to publish a milestone. |
| **Board / roadmap** | GitHub Project `Sidekicks` | Status columns and the roadmap view over all issues. |
| **Release** | GitHub release + tag `vX.Y.Z` | Created at publication, from the release notes. |

Epic and milestone are independent axes: an epic's issues spread over several milestones;
an issue has at most one of each.

## 3. Vocabularies

### Milestones (the release plan of the port)

`v0.1.0 · Walking skeleton` → `v0.2.0 · Talk to one agent` → `v0.3.0 · Channels & multi-agent`
→ `v0.4.0 · Agent workspaces` → `v0.5.0 · Agent creation & lifecycle` → `v0.6.0 · Polish & parity`
→ `v1.0.0 · Release` → `v1.1.0 · mini-me` (everything specific to the mini-me agent, epic #118), plus the parking lot `Post-1.0 · Ideas`. List the current ones with
`gh api repos/bots-garden/sidekicks/milestones --jq '.[]|[.number,.title,.state]|@tsv'`.

### Labels

| Kind | Labels |
| --- | --- |
| Type (one) | `enhancement` (feature), `bug`, `chore`, `spike`, `documentation`, `question`, `release`, `epic` |
| Priority (at most one) | `priority: high`, `priority: medium`, `priority: low` |
| Area (one or more) | `area: acp`, `area: agents`, `area: ui`, `area: config`, `area: store`, `area: channels`, `area: workspace`, `area: terminal`, `area: sbx`, `area: assistants`, `area: infra`, `area: quality`, `area: packaging`, `area: docs`, `area: i18n`, `area: a11y` |

GitHub does not enforce "one per scope": keep to one type and at most one priority yourself.
Colours of a new label: pick one not already used by a neighbour (`gh label list`).

### Epics

Foundation and architecture · Configuration and Settings · ACP client · Agent processes ·
Interface shell and design system · Conversation · Channels and multi-agent · History store ·
Agent workspaces · Terminals · Agent instructions and skills · Agent assistants and lifecycle ·
Client tools for agents · Quality and CI · Packaging and release · Documentation · Ideas after 1.0.
Find one with `gh issue list --label epic --state all --json number,title`.

## 4. Writing an issue

Title: imperative or a noun phrase, one line, no trailing period, no number prefix.
`spike` titles start with `Spike:`, release issues are `Publish version X.Y.Z`, epics `Epic: …`.

Body template (keep the headings; drop the empty ones):

```markdown
## Context
Why this is needed, in two to five sentences. What the Go 1.7.0 application does, when this ports it.

## Acceptance criteria
- [ ] Observable, testable outcome
- [ ] Another one
- [ ] Definition of done: unit tests, documentation EN + FR when user-facing, `make check` green, `.memory/` updated (see `CLAUDE.md`).

## References
- Epic: #12
- Depends on: #7, #9
- Go 1.7.0 reference: `internal/channels` (original project: https://git.rickub.com/bots-garden/sidekicks)

## Notes
Open questions, traps, links.
```

- Acceptance criteria are the contract: `methodical-dev` turns them into the plan and the tests.
- **Spikes** end in a decision (an ADR under `docs/adr/` or a comment), not in production code.
- **Bugs**: add *Steps to reproduce*, *Expected*, *Actual*, and the version or commit.
- Dependencies are written as `Depends on: #N` in the body (GitHub shows the cross-reference).
  A hard blocker may also be recorded with the *blocked by* relationship in the web UI.

### Create

```bash
gh issue create \
  --title "Short English title" \
  --label "enhancement,area: ui,priority: medium" \
  --milestone "v0.2.0 · Talk to one agent" \
  --body-file - <<'EOF'
## Context
…
EOF
```

`gh issue create` prints the URL; the number is its last path segment.

### Attach to an epic (sub-issue)

```bash
EPIC=12; ISSUE=47
ID=$(gh api repos/bots-garden/sidekicks/issues/$ISSUE --jq .id)      # the database id, not the number
gh api -X POST repos/bots-garden/sidekicks/issues/$EPIC/sub_issues -F sub_issue_id=$ID
gh api repos/bots-garden/sidekicks/issues/$EPIC/sub_issues --jq '.[]|[.number,.state,.title]|@tsv'   # list
gh api repos/bots-garden/sidekicks/issues/$EPIC --jq '.sub_issues_summary'                           # progress
```

### Create an epic

Only after the user agreed to a new theme:

```bash
gh issue create --title "Epic: <Theme>" --label epic --body-file - <<'EOF'
<One paragraph: what the theme covers.>

Sub-issues are attached to this issue. Milestones say **when** something ships; this epic says **what theme** it belongs to.
EOF
```

## 5. Everyday operations

| Goal | Command |
| --- | --- |
| Find an issue | `gh issue list --search "mentions in:title,body" --state all` |
| Show one | `gh issue view N --comments` |
| Open ones of a milestone | `gh issue list --milestone "v0.2.0 · Talk to one agent"` |
| Next work (priority) | `gh issue list --label "priority: high" --state open` |
| Comment | `gh issue comment N --body-file -` |
| Change labels | `gh issue edit N --add-label "area: ui" --remove-label "priority: low"` |
| Move to a milestone | `gh issue edit N --milestone "v0.3.0 · Channels & multi-agent"` |
| Tick a criterion | edit the body: `gh issue view N --json body --jq .body > /tmp/b.md`, change `- [ ]` to `- [x]`, `gh issue edit N --body-file /tmp/b.md` |
| Close with a reason | `gh issue close N --reason completed --comment "Done in #PR"` (or `--reason "not planned"`) |
| Milestone progress | `gh api repos/bots-garden/sidekicks/milestones/<n> --jq '[.title,.open_issues,.closed_issues]'` |

Closing is automatic when a pull request says `Closes #N` and is merged. Do not tick criteria
that were not verified.

### Milestones

```bash
gh api repos/bots-garden/sidekicks/milestones -f title="vX.Y.Z · Name" -f description="What it brings" -f due_on="2027-03-01T00:00:00Z"
gh api -X PATCH repos/bots-garden/sidekicks/milestones/<n> -f state=closed      # when its release is published
```

## 6. The GitHub Project

One organisation Project, `Sidekicks` (https://github.com/orgs/bots-garden/projects/4), with
a board whose **Status** field is: *Backlog* (not startable: an issue it depends on is open, or a
spike must decide first) · *Ready* (startable: every `Depends on` issue is closed and the criteria
are clear) · *In progress* (a branch exists) · *In review* (pull request open) · *Done* (merged).
**Dates.** Milestones carry the real constraint: `v1.0.0` is due **2026-12-31** and the earlier
ones were extrapolated backwards (v0.1.0 12-09, v0.2.0 12-15, v0.3.0 12-18, v0.4.0 12-22, v0.5.0
12-25, v0.6.0 12-28; after 1.0.0, set 2026-12-05 so every issue shows on the Roadmap: `v1.1.0 · mini-me` 2027-01-08 (issues 01-01 → 01-08) and `Post-1.0 · Ideas` 2027-01-31 (issues 01-09 → 01-31), placeholders rather than commitments). Every issue, epics included, has both dates; a new issue must get them too. Each issue has the Project fields **Start date**
and **Target date**, *estimated* from its dependencies inside its milestone window (an issue starts
after the issues it depends on; one nothing waits for may run to the milestone's date; a release
issue is a single day; an epic spans its sub-issues). They exist to feed the Roadmap view, they are
not commitments. A new issue gets dates in the same spirit (inside its milestone's window, after
its dependencies), set through the GraphQL mutation `updateIssueFieldValue`: **Start date** and **Target date**
are *issue fields* defined at the organisation level (`gh project item-edit` is refused for them), so
they are written on the issue, not on the Project item, and `gh project item-list` does not show them.
Field ids: Start date `IFD_kgDOAHxPNQ`, Target date `IFD_kgDOAHxPNg`
(`gh api graphql -f query='{organization(login:"bots-garden"){issueFields(first:20){nodes{__typename ... on IssueFieldDate{id name}}}}}'`).

```bash
NODE=$(gh api repos/bots-garden/sidekicks/issues/N --jq .node_id)
gh api graphql -f query='mutation($id:ID!,$f:ID!,$d:String){ updateIssueFieldValue(input:{issueId:$id, issueField:{fieldId:$f, dateValue:$d}}){ clientMutationId } }' \
  -f id="$NODE" -f f="IFD_kgDOAHxPNQ" -f d="2026-12-10"
# read back: { repository(owner:"bots-garden",name:"sidekicks"){ issue(number:N){ issueFieldValues(first:10){ nodes{ ... on IssueFieldDateValue{ value field{ ... on IssueFieldDate{ name } } } } } } } }
```

A slipping milestone moves the following
ones: update their `due_on` and the dates of their issues, and tell the user, never silently.
A dependency must never point at a later milestone (check this when creating or moving an issue).
Views: Board (Status columns, current milestone), a Roadmap (date fields *Start date* / *Target date*, milestone markers, grouped by
Milestone), and an Epics table. When an issue closes, move the issues that depended on it from *Backlog* to
*Ready* (`gh issue list --search "Depends on: #N in:body"`). **Projects need the token scope
`project`**; if `gh project list --owner bots-garden` says the scope is missing, ask the user to run
on their host `gh auth refresh -s project` and
`sbx secret set github --sandbox <sandbox-name> -t "$(gh auth token)"`.

```bash
gh project list --owner bots-garden
gh project item-add <project-number> --owner bots-garden --url https://github.com/bots-garden/sidekicks/issues/N
gh project field-list <project-number> --owner bots-garden
gh project item-edit --project-id <id> --id <item-id> --field-id <status-field-id> --single-select-option-id <option-id>
```

Every new issue is added to the Project; moving an issue to *In progress* when work starts and
to *Done* when merged is part of the workflow (the built-in workflows may do the last one).

## 7. Releases

A milestone ends with its `Publish version X.Y.Z` issue. Publication = version bump, release
notes `docs/release-notes/vX.Y.Z.md` + `.fr.md`, `make verify`, packages, then:

```bash
git tag vX.Y.Z && git push origin vX.Y.Z
gh release create vX.Y.Z --title "vX.Y.Z" --notes-file docs/release-notes/vX.Y.Z.md --verify-tag [dist/*]
gh api -X PATCH repos/bots-garden/sidekicks/milestones/<n> -f state=closed
```

Creating a tag or a release is outward-facing: do it only when the user asked to publish.
Pre-releases (`--prerelease`) for every `0.x`.

## 8. Workflow — "create the ticket for this"

1. Understand the request (it may be in French); search for an existing issue first.
2. Pick the type, the area(s), the priority, the milestone (the earliest one the work fits in,
   or ask), and the epic (the theme that matches).
3. Write the issue **in English** with the template of §4; acceptance criteria are observable.
4. Create it, attach it to the epic, add it to the Project.
5. Report: number, title, URL, milestone, epic. Then the next step is `methodical-dev` for that issue.

For a large request ("plan this feature"): propose the breakdown (epic, issues with titles,
milestone, labels, dependencies) and wait for the go before creating.

## 9. Checklist before you finish

- [ ] Title and body are in English; no French left.
- [ ] One type label, at most one priority label, at least one area label.
- [ ] A milestone (or `Post-1.0 · Ideas`) and an epic.
- [ ] Dependencies written as `Depends on: #N`; the numbers exist.
- [ ] Acceptance criteria are observable and include the definition of done (unless a spike).
- [ ] Added to the GitHub Project (or the user told that the token lacks the `project` scope).
- [ ] The URL was given to the user.
