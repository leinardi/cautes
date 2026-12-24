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

//! The release workflows hold together (docs/internal/release.md): the bump and the merge agree on the
//! version command and the allowed files, which are the four files of the version and the paths that
//! start the publish run; every reusable workflow of gh-reusable-workflows is pinned to one commit; the
//! publish jobs run in their order, each only after the one before; the dry run gates, checks and
//! collects the bumped tree; no release workflow reaches a secret or an environment, as the Flathub pull
//! request is opened with the maintainer's own login; and the dispatch takes the inputs
//! scripts/release.sh gives it. The stable check installs what Flathub publishes on stable, and CI's
//! dispatch, which version-bump-pr runs on the bump branch, needs no input. What the shared workflows
//! do themselves, their own tests check. Every rule has a negative control.

use meta::{document, edited, parse, repo};
use repo_meta::bump_release::{BumpRelease, JobRule, ReleaseAssets};
use repo_meta::yaml::{Value, scalar_text};
use repo_meta::{Problem, report};

const RELEASE: &str = ".github/workflows/release.yaml";
const PUBLISH: &str = ".github/workflows/release-publish.yaml";

const VERSION_COMMAND: (&str, &str) = ("version_command", "make -s release-version");
const ALLOWED_FILES: (&str, &str) = (
    "allowed_files",
    "Cargo.toml Cargo.lock meson.build data/com.leinardi.Cautes.metainfo.xml.in.in",
);
const CI_WORKFLOW: (&str, &str) = ("ci_workflow", "ci.yaml");
const IMAGE: (&str, &str) = (
    "container_image",
    "ghcr.io/flathub-infra/flatpak-github-actions:gnome-51",
);
/// The release rust-toolchain.toml pins: toolchain.rs compares them.
const TOOLCHAIN: (&str, &str) = ("rust_toolchain", "1.100.1");
/// The engine self-test and the report test, registered and strict; cargo test is CI's.
const CONFIG_OPTS: (&str, &str) = (
    "config_opts",
    "-Dengine_selftest=true\n-Dcargo_tests=false\n",
);
const TEST_ARGS: (&str, &str) = ("test_args", "--env=CAUTES_ENGINE_SELFTEST_STRICT=1");
/// Reads the log of those tests (`engine_tests.rs`). With it the gate restores no cache: a module taken
/// from one is not tested.
const VERIFY: (&str, &str) = ("verify_command", "scripts/check-engine-tests.sh");
const PATCH: (&str, &str) = ("patch_artifact", "version-bump-pr-patch");

const DRY_RUN: Option<&str> = Some("inputs.dry_run");
const RELEASED: Option<&str> = Some("needs.decide.outputs.release == 'true'");

const GATE: Option<&str> =
    Some("leinardi/gh-reusable-workflows/.github/workflows/flatpak-release-gate.yaml");
const FLATHUB: Option<&str> =
    Some("leinardi/gh-reusable-workflows/.github/workflows/flathub-check.yaml");
const ASSETS: Option<&str> =
    Some("leinardi/gh-reusable-workflows/.github/workflows/flatpak-release-assets.yaml");

