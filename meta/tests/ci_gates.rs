// Copyright 2026 Roberto Leinardi.
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.
//
// Adapted from swarm-device-access/meta/tests/ci_gates.rs at 4cd31c4, originally
// Apache-2.0-licensed, Copyright (c) 2026 Roberto Leinardi

//! Every CI gate is required: each job of ci.yaml that is a gate rather than an annotation is
//! needed by `ci-result`, the one required check, and `pre-commit-all` skips only the hooks that
//! needed jobs run instead. The job that stands in for the cargo-test hook tests every member of the
//! application's workspace, on every architecture that ships.

use std::collections::{BTreeMap, BTreeSet};

use meta::repo;
use serde_yaml_ng::Value;

const CI_WORKFLOW: &str = ".github/workflows/ci.yaml";
const RESULT_JOB: &str = "ci-result";
const PRE_COMMIT_JOB: &str = "pre-commit-all";
const SDK_JOB: &str = "sdk-checks";
const META_JOB: &str = "meta";
const DENY_JOB: &str = "deny";
const FLATPAK_JOB: &str = "flatpak";
/// The runners of the architectures Cautes ships for, x86-64 and aarch64: sdk-checks runs on both.
const SHIPPED_RUNNERS: [&str; 2] = ["ubuntu-26.04", "ubuntu-26.04-arm"];

/// For each hook `pre-commit-all` may skip, the ci.yaml jobs that run it instead. A skip is only
/// safe when every one of those jobs exists and `ci-result` needs it.
///
/// cargo-test runs `cargo test --workspace` locally; cautes needs GTK 4 and libadwaita, which only the
/// GNOME SDK has, so sdk-checks, which runs in the SDK with its target directory cached, names the
/// packages (`cargo_test_job_covers_the_workspace` checks that they are every member). The
/// meta-tests, a workspace of their own, need the meta job's tools on the bare runner.
const SKIPPED_HOOK_RUNNERS: &[(&str, &[&str])] = &[
    ("cargo-clippy", &[SDK_JOB]),
    ("cargo-clippy-meta", &[META_JOB]),
    ("cargo-test", &[SDK_JOB]),
    ("cargo-test-meta", &[META_JOB]),
    ("cargo-deny", &[DENY_JOB]),
    ("cargo-deny-meta", &[DENY_JOB]),
    ("blueprint-format", &[SDK_JOB]),
    ("meson-format", &[SDK_JOB]),
    ("flatpak-builder-lint", &["flatpak"]),
];

/// For each hook `pre-commit-all` skips, the job that runs it instead and what that job must run:
/// a fragment of one of its `run` lines. Each is the hook's own command (.pre-commit-config.yaml), or
/// the make target that runs it, so a job that drops the line no longer stands in for the hook.
/// cargo-test is checked by `cargo_test_job_covers_the_workspace` instead.
const SKIPPED_HOOK_COMMANDS: &[(&str, &str, &str)] = &[
    (
        "cargo-clippy",
        SDK_JOB,
        "cargo clippy --workspace --all-targets --all-features --locked -- -D warnings",
    ),
    (
        "cargo-clippy-meta",
        META_JOB,
        "cargo clippy --manifest-path meta/Cargo.toml --workspace --all-targets --all-features --locked -- -D warnings",
    ),
    (
        "cargo-test-meta",
        META_JOB,
        "cargo test --manifest-path meta/Cargo.toml --workspace --locked",
    ),
    ("cargo-deny", DENY_JOB, "make rust-deny"),
    ("cargo-deny-meta", DENY_JOB, "make rust-deny"),
    ("blueprint-format", SDK_JOB, "blueprint-compiler format "),
    ("meson-format", SDK_JOB, "meson format --check-diff "),
    (
        "flatpak-builder-lint",
        FLATPAK_JOB,
        "make flatpak-lint-manifest",
    ),
];

/// The condition of a job that runs only when the workflow is started by hand, to make something
/// (the aarch64 capture of the machine crate) rather than to judge a change: it never runs on a
/// pull request or a push, so `ci-result` does not need it. Only this exact condition counts.
const DISPATCH_ONLY: &str = "github.event_name == 'workflow_dispatch'";

