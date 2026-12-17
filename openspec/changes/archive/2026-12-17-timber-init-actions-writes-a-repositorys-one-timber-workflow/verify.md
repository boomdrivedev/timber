# Verify: timber-init-actions-writes-a-repositorys-one-timber-workflow

Verified on `change/timber-init-actions-writes-a-repositorys-one-timber-workflow`
at `bda9a1a8`, against `bolt/timber-writes-an-actions-workflow-and-drafts-its-release`
at `945965f`, which the branch has taken by its merge `83e67b05`.

## Outcome

The work holds. The checks pass, every task is done, the change
validates strictly, and every requirement and scenario of its four delta
specs is met by the code. The change is archived.

## The checks

`sluice exec bolt/timber-writes-an-actions-workflow-and-drafts-its-release`,
run once with no command, read the bolt at `945965f` and ran the checks
the head touches since `945965f`: `root:format`, `root:lint-cargo-deny`,
`nix:typecheck`, `cli:schema-generated`, and lint and typecheck of
`seams`, `fakes`, `core`, `verify`, `conformance` and `cli`.
**Passed: 16 tasks (12 replayed), exit 0.** The results are recorded
under their keys for `bda9a1a`. sluice named no conflict with the bolt.

## The merge of the bolt

The bolt's head, `945965f`, lands #107 and #108, the GitHub release
target's draft table, and is the merge base of this branch. The merge
`83e67b05` equals `git merge-tree` of `5d0b4a1d` and `945965f` in every
file but the one conflict, in
`crates/timber/src/profiles/target/github_release/mod.rs`. Its
resolution keeps both sides, as task 2.2 says: the target's
`credentials` stands before `current`, and `current` keeps the bolt's
body and its doc comment naming a draft table's highest major version
tag. `github_release/tests.rs` merged clean and holds the bolt's tests
and this change's two `credentials_` tests.

Since `12d2d699`, the head the work was first built to, each file
outside `openspec/` changed by the same lines as the bolt's own change
from `88c6fcd` to `945965f`, and by nothing of this change's. The four
specs under `openspec/specs/` that this change writes are as the bolt
holds them. The bolt changes the spec `github-release-target` alone, so
the archive below conflicts with nothing.

The bolt's table reads `draft` beside `credential` and `assets`.
`credentials` reads the table through the same `Table::read`, so it
answers a draft table's `credential` too. A key the target does not read
is refused in the same words as `desired` refuses it.

## OpenSpec

- `openspec instructions apply --change timber-init-actions-writes-a-repositorys-one-timber-workflow --json`:
  state `all_done`, 11 of 11 tasks done.
- `openspec validate timber-init-actions-writes-a-repositorys-one-timber-workflow --strict`:
  `Change 'timber-init-actions-writes-a-repositorys-one-timber-workflow' is valid`.
- Every delta is ADDED, `actions-workflow` a new capability, so the
  archive drops no scenario of a spec in place.

## Requirements and scenarios

Each scenario was traced to the code that does it and the test that
asserts its THEN. Each scenario below is met.