/// Every job of the two workflows.
const RULES: &[JobRule<'static>] = &[
    JobRule {
        file: RELEASE,
        job: "policy",
        needs: &[],
        condition: None,
        calls: None,
        with: &[],
    },
    JobRule {
        file: RELEASE,
        job: "bump",
        needs: &["policy"],
        condition: None,
        calls: Some("leinardi/gh-reusable-workflows/.github/workflows/version-bump-pr.yaml"),
        with: &[
            ("version", "${{ inputs.version }}"),
            ("dry_run", "${{ inputs.dry_run }}"),
            VERSION_COMMAND,
            (
                "bump_command",
                "make release-bump VERSION=\"$RELEASE_VERSION\"",
            ),
            ALLOWED_FILES,
            CI_WORKFLOW,
        ],
    },
    JobRule {
        file: RELEASE,
        job: "gate",
        needs: &["bump"],
        condition: DRY_RUN,
        calls: GATE,
        with: &[IMAGE, TOOLCHAIN, CONFIG_OPTS, TEST_ARGS, VERIFY, PATCH],
    },
    JobRule {
        file: RELEASE,
        job: "flathub",
        needs: &["bump"],
        condition: DRY_RUN,
        calls: FLATHUB,
        with: &[
            ("tag", "${{ needs.bump.outputs.tag }}"),
            IMAGE,
            PATCH,
            ("build_payload", "true"),
        ],
    },
    JobRule {
        file: RELEASE,
        job: "assets",
        needs: &["bump", "gate", "flathub"],
        condition: DRY_RUN,
        calls: ASSETS,
        with: &[],
    },
    JobRule {
        file: RELEASE,
        job: "summary",
        needs: &["bump", "gate", "flathub", "assets"],
        condition: Some("always() && inputs.dry_run && needs.bump.result == 'success'"),
        calls: None,
        with: &[],
    },
    JobRule {
        file: PUBLISH,
        job: "decide",
        needs: &[],
        condition: None,
        calls: Some("leinardi/gh-reusable-workflows/.github/workflows/release-on-merge.yaml"),
        with: &[
            VERSION_COMMAND,
            ALLOWED_FILES,
            CI_WORKFLOW,
            ("ci_timeout_minutes", "90"),
        ],
    },
    JobRule {
        file: PUBLISH,
        job: "gate",
        needs: &["decide"],
        condition: RELEASED,
        calls: GATE,
        with: &[IMAGE, TOOLCHAIN, CONFIG_OPTS, TEST_ARGS, VERIFY],
    },
    JobRule {
        file: PUBLISH,
        job: "flathub",
        needs: &["decide"],
        condition: RELEASED,
        calls: FLATHUB,
        // The tag does not exist yet, so only the dry run can build the payload.
        with: &[
            ("tag", "${{ needs.decide.outputs.tag }}"),
            IMAGE,
            ("build_payload", "false"),
        ],
    },
    JobRule {
        file: PUBLISH,
        job: "assets",
        needs: &["decide", "gate", "flathub"],
        condition: RELEASED,
        calls: ASSETS,
        with: &[],
    },
    JobRule {
        file: PUBLISH,
        job: "publish",
        needs: &["decide", "assets"],
        condition: RELEASED,
        calls: Some("leinardi/gh-reusable-workflows/.github/workflows/simple-tag-and-release.yaml"),
        with: &[
            ("version", "${{ needs.decide.outputs.tag }}"),
            (
                "prerelease",
                "${{ startsWith(needs.decide.outputs.tag, 'v0.') }}",
            ),
            ("artifact_name", "release-assets"),
        ],
    },
];

const WIRING: BumpRelease<'static> = BumpRelease {
    release: RELEASE,
    publish: PUBLISH,
    trunk: "main",
    version_files: &[
        "Cargo.toml",
        "Cargo.lock",
        "meson.build",
        "data/com.leinardi.Cautes.metainfo.xml.in.in",
    ],
    rules: RULES,
};

const ATTACHED: ReleaseAssets<'static> = ReleaseAssets {
    file: PUBLISH,
    job: "assets",
    publisher: "publish",
    assets: &[
        "flathub-payload.tar",
        "cautes-aarch64.flatpak",
        "cautes-x86_64.flatpak",
    ],
};

