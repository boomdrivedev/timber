# Verification

The repository's checks pass, OpenSpec's hold, and the work meets each
requirement of the change's specs. Verified at `3227a3d13` against
`bolt/timbers-core-names-no-github-in-its-workflow`, at `84d49ec5f`.

## The checks

`sluice exec bolt/timbers-core-names-no-github-in-its-workflow`, run once:
exit 0, "passed: 22 tasks (18 replayed)", "recorded 4 results under their
keys for 3227a3d". The replayed tasks, each crate's lint and tests among
them, are earlier passes of the same inputs, whose output the run printed.

## OpenSpec

- `openspec instructions apply --json`: 14 of 14 tasks complete, none
  remaining.
- `openspec validate --strict`: "Change
  'timbers-workflow-file-comes-from-its-github-profile' is valid".

## Requirements read against the work

Read in the code and in the tests. Each test named here is among the passes
that the checks printed.

| spec | requirement | what was read | |
|---|---|---|---|
| `actions-workflow` | The GitHub profile alone writes the workflow | `profiles/workflow/github/mod.rs` holds the text, the path, the action, the service's name and each expression; `init.rs`, `check.rs`, `check/release.rs` and `check/workflows.rs` take them from it; `init_actions_and_the_check_read_one_text` | met |
| `actions-workflow` | The core gives the installations and what runs each one | `installations_in_ci` and `InstallationRun` in `timber-core/src/actions.rs`; `installations_in_ci_name_what_runs_each`, which holds that the host's target is asked nothing; `actions_names_no_github`, and a search of the file for `github` finds nothing | met |
| `actions-workflow` | A test holds the workflow's bytes | six whole-text snapshots: none of the parts, a commit, two sign-ins, a release's credential, a key's credential, and `actions_every_part_at_once` with the pattern; insta fails on any other byte | met |
| `seam-contracts` | One interface per seam | `Target` has the six operations it had and `run_gives_credentials`; its file names no service and no target | met |
| `seam-contracts` | A target says whether what runs an installation gives its credentials | the scenario "who gives the credentials" in `timber-conformance`, over the fake, `github_release`, Dash0 and the fleet push; each answer is made from the target's own code | met |
| `seam-fakes` | The fake target says what a test sets of who gives its credentials | `credentials_given_by`, and the two tests `the_run_gives_credentials_*`, the record of the asks among them | met |
| `github-release-target` | The target says that a GitHub job gives its token | `Adapter::run_gives_credentials`; `who_gives_the_credentials_of_each_adapter`, over timber's own, a repository's own of the name, and each other bound target | met |

The bytes stay the same: the function `text` is identical to the one at
`84d49ec5f`, line for line, and the commit that moves the six snapshots,
`9756f74c8`, renames each with no content changed (`R100`).
`.github/workflows/timber.yml` and `end_to_end/init_actions.rs` have no
difference from `84d49ec5f`.

The policy's reader keeps its own list of the CI services it takes,
`CI_SERVICES` in `timber-verify`, and `place.rs` still says GitHub in two
refusals. The design and the proposal say both, and neither is part of the
workflow.

## Not run here

The binary tier is no part of the checks above. Its `init_actions` tests
rest on the apply stage's run, as task 4.3 is ticked. The live rig of the
GitHub release target reaches GitHub with a person's token, and was not run.
