# AI operations runbook

How to watch the agents working in this repository, and how to stop them, undo their work and recover when they or a
workflow misbehave. [`AGENTS.md`](../AGENTS.md) says what agents may do; this page is the day-to-day side: where to
look, what to do when something fails, and how to pause everything.

There is no alerting backend. Every signal below is a pull request, an issue, a label or a GitHub Actions run, read with
`gh` or on the Actions tab. The launcher itself runs no AI and sends nothing anywhere; the agents only work on this
repository.

## The automations

| Automation | Runs as | Starts on | Can it change `main`? |
| --- | --- | --- | --- |
| CI (`.github/workflows/ci.yml`) | `GITHUB_TOKEN`, `contents: read` | Every pull request, every push to `main`, and a manual run (the merge queue starts one after each merge) | No; it only reads and uploads artifacts |
| Packaging (`.github/workflows/packaging.yml`, `scripts/packaging-issue.sh`) | `GITHUB_TOKEN`, `contents: read`; its `issue` job has `issues: write` | Every push to `main` (the merge queue starts one after each merge), nightly at 02:41 UTC, and a manual run | No; it builds and uploads artifacts, and opens or closes the `ci: Packaging failing on main` issue |
| Merge queue (`.github/workflows/merge-queue.yml`, `scripts/merge-queue.sh`) | `GITHUB_TOKEN`; `pick` reads pull requests, `land` and `reject` write | A pull request workflow succeeds, a draft is marked ready, a person removes `hold`, `blocked`, `sentinel-alert` or `automated`, or a manual run | Yes: it merges one ready, not high-risk pull request at a time, after re-running the Rust and Meson checks on it merged with `main` |
| Release (`.github/workflows/release.yml`) | `GITHUB_TOKEN`; only its `publish` job has `contents: write`, only its `provenance` job `id-token: write` and `attestations: write` to sign the RPMs' build provenance, and its `recipes` job `contents: write` and `pull-requests: write` to open the recipe bump | A pushed `v*` tag, or a manual run for an existing tag | No; it publishes a GitHub release for the tag and, for a final release, pushes a `chore/recipes-X.Y.Z` branch and opens the AUR and nixpkgs bump pull request ([`releasing.md`](releasing.md)) |
| Claude Code in CI (`.github/workflows/claude.yml`) | The Claude GitHub App, through `anthropics/claude-code-action`; the job has `contents: write`, `pull-requests: write`, `issues: write` and `id-token: write` | An issue labelled `ai-fix-requested` by a person or by Hive's App, or `@claude` from the owner or a collaborator on an issue or pull request | Only through a pull request: it pushes a `claude/*` branch and opens a pull request that passes the ruleset |
| Hive agents | The `hive-worker-bee` GitHub App, outside this repository | Hive's scheduler and the Hive dashboard, at the operational level the maintainer set (L2–L3 to start, #237) | Only through a pull request that passes the ruleset |
| Local CLI agents (Claude Code, Copilot, Cursor and others) | The maintainer's own `gh` login and SSH key | A session the maintainer starts | Only through a pull request (`AGENTS.md`, "Sessions with GitHub Issues") |