/// The jobs that only post review comments on a pull request; `ci-result` does not need them,
/// because `pre-commit-all` runs the same hooks on every file.
const ANNOTATE_ONLY_JOBS: [&str; 5] = [
    "actionlint",
    "pre-commit-hooks",
    "markdownlint",
    "shellcheck",
    "yamllint",
];

/// One job of the workflow: the jobs it needs, the `SKIP` value of each of its steps, the shell
/// its steps run and the runners of its matrix.
#[derive(Debug, Default)]
struct Job {
    needs: Vec<String>,
    /// Its `if`, when it is a string.
    condition: Option<String>,
    skips: Vec<String>,
    runs: Vec<String>,
    /// The `runner` of each entry of its matrix, when it runs on `matrix.runner`.
    runners: BTreeSet<String>,
}

/// The part of ci.yaml these checks read, by job name.
fn parse_ci(content: &str) -> BTreeMap<String, Job> {
    let document: Value = serde_yaml_ng::from_str(content)
        .unwrap_or_else(|error| panic!("parse the CI workflow: {error}"));
    let Some(jobs) = document.get("jobs").and_then(Value::as_mapping) else {
        return BTreeMap::new();
    };
    jobs.iter()
        .filter_map(|(name, job)| {
            let needs = match job.get("needs") {
                Some(Value::String(need)) => vec![need.clone()],
                Some(Value::Sequence(needs)) => needs
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect(),
                Some(
                    Value::Null
                    | Value::Bool(_)
                    | Value::Number(_)
                    | Value::Mapping(_)
                    | Value::Tagged(_),
                )
                | None => Vec::new(),
            };
            let steps: &[Value] = job
                .get("steps")
                .and_then(Value::as_sequence)
                .map_or(&[], Vec::as_slice);
            let skips = steps
                .iter()
                .filter_map(|step| step.get("env")?.get("SKIP")?.as_str())
                .map(str::to_owned)
                .collect();
            let runs = steps
                .iter()
                .filter_map(|step| step.get("run")?.as_str())
                .map(str::to_owned)
                .collect();
            let runners = (job.get("runs-on").and_then(Value::as_str)
                == Some("${{ matrix.runner }}"))
            .then(|| job["strategy"]["matrix"]["include"].as_sequence())
            .flatten()
            .into_iter()
            .flatten()
            .filter_map(|entry| entry["runner"].as_str())
            .map(str::to_owned)
            .collect();
            let condition = job.get("if").and_then(Value::as_str).map(str::to_owned);
            Some((
                name.as_str()?.to_owned(),
                Job {
                    needs,
                    condition,
                    skips,
                    runs,
                    runners,
                },
            ))
        })
        .collect()
}

/// Every gate job `ci-result` does not need: every job but the annotations and the dispatch-only
/// ones.
fn ci_result_problems(jobs: &BTreeMap<String, Job>) -> Vec<String> {
    let Some(result) = jobs.get(RESULT_JOB) else {
        return vec![format!("the CI workflow has no {RESULT_JOB} job")];
    };
    jobs.iter()
        .filter(|(name, job)| {
            *name != RESULT_JOB
                && !ANNOTATE_ONLY_JOBS.contains(&name.as_str())
                && job.condition.as_deref() != Some(DISPATCH_ONLY)
        })
        .map(|(name, _)| name)
        .filter(|name| !result.needs.contains(name))
        .map(|name| format!("{RESULT_JOB} does not need the {name} job"))
        .collect()
}

