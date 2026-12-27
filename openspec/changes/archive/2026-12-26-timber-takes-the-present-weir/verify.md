# Verify report

Read at `3e91272bf`, which holds `bolt/timber-next`. **The checks pass and
the work meets the change.**

## The checks

`sluice exec bolt/timber-next`, run once on `3e91272bf`: exit 0, 26 tasks
passed and recorded for the head. Among them are `core:test` (761 tests),
`command:test` (1,530 of the library and 64 of its other program),
`conformance:test`, `verify:test`, `verify:module`, `nix:typecheck`,
`nix:test`, `root:lint-cargo-deny`, `site:build` and `cli:test`.

The run holds no end-to-end test of `timber-command`: those are in
`command:tools`, which no gate asks for, and this stage did not run them.
Task 5.5 is ticked for them, and names three that fail on the bolt too.

## OpenSpec

- `openspec instructions apply --change timber-takes-the-present-weir
  --json`: 20 of 20 tasks complete, state `all_done`.
- `openspec validate timber-takes-the-present-weir --strict`: valid.

## The specs against the work

"Read" means held by the code as read, with no test of that exact scenario.

| requirement | held by |
|---|---|
| Four commands hold the store for each act alone | `Client::ask` lets go after each act, answered or failed; `bind_in` turns it on for the four. `a_command_lets_its_store_go_and_takes_a_way_again_at_its_next_act`, `a_file_with_no_drive_store_keeps_the_chain_in_the_drives_store_and_reaches_no_remote` with a second reader beside each of the four, `a_recorded_move_refused_as_not_after_the_head_answers_naming_it_and_the_refusal_is_recorded`, `a_jobs_command_lets_nothing_go` |
| A recorded refusal holds no path of the computer | `recorded_words` cleans the source's profile and the words in every store. `a_refusal_of_the_act_policy_reads_back` holds the store with no sync; the synced store takes the same function, and the whole words on the terminal are read |
| A publish's record names its layout's folder | `PATHS` names `v1.Published /store` only where the store has no sync. `a_version_in_a_layout_named_with_a_tilde_is_found_from_another_folder`, an end-to-end test, not run here |
| A read of an event leaves out what its version lacks | `gate_outside_version_3_is_refused` |
| The serving process leads timber's stores | the way to the store is as it was, taken again at each act; the client's and the serving process's tests |
| Each refused act is a Refused event | one `v3.Refused` for each refusal, its text cleaned; the drive store's tests |

No older revision of weir, LiveStore or sluice is left in `Cargo.toml`,
`Cargo.lock` or `nix/`.

`v2.ApplyStarted` has no field named to weir. Only the cloud writes that
event, and weir checks an event at a host's commit, so nothing is refused
for it.
