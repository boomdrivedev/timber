# Verify: timbers-store-records-the-policy-each-landing-declares

Verified on `change/timbers-store-records-the-policy-each-landing-declares`
at `57a38fb7`, cut from `bolt/timber-keeps-each-drives-releases-in-its-store`.

**Verdict: not archived.** The whole checks fail: `check-fast` stops on
`conformance:coverage`, because the publish group's new policy scenarios
cite clause 135, which the conformance register still holds pending.
The change goes back to its code stage.

## The whole checks

Each layer ran once, as the repository's CLAUDE.md names them, each
through `devenv shell -- moon run ':#<layer>'`.

| layer | exit | outcome |
|---|---|---|
| `check-static` | 0 | passes |
| `check-fast` | 1 | fails on `conformance:coverage` |
| `check-tools` | 0 | passes: `cli:tools`, 184 passed, `a_publish_records_the_policy_its_landing_declares` among them |

### check-fast: `conformance:coverage`

```
conformance:coverage | cited and registered 135: `a landing's policy recorded` of publish, `a landing that touched no component` of publish, `a policy that cannot be read` of publish, `a policy the keeper cannot hold` of publish, `a revision not landed records no policy` of publish cites it, so it leaves the register
conformance:coverage | read at boomdrivedev/blueprints fecf4d9

  × Task conformance:coverage failed to run.
  ╰─▶ Process cargo failed: exit code 1
```

`crates/timber-conformance/src/register.rs:41` holds clause 135 pending
(unit "bolt 5 · the driver and the pool run publish": "A check job pushes
what its run left before the landing and a publish takes its outputs from
the store, and no publish reads the store for them yet"). The five policy
scenarios that task 4.2 added to `crates/timber-conformance/src/core/publish.rs`
cite 135, and the coverage check refuses a clause that is both cited and
registered pending.

Clause 135 of the statement (section A.9, The cache) says that a host
pushes the cache entries of the tasks it ran. It says nothing of a
policy or of the keeper. The clauses of the policy are in B.5 (82, 83,
131, 136). The change's own documents cite 135 for the policy's record
in the same way: the design (line 263, "each citing 57, 58, 61, 65, 135
and 136"), the publishing delta ("(65, 135, 136, …)" in "A publish records
the policy its landing declares"), the seam-contracts delta ("(65, 135,
136)" in "The keeper records the policy a landing declares"), and the
conformance-suite delta ("citing 57, 58, 61, 65, 135 and 136" in "The
publish group holds the policy a landing declares"). Taking 135 out of
the register would claim that a publish reads its outputs from the store,
which no scenario holds. The citation is the defect, not the register.

Because moon stops the run at the first failed task, `cli:test`,
`conformance:test`, `cli:lint` and `conformance:lint` were cut short and
gave no outcome. Every other task of the layer that finished passed:
`seams:test` (119 passed), `fakes:test`, `core:test` (593 passed),
`site:build`, `cli:schema-generated`, `root:changes`, `root:specs`
(55 passed), `root:format`, the typechecks and the remaining lints.

## OpenSpec

- `openspec instructions apply --change timbers-store-records-the-policy-each-landing-declares --json`
  answers `state: all_done`: all 19 tasks are ticked.
- `openspec validate timbers-store-records-the-policy-each-landing-declares --strict`
  answers "Change 'timbers-store-records-the-policy-each-landing-declares' is
  valid" and exits 0.
- The three claims of tasks 3.4 and 4.5 are proposed in Boom (`boom show`):
  `timbers-policy-event-is-recorded-under-the-publishs-permission-with-no-envelope`
  (c371d4b822da), `timbers-keeper-holds-a-policy-once-where-its-newest-read-from-its-source-declares-the-same`
  (71e442f4ae6c) and `a-publish-records-its-landings-policy-after-its-root-and-before-its-components`
  (48cddba33560). None is accepted yet. Accepting them is the person's act.

## The specs against the work

Each requirement was read against the code and its tests. Apart from the
citation of 135 above, the work meets them.

| delta | requirement | where the work holds it |
|---|---|---|
| drive-store | one schema with `Declared` | `schema/v1/Declared.schema.json`, closed, every property required; `cli:schema-generated` passes |
| drive-store | each policy is a `Declared` event | `keeper.rs` `declared`, `applied_by_written` (`{ by, name }`); keeper test `applied_by_is_written_as_by_and_name_and_read_back` |
| drive-store | the publish's permission | `Declared` and `Published` both name `timber.publish` in `x-permission` |
| drive-store | a row of `policies` per event | `open.rs` `POLICIES`; `the_tables_write_a_row_for_each_event_by_its_sequence`, `a_store_written_before_the_policies_table_opens_with_it` |
| seam-contracts | the keeper records a policy | `Record::Policy`, `DeclaredPolicy::of`; seams `a_declared_policy_is_made_from_the_policys_answers`; fake `a_policys_record_scripted_unreadable_holds_no_policy_and_a_publish_goes_through` |
| seam-contracts | held once where the newest declares the same | `keeper.rs` compares with the newest row only while `read()` is `Read::Source`; fake compares only while reachable; keeper, fake and conformance tests for each scenario |
| seam-contracts | the keeper answers its policies | `Keeper::policies` in sequence order, absent where none, unreadable where a row cannot be read or the source was never read; `each_repositorys_policies_are_its_own`; fake's never-read check |
| seam-fakes | the fake keeper keeps policies | `LedgerState::policies`, `Recording::Policy`, `LedgerOp::Policies`, `policies_recorded`; the five module tests |
| conformance-suite | the keeper's group holds the records | the four policy scenarios in `seams/ledger.rs`, run over the fake and over `DriveRig` |
| conformance-suite | publish's refusals, channels declared or not | `channels_declared_or_not` compares the components, names each world's channels, asks no chain and no target; `only_publishes_and_policies_recorded` |
| conformance-suite | the publish group holds the policy | the five scenarios in `core/publish.rs`; they fail coverage through their citation of 135 |
| publishing | a publish records the policy | `publish.rs` `policy` runs after `carry::root` and before any component is derived; core tests for each scenario |
| publishing | a policy that cannot be read or held stops no component | `policy` answers apart and records no refusal; `environments_that_cannot_be_read_stop_no_component`, `a_policy_the_keeper_cannot_hold_stops_no_component` |
| publishing | the answer names the policy | `Publish::policy`, serialized as `policy` through `answer_json`; the end-to-end `a_publish_records_the_policy_its_landing_declares` |
| command-line | the exit is the worst of every part | `commands/publish.rs` `exit` chains the policy's answer; `a_policy_that_cannot_be_read_prints_its_words_and_exits_unreadable` |
| command-line | publish prints the policy | `policy at <revision>: <n> environments, <m> channels`, or `policy:` and its answer; `the_text_names_the_policy_before_the_components` |

The publishing scenario "The policy in the answer" (a bound `eu` after
`us`, read as JSON) has no test of its own. It holds through
`a_declared_policy_is_made_from_the_policys_answers`, which makes `eu`
bound to `us` and after `us`, and through the answer's serialization of
the policy as made.

A publish that names a component the policy does not declare records the
policy and is then refused whole, naming no policy. This agrees with
"whatever it then publishes" and with "A publish refused whole SHALL name
no policy".

## What the code stage does

Stop citing clause 135 for the policy's record, and cite instead the
clause of the policy that holds it, if one does. The citation is in the
five scenarios of `crates/timber-conformance/src/core/publish.rs`. It is
also in the publishing, seam-contracts and conformance-suite deltas and in
the design, so amend them with it. Then run `check-fast` again. Keep 135
in the register: no publish reads its outputs from the store yet.