| Spec | What holds it |
|---|---|
| actions-workflow, one job of one step | `timber-core/src/actions.rs`'s `text` writes `name: timber`, `permissions: {}`, the job `timber` with `contents`, `deployments`, `id-token` and `packages` write, and the one step `boomdrivedev/timber-action@v1` with `drive: ${{ vars.TIMBER_DRIVE }}` and `credentials: ${{ secrets.TIMBER_CREDENTIALS }}`, no `registry`. Tests: `actions_a_policy_of_no_installation_and_no_pattern` (the whole text as its snapshot) and `actions_no_step_but_timbers_action`. |
| actions-workflow, push of the branch and each pattern's branches | `actions` sorts the patterns' branches by prefix and keeps each once; `text` writes the governed branch first, then each `'<prefix>/**'`. Tests: `actions_two_patterns_one_branch_named_twice` (`[main, 'bolt/**', 'release/**']`) and the snapshot's `[main]`. |
| actions-workflow, deletion | `delete:` and the job's `if` only where a pattern is declared, `startsWith(github.event.ref, '<prefix>/')` for each. Tests: `actions_a_patterns_branches_deleted`, `actions_no_pattern_no_deletion`. |
| actions-workflow, the dispatch's six inputs | `drive: {required: true}`, then `component`, the installation's name, `channel`, `after`, `machine`, in order. Test: `actions_the_dispatchs_inputs`. |
| actions-workflow, the machine | `runs-on: ${{ inputs.machine \|\| 'ubuntu-latest' }}`. Test: `actions_the_jobs_runner`. |
| actions-workflow, the installation's secrets | The job's set of secrets named by the dispatch's installation input, with `deployment: false` and nothing else. Test: `actions_the_jobs_secrets_set`. |
| actions-workflow, one run at a time | The group as the scenario writes it, a deletion in its own branch's group, `cancel-in-progress: false`. Test: `actions_the_jobs_concurrency`. |
| actions-workflow, one secret | The step's `credentials` on every run; the answer's `installations` hold each one applied by `ci = "github-actions"`, by component then name, credentials sorted and once each; the text names none. Tests: `actions_one_installations_credential` (snapshot; `cache-darwin` with `cachix-boomdrive`), `actions_two_installations_each_its_credentials`, `actions_an_installation_a_host_applies`. |
| actions-workflow, two of one name | `one_of_each_name` refuses before any target is asked, naming each and the name. Test: `actions_two_installations_of_one_name`. |
| actions-workflow, the same policy writes the same file | `text` takes the branch and the patterns alone. Tests: `actions_two_heads_of_one_policy`, `actions_credentials_leave_the_file_as_it_is`. |
| command-line, writes from a landed head | `commands/init.rs`: `--branch` (default `main`), `--force`, `--json`; `actions` checks the landing before the policy; the file is written under the checkout's root, its folders made. Tests: `init_actions_no_workflow_yet`, `init_actions_a_head_not_landed` (and core's `actions_a_head_not_landed`, the policy not asked), `init_actions_a_checkouts_policy_is_not_read`. |
| command-line, names each installation's secret | `installation_words` names each installation and each credential its `TIMBER_CREDENTIALS` holds a line for, no value. Test: `init_actions_the_caches_credential_named`. |
| command-line, leaves a file as timber writes it | `reading::read` answers `AsWritten` on equal bytes; the file is left, exit 0. Test: `init_actions_run_again_on_the_same_policy`. |
| command-line, leaves a file that differs unless forced | `Differs` names the first line, what it holds and what timber writes; exit 1, `--force` writes. Tests: `init_actions_a_workflow_kept_by_hand`, `init_actions_a_rewrite_after_the_policy_changes`, `init_actions_a_file_with_a_step_of_its_own`, and `reading`'s five tests. |
| command-line, bound to the landing, the policy and the targets | `For::Init` binds the store unopened, no signer, no credential's file. Test: `init_binds_the_targets_and_no_store_and_no_signer`. The command writes only the workflow. |
| command-line, nothing written on a missing answer | An unreadable or absent answer is printed in the source's words and exits 3 or 4, before any write. Tests: `init_actions_a_target_that_cannot_read_its_settings` (exit 3, `github` and `token`, no `ghp_abc`), `init_actions_a_target_profile_not_bound` (exit 4). |
| command-line, readable by a program | `json_of` prints the core's one form; a file left is a refusal beside which `left` names the path, line, what it holds and what timber writes. Tests: `init_actions_a_written_file_as_json`, `init_actions_a_file_left_as_json` (line 3). |
| policy-file, a pattern names its branches | `profiles/policy/file/mod.rs`: a table whose name ends in `/*` goes to `pattern_of`, never to `in_force` or `held`, read for `branches` alone. Tests: `channel_pattern_for_each_bolt`, `channel_pattern_of_a_component`. |
| policy-file, a pattern is no channel in force | Patterns sorted by name then component, beside `beta` and `stable`. Tests: `channel_pattern_beside_beta_and_stable`, `channel_pattern_none_declared`. |
| policy-file, a pattern outside its form | `pattern_of` and `branch_pattern` refuse no `branches`, `bolt/**`, `bolt`, a list, and a `*` before the `/*`. Snapshots of the five `wrong/` cases, each naming `[channels."alpha/*"]` (or `[channels."al*ha/*"]`) and `branches`. |
| policy-file, branches on a channel that is no pattern | The snapshot of `branches-under-beta.toml` names `[channels.beta]` and `branches`, saying only a channel pattern names branches. |
| seam-contracts, patterns apart | `timber-seams/src/policy.rs`: `PolicyChannels.patterns` under `#[serde(default)]`. Tests: `channel_patterns_are_written_and_read_back`, `channel_patterns_absent_from_an_answer_read_as_none`. |
| seam-contracts, a target's credentials | `Target::credentials` in each implementor: the GitHub release table's `credential`, read by the bolt's `Table::read` with its `draft`, and the Dash0 table's, the Nix cache's for Cachix and none for Attic, an adapter's `credentials` map's values once each in order, the clan push none. Tests: `credentials_are_the_tables_credential`, `credentials_of_a_key_the_target_does_not_read`, `credentials_of_an_attic_cache_are_none`, `credentials_are_the_dashboards_credential`, `credentials_are_the_installations_map_in_order`, `credentials_of_a_clan_push_are_none`. |

The end-to-end program `crates/timber/tests/end_to_end/init_actions.rs`
runs the built binary as task 4.3 names, `actionlint` over each file it
writes. The site's section "The timber workflow" in
`site/src/content/docs/guides/self-hosting.mdx` shows the file as the
core writes it for its policy and says each point task 4.4 names.
`yaml-rust2` is out of the workspace's and the `timber` crate's
dependencies, and `Cargo.lock` keeps 0.11.1 through `config`.

## Notes

- The checks `sluice exec` ran are the gate's static layer; it ran no
  test, and this stage ran none of its own choosing. The tests named
  above are the apply stage's checks, ticked on its runs.