/// Every hook `pre-commit-all` skips that is not a hook of `hooks` (the pre-commit
/// configuration), or is not run by jobs `ci-result` needs.
fn skip_problems(jobs: &BTreeMap<String, Job>, hooks: &str) -> Vec<String> {
    let Some(job) = jobs.get(PRE_COMMIT_JOB) else {
        return vec![format!("the CI workflow has no {PRE_COMMIT_JOB} job")];
    };
    let needed: &[String] = jobs
        .get(RESULT_JOB)
        .map_or(&[], |result| result.needs.as_slice());
    let mut problems = Vec::new();
    for hook in job.skips.iter().flat_map(|skip| skip.split(',')) {
        let hook = hook.trim();
        if hook.is_empty() {
            continue;
        }
        if !hooks.contains(&format!("- id: {hook}\n")) {
            problems.push(format!("{PRE_COMMIT_JOB} skips {hook}, which is no hook"));
            continue;
        }
        let Some((_, runners)) = SKIPPED_HOOK_RUNNERS
            .iter()
            .find(|(skipped, _)| *skipped == hook)
        else {
            problems.push(format!(
                "{PRE_COMMIT_JOB} skips {hook}, which no dedicated job is recorded to run"
            ));
            continue;
        };
        for runner in *runners {
            if !jobs.contains_key(*runner) {
                problems.push(format!(
                    "{PRE_COMMIT_JOB} skips {hook}, to be run by the {runner} job, which does \
                     not exist"
                ));
            } else if !needed.iter().any(|need| need == runner) {
                problems.push(format!(
                    "{PRE_COMMIT_JOB} skips {hook}, run by the {runner} job, which {RESULT_JOB} \
                     does not need"
                ));
            }
        }
    }
    problems
}

/// Every skipped hook whose job does not run the hook's command (`SKIPPED_HOOK_COMMANDS`).
fn command_problems(jobs: &BTreeMap<String, Job>) -> Vec<String> {
    let skipped: Vec<&str> = jobs
        .get(PRE_COMMIT_JOB)
        .map_or_else(Default::default, |job| {
            job.skips
                .iter()
                .flat_map(|skip| skip.split(','))
                .map(str::trim)
                .collect()
        });
    SKIPPED_HOOK_COMMANDS
        .iter()
        .filter(|(hook, _, _)| skipped.contains(hook))
        .filter(|(_, runner, command)| {
            !jobs.get(*runner).is_some_and(|job| {
                job.runs
                    .iter()
                    .flat_map(|run| run.lines())
                    .any(|line| line.contains(command))
            })
        })
        .map(|(hook, runner, command)| {
            format!("{PRE_COMMIT_JOB} skips {hook}, but the {runner} job does not run {command:?}")
        })
        .collect()
}

/// The packages the `cargo test` commands of `job` name with `-p`.
fn tested_packages(job: &Job) -> BTreeSet<String> {
    let mut packages = BTreeSet::new();
    for line in job.runs.iter().flat_map(|run| run.lines()) {
        let words: Vec<&str> = line.split_whitespace().collect();
        if !words.windows(2).any(|pair| pair == ["cargo", "test"]) {
            continue;
        }
        for pair in words.windows(2) {
            if pair[0] == "-p" || pair[0] == "--package" {
                packages.insert(pair[1].to_owned());
            }
        }
    }
    packages
}

/// What is wrong with the `cargo test` of sdk-checks: with `-p`, it tests exactly `members`.
fn cargo_test_problems(jobs: &BTreeMap<String, Job>, members: &BTreeSet<String>) -> Vec<String> {
    let Some(job) = jobs.get(SDK_JOB) else {
        return vec![format!("the CI workflow has no {SDK_JOB} job")];
    };
    let tested = tested_packages(job);
    if tested.is_empty() {
        return vec![format!("the {SDK_JOB} job runs no cargo test -p <package>")];
    }
    let mut problems = Vec::new();
    for missing in members.difference(&tested) {
        problems.push(format!(
            "no CI job runs the tests of the workspace member {missing}"
        ));
    }
    for unknown in tested.difference(members) {
        problems.push(format!("CI tests {unknown}, which is no workspace member"));
    }
    problems
}

/// Each runner of `SHIPPED_RUNNERS` that sdk-checks, which tests the packages that ship, does not
/// run on.
fn architecture_problems(jobs: &BTreeMap<String, Job>) -> Vec<String> {
    let Some(job) = jobs.get(SDK_JOB) else {
        return vec![format!("the CI workflow has no {SDK_JOB} job")];
    };
    SHIPPED_RUNNERS
        .iter()
        .filter(|runner| !job.runners.contains(**runner))
        .map(|runner| format!("the {SDK_JOB} job does not run on {runner}"))
        .collect()
}

