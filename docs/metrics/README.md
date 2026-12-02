# Metrics

The repository's metrics: the gates every change passes, what each one measures and what a failure means, where its
result is published, and how to reproduce it locally. Every metric here comes from a command, script or workflow in the
repository; nothing is collected from the app or its users, which sends no telemetry.

Results are published as GitHub Actions **checks** on each pull request and push to `main` (open the run on the
[Actions tab](https://github.com/Tim-van-Oudheusden/pindu-launcher/actions) for the logs) and, where noted, as a
downloadable **run artifact**. The gates and their settings live in version control (`Cargo.toml`'s
`[workspace.lints]`, `clippy.toml`, `rustfmt.toml`, the Meson tests, `build-aux/flatpak/lint-exceptions.json`), so a
change to one is reviewed like code. [`CONTRIBUTING.md`](../../CONTRIBUTING.md#quality-gates) says which to run before
opening a pull request.

## Index

| Metric | Measures | Source | Cadence | Published as |
| --- | --- | --- | --- | --- |
| [Formatting](#formatting) | Code matches `rustfmt.toml` | `cargo fmt --all --check` in `ci.yml` (`checks`) | Every PR and push to `main` | `Rust and Meson checks` |
| [Lints](#lints) | The Rust for Linux lint set and clippy, warnings as errors | `cargo clippy` in `ci.yml` (`checks`) | Same | `Rust and Meson checks` |
| [Documentation](#documentation) | Rustdoc lints and docs on every public item | `cargo doc` in `ci.yml` (`checks`) | Same | `Rust and Meson checks` |
| [Unit and fixture tests](#unit-and-fixture-tests) | Behaviour of the core, the importers against fixtures, and the UI crate's logic | `cargo test --workspace` in `ci.yml` (`checks`), and the `cargo` Meson suite | Same | `Rust and Meson checks` |
| [Data files](#data-files) | Desktop file, MetaInfo and GSettings schema are valid | `data` Meson suite | Same | `Rust and Meson checks`; inside both Flatpak builds |
| [Translations](#translations) | Every file with strings is in `POTFILES.in`; the template matches the code; every translation keeps its source's `{placeholders}` | `po` Meson suite, `po/check-pot.sh`; `tests/scripts/test_translations.py` | Same | `Rust and Meson checks`; `Script tests` |
| [Versions](#versions) | Meson, Cargo, MetaInfo, RPM and DEB name one version | `versions` Meson test (`build-aux/check-version.sh`) | Every PR and push; on a tag against the tag | `Rust and Meson checks`; Release's `Check the tag against the versions` |
| [Manifest parity](#manifest-parity) | Release manifest grants exactly the development manifest's permissions and modules | `manifests` Meson test (`build-aux/check-manifests.sh`) | Every PR and push | `Rust and Meson checks` |
| [Tooling tests](#tooling-tests) | The version, manifest and release-notes scripts catch what they are meant to catch | `tooling` Meson suite (`tests/tooling/`) | Every PR and push | `Rust and Meson checks`; inside both Flatpak builds |
| [Minimum Rust version](#minimum-rust-version) | The workspace compiles with `Cargo.toml`'s `rust-version` | `cargo check` with that toolchain in `ci.yml` (`msrv`) | Every PR and push | `Minimum supported Rust version` |
| [Coverage floors](#coverage-floors) | `pindu-core`'s line, region and function coverage stays at or above the floors in `.github/auto-qa-tuning.json` | `cargo llvm-cov` and `scripts/coverage-check.sh` in `coverage-gate.yml` (`coverage`) | Every PR and push to `main` | `Unit-test coverage floors`; `coverage-report` artifact |
| [Mutants in changed core code](#mutants-in-changed-core-code) | The tests catch a mutation of each `pindu-core` line a pull request changes | `cargo mutants --in-diff` in `coverage-gate.yml` (`mutants`) | Every PR | `Mutants in changed pindu-core code`; `mutants-report` artifact |
| [Library scale](#library-scale) | Time the core takes to load, sort, filter and search 10,000 games with artwork paths | `library_bench` example of `pindu-core` | By hand, when library loading, sorting, filtering or search changes | [`library-scale.md`](library-scale.md) |
| [UI smoke test](#ui-smoke-test) | The installed app starts and stays up without a panic or GLib critical | `ui-smoke` Meson test (`tests/e2e/ui-smoke.sh`) | The development Flatpak on every PR; every Flatpak build and native package on every push to `main`, nightly and on every tag | `Flatpak build, …` and `Native package install and UI smoke test` checks |
| [Flatpak build and lint](#flatpak-build-and-lint) | Both manifests build, test and pass `flatpak-builder-lint` | `ci.yml` (`flatpak`: development, x86_64), `packaging.yml` (`flatpak`: release, and both on aarch64), `release.yml` (`flatpak`) | Development on every PR (skipped when only docs or translations change); all on every push to `main`, nightly and every release tag | `Flatpak build, UI smoke test and lint (…)`; bundle artifacts |
| [Source tarball](#source-tarball) | `meson dist` vendors the crates and builds and tests offline | `packaging.yml` and `release.yml` (`sources`) | Every push to `main`, nightly, every release tag | `Source tarball with vendored crates`; `sources` artifact |
| [Native packages](#native-packages) | RPM and DEBs build offline from the tarball, install in clean containers and start | `packaging.yml` and `release.yml` (`packages`, `packages-smoke`) | Same | `Native package (…)` and smoke checks; `package-*` artifacts |
| [AI audit trail](#ai-audit-trail) | Every PR merged into `main`: source (Hive, Claude Code in CI, Dependabot, other), agent, model, author, merger | `scripts/ai-audit-report.sh` via `ai-audit.yml` | Weekly (Mon 06:17 UTC, past 7 days), manual | Job summary; `ai-audit` artifact (report and raw PR data, kept 90 days) |

## Formatting

`rustfmt` with the settings in `rustfmt.toml`. A failure means a file differs from what `cargo fmt --all` writes.

```sh
cargo fmt --all --check
```

## Lints

The workspace lint set (`[workspace.lints]` in `Cargo.toml`, from the Linux kernel's Rust flags) plus clippy with
`clippy.toml`, on every target, with warnings as errors. A failure is a real finding to fix; a lint that is wrong for
one item gets `#[expect(lint, reason = "...")]`, never `#[allow]` ([Lints](../../AGENTS.md#lints)). The generated
libmanette bindings are exempt.

```sh
cargo clippy --workspace --all-targets -- -D warnings
```

## Documentation

Rustdoc with warnings as errors: broken intra-doc links and the rustdoc lints. With `missing_docs` in the lint set,
every public item, field, variant and constant carries documentation.

```sh
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

## Unit and fixture tests

The workspace's tests: `pindu-core`'s unit tests need no display, and its importer tests in
`crates/pindu-core/tests/import/` read fixture copies of each launcher's data (`crates/pindu-core/tests/fixtures/`) in
native and Flatpak layouts. A failure means behaviour changed; fix the code, never the test
([Testing](../../AGENTS.md#testing)). Meson runs the same tests as its `cargo-test` test in the `cargo` suite, so they
also run inside the Flatpak builds and the tarball check.

```sh
cargo test --workspace
meson test -C _build --suite cargo
```

## Data files

The `data` Meson suite: `validate-desktop` (`desktop-file-validate` on the desktop file), `validate-metainfo`
(`appstreamcli validate --no-net` on the MetaInfo, which also carries the release notes) and `validate-schema`
(`glib-compile-schemas --strict` on the GSettings schema). The Blueprint files are compiled by the build itself, so a
broken one fails `meson compile`.

```sh
meson test -C _build --suite data
```

## Translations

`check-potfiles` (the `po` suite, `po/check-potfiles.py`) fails when a file with translatable strings is missing from
`po/POTFILES.in`. `po/check-pot.sh` fails when `po/pindu-launcher.pot` misses a string the code has or keeps one it no
longer has, ignoring source locations and dates; refresh it with `meson compile -C _build pindu-launcher-pot`.
`tests/scripts/test_translations.py`, in the `Script tests` job, fails when a translated, non-fuzzy entry in a
`po/*.po` file drops a `{name}` placeholder of its source string or uses one the source does not have; a plural form
may leave out `{count}` ([Placeholders](../translating.md#placeholders)).

```sh
meson test -C _build --suite po
po/check-pot.sh _build
python3 -m unittest discover -s tests/scripts -p test_translations.py
```

## Versions

`build-aux/check-version.sh` compares the version in `meson.build`, `Cargo.toml`, the MetaInfo's newest `<release>`,
the RPM spec and the newest Debian changelog entry. With a tag argument, as the Release workflow passes, the tag must be
that version with a `v` prefix, and `build-aux/release-notes.py` must find notes for it. A pre-release `X.Y.Z-rc.N` is
written `X.Y.Z~rcN` in the MetaInfo (as `type="development"`), the RPM and the DEB. A failure means a release bump
missed a file ([`docs/releasing.md`](../releasing.md)).

```sh
meson test -C _build versions
build-aux/check-version.sh vX.Y.Z
```

## Manifest parity

`build-aux/check-manifests.sh` compares everything from `finish-args:` on in the two manifests in
`build-aux/flatpak/`, minus the lines that differ on purpose (the development build's debug environment, profile and
build type). A failure means the release manifest's permissions or modules drifted from the development manifest's;
permissions themselves are the maintainer's call ([`SECURITY-AI.md`](../security/SECURITY-AI.md)).

```sh
meson test -C _build manifests
```

## Tooling tests

The `tooling` Meson suite runs the Python `unittest` files in `tests/tooling/` against the scripts in `build-aux/`:
`check-version.sh` and `check-manifests.sh` must pass on the repository and fail on temporary copies with a mismatched
version, a mismatched tag, or a release manifest that gains a permission or a module, and `release-notes.py` must print
the newest MetaInfo release's notes and fail for an unknown version. A failure means a script no longer does what CI
and the Release workflow rely on it to do.

```sh
meson test -C _build --suite tooling
python3 tests/tooling/test_check_version.py   # one file, without Meson
```

## Minimum Rust version

`Cargo.toml`'s `rust-version` is the oldest compiler the README, CONTRIBUTING, the RPM spec and the Debian control
promise. Every other job builds with the SDK's newest stable Rust, so this one installs the declared version with
rustup in the GNOME 51 SDK and runs `cargo check` on every crate and target. A failure means the code uses a language
or library feature newer than the floor: rewrite it, or have the maintainer raise the floor in all five places.

```sh
msrv=$(sed -n 's/^rust-version = "\([^"]*\)"$/\1/p' Cargo.toml)
rustup toolchain install "$msrv" --profile minimal
cargo "+$msrv" check --workspace --all-targets --locked
```

## Coverage floors

`cargo-llvm-cov` 0.9.1 measures the unit and fixture tests' line, region and function coverage of `pindu-core`, and
`scripts/coverage-check.sh` compares it with the floors under `floors.core` in `.github/auto-qa-tuning.json`, in
percent. Branch coverage would need a nightly compiler, so it is not measured. `pindu-ui` is GTK code and has no floor;
the [UI smoke test](#ui-smoke-test) covers it. A failure means new or changed core code has no test that runs it: add
one. The weekly `Quality report` workflow runs `scripts/auto-qa-tuner.sh`, which proposes floors raised to the observed
coverage minus the config's `margin` and never lowers one; the maintainer commits the tuned file through a pull
request. `sh scripts/coverage-check.test.sh` tests the floor check.

The `coverage-report` artifact holds `coverage.json`, the per-file summary the floor check and the tuner read, and
`lcov.info`, which `cargo llvm-cov report --lcov` writes from the same test run: its `DA:` records say which lines of
each file the tests never run, so finding them needs no rerun of the suite.

CI runs this in the GNOME 51 SDK, whose Rust extension ships the LLVM tools. With rustup, add them first; the check
needs `jq`:

```sh
rustup component add llvm-tools-preview
cargo install --locked cargo-llvm-cov --version 0.9.1
mkdir -p _build
cargo llvm-cov --package pindu-core --json --summary-only --output-path _build/coverage.json
cargo llvm-cov report --package pindu-core --lcov --output-path _build/lcov.info
scripts/coverage-check.sh _build/coverage.json .github/auto-qa-tuning.json
```

## Mutants in changed core code

A coverage floor cannot fail on one new branch that no test asserts (#346, #450, #485). This check runs `cargo-mutants`
27.1.0 on only the `pindu-core` lines the pull request changes: each mutant, such as a function body replaced by a
default value or a changed operator, must make a test fail. A mutant that survives on one of those lines fails the
check; survivors already on `main` block nothing, and a pull request that changes no `pindu-core` code passes at once.
A failure means no test catches that change to the code: add a test that fails for the listed mutant
([Testing](../../AGENTS.md#testing)). The `mutants-report` artifact holds `mutants.out/`, whose `missed.txt` lists the
survivors. It mutates on pull requests only; on a push to `main` it builds `pindu-core`'s tests and `cargo-mutants`
into the cache that pull requests restore. Changes to test code alone produce no mutants.

From the branch, against an up-to-date `origin/main`:

```sh
cargo install --locked cargo-mutants --version 27.1.0
mkdir -p _build
git diff origin/main...HEAD -- crates/pindu-core > _build/pr.diff
cargo mutants --package pindu-core --in-diff _build/pr.diff --output _build
```

## Library scale

`crates/pindu-core/examples/library_bench.rs` times the core's library load, sort, filter and search at 10,000 games
with artwork paths, on a generated library that is the same on every run. It is a measurement, not a gate: nothing
fails, and it runs by hand, not in CI, because timings on shared runners do not compare between runs. Re-run it when
library loading, sorting, filtering or search changes, and record the result with the machine in
[`library-scale.md`](library-scale.md), which also says what each step measures. `cargo clippy --all-targets` and
`cargo test` build it, so it keeps compiling.

```sh
cargo run --release -p pindu-core --example library_bench [GAMES] [RUNS]
```

## UI smoke test

`tests/e2e/ui-smoke.sh` starts the installed app with an empty library and settings, on its own D-Bus session, with
`G_DEBUG=fatal-criticals`, and fails if it is not still running five seconds later. It needs a display and the
installed resources, so a plain `meson test` skips it (exit 77); it runs under xvfb in both Flatpak builds and, through
`build-aux/package-smoke.sh`, in every native package. With `--fullscreen APP_ID` it starts the app in fullscreen mode
with the navigation sounds on and plays one, and fails if the window is not in fullscreen mode or the log says Home's
background or the sound could not play, which is how a missing GStreamer plug-in shows; the native package smoke test
runs it that way too.

```sh
meson test -C _build ui-smoke   # after meson install, with a display
```

## Flatpak build and lint

The `flatpak` jobs build the development and the release manifest with `flatpak-builder` and `run-tests`, so the Meson
tests, the UI smoke test included, run inside the GNOME 51 SDK after the install. They then lint the manifest and the
exported repository (MetaInfo, desktop file, icons) with `flatpak-builder-lint`; the exceptions in
`build-aux/flatpak/lint-exceptions.json` each say why. CI builds the development manifest on x86_64 for every pull
request; Packaging builds the release manifest and both on aarch64 after the merge (#362). The development bundle is
uploaded as an artifact ([Installing](../../README.md#installing)).

```sh
flatpak-builder --user --install --force-clean _flatpak \
  build-aux/flatpak/io.github.tim_van_oudheusden.pindu-launcher-devel.yml
flatpak-builder-lint --exceptions --user-exceptions build-aux/flatpak/lint-exceptions.json manifest \
  build-aux/flatpak/io.github.tim_van_oudheusden.pindu-launcher-devel.yml
```

## Source tarball

`meson dist` runs `build-aux/dist-vendor.sh`, which vendors the locked crates into the tarball, then builds and tests
the tarball offline, as a distribution's package builder would. A failure means the release tarball could not build
without network.

```sh
meson setup _dist && meson dist -C _dist --formats xztar
```

## Native packages

`build-aux/rpm/build.sh` and `build-aux/deb/build.sh` build an RPM for Fedora 45 and DEBs for Debian testing and
Ubuntu 26.10 offline from the tarball, each in its distribution's container. `build-aux/package-smoke.sh` then installs
each package in a clean container with only the dependencies it declares and runs the UI smoke test under Xvfb, once
as it starts and once in fullscreen mode. A failure means a package misses a dependency (a glycin loader or a GStreamer
plug-in, say) or a file. Packaging runs them after each merge and nightly, and a failure there pauses the merge queue
([AI operations runbook](../ai-ops-runbook.md#packaging-fails-on-main)). When a new distribution release qualifies,
add it to the matrices of `packaging.yml` and `release.yml` ([`docs/releasing.md`](../releasing.md)).

```sh
podman run --rm -v "$PWD:/src:Z" -w /src registry.fedoraproject.org/fedora:45 \
  build-aux/rpm/build.sh _dist/meson-dist/pindu-launcher-*.tar.xz packages
```

## AI audit trail

A record of what reached `main` and who was behind it. Each PR merged in the window (default 7 days) gets one source
from `scripts/lib/pr-source.jq`, the rule the PR acceptance metric also uses, checked in this order:

- **Hive**: the PR body has a signature line of its own, `-- hive: agent=<name> … model=<model> …` (PRs merged
  before 2026-11-20 used an em-dash, `— hive: …`, and local agent runs signed `— omp (Claude Code), model=<model>`),
  or the PR is authored by the `hive-worker-bee` GitHub App.
- **Claude Code (CI)**: head branch `claude/*` (`claude.yml`).
- **Dependabot**: head branch `dependabot/*`.
- **Other**: anything else, such as the maintainer's own PRs and local agent runs that open a PR under the
  maintainer's account without a signature.

The agent and model come from the signature line (a local run signs without `agent=`, shown as `—`). Without a model
there, the model is the name in the commits' `Co-Authored-By: <name> <noreply@anthropic.com>` trailers, which Claude
Code writes (for example `Claude Opus 4.5`). A trailer names a model but does not change the source.

The report counts merges per source and per merging account (a merge with no recorded merger is listed last as
unknown), then lists every merge oldest first with its source, agent, model, author, merger, branch and title. The
weekly run covers the past 7 days, so consecutive runs leave no gap. The workflow fetches the commit messages with a
GraphQL query of its own, because `gh pr list --json commits` also asks for every commit's authors and exceeds
GitHub's node limit. The `ai-audit` artifact keeps the report and the raw pull request data (`ai-audit-prs.json`) for
90 days. `sh scripts/ai-audit-report.test.sh` tests the script, in the coverage gate's **Test the scripts** step.

Run it with a different window from the Actions tab (**AI audit trail → Run workflow → days**), or locally with an
authenticated `gh`, here without the commits, so models come from signature lines only:

```sh
since="$(date -u -d '7 days ago' +%Y-%m-%d)"
gh pr list -R Tim-van-Oudheusden/pindu-launcher --base main --state merged --limit 1000 --search "merged:>=${since}" \
  --json number,title,author,headRefName,mergedAt,mergedBy,body | scripts/ai-audit-report.sh --since "$since"
```

## Adding a metric

1. Compute it with a command or a script under `build-aux/` that runs the same locally and in CI, and give it a Meson
   test where it can run offline.
2. Run it from a workflow, with only the token permissions it needs, and publish the result as a check, plus an
   artifact if it is worth downloading.
3. Add a row to the index and a section saying what it measures, what a failure means and how to reproduce it.
