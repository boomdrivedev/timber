# Verification

Verified at `833a3659a`, against
`bolt/timber-moves-a-channel-only-after-the-checks-it-requires` at
`d4f55cf`. The checks pass, OpenSpec holds the change complete and valid,
and the work meets each requirement of its specs.

## Checks

`sluice exec bolt/timber-moves-a-channel-only-after-the-checks-it-requires`,
run once with no command after it, exits 0: `passed: 31 tasks (26
replayed)`, `recorded 5 results under their keys for 833a365`.

sluice left out four tasks that run only in the pool `forge`:
`cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`,
`cli:dist-aarch64-darwin` and `site:release`.

The binary tier, `check-tools`, is not among the checks that the
repository names here, so this stage did not run it. The tests there that
the change touches (`landing_branch`, `landing_sluice` and
`publish_no_outputs`) were read, and rest on the runs that tasks 2.3 and
9.1 record.

## OpenSpec

- `openspec instructions apply --change timber-asks-for-each-check-that-a-version-lacks --json`:
  state `all_done`, 27 of 27 tasks complete.
- `openspec validate timber-asks-for-each-check-that-a-version-lacks --strict`:
  the change is valid.

## Requirements

Each was read against the code and the tests named.

| spec | how the work meets it | tests |
|---|---|---|
| `version-qualification` | `qualify` in `crates/timber-core/src/qualify.rs` judges by status' own `newest_for` and `standings`, makes one ask for the missing checks, and asks for none after a failure with `--due`; `commands/qualify.rs` prints it | `core/qualify.rs`: `a_named_version_*`, `what_is_due_*`, `only_qualify_asks_the_landing_for_a_check`; `timber_qualify_prints_*` |
| `version-checks` | `qualify_command` in `crates/timber-seams/src/standing.rs` gives the command to a refusal and to status; no `timber test` is left in `crates/`, `site/` or `plugins/` | `a_refusal_for_checks_names_each_and_the_command`, `promote_names_each_check_missing_and_the_command` |
| `channel-status` | `ChannelChecks::ask`; `counted_at_head` counts a move's results only past `move_counts` and `check::placed`, which verify and `check::head` call too, and asks no version's store | `a_missing_checks_command_*`, `a_channels_checks_*`, `status_prints_each_required_check_and_carries_it_in_its_json` |
| `policy-file` | `check_times_of` in `crates/timber-verify/src/policy/mod.rs` judges both keys by `weir-cadence` and jiff's bundled zones, then drops them | `a_channels_check_schedule_*`, eleven files of `policy/wrong/` with their snapshots, `timber_check_reads_a_check_schedule` |
| `seam-contracts` | `Landing::ask_checks`, `AsksAnswered` and `Why::NotAsked` with its four reasons | `every_ask_not_taken_reads_back_from_its_json` and the round trips |
| `sluice-landing` | `profiles/landing/sluice/asks.rs` runs `sluice check` once and tells a refusal from a failure by its document | `sluice_check_*`, over sluice's example documents |
| `branch-landing` | the plain branch refuses as `no_act`, with git not run | `a_plain_branch_refuses_an_ask_naming_each_check` |
| `seam-fakes` | the fake landing's scripted states and refusal | `asks_are_answered_as_scripted` |
| `conformance-suite` | the scenario "checks asked for at a revision" | the landing's group over the fake; over both landings in the binary tier |
| `host-bindings` | `For::Qualify` binds as status does, its landing wrapped by `InJob` in a CI job | `timber_qualify_binds_*` |

## Findings

None that the change has to answer.
