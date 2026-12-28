# Verify

Read at `b43b77641`, against the bolt
`timber-tells-other-tools-of-its-versions-and-deploys` at `1b17818`. The checks
pass and the work holds, so the change is archived.

## Outcome

| check | outcome |
|---|---|
| `sluice exec bolt/timber-tells-other-tools-of-its-versions-and-deploys` | passed: 46 tasks, 29 of them replayed; `command:test`, `core:test` and `site:build` ran anew |
| `openspec validate … --strict` | valid |
| `openspec instructions apply … --json` | 32 of 32 tasks done |

The checks were started twice and ran once: the first start was in the
change's folder, where sluice opened no repository, exited 3 and ran no
check. `cli:dist-*` and `site:release` run only in the forge, and were left
out.

## The requirements

Read against the code and the tests that cover them. No requirement or
scenario was found unmet.

| spec | what holds it |
|---|---|
| `integrations` | `policy/integrations.rs` in `timber-verify`, its tests `definition_`, `release_` and `off_`, and the cases of `policy/wrong/`; `integration_` in `check.rs` and `command_line.rs`; `release_files_` in the core; `end_to_end/integrations.rs` |
| `policy-file` | `policy/keys.rs` and its tests, `assets_as_files` and the tests `assets_` |
| `adapter-definitions` | `adapter/definition.rs`, its cases of `release` in `adapter/wrong/definitions/`, and `a_setting_that_fills_no_placeholder_may_bear_the_name_of_one` |
| `github-release-target` | `github_release.toml`, `github_release/mod.rs` and its tests, and the tests of `gh.rs`, which hand the definition `files` |
| `installation-credentials`, `actions-workflow` | `settings_of` in `actions.rs`, used by the three places that build an installation; the tests `release_token_` |
| `seam-contracts` | `github_release/mod.rs` and the target's conformance group, where `files` is not required |

The site and the skill say what the code does: `credential` is optional in
GitHub's table where `github-actions` runs the release, and required in
Dash0's.

The binary tier, `end_to_end`, and the live release that a person runs by
hand are in no named check. Their tests were read here, not run.
