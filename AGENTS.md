# AGENTS.md

## What this is

Cautes is a GNOME desktop application that stress-tests the processor and the memory of a Linux
machine, watches the machine while the tests run and turns what the test engines report into a
verdict. It is distributed through Flathub as `com.leinardi.Cautes`. Until `1.0.0` it was GST,
`com.leinardi.gst`, which is rebased onto the new ID ([architecture.md,
"Names"](docs/architecture.md#names)).

The application is Rust + gtk4-rs + libadwaita, and `main` is the trunk and default branch. The
Python sources of `0.7.x` are only in the `0.7.x` tags and on GitLab. What to build is in
[`docs/architecture.md`](docs/architecture.md) and the interface specification
[`docs/internal/ui.md`](docs/internal/ui.md); the order of the work, task by task, is in
[`docs/internal/roadmap.md`](docs/internal/roadmap.md); why is in the research
([`docs/internal/research/README.md`](docs/internal/research/README.md)).

Layout ([architecture.md, "Workspace"](docs/architecture.md#workspace)): a Cargo workspace whose
root package `cautes` in `src/` is the application; `engine/` runs the tests and turns what the
engines report into verdicts; `machine/` reads the machine; `ramtest/` is the memory test worker
`cautes-ramtest`. `meta/` holds the repository meta-tests (`meta/tests/`), in a workspace of its own
with its own `Cargo.lock` and `deny.toml`: the root excludes it, so nothing it depends on enters the
application's lock file or `cargo-sources.json`. A bare `cargo` command at the root therefore leaves
`meta/` out; the make targets run in both. The application is built by Meson following the GNOME
Rust app layout (`meson.build`, `data/`, `po/`), with Blueprint templates, a GResource bundle, a
GSettings schema and gettext. It shows the Test, Sensors, Hardware and History views, sequences, a
past run's result page, the share and support report dialogs, Preferences, Keyboard Shortcuts and
About; it can keep running in the background with a tray icon, sends notifications and asks before a
running test is closed. Its command line for users is `cautes run`, `cautes sensors`, `cautes
hardware`, `cautes history` and `cautes report` (in `src/cli/`); Devel builds add the demo mode,
`cautes demo` (`src/demo/`). The engine guard `cautes-engine-guard` and `cautes-ramtest` are
installed into `libexec`. The Flatpak manifests are in `build-aux/`: the Devel and the stable one,
both with the engine modules (`build-aux/modules/`, Mlucas with the patches in
`build-aux/patches/mlucas/`, OpenDCDiag on x86-64), which install into `/app/libexec`. CI is
`.github/workflows/ci.yaml`: pre-commit on every file, the meta-tests, cargo-deny, the Devel Flatpak
with `meson test` and the smoke test on x86-64 and aarch64, the stable build, and the checks that
need the GNOME SDK; its `ci-result` job is the one required check of CI. It allows two skipped jobs
only: the advisory audit, on a change that touches no dependency input (`.github/ci-changes.rules`),
a push or a dispatch; and `conventional-commits`, on a push or a dispatch. Releases use the pipeline
shared with GX52 ([shared-code.md](docs/internal/shared-code.md)): `release.yaml` opens the bump
pull request, `release-publish.yaml` tags and publishes its merge after the shared gate
(`flatpak-release-gate`, with `scripts/check-engine-tests.sh`) and the shared Flathub check
(`flathub-check`, the payload of `scripts/flathub-manifest.sh`), and `make release`
(`scripts/release.sh`) drives it all with the maintainer's `gh` login; the Flathub pull requests are
the maintainer's (`scripts/flathub-release.sh`). All of it reads the application's names from
`build-aux/release.conf`. The commands are in [`RELEASING.md`](RELEASING.md), the rest in
[`docs/internal/release.md`](docs/internal/release.md).

## Common commands

```bash
# Each rust-*, deny and audit target runs its command in both workspaces: as written here, and with
# --manifest-path meta/Cargo.toml.
make verify-rust   # rust-build, rust-fmt-check, rust-clippy (-D warnings), rust-test, rust-doc
make rust-build    # cargo build --workspace --all-targets --all-features --locked
make rust-test     # cargo test --workspace --locked (meta-tests: in their own workspace)
make rust-clippy   # cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
make rust-fmt      # cargo fmt --all
make rust-fmt-check  # cargo fmt --all --check
make rust-doc      # cargo doc --workspace --all-features --no-deps --locked, warnings as errors
make rust-deny     # cargo deny --workspace check (network required)
make rust-deny-offline  # the same without the advisories, offline (after fetching both locks)
make audit-deps    # cargo deny --workspace check advisories (network required)
make verify        # verify-rust and meson-test: every check a change has to pass
make check         # pre-commit on all files: the authoritative local gate
make check-stage   # pre-commit on staging area only
make pre-commit-install  # install the pre-commit and commit-msg hooks
make help          # every target with its one-line description

make meson-setup   # meson setup _build -Dprofile=development (once; Meson reconfigures itself)
make meson-compile # build the Devel app (com.leinardi.Cautes.Devel) with Meson
make meson-test    # meson test: cargo test of cautes, engine, machine, ramtest; desktop, metainfo, schema
make meson-run     # meson devenv -C _build ./src/cautes: run uninstalled
make meson-install # meson install -C _build
make demo-check    # the demo's actions on the real window, on a private headless weston

make flatpak-build # Devel Flatpak into _flatpak/repo via org.flatpak.Builder (meson test: engine tests)
make flatpak-install  # the same without meson test (FLATPAK_TESTS=1 runs it), installed for the user
make flatpak-bundle   # _flatpak/com.leinardi.Cautes.Devel.flatpak
make smoke-test    # flatpak-bundle, then launch it on a headless weston: window mapped, app.quit, exit 0
make demo-capture  # flatpak-install, then every shot of the demo's manifest into _demo/captures
make harness-check # flatpak-bundle, then every test kind and a sequence through cautes harness, replayed
make radix-sweep   # flatpak-bundle, then every Mlucas radix set of every FFT length Cautes uses
make campaign-prove  # the campaign's comparison proved on the fake Mlucas through cautes harness trial
make campaign      # flatpak-bundle, campaign-prove, then spike 5's fault injection through the trial mode
make flatpak-build-stable  # the stable manifest offline from a clean state, then its binaries and licences
make flatpak-lint-manifest # flatpak-builder-lint on both manifests (also a pre-commit hook)
make flatpak-lint-repo     # flatpak-builder-lint on _flatpak/repo
make cargo-sources # regenerate build-aux/cargo-sources.json from Cargo.lock (network required)
make screenshots   # the metainfo's screenshots into data/screenshots, from the demo (weston)
make promo-video   # record the demo and render the promo video into _promo (PROMO_OPTIONS=stills|render|"record TAKE")
make promo-publish # upload the rendered video to GitHub (public), link it in README.md and docs/index.md
make i18n-update   # extract the strings into po/cautes.pot and merge them into every catalog
make i18n-check    # the template matches the sources, the catalogs are well formed (in meson-test)
make locale-screenshots LOCALE=it [LC_ALL_OVERRIDE=it_IT]  # every page and command into _locale-screenshots
make stable-locale-check  # after flatpak-build-stable: its translations as Flathub ships them

make release-version  # the version the tree carries (Cargo.toml [package] version)
make release-bump VERSION=X.Y.Z  # write it into Cargo.toml, Cargo.lock, meson.build, metainfo (no commit)
make release-dry-run [VERSION=X.Y.Z]  # when the payload changed (RELEASING.md): the dry run of the current (pushed) branch
make release [VERSION=X.Y.Z] [FLATHUB=none]  # a whole release, resumable (RELEASING.md)
make flathub-pr VERSION=X.Y.Z [FLATHUB_BASE=master]  # the Flathub pull request of a release (default: beta)
make flathub-merge [FLATHUB_BASE=master]  # merge the built Flathub pull request on confirmation (default: beta)
make flathub-beta VERSION=X.Y.Z  # once: create Flathub's beta branch from a passed test build
make flathub-promote VERSION=X.Y.Z  # the Flathub master pull request of a release tested on beta
```

The application and the Meson targets need the GTK 4 and libadwaita development files on the host,
at the versions the crate features require (GNOME 50: GTK 4.22, libadwaita 1.9), plus Meson,
`blueprint-compiler` and the two validators `meson setup` refuses to run without
(`desktop-file-validate`, `appstreamcli`); CONTRIBUTING.md has the install command. The Flatpak
targets need `flatpak` with the `org.flatpak.Builder` Flatpak from Flathub; `cargo-sources` needs
`uv` and `curl`; `smoke-test`, `demo-check` and `demo-capture` need `weston` and
`dbus-run-session`; `promo-video` names what it misses.

The Makefile pulls shared snippets from `leinardi/make-common@v1` into `.mk/` on first run. To
refresh: `make mk-common-update`. Repo-local targets go in their own `.mk/<fragment>.mk`, listed in
the Makefile's `MK_LOCAL_FILES`; never add recipes to the Makefile itself.

### Generated or vendored: never hand-edit

- The files fetched from make-common (under its MIT license) and refreshed with `make
  mk-common-update`; a change is ported upstream ([shared-code.md](docs/internal/shared-code.md)):
  the fragments of `MK_COMMON_FILES` in `.mk/` (`help`, `pre-commit`, `zensical`, `meson`,
  `flatpak`, `flathub`, `app-release`), `.mk/.mk-common-version`, the scripts of `MK_COMMON_SCRIPTS`
  in `scripts/` (`app-release-bump.sh`, `flathub-manifest.sh`, `flathub-refs.jq`,
  `flathub-release.sh`, `release-conf.sh`, `release-policy.sh`, `release.sh`) and
  `scripts/bootstrap-mk-common.sh`.

## Conventions worth knowing

- Every Rust and shell source, the Makefile and the repo-local `.mk` fragments carry the
  GPL-3.0-or-later header (the IntelliJ `GPL-3.0-or-later` copyright profile), with the year of the
  file's first commit, after any shebang. The `check-license-headers` hook of make-common checks the
  whole tree by the rules of `.license-headers.conf`; make-common's files and Rust fixtures under
  `testdata/` are exempt. A file reused from another project of the same author under another
  licence adds a provenance comment below the header (`Adapted from <repo>/<path> at <commit>,
  originally <MIT|Apache-2.0>-licensed, Copyright (c) <year> Roberto Leinardi`), complete, and never
  the original licence block. GX52 is the same author and licence: a file taken from it keeps its
  header and any provenance comment it already has.
- Outside the hooks: `spikes/` (kept as the record) and `art/prototype/`. The list is the `exclude`
  of `.pre-commit-config.yaml` and, because the licence header hook lists files itself, the `exempt`
  lines of `.license-headers.conf`: change both together (the `exclusion_lists` meta-test compares
  them). The `docs` meta-test skips the same files.
- GObject type names use the prefix `Stress` (`StressApplication`, `StressWindow`), never `Gst`,
  which belongs to GStreamer.
- The lint set lives in the root `[workspace.lints]`, with the same set in `meta/Cargo.toml`; every
  member opts in with `[lints] workspace = true` and adds no lint table of its own (the
  `workspace_lints` meta-test checks both). `unsafe_code` is denied in both workspaces. `ramtest`
  (the memory test worker) is the only member that uses `unsafe`, with `#[expect(unsafe_code, reason
  = "...")]` and a safety argument on each item that needs it (the `unsafe_items` meta-test). The
  one exception outside it is `set_locale` in `src/main.rs`, which sets the commands' locale while
  the process has one thread; the meta-test allows that function and nothing else in the
  application. `engine` starts and ends processes through the safe APIs of `rustix`, `nix` and
  `signal-hook` (architecture.md).
- `machine`, `engine` and `ramtest` depend on no GLib or GTK crate; `machine` starts no process
  and writes nothing (but the temporary trees of its `test-util` feature, for tests).
- Nothing blocks the GTK main thread. Engines, sensors and file I/O run in their own processes,
  threads or async tasks; the UI reaches them through channels.
- Engines run as the user, never as root, and their output is untrusted input: only the documented
  signals become a verdict.
- Every user-visible string is translatable from the first commit, and every interactive widget
  has an accessible label.
- Every catalog in `po/` is complete: a change to a string runs `make i18n-update` and translates it
  in every language of `po/LINGUAS`, in the same change. Never run Meson's `cautes-pot` and
  `cautes-update-po`: they extract other messages (`scripts/i18n.sh`).
- The app ID is `com.leinardi.Cautes`; development builds use `com.leinardi.Cautes.Devel` so both
  can be installed side by side.
- Prose in Markdown wraps at 100 columns (markdownlint in `make check`).

## Project skills

Skills live in `.agents/skills/` (symlinked as `.claude/skills`). Load them before the work, not
after review:

- `adversarial-review` — for any review request ("review my diff", "is this ready to merge").
- `promo-video` — to make the promo video again, or change its scenes, captions, length or format.

For Rust and GTK code, also load the user-level `gtk-rs-development` and `rust-best-practices`
skills (and `gtk-rs-review` / `rust-review` when reviewing).

## Quality rules not enforced by tooling

- **Reuse before writing.** Check the workspace for an existing helper before adding one, and
  check GX52 for a component that can be taken over instead of rewritten.
- **Deletion smell.** Removing a user-visible surface (a setting, a test option, a documented
  behaviour) and flipping its test to assert absence needs a line in `docs/**` that retires it; a
  commit message is not enough.
- **Suppressions show their work.** A new `#[expect(...)]` or `# shellcheck disable=` explains
  why the fix does not apply here, not which rule fired; `#[expect]` carries it in
  `reason = "..."`.

## Validation matrix

Run before considering an edit done. `make check` applies to every row.

| You edited | Run |
| --- | --- |
| `**/*.rs`, `clippy.toml`, `rustfmt.toml` | `make verify`, then `make check-stage` |
| a `Cargo.toml`, `Cargo.lock` or `deny.toml` (`meta/` included), `rust-toolchain.toml` | `make verify`, `make rust-deny` (network) |
| `**/*.blp`, `meson.build`, `meson.options`, `src/meson.build`, `data/**`, `po/**` | `make meson-test`, `cargo test --manifest-path meta/Cargo.toml --locked --test translations`, `make check` (blueprint and meson format hooks); `make meson-run` when the change is visible |
| `meson.build`, `data/com.leinardi.Cautes.metainfo.xml.in.in` (the version) | `cargo test --manifest-path meta/Cargo.toml --locked --test version` |
| `build-aux/*.json`, `build-aux/modules/**`, `build-aux/patches/**` | `make flatpak-lint-manifest`, `make flatpak-build` (engine tests, strict), `make smoke-test`, `make flatpak-build-stable` |
| `tests/engine-selftest.sh`, `tests/engine-report.sh`, `tests/meson.build` | `make flatpak-build` (it runs only there) |
| `scripts/smoke-test.sh` | `make smoke-test`; once a release is published, `scripts/smoke-test.sh --stable X.Y.Z` |
| `scripts/demo-check.sh`, `src/demo/**`, `src/application.rs`, `src/window.rs` | `make demo-check` |
| `scripts/demo-capture.sh`, `src/demo/capture/**`, a view or card the manifest shows | `make demo-capture`, twice: the shots byte-identical |
| a translatable string, `po/**`, `scripts/i18n.sh` | `make i18n-update`, then `make meson-test` and `cargo test --manifest-path meta/Cargo.toml --locked --test translations`; `make locale-screenshots LOCALE=<tag>` for a changed translation, and look at the pages it is on |
| `src/demo/capture/manifest/locale.rs`, `src/demo/capture/whole.rs`, `src/demo/cli.rs` | `make locale-screenshots LOCALE=en`, and `make demo-capture` as above |
| `scripts/check-stable-locales.sh`, `scripts/locale-of.sh`, `scripts/private-flatpak.sh` | `make flatpak-build-stable`, `make stable-locale-check` |
| `scripts/harness-check.sh`, `scripts/private-flatpak.sh`, `src/harness.rs`, `src/cli/**`, `engine/src/session.rs` | `make harness-check` |
| `scripts/radix-sweep.sh`, a Mlucas patch, the FFT lengths of `engine/src/plan.rs` | `make radix-sweep RADIX_SWEEP_OPTIONS=--coverage`, and a CI dispatch with `radix-sweep` for aarch64 |
| `scripts/campaign/**`, `engine/src/trial.rs`, `engine/src/supervisor/evidence.rs` | `make campaign-prove`; `make campaign` when the trial or the judgement changes |
| `scripts/check-flatpak-app.sh` | `make flatpak-build-stable` |
| `.mk/checks.mk`, `.mk/verify.mk` | `make help`, and the targets the edit touched |
| `meta/**` | `make verify` |
| `.license-headers.conf` | `pre-commit run check-license-headers --all-files --verbose`, `cargo test --manifest-path meta/Cargo.toml --locked --test exclusion_lists` |
| `scripts/check-engine-tests.sh` | `cargo test --manifest-path meta/Cargo.toml --locked --test engine_tests`, and `make release-dry-run` once pushed |
| `.pre-commit-config.yaml`, `Makefile`, `.mk/**` | `make check`, `cargo test --manifest-path meta/Cargo.toml --locked` (vacuous flags, whole-tree hooks), `make help` |
| `.github/ci-changes.rules`, a new top-level path | `cargo test --manifest-path meta/Cargo.toml --locked --test ci_wiring`; a `none` rule must be for a path `make rust-deny` does not read |
| `.github/**` | `make check` (actionlint, yamllint, prettier), `cargo test --manifest-path meta/Cargo.toml --locked --test vacuous_flags --test ci_gates --test ci_wiring --test toolchain` |
| `.github/workflows/release*.yaml`, `.github/workflows/stable-check.yaml` | the `.github/**` row, `cargo test --manifest-path meta/Cargo.toml --locked --test release_workflows`, and `make release-dry-run` once pushed |
| `build-aux/release.conf`, a `make mk-common-update` | `cargo test --manifest-path meta/Cargo.toml --locked --test release_conf --test version`, `make help`, `make release-bump VERSION=X.Y.Z` on a scratch clone |
| `build-aux/flathub/**` | `make check`; it reaches Flathub with the next release's pull request |
| `data/screenshots/**`, the store shots of `src/demo/capture/manifest.rs`, the metainfo | `make screenshots` (the shots byte-identical on a second run), `cargo test --manifest-path meta/Cargo.toml --locked --test metainfo --test screenshots` |
| `scripts/promo/**` | `make promo-video`, and look at `_promo/contact-sheet.png` |
| `.markdownlint-cli2.yaml`, `.yamllint.yaml`, `.prettierrc.json`, `.prettierignore`, `checkmake.ini`, `.editorconfig` | `make check` |
| `.claude/settings.json` | `make check` (check-json); run its hook once by editing a `.rs` file in Claude Code |
| `scripts/hooks/rustfmt-on-edit.sh` | shellcheck (in `make check`); run it once by editing a `.rs` file in Claude Code |
| `zensical.toml`, `tools/docs/**`, `overrides/**`, `docs/stylesheets/**`, `docs/assets/**`, `.github/workflows/docs.yaml`, a page of `docs/` outside `docs/internal/` | `make docs-build` (the strict site build into the ignored `site/`), and the Markdown row |
| `docs/**/*.md`, other Markdown | `cargo test --manifest-path meta/Cargo.toml --locked --test docs` (the `docs-links` hook); prose wraps at 100 columns (markdownlint in `make check`) |
| `.agents/skills/**` | the Markdown row |

## Pull request reviews

[ai-code-review](https://github.com/leinardi/ai-code-review) reviews every pull request with Claude
(`.github/workflows/ai-review.yaml`, settings in `.ai-code-review.yaml`; the versions on `main`
count). The App `leinardi-ai-review-public` posts the results. It replaces CodeRabbit: do not comment
`@coderabbitai` any more.

- **It starts by itself** when a pull request is opened, marked ready or pushed to. Comment `/review`,
  with nothing else in the comment, to get a review again or after a failed one. Every review uses the
  maintainer's Claude plan, so push finished work, not every small step.
- **One comment is the summary**, edited after each round: the result, the open findings and a prompt
  with all of them. New findings on the diff also get inline comments. Older reviews are hidden.
- **Check each finding against the code.** Fix it, or answer in its conversation why it does not hold:
  the next round reads the answer. Conversations about fixed findings are resolved automatically.
- **The required check `ai-code-review (main)`** is green when nothing blocks the merge, yellow while
  there is no result, and red for blocking findings or a failed review; its text gives the reason.
- **Approvals:** the App approves the maintainer's pull requests when nothing blocks them. It never
  approves those of bots, such as Dependabot, or from forks: they get the comment, the check and,
  where something blocks, a request for changes, and the maintainer decides. A fork's pull request
  needs a `/review` from the maintainer for each commit.
- A push makes the approval outdated, and a pull request has to be up to date with `main`: update it
  once, right before the merge.

## Commit messages

All commits MUST be Conventional Commits 1.0.0 **with a scope**:
`<type>(<scope>)[!]: <description>`, optional blank-line body and footers. Enforced by the
`conventional-pre-commit` `commit-msg` hook (`--force-scope`). Types: `feat`, `fix`, `docs`,
`test`, `refactor`, `perf`, `build`, `ci`, `chore`, `style`, `revert`. Breaking changes use `!`
before `:` or a `BREAKING CHANGE:` footer. Examples: `build(tooling): copy the tooling of GX52`,
`ci(dependabot): group cargo updates`.

From `1.0.0` on, release versions are derived from the commits since the last tag, as in GX52, so
a wrong type ships a wrong version: `feat` is a minor, `fix` a patch, `!` a major, and every other
type bumps nothing. Pick the type by whether the change should ship, not by what kind of change it
is. Milestones land in `main` as merge commits, so every commit counts, not just the pull
request title.