/// The package names of the members of the application's workspace.
fn workspace_packages() -> BTreeSet<String> {
    let parse = |relative: &str| -> toml::Table {
        repo::read(relative)
            .parse()
            .unwrap_or_else(|error| panic!("parse {relative}: {error}"))
    };
    let root = parse("Cargo.toml");
    let members = root
        .get("workspace")
        .and_then(|workspace| workspace.get("members"))
        .and_then(toml::Value::as_array)
        .unwrap_or_else(|| panic!("the root Cargo.toml lists no workspace members"));
    members
        .iter()
        .map(|member| {
            let member = member
                .as_str()
                .unwrap_or_else(|| panic!("member {member} is not a path"));
            let manifest = parse(&format!("{member}/Cargo.toml"));
            manifest
                .get("package")
                .and_then(|package| package.get("name"))
                .and_then(toml::Value::as_str)
                .unwrap_or_else(|| panic!("{member}/Cargo.toml names no package"))
                .to_owned()
        })
        .collect()
}

/// Every job of ci.yaml that is a gate rather than an annotation is needed by `ci-result`, so a
/// new gate cannot fail without failing the pull request.
#[test]
fn ci_gates_are_required() {
    let problems = ci_result_problems(&parse_ci(&repo::read(CI_WORKFLOW)));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// `pre-commit-all` runs every hook on every file except the ones in its `SKIP` list, and each of
/// those must be run by jobs `ci-result` needs.
#[test]
fn pre_commit_all_skips_only_hooks_run_elsewhere() {
    let jobs = parse_ci(&repo::read(CI_WORKFLOW));
    assert!(
        jobs.get(PRE_COMMIT_JOB)
            .is_some_and(|job| !job.skips.is_empty()),
        "{PRE_COMMIT_JOB} skips nothing; the check would pass on nothing"
    );
    let problems = skip_problems(&jobs, &repo::read(".pre-commit-config.yaml"));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Each job that stands in for a skipped hook runs that hook's command, so dropping the command
/// from the job cannot leave the hook unrun.
#[test]
fn skipped_hooks_run_their_commands() {
    let jobs = parse_ci(&repo::read(CI_WORKFLOW));
    let problems = command_problems(&jobs);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    let skipped = jobs
        .get(PRE_COMMIT_JOB)
        .map_or_else(Default::default, |job| job.skips.join(","));
    for hook in skipped
        .split(',')
        .map(str::trim)
        .filter(|hook| *hook != "cargo-test")
    {
        assert!(
            SKIPPED_HOOK_COMMANDS
                .iter()
                .any(|(skipped, _, _)| *skipped == hook),
            "{PRE_COMMIT_JOB} skips {hook}, whose command is not recorded"
        );
    }
}

/// The negative control of the commands: each command removed from the workflow is a problem
/// naming every hook it stands in for.
#[test]
fn skipped_hook_command_rules() {
    let workflow = repo::read(CI_WORKFLOW);
    for (_, _, command) in SKIPPED_HOOK_COMMANDS {
        let broken = workflow.replace(command, "echo dropped");
        assert_ne!(broken, workflow, "the workflow has no {command:?}");
        let problems = command_problems(&parse_ci(&broken));
        let hooks: Vec<&str> = SKIPPED_HOOK_COMMANDS
            .iter()
            .filter(|(_, _, other)| other == command)
            .map(|(hook, _, _)| *hook)
            .collect();
        assert!(
            problems.len() == hooks.len()
                && hooks
                    .iter()
                    .zip(&problems)
                    .all(|(hook, problem)| problem.contains(&format!("skips {hook},"))),
            "{hooks:?}: {problems:#?}"
        );
    }
}

/// The job that stands in for the cargo-test hook tests every workspace member, so a new member
/// cannot fall out of CI.
#[test]
fn cargo_test_job_covers_the_workspace() {
    let members = workspace_packages();
    assert!(
        members.len() >= 3,
        "the workspace members were not read: {members:?}"
    );
    let problems = cargo_test_problems(&parse_ci(&repo::read(CI_WORKFLOW)), &members);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The packages that ship are tested on every architecture that ships; without the aarch64 entry of
/// the matrix, or without the matrix, the check fails.
#[test]
fn shipped_packages_are_tested_on_every_architecture() {
    let workflow = repo::read(CI_WORKFLOW);
    let problems = architecture_problems(&parse_ci(&workflow));
    assert!(problems.is_empty(), "{}", problems.join("\n"));

    let broken = workflow.replace("runner: ubuntu-26.04-arm", "runner: ubuntu-26.04");
    let problems = architecture_problems(&parse_ci(&broken));
    assert!(
        problems.len() == 1 && problems[0].contains("ubuntu-26.04-arm"),
        "{problems:#?}"
    );
    let problems = architecture_problems(&parse_ci(
        "jobs:\n  sdk-checks:\n    runs-on: ubuntu-26.04\n    steps: []\n",
    ));
    assert_eq!(problems.len(), SHIPPED_RUNNERS.len(), "{problems:#?}");
}

/// The negative control of the three checks above.
#[test]
fn ci_structure_rules() {
    let jobs = parse_ci(
        "jobs:
  pre-commit-all:
    steps:
      - env:
          SKIP: cargo-test-meta,cargo-clippy,unknown-hook,meson-format
  sdk-checks:
    steps:
      - run: cargo clippy --workspace -- -D warnings
  flatpak:
    steps:
      - uses: flatpak/flatpak-github-actions/flatpak-builder@0123456789abcdef0123456789abcdef01234567
        with:
          run-tests: true
  meta:
    steps:
      - run: cargo test --manifest-path meta/Cargo.toml --workspace --locked
  test:
    steps: []
  markdownlint:
    steps: []
  capture:
    if: github.event_name == 'workflow_dispatch'
    steps: []
  sneaky:
    if: github.event_name == 'workflow_dispatch' || true
    steps: []
  ci-result:
    needs: [pre-commit-all, sdk-checks, flatpak, test]
",
    );
    let hooks = "      - id: cargo-test-meta\n      - id: cargo-clippy\n      - id: meson-format\n";

    // meta and sneaky are gates ci-result does not need; markdownlint only annotates, and capture
    // runs only when started by hand.
    let problems = ci_result_problems(&jobs);
    assert!(
        problems.len() == 2 && problems[0].contains("meta") && problems[1].contains("sneaky"),
        "want two problems naming meta and sneaky, got {problems:?}"
    );

    // cargo-test-meta is run by meta, which ci-result does not need; cargo-clippy and
    // meson-format by sdk-checks, which it does; unknown-hook is not a hook at all.
    let problems = skip_problems(&jobs, hooks);
    assert_eq!(problems.len(), 2, "{problems:#?}");
    assert!(
        problems[0].contains("cargo-test-meta") && problems[0].contains("the meta job"),
        "{problems:#?}"
    );

    // A flatpak-builder-lint skip with no flatpak job at all.
    let problems = skip_problems(
        &parse_ci(
            "jobs:\n  pre-commit-all:\n    steps:\n      - env:\n          SKIP: \
             flatpak-builder-lint\n  ci-result:\n    needs: [pre-commit-all]\n",
        ),
        "      - id: flatpak-builder-lint\n",
    );
    assert!(
        problems.len() == 1 && problems[0].contains("does not exist"),
        "{problems:#?}"
    );

    let problems = skip_problems(&parse_ci("jobs:\n  ci-result:\n    needs: []\n"), hooks);
    assert_eq!(
        problems.len(),
        1,
        "a workflow without pre-commit-all: {problems:?}"
    );
    let problems = ci_result_problems(&parse_ci("jobs:\n  test:\n    steps: []\n"));
    assert_eq!(
        problems.len(),
        1,
        "a workflow without ci-result: {problems:?}"
    );
}

/// The negative control of the cargo-test job: a member it leaves out, a package that is no member,
/// a job that runs no `cargo test -p` and a missing job are each refused.
#[test]
fn cargo_test_rules() {
    let ci = |command: &str| {
        parse_ci(&format!(
            "jobs:\n  sdk-checks:\n    steps:\n      - run: |\n          {command}\n"
        ))
    };
    let command =
        "GSETTINGS_BACKEND=memory cargo test --locked -p cautes -p engine -p machine -p ramtest";
    let members: BTreeSet<String> = ["engine", "cautes", "machine", "ramtest"]
        .map(str::to_owned)
        .into();
    assert_eq!(
        cargo_test_problems(&ci(command), &members),
        Vec::<String>::new()
    );
    for (jobs, needle) in [
        (ci(&command.replace(" -p ramtest", "")), "ramtest"),
        (ci(&format!("{command} -p ghost")), "ghost"),
        (
            ci("cargo build --locked"),
            "the sdk-checks job runs no cargo test",
        ),
        (
            parse_ci("jobs:\n  meta:\n    steps: []\n"),
            "has no sdk-checks job",
        ),
    ] {
        let problems = cargo_test_problems(&jobs, &members);
        assert!(
            problems.len() == 1 && problems[0].contains(needle),
            "{needle}: {problems:#?}"
        );
    }
}

/// Rustdoc warnings must fail the local verify target and CI, for each workspace: the sdk-checks job
/// runs `make rust-doc-app` in the GNOME SDK, and the meta job `make rust-doc-meta`.
fn rustdoc_gate_present(fragment: &str, workflow: &str) -> bool {
    const DOC: &str = "RUSTDOCFLAGS=\"$(RUSTDOCFLAGS) -D warnings\" $(CARGO) doc";
    const SCOPE: &str = "--workspace --all-features --no-deps --locked";
    let has = |rule: &str| fragment.contains(&format!("\n{rule}\n"));
    let verify = fragment.lines().any(|line| {
        line.starts_with("verify-rust:")
            && line.split_whitespace().any(|target| target == "rust-doc")
    });
    let recipes =
        has("rust-doc: rust-doc-app rust-doc-meta ## Check Rust documentation, warnings as errors")
            && has(&format!("rust-doc-app:\n\t{DOC} {SCOPE}"))
            && has(&format!(
                "rust-doc-meta:\n\t{DOC} --manifest-path $(META_MANIFEST) {SCOPE}"
            ));
    let jobs = parse_ci(workflow);
    let runs = |job: &str, command: &str| {
        jobs.get(job).is_some_and(|job| {
            job.runs
                .iter()
                .flat_map(|run| run.lines())
                .any(|line| line.trim() == command)
        })
    };
    verify && recipes && runs(SDK_JOB, "make rust-doc-app") && runs(META_JOB, "make rust-doc-meta")
}

#[test]
fn rust_documentation_is_a_required_gate() {
    assert!(rustdoc_gate_present(
        &repo::read(".mk/rust.mk"),
        &repo::read(CI_WORKFLOW),
    ));
}

/// Negative controls: a gate absent from verify or CI, or one allowing warnings, must fail.
#[test]
fn weakened_rustdoc_gates_are_refused() {
    let fragment = repo::read(".mk/rust.mk");
    let workflow = repo::read(CI_WORKFLOW);
    for (from, to) in [
        ("rust-test rust-doc", "rust-test"),
        (
            " -D warnings\" $(CARGO) doc --workspace",
            "\" $(CARGO) doc --workspace",
        ),
        (
            " -D warnings\" $(CARGO) doc --manifest",
            "\" $(CARGO) doc --manifest",
        ),
        (
            "rust-doc: rust-doc-app rust-doc-meta",
            "rust-doc: rust-doc-app",
        ),
    ] {
        let broken = fragment.replace(from, to);
        assert_ne!(broken, fragment, "{from:?} is gone");
        assert!(!rustdoc_gate_present(&broken, &workflow), "{from:?}");
    }
    for command in ["make rust-doc-app\n", "make rust-doc-meta\n"] {
        let without = workflow.replace(command, "echo missing documentation gate\n");
        assert_ne!(without, workflow, "the workflow runs no {command:?} line");
        assert!(!rustdoc_gate_present(&fragment, &without), "{command:?}");
    }
}