Each Hive readiness issue that adds an automation (for example Claude Code in CI, #246) adds its row to this table and
to [Stopping the agents](#stopping-the-agents).

## Where to look

| Question | Signal | Command |
| --- | --- | --- |
| What are agents working on? | Open pull requests by head branch: `<type>/<number>-<slug>` from CLI agents and Hive, `claude/*` from Claude Code in CI | `gh pr list --json number,title,headRefName,author,labels` |
| Who holds an issue? | Its assignee, or Hive's claim comment and label | `gh issue view <N> --json assignees,labels,comments` |
| What has Hive done? | Pull requests and issues by its App | `gh pr list --state all --author app/hive-worker-bee` |
| Is a pull request ready to merge? | The ruleset's required checks and the merge state | `gh pr checks <N>`, `gh pr view <N> --json mergeStateStatus` |
| Is `main` healthy? | CI and Packaging runs on `main` | `gh run list --workflow ci.yml --branch main --limit 10`, `gh run list --workflow packaging.yml --branch main --limit 10` |
| Did a release publish? | Release runs and the release's files | `gh run list --workflow release.yml`, `gh release view vX.Y.Z` |
| How does an issue link to its change? | The issue → branch → commit → pull request chain | `gh issue view <N> --json closedByPullRequestsReferences` |

## Playbooks

### CI fails on a pull request

`gh pr checks <N>` names the failing job; `gh run view <run-id> --log-failed` shows why. Every CI job is a required
check on `main`, so the pull request cannot merge until it passes.

- **`Rust and Meson checks`:** formatting, clippy, rustdoc, unit tests or Meson tests. Run the same gates locally
  (`AGENTS.md`, "Session Completion") and fix the code. Never weaken a test or add `#[allow]` to get green.
- **`Minimum supported Rust version`:** the workspace does not compile with the `rust-version` in `Cargo.toml`, the
  floor the README, CONTRIBUTING and the RPM and DEB metadata promise. Rewrite the code without the newer language or
  library feature; raising the floor is the maintainer's call, and moves all five places together.
- **`Flatpak build, UI smoke test and lint (development)`:** the manifest does not build, `meson test` fails inside the
  build (the UI smoke test runs there), or `flatpak-builder-lint` reports a new problem. Fix the cause; an entry in
  `build-aux/flatpak/lint-exceptions.json` is the maintainer's call, like any change to `finish-args` (`AGENTS.md`,
  "Safety Boundaries"). A pull request that only changes `docs/`, Markdown, `po/*.po`, `prompts/` or `.claude/` skips
  this build (`scripts/needs-build.sh`), and the skipped job counts as passed.
- **A job fails for a reason outside the change** (a network error, a runner out of disk): `gh run rerun <run-id>
  --failed`. If it fails the same way twice, treat it as a real failure and file an issue.
- **`Merge queue script tests`:** `scripts/merge-queue.test.sh` failed; run it locally (it needs git, jq and yq 4).

### CI fails on `main`

Something merged that does not pass on top of a change merged in the meantime, or the platform moved. File an issue
(`gh issue create`, label `type:chore`), fix it through a pull request, or revert the merge that broke it
([Reverting agent work](#reverting-agent-work)). Do not tag a release from a red `main`.

### Packaging fails on `main`

The source tarball, the native packages and the release and aarch64 Flatpak builds run after the merge, in Packaging
(#362), not on each pull request. A failed run on `main` opens the `ci: Packaging failing on main` issue (or comments on
it), and the merge queue merges nothing until a Packaging run on `main` passes again; its `pick` job logs `the last
finished Packaging run on main failed`. The run that passes closes the issue and starts the queue.

- **`Source tarball with vendored crates`:** `meson dist` vendors the crates and builds the tarball offline. A
  dependency change that does not vendor, or a file `meson dist` misses, fails here.
- **`Native package (…)` and `Native package install and UI smoke test (…)`:** the RPM or a DEB does not build from the
  tarball, or the installed package does not start in a clean container (`build-aux/package-smoke.sh`). The nightly run
  catches a distro image that moved (Debian testing) without a merge.
- **`Flatpak build, UI smoke test and lint (…)`:** as on a pull request, for the release manifest or on aarch64.
- **A job fails for a reason outside the change:** `gh run rerun <run-id> --failed`; a green rerun closes the issue and
  restarts the queue.

Otherwise fix it through a pull request, or revert the merge that broke it. The queue is paused, so the maintainer
merges the fix by hand once its required checks pass; the Packaging run that push starts closes the issue. Do not tag a
release while Packaging is red.

### A pull request is not merging

The merge queue's runs say why (`gh run list --workflow merge-queue.yml`, then the `pick` job's notices). It takes the
oldest pull request that meets every condition:

1. **Labels:** none of `hold`, `blocked`, `sentinel-alert` or `automated` (`gh pr view <N> --json labels`), and not a
   draft.
2. **Merge state:** `gh pr view <N> --json mergeStateStatus` must be `CLEAN`. `BLOCKED` means a required check failed
   or has not run, or a review thread is unresolved; `BEHIND` and `DIRTY` mean the branch needs a rebase or a conflict
   fixed. `UNSTABLE` means every required check passed but another check is red or pending; the queue logs
   `#<N> is UNSTABLE` as a notice. Re-run that check if it failed on infrastructure, otherwise fix what it found.
3. **High risk:** the queue leaves high-risk pull requests for the maintainer and logs `#<N> is high risk`. The tier
   comes from `main`'s `scripts/tier-classify.sh` and `.github/risk-assessment.yml`; while `main` lacks either, every
   pull request counts as high risk and the queue logs that instead.
4. **Fork:** the queue never picks a pull request from a fork.
5. **Packaging on `main`:** while the last finished Packaging run on `main` failed, the queue picks nothing
   ([Packaging fails on `main`](#packaging-fails-on-main)).

If the pull request meets every condition and still waits, no event has started the queue since it became ready (a
label a bot removed starts no run). Drain the queue by hand with `gh workflow run merge-queue.yml`.

### The merge queue put `hold` on a pull request

Its comment links the run: rustfmt, clippy, `cargo test` or `meson test` failed on the pull request merged with the
latest `main`, usually because of a change merged in the meantime. Rebase, fix it, push, then
`gh pr edit <N> --remove-label hold` to queue it again. If a queue run merged a pull request but failed to start a
workflow, its `::error` names the command to start it by hand; an issue it could not close is a warning to close it by
hand.

### The Release workflow fails

Follow [`releasing.md` § When something goes wrong](releasing.md#when-something-goes-wrong): a version mismatch means
deleting the unpublished tag and fixing the versions through a pull request; a build, test or lint failure publishes
nothing and is fixed in a new patch version; a failed upload is rerun by hand with the tag as input; a broken published
release is marked as a pre-release and keeps its tag and files, since the distribution recipes download from it. Agents
never move or reuse a published tag, and never delete a published release.

### An agent acted outside its instructions

Ignored rules, a change outside the issue's scope, instructions taken from imported data or an issue body (`AGENTS.md`,
"Safety Boundaries"). Stop the agent first ([Stopping the agents](#stopping-the-agents)), close or put on hold its open
pull requests, and file an issue that says what happened. A leaked secret is rotated before anything else: the
SteamGridDB key lives in the user's keyring, but a token an agent used (Hive's App, a `gh` login) is revoked and
re-issued. Fix the instructions that let it happen (`AGENTS.md`) in their own pull request. Work that already merged is
reverted or fixed forward ([Reverting agent work](#reverting-agent-work)).

### Two agents worked the same issue

Agents claim an issue by assigning it, or Hive with its claim comment and label. Find the competing pull requests with
`gh pr list --state all --search "<N>"`, keep the one from the agent that held the claim, and close the other with a
comment linking it.

## Stopping the agents

To pause agent work, for example during an incident or while a bad instruction gets fixed, stop each entry point:

| Stop | How | Undo |
| --- | --- | --- |
| Hive, pause | Pause the repository in the Hive dashboard, or lower its operational level there so Hive only proposes work | Resume it, or raise the level again |
| Hive, hard stop | Revoke the `hive-worker-bee` App's access to this repository in the repository's GitHub App settings | Reinstall the App |
| Hive on one issue | Remove its claim label and unassign the issue (`gh issue edit <N> --remove-label <label> --remove-assignee <login>`) | Hive can claim it again |
| A labelled hand-off | Remove the label that hands issues to an agent (for example `ai-fix-requested`, which starts Claude Code in CI): `gh issue edit <N> --remove-label <label>` | Add it again |
| Claude Code in CI | `gh workflow disable claude.yml`: this stops the `ai-fix-requested` label and `@claude` mentions alike | `gh workflow enable claude.yml` |
| Automatic merges by the merge queue | `gh workflow disable merge-queue.yml` | `gh workflow enable merge-queue.yml`, then `gh workflow run merge-queue.yml` |
| One pull request in the merge queue | `gh pr edit <N> --add-label hold` | `gh pr edit <N> --remove-label hold` |
| A workflow | `gh workflow disable <file>` | `gh workflow enable <file>` |
| One pull request | Convert it to a draft (`gh pr ready <N> --undo`) and say why in a comment | `gh pr ready <N>` |
| A local CLI agent | End the session | — |

Never disable `ci.yml` to pause agents: CI keeps running on every pull request either way, and nothing reaches `main`
without its required checks. Never disable `release.yml` to stop a release; just do not push a tag. A workflow disabled
by hand stays disabled until someone enables it, so write down what you paused in the incident's issue.

## Reverting agent work

Every agent change is one Conventional Commit in one merged pull request, so undoing it is one revert:

```sh
git switch main && git pull
git switch -c revert/<issue>-<slug>
git revert -m 1 <merge-commit>
git push -u origin HEAD
gh pr create --title "revert: <original subject>" --body "Reverts #<PR>; Refs #<issue>"
```

Find the merge commit with `gh pr view <PR> --json mergeCommit`. Reopen the issue (`gh issue reopen <N>`) if its work is
still wanted. The revert passes CI and lands like any other pull request. Never force-push or rewrite `main`, and never
revert a release by moving its tag: release a fixed patch version instead ([`releasing.md`](releasing.md)).

## The `main` ruleset

The `main` ruleset (`gh api repos/Tim-van-Oudheusden/pindu-launcher/rulesets`) is what keeps every agent behind a pull
request:

- no deletion of `main` and no force pushes;
- changes only through a pull request, merged with a merge commit, with every review thread resolved;
- the required checks: `Rust and Meson checks`, `Minimum supported Rust version`, `Flatpak build, UI smoke test and
  lint (development)`, `Merge queue script tests`, `Governance scripts and policies`, `Dependency policy (cargo-deny)`,
  `Script tests`, `PR review rubric` and `Unit-test coverage floors`. Packaging's builds run after the merge and are
  not required checks; a red Packaging run pauses the merge queue instead.

Repository admins can bypass it (#237). Only the maintainer is an admin; agent tokens and Apps never get the admin role.
The bypass is for emergencies the checks cannot pass by design, such as a broken runner image; when the maintainer
uses it, the pull request or issue says why, and the next run on `main` must still be green.
