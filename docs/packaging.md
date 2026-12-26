# Packaging for distributions

Cautes is released on [Flathub](https://flathub.org/apps/com.leinardi.Cautes), and the maintainer
does not make packages for distributions. This page is for those who do: what a complete package
installs, how each part is built, and where a native install differs from the Flatpak. The Flatpak
manifests in `build-aux/` are the reference for everything here; when this page and a manifest
disagree, the manifest is right, and an issue is welcome.

## What a package installs

| Path | Built from |
| --- | --- |
| `bin/cautes` | Cautes, with Meson |
| `libexec/cautes-ramtest`, the memory test worker | Cautes, with Meson |
| `libexec/cautes-engine-guard`, which every engine runs under | Cautes, with Meson |
| `libexec/mlucas-sse2`, `mlucas-avx2`, `mlucas-avx512` (x86-64), `libexec/mlucas-asimd` (aarch64) | Mlucas, patched |
| `libexec/opendcdiag` (x86-64 only) | OpenDCDiag |
| The desktop file, metainfo, GSettings schema, icons and translations under `share/` | Cautes, with Meson |

`libexec` stands for Meson's `libexecdir`. Cautes compiles that directory in and looks there for
the guard and every engine, by these exact names. A private directory such as
`--libexecdir=lib/cautes` works, as long as all of these programs go into it.

Cautes runs without the processor engines: a test whose engine is missing is shown as unavailable,
with the reason, and `cautes report` records which engines it found. Without Mlucas and OpenDCDiag
only the memory test is left, so please ship them; if they are packaged separately, make Cautes
depend on them.

## Cautes

Build dependencies:

- Rust and Cargo, at least the `rust-version` of `Cargo.toml`: Cargo refuses an older compiler.
- Meson 1.1 or newer and `blueprint-compiler` 0.16 or newer.
- The development files of GLib 2.88, GTK 4.22 and libadwaita 1.9 (GNOME 50), with
  `glib-compile-resources` and `glib-compile-schemas`.
- gettext, `desktop-file-validate` (desktop-file-utils) and `appstreamcli` (appstream): `meson
  setup` stops without the two validators, which `meson test` uses.

```bash
meson setup _build --prefix=/usr
meson compile -C _build
meson test -C _build
meson install -C _build
```

Keep the default `profile`: it builds the release binaries with the application ID
`com.leinardi.Cautes`. The `development` profile builds the Devel application in debug mode.

**Crates offline.** Every Cargo command runs with `--locked`, and Meson sets `CARGO_HOME` to
`_build/cargo-home`, so crates fetched into the usual `~/.cargo` are not seen. Vendor them and
point Cargo to them in that directory, which Meson does not clear:

```bash
cargo vendor --locked "$PWD/vendor"
mkdir -p _build/cargo-home
cat >_build/cargo-home/config.toml <<EOF
[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "$PWD/vendor"
EOF
```

A `.cargo/config.toml` at the root of the source tree works too when the build directory is inside
it, which is what the Flatpak manifests do with `build-aux/cargo-sources.json`.

**Tests.** `meson test` runs `cargo test` of the application, `engine`, `machine` and
`ramtest`, and validates the desktop file, the metainfo and the schema. `-Dcargo_tests=false`
leaves out the Cargo part. Leave `engine_selftest` off: it runs the engines from the installed
`libexecdir`, which only the Flatpak build has filled at that point.

## Mlucas

- **Source**: [Mlucas](https://github.com/primesearch/Mlucas) at the commit of
  `build-aux/modules/mlucas.json`. The About dialog and every run's record name that commit
  (`MLUCAS_COMMIT` in `src/words/kinds.rs`), so build the same one. A Mlucas that a distribution
  already packages is an older release without the patches below, and does not work with Cautes.
- **Patches**: the three of `build-aux/patches/mlucas/`, in order. They give Mlucas an exit status
  that tells a failed self-test, `-loop` and `-report`, and Cautes relies on all three. They are
  offered upstream in [issue 408](https://github.com/primesearch/Mlucas/issues/408) and stay until
  the pinned commit has them.
- **Build**: `bash makemake.sh <mode> no_gmp` once per mode, which leaves the program in
  `obj_<mode>/Mlucas`; install it as `libexec/mlucas-<mode>`. The modes are `sse2`, `avx2` and
  `avx512` on x86-64 and `asimd` on aarch64. Build them all: Cautes chooses one at run time from the
  CPU flags in `/proc/cpuinfo`. With an explicit mode `makemake.sh` does not use
  `-march=native`, so the build machine does not leak into the programs.
- **Compiler flags**: the Flatpak passes none of its own (`cflags-override`) and builds with the
  flags `makemake.sh` chooses, `-O3` among them. That is the build that is tested.
- **Libraries**: only `libc` and `libm`.
- **Licence**: GPL-2.0-or-later. A few files are under terms that go with it: `getRealTime.c`
  (CC-BY-3.0), `rng_isaac.*` (public domain) and `threadpool.*` (BSD-3-Clause and GPL).

## OpenDCDiag

- **Source**: [OpenDCDiag](https://github.com/opendcdiag/opendcdiag) at the commit of
  `build-aux/modules/opendcdiag.json` (`OPENDCDIAG_COMMIT` in `src/words/kinds.rs`), unpatched.
  x86-64 only.
- **Build**: Meson with `--buildtype=release -Dselftests=false`; install the `opendcdiag` program
  into Cautes's `libexecdir` (the Flatpak passes `--bindir=libexec`). `-Dselftests=false` leaves
  out the tests of its own framework that fail on purpose.
- **Build dependencies**: the Boost headers (1.90.0 in the Flatpak) and Eigen 3.4, which OpenDCDiag
  finds with pkg-config, so Eigen has to be installed with its `eigen3.pc`.
- **Compiler flags**: do not build it with `_FORTIFY_SOURCE=3`, which the default flags of several
  distributions set. OpenDCDiag replaces `malloc` with a wrapper that clears
  `malloc_usable_size()` bytes of every block, and level 3 checks against that size: the program
  aborts before `main` with `*** buffer overflow detected ***`, `--version` included. Level 2,
  which its build sets itself, works. The Flatpak passes no flags of its own here either.
- **Processor**: its build targets Haswell (`-march=haswell`), so the program needs AVX2, FMA and
  BMI2; Cautes does not offer it on older processors. Keep that target.
- **Libraries**: `libstdc++`, `libgcc_s`, zlib and zstd.

## Native and Flatpak

A native Cautes behaves as the Flatpak does, with these differences:

- **Running in the background**: the Background portal decides only for sandboxed applications, so
  a native Cautes hides its window without asking. The tray icon needs a StatusNotifierItem host, as
  in the Flatpak.
- **Suspend and idle** are inhibited through the Inhibit portal, and through
  `org.freedesktop.login1` and `org.freedesktop.ScreenSaver` where there is no portal.
- **One test at a time** holds within one installation: a native Cautes and the Flatpak do not see
  each other's runs, so both can run a test at the same time.