/// The scripts of a job's steps that always run, joined.
fn scripts(workflow: &Value, job: &str) -> String {
    workflow
        .get("jobs")
        .and_then(|jobs| jobs.get(job)?.get("steps")?.as_array())
        .into_iter()
        .flatten()
        .filter(|step| step.get("if").is_none())
        .filter_map(|step| step.get("run")?.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

/// What is wrong with the dispatch: the inputs scripts/release.sh gives, a dry run unless it says
/// otherwise, a real run only from the trunk, the version policy checked first, and a dry run that
/// fails with each of its checks.
fn dispatch_problems(release: &Value) -> Vec<Problem> {
    let at = |message: &str| Problem::at(RELEASE, message);
    let mut problems = Vec::new();
    let inputs = release
        .get("on")
        .and_then(|on| on.get("workflow_dispatch")?.get("inputs")?.as_object());
    let found: Vec<(&str, String, String)> = inputs
        .into_iter()
        .flatten()
        .map(|(name, input)| {
            let of = |key: &str| input.get(key).map_or_default(scalar_text);
            (name.as_str(), of("type"), of("default"))
        })
        .collect();
    for want in [("version", "string", ""), ("dry_run", "boolean", "true")] {
        if !found
            .iter()
            .any(|(name, kind, default)| (*name, kind.as_str(), default.as_str()) == want)
        {
            problems.push(at(&format!("takes no input {want:?}")));
        }
    }
    if found.len() != 2 {
        problems.push(at("takes more, or fewer, inputs than version and dry_run"));
    }
    let policy = scripts(release, "policy");
    if !policy.contains("[ \"$DRY_RUN\" != \"true\" ] && [ \"$REF\" != \"refs/heads/main\" ]") {
        problems.push(at("policy lets a real run off the trunk"));
    }
    if !policy.contains("scripts/release-policy.sh \"$VERSION\"") {
        problems.push(at("policy does not check the version"));
    }
    let summary = scripts(release, "summary");
    for result in ["GATE", "FLATHUB", "ASSETS"] {
        if !summary.contains(&format!("[ \"${result}\" = success ]")) {
            problems.push(at(&format!("summary does not require {result}")));
        }
    }
    problems
}

fn all_problems(release: &Value, publish: &Value) -> Vec<Problem> {
    [
        WIRING.problems(&[(RELEASE, release), (PUBLISH, publish)]),
        ATTACHED.problems(publish),
        dispatch_problems(release),
    ]
    .concat()
}

#[test]
fn the_release_workflows_hold_together() {
    let problems = all_problems(&document(RELEASE), &document(PUBLISH));
    assert!(problems.is_empty(), "{}", report(&problems));
}

/// Alterations of the real workflows, and what their problem must say.
const BREAKS: &[(&str, &str, &str, &str)] = &[
    (
        PUBLISH,
        "      allowed_files: Cargo.toml Cargo.lock",
        "      allowed_files: Cargo.toml",
        "decide allows",
    ),
    (
        PUBLISH,
        "      - meson.build\n",
        "",
        "runs on pushes of the paths",
    ),
    (
        RELEASE,
        "version_command: make -s release-version",
        "version_command: cat VERSION",
        "bump's version_command",
    ),
    (
        RELEASE,
        "      dry_run: ${{ inputs.dry_run }}\n",
        "      dry_run: ${{ inputs.dry_run }}\n      base_branch: other\n",
        "base_branch",
    ),
    (
        PUBLISH,
        "    needs: [decide, assets]\n",
        "    needs: decide\n",
        "publish needs decide",
    ),
    (
        PUBLISH,
        "needs: [decide, gate, flathub]",
        "needs: [decide, gate]",
        "assets needs",
    ),
    (
        PUBLISH,
        "artifact_name: release-assets",
        "artifact_name: cautes-bundles",
        "artifact_name",
    ),
    (
        PUBLISH,
        "prerelease: ${{ startsWith(needs.decide.outputs.tag, 'v0.') }}",
        "prerelease: false",
        "prerelease",
    ),
    (
        RELEASE,
        "      patch_artifact: version-bump-pr-patch\n",
        "",
        "gate's patch_artifact",
    ),
    (
        RELEASE,
        "        -Dengine_selftest=true\n",
        "",
        "gate's config_opts",
    ),
    (
        PUBLISH,
        "        -Dcargo_tests=false\n",
        "        -Dcargo_tests=true\n",
        "gate's config_opts",
    ),
    (
        PUBLISH,
        "      test_args: --env=CAUTES_ENGINE_SELFTEST_STRICT=1\n",
        "",
        "gate's test_args",
    ),
    (
        PUBLISH,
        "      verify_command: scripts/check-engine-tests.sh\n",
        "",
        "gate's verify_command",
    ),
    (
        PUBLISH,
        "      verify_command: scripts/check-engine-tests.sh\n",
        "      verify_command: scripts/check-engine-tests.sh\n      restore_cache: true\n",
        "restore_cache",
    ),
    (
        RELEASE,
        "build_payload: true",
        "build_payload: false",
        "flathub's build_payload",
    ),
    (
        PUBLISH,
        "  publish:\n    needs",
        "  publish:\n    environment: release\n    needs",
        "environment",
    ),
    (
        PUBLISH,
        "  assets:\n    needs",
        "  assets:\n    secrets: inherit\n    needs",
        "secret",
    ),
    (
        RELEASE,
        "        default: true\n",
        "        default: false\n",
        "dry_run",
    ),
    (
        RELEASE,
        "\"$REF\" != \"refs/heads/main\"",
        "\"$REF\" != \"refs/heads/other\"",
        "off the trunk",
    ),
    (
        RELEASE,
        "run: scripts/release-policy.sh \"$VERSION\"",
        "run: echo \"$VERSION\"",
        "does not check the version",
    ),
    (
        RELEASE,
        " && [ \"$ASSETS\" = success ]",
        "",
        "summary does not require ASSETS",
    ),
];

/// The text of the two workflows with one altered, checked.
fn problems_of(file: &str, altered: &str) -> String {
    let document = |name: &str| {
        if name == file {
            parse(name, altered)
        } else {
            document(name)
        }
    };
    report(&all_problems(&document(RELEASE), &document(PUBLISH)))
}

#[test]
fn the_checks_catch_each_break() {
    for (file, from, to, want) in BREAKS {
        let problems = problems_of(file, &edited(&repo().read(file), from, to));
        assert!(
            problems.contains(want),
            "{file}: {from:?} -> {to:?}: {problems}"
        );
    }
}

/// The negative control of the pins, which move: one call at another commit, and one on a branch.
#[test]
fn the_pins_are_one_commit() {
    let publish = repo().read(PUBLISH);
    let call = "flathub-check.yaml@";
    let pin = publish
        .split_once(call)
        .and_then(|(_, rest)| rest.get(..40))
        .expect("the publish run calls flathub-check");
    for (other, want) in [
        ("1".repeat(40), "not at one commit"),
        ("main".to_owned(), "SHA"),
    ] {
        let altered = edited(&publish, &format!("{call}{pin}"), &format!("{call}{other}"));
        let problems = problems_of(PUBLISH, &altered);
        assert!(problems.contains(want), "{other}: {problems}");
    }
}

/// Dispatched by hand once Flathub has published a release.
const STABLE_CHECK: &str = ".github/workflows/stable-check.yaml";
const CI: &str = ".github/workflows/ci.yaml";

/// The dispatch inputs of `workflow`: name, type, whether it is required, and default.
fn dispatch_inputs(workflow: &Value) -> Vec<(String, String, bool, String)> {
    workflow
        .pointer("/on/workflow_dispatch/inputs")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .map(|(name, input)| {
            let of = |key: &str| input.get(key).map_or_default(scalar_text);
            (
                name.clone(),
                of("type"),
                of("required") == "true",
                of("default"),
            )
        })
        .collect()
}

/// What is wrong with the stable check: it takes the version Flathub should publish, required, and
/// gives it to scripts/smoke-test.sh --stable.
fn stable_problems(stable: &Value) -> Vec<Problem> {
    let mut problems = Vec::new();
    if dispatch_inputs(stable) != [("version".into(), "string".into(), true, String::new())] {
        problems.push(Problem::at(STABLE_CHECK, "does not require a version"));
    }
    let installs = stable
        .pointer("/jobs/install/steps")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .any(|step| {
            let of = |path: &str| step.pointer(path).and_then(Value::as_str);
            of("/run") == Some(r#"scripts/smoke-test.sh --stable "$VERSION""#)
                && of("/env/VERSION") == Some("${{ inputs.version }}")
        });
    if !installs {
        problems.push(Problem::at(
            STABLE_CHECK,
            "does not run scripts/smoke-test.sh --stable with the version given",
        ));
    }
    problems
}

#[test]
fn the_stable_check_installs_the_version_given() {
    let content = repo().read(STABLE_CHECK);
    let problems = stable_problems(&parse(STABLE_CHECK, &content));
    assert!(problems.is_empty(), "{}", report(&problems));
    for (from, to) in [
        ("--stable \"$VERSION\"", "--beta \"$VERSION\""),
        ("VERSION: ${{ inputs.version }}", "VERSION: 1.0.0"),
        ("required: true", "required: false"),
    ] {
        let problems = stable_problems(&parse(STABLE_CHECK, &edited(&content, from, to)));
        assert_eq!(problems.len(), 1, "{from:?}: {}", report(&problems));
    }
}

/// The one input of ci.yaml's dispatch: the long sweep of the Mlucas radix sets, off unless asked for.
#[test]
fn the_ci_dispatch_needs_no_input() {
    let sweep = |content: &str| {
        dispatch_inputs(&parse(CI, content))
            == [(
                "radix-sweep".into(),
                "boolean".into(),
                false,
                "false".into(),
            )]
    };
    let content = repo().read(CI);
    assert!(sweep(&content));
    assert!(!sweep(&edited(
        &content,
        "        type: boolean\n        default: false\n",
        "        type: boolean\n        default: true\n",
    )));
}
