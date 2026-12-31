# Contributing

Bug reports, test reports from your machines, translations and pull requests are welcome. Cautes is
maintained in spare time, so reviews happen on a best-effort basis.

Cautes is written in Rust with GTK 4 and libadwaita; from `1.0.0` it replaces the legacy `0.7.x`
Python application, which the `0.7.x` tags keep.
What is being built, and in which order, is in [docs/architecture.md](docs/architecture.md) and
[docs/internal/roadmap.md](docs/internal/roadmap.md).

## Opening issues

Use the issue templates: a bug report, a feature request or a question. For a bug, give the Cautes
version, how it was installed (Flathub stable, Flathub beta or a source build), the machine (CPU,
memory, motherboard and firmware, and any overclocking), the test and engine involved, and the
terminal output with `RUST_LOG=debug`.

A test that fails on an overclocked or undervolted machine is usually Cautes doing its job: say so in
the report only if you believe the machine is stable and Cautes is wrong.

Security issues go through private reporting, not a public issue: see [SECURITY.md](SECURITY.md).

## Prerequisites

- Linux with GTK 4 and libadwaita at the versions GNOME 50 ships (GTK 4.22, libadwaita 1.9), Meson,
  gettext, `blueprint-compiler` and the two validators `meson setup` refuses to run without
  (`desktop-file-validate`, `appstreamcli`). On Ubuntu 26.04:

  ```bash
  sudo apt install libgtk-4-dev libadwaita-1-dev blueprint-compiler meson gettext \
      desktop-file-utils appstream
  ```

- Rust through `rustup`: `rust-toolchain.toml` pins the release and its components. For
  `make machine-capture` (the static capture tool of the `machine` crate) also
  `rustup target add x86_64-unknown-linux-musl`.
- [`pre-commit`](https://pre-commit.com/): install the hooks once with `make pre-commit-install`
  (it installs both the `pre-commit` and the `commit-msg` hook).
- `make`, `git` and `curl` (the Makefile fetches its shared fragments on first run), and Node.js
  for the prettier hook.
- [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) for the dependency checks
  (`cargo install --locked cargo-deny`).
- For the Flatpak builds: `flatpak` with the `org.flatpak.Builder` Flatpak from Flathub; for
  `make cargo-sources` also `uv`; for `make smoke-test` and
  `make locale-screenshots` also `weston` (`sudo apt install weston`).

## Building and running

The development build has the app ID `com.leinardi.Cautes.Devel` and keeps its own settings; as a
Flatpak it installs next to the stable application.

```bash
make meson-setup     # once: meson setup _build -Dprofile=development
make meson-compile   # build with Meson
make meson-run       # run uninstalled, with the compiled resources and schema
make flatpak-install # build the Devel Flatpak with the engines, without its tests, and install it
flatpak run com.leinardi.Cautes.Devel
```

The Devel Flatpak build runs `meson test` inside the SDK: the desktop, metainfo and schema checks
and two short tests of the bundled engines on the first CPU of the build's affinity mask, but
not the rest of `cargo test`, which `make verify` runs on the host and CI in its `sdk-checks`
job; `make smoke-test` launches the bundle on a headless weston and quits it.

`make help` lists every target. The workspace is described in
[docs/architecture.md](docs/architecture.md).

## Checks

```bash
make verify       # build, rustfmt check, clippy -D warnings, tests, rustdoc, meson test
make rust-deny    # cargo-deny: advisories, licences, bans, sources (network required)
make check        # the full pre-commit suite, the authoritative local gate
make check-stage  # the same on the staged files only
make help         # every target with its one-line description
```

The table in [AGENTS.md](AGENTS.md#validation-matrix) says which extra checks a change to a given
file needs.

A few rules the tools do not enforce:

- Nothing blocks the GTK main thread: engines, sensors and file I/O run in their own processes,
  threads or async tasks.
- Engines run as the user, never as root, and only the documented signals of an engine (a failed
  line, the exit status, a signal, silence) become a verdict.
- Every user-visible string is translatable, and every interactive widget has an accessible label.
- Every Rust and shell source carries the GPL-3.0-or-later header with the year of its first
  commit (the `check-license-headers` hook checks it).

## Branches and pull requests

Open pull requests against `main`. Name branches
`<type>/<short-description>` (`fix/sensor-scaling`); milestone branches are named after the
milestone (`m0/project-setup`). Keep a pull request to one logical change, and make sure CI passes.

Pull requests are merged with merge commits, so every commit lands as it is: each commit needs a
correct message, not just the pull request.

An automatic reviewer comments on pull requests. On one from a fork, a maintainer starts it. If one
of its findings is wrong, say why in its conversation.

## Commit messages

All commits follow [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/)
with a scope: `<type>(<scope>)[!]: <description>`, lower case and imperative. The `commit-msg`
hook enforces it.

```text
build(tooling): copy the tooling of GX52
fix(sensors): skip a hwmon file that cannot be read
docs(roadmap): record the result of M0
```

Types: `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `chore`, `style`,
`revert`. Mark a breaking change with `!` before the colon or a `BREAKING CHANGE:` footer.

From `1.0.0` on, the release version is derived from these types: any `feat` makes the next
release a minor, any `fix` a patch, `!` a major, and the other types bump nothing. Pick the type by
whether the change should ship.

## Translations

Every translatable source is listed in `po/POTFILES.in` (a meta-test checks the list is complete).
After changing a string, refresh the template `po/cautes.pot` and merge it into the catalogs:

```bash
make i18n-update   # writes po/cautes.pot and po/*.po
make i18n-check    # part of make meson-test
```

Do not use Meson's own `cautes-pot` and `cautes-update-po` targets: with the gettext of the GNOME SDK
they can drop messages from the Rust sources (`scripts/i18n.sh` says why).

Every catalog is complete: a change that adds or edits a string translates it in every language of
`po/LINGUAS`, and the checks refuse a missing, empty or fuzzy message
(`meta/tests/translations.rs`). If you do not speak them all, say so in the pull request and the
maintainer fills in the rest. Corrections to a translation are welcome on their own.

To add a language:

1. Add its code to `po/LINGUAS` and to `SHIPPED` in `meta/tests/translations.rs`, and create
   `po/<code>.po` with `msginit`, or by copying the template. A language whose locale is not its
   code twice, such as Swedish (`sv_SE`), also goes into `scripts/locale-of.sh`.
2. Add its row to `EXPECTED_FORMS` in `meta/tests/translations.rs`, unless it has one: which plural
   form some numbers take.
3. Translate. Keep every `{placeholder}`, one mnemonic `_` where the English has one, and in English
   the options of the command line, the names of the engines and what the notes for translators say.
   A verdict, a warning or a limit promises exactly what the English does: a test that passed never
   shows that a machine is stable.
4. Look at the result: `make locale-screenshots LOCALE=<code>` captures every page and what the
   commands print into `_locale-screenshots/<code>/`
   ([release.md](docs/internal/release.md#pages-in-one-language)).

## Reused code

A file adapted from another project of the same author under another licence keeps a provenance
line below the license header (`Adapted from <repo>/<path> at <commit>, originally
<MIT|Apache-2.0>-licensed, ...`). Keep it when changing the file.
