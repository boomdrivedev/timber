# Verification

The repository's checks and OpenSpec's pass, and the work meets the
requirements of the change's specs. The second reading found no fault to
mend. Verified at `4294b4d78`, the change with
`bolt/timber-tells-other-tools-of-its-versions-and-deploys` at `d26a10285`
merged in, without a conflict. The reader did not write the change.

## The checks

`sluice exec bolt/timber-tells-other-tools-of-its-versions-and-deploys`, run
once with no command after it: exit 0, "passed: 27 tasks", "recorded 27
results under their keys for 4294b4d". No test failed, so none was run
again. It left out the three `cli:dist-*` archives and `site:release`, which
run only in the forge.

No test asks a real Jira site. What only a person can try is in `design.md`,
and was not tried.

## OpenSpec

- `openspec instructions apply --json`: 45 of 45 tasks complete, `all_done`.
- `openspec validate --strict`: "Change 'timber-ships-jiras-two-adapters' is
  valid".

## The reading for faults

The whole code of the change was read, and its tests by their names and
their passes.

| fault looked for | what the code does |
|---|---|
| loses or repeats work | The target reads all before it writes and writes only what differs. The marker's `applying` makes the next apply finish one that was cut off, and a version whose answer was lost is known by timber's line. A deployment is named by its move, and a state keeps its number for each try. |
| stops something for good | Each request ends in 30 seconds, and each state in its minute. No tool changes an apply's answer. Commits that cannot be read stop only `jira_version`, as its spec says. A refusal names what to mend. |
| lets a failed check through | The version is judged before its issues are read and before a tool is told. `succeeded` and `inactive` come only after this apply's report is recorded. |
| leaks a key or a client's words | A key goes to the hosts that it was made for, and no redirect is followed. Each word of an answer goes through `Sent`, which holds each side, the base64 form and the token. A failure sent to Jira is timber's own line. A wrong `site` or credential is named without its value. |

## Requirements read against the work

Each test named here passed in the run above. A name that ends in `_` stands
for each test that begins so.

| spec | code | tests |
|---|---|---|
| `version-issues` | `timber-core/src/issues.rs`, `timber-seams/src/issue.rs` | `text_`, `issue_key_`, `issues_are_`, `issues_of_` |
| `jira-version-target`: table and credential | `jira_version/table.rs`, `project.rs` | `the_three_keys_are_read`, `each_wrong_table_answers_as_its_snapshot`, `scoped_` |
| `jira-version-target`: no answer shows a credential | `profiles/sent.rs`, `profiles/jira/mod.rs` | `credential_`, `release_that_is_refused_with_the_key_shows_neither_side_of_it`, `release_answer_that_repeats_the_key_` |
| `jira-version-target`: released, not sent, passed over | `jira_version/mod.rs` | `release_`, `issues_that_`, `issues_of_` |
| `jira-version-target`: back, marks, second run, record | `jira_version/mod.rs`, `marks.rs` | `back_`, `marker_`, `again_` |
| `jira-version-target`: target group | `jira_version/tests.rs` | `the_target_group_passes_over_the_stand_in_holding_a_marker` |
| `jira-deployments` | `profiles/tools/jira/mod.rs` | `deployment_`, `left_out_`, `twice_`, `unknown_`, `key_`, `inactive_is_sent_nowhere_and_said_nowhere` |
| `integrations` | `policy/integrations.rs`, `integrations.toml`, `site.rs`, `tell.rs` | `jira_`, `site_`, `definition_that_tells_with_settings_is_timbers_own_alone` |
| `deploy-telling` | `timber-core/src/telling.rs`, `apply.rs`, `profiles/tools/program.rs` | `tells_inactive_`, `program_issues_`, `program_inactive_` |
| `installation-apply`, `seam-contracts` | `timber-core/src/apply.rs`, `timber-seams` | `issues_of_the_versions_commits_reach_the_target_and_each_tool`, `tells_number_`, `tools_told_`, `running_note_`, `inactive_is_written_with_the_version_before` |
| `seam-fakes`, `command-line` | `timber-fakes/src/target.rs`, `commands/apply.rs` | `the_fake_targets_note_is_in_the_reports_of_its_installation_alone`, `note_is_` |
| `conformance-suite` | `timber-conformance/src/core/apply.rs` | `the_core_applies_over_the_fakes` |
| `host-bindings` | `profiles/target/mod.rs` | the lists of bound targets in `bindings/tests.rs` |

`jira_holds_the_version_and_its_deploy_and_follows_the_channel_back` runs
both adapters over one stand-in: a release, a deploy, a second run and a move
back.

## Left as it is

`sluice exec main` names 17 files of the bolt that would conflict with
`main` at `c9a6996`, `timber-core/src/apply.rs` and
`timber-seams/src/target.rs` among them. `main` is not merged here: a fix
takes it into the whole bolt.
