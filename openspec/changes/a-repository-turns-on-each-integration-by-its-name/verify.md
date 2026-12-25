# Verify

Read at `51a13d41e`, against the bolt
`timber-tells-other-tools-of-its-versions-and-deploys` at `1b17818`. Two
checks fail and one page of the site is wrong, so the change goes back to its
apply stage and is not archived.

## Outcome

| check | outcome |
|---|---|
| `sluice exec bolt/timber-tells-other-tools-of-its-versions-and-deploys`, run once | failed, exit 1: `command:test`, 20 tests, and `core:test`, 1 test; the other tasks passed. `cli:dist-*` and `site:release` run only in the forge, and were left out |
| `openspec validate … --strict` | valid |
| `openspec instructions apply … --json` | 29 of 29 tasks done |
| `openspec archive` | not run |

One more command was run, to confirm the first finding before the checks
ended: `sluice exec main -- moon run command:test-files -- --lib
profiles::target::github_release::gh::`, 0 passed and 20 failed.

## What the apply stage must do

### 1. The tests of `gh.rs` still name `assets`

`crates/timber-command/src/profiles/target/github_release/gh.rs:705` gives
timber's own definition the settings `{ "credential": "FLUME_RELEASES",
"assets": [] }`. The definition reads `files`, so all 20 tests of
`profiles::target::github_release::gh::tests` that use it panic at line 707:

> the table names assets, which the github_release adapter does not read; the
> github_release adapter reads draft, files and credential

Rename the setting there. The `assets` at line 898 is a key of `gh`'s own
answer and stays. Task 1.1's filter, `github_release::tests::`, leaves out
`github_release::gh::tests::`, so the task passed without them.

### 2. A test of the core's reading meets the token that a release is now given

`reading::a_key_with_no_store_is_refused_but_for_a_release_in_a_job`, in
`crates/timber-core/tests/core/reading.rs:421`, expects one refusal and gets
two. The first is new:

> setting credential of github: the fake target reads no setting credential

Its `github` is a release in GitHub Actions whose table names no `credential`,
so `settings_of` now hands the target `credential = "TIMBER_GITHUB_TOKEN"`, as
the design's decision 5 says, and the fake target of the test does not read
that setting. The behaviour is the specified one; the test's target is what
does not follow it. Tasks 3.1 to 3.3 ran only `actions::` and `apply::`.

### 3. The site says that Dash0's credential is GitHub's token

In `site/src/content/docs/guides/integrations/targets.mdx`, the row that says
that `credential` is optional, and is the job's own token by the name
`TIMBER_GITHUB_TOKEN`, was written into the table of "Dash0's dashboards"
(line 1160), beside "a token that may write the dataset". Dash0's target
requires `credential`, and the page says so two lines above the table.
The table of "A GitHub release" (line 1426), which the row was for, still
does not say that `credential` is optional.

Put Dash0's row back as it was, and write the new words in GitHub's table
(task 5.1; `installation-credentials`, "A release in a job that names no
credential takes the job's token by timber's name").

## The requirements

Read against the code and the tests that cover them. But for the three
findings, no requirement was found unmet.

| spec | what holds it |
|---|---|
| `integrations` | `policy/integrations.rs`, its tests `definition_`, `release_` and `off_`, and the cases of `policy/wrong/`; `integration_` in `check.rs` and `command_line.rs`; `release_files_` in the core; `end_to_end/integrations.rs` |
| `policy-file` | `policy/keys.rs` and its tests, `assets_as_files` and the tests `assets_` |
| `adapter-definitions` | `adapter/definition.rs`, the cases `a-release` and `a-release-beside-an-apply`, and `a_setting_that_fills_no_placeholder_may_bear_the_name_of_one` |
| `github-release-target` | `github_release.toml`, `github_release/mod.rs` and its tests, which pass; the runs of `gh` themselves are unproven until finding 1 is mended |
| `installation-credentials`, `actions-workflow` | `settings_of` in `actions.rs`, used by the three places that build an installation; the tests `release_token_` |
| `seam-contracts` | `github_release.rs` and the target's conformance group, where `files` is not required |

The binary tier, `end_to_end`, is in no named check and was not run here: its
tests were read, not run.
