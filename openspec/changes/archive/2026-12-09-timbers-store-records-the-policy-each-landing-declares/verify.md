# Verify: timbers-store-records-the-policy-each-landing-declares

Verified on `change/timbers-store-records-the-policy-each-landing-declares`
at `586467e8`, cut from `bolt/timber-keeps-each-drives-releases-in-its-store`.

**Verdict: the work holds, and the change is archived.** Each layer of
the whole checks passes, every task is done, the change validates
strictly, and the work meets each requirement and scenario of its six
deltas.

## The whole checks

Each layer ran once, as the repository's CLAUDE.md names them, each
through `devenv shell -- moon run ':#<layer>'`, on the branch as it
stood with a clean tree.

| layer | exit | outcome |
|---|---|---|
| `check-static` | 0 | passes: 17 tasks, the format, lints and typechecks of every project, `cli:schema-generated` among them |
| `check-fast` | 0 | passes: 46 tasks; `seams:test` 119, `fakes:test` 8, `core:test` 24 and 593, `conformance:test` 37 and 38, `cli:test` 949 and 54, `root:specs` 55, each with none failed; `conformance:coverage`, `site:build`, `root:changes` and `root:format` pass |
| `check-tools` | 0 | passes: `cli:tools`, 184 passed, `one_host::a_publish_records_the_policy_its_landing_declares` among them; the 14 `live::` tests are skipped by the task, as the binary tier does |

`conformance:coverage` reads the statement at `boomdrivedev/blueprints
fecf4d9`. The publish group's policy scenarios cite 57, 58, 61, 65, 131
and 136 (`crates/timber-conformance/src/core/publish.rs`, `POLICY_CITES`).
Clause 131 is the policy seam's `channels`, which the policy's record
holds beside 136's environments, and no unit holds it pending. Clause 135,
of the cache, stays pending in the register (`register.rs:41`) and no
scenario of this change cites it, nor does any document of the change.

## OpenSpec

- `openspec instructions apply --change timbers-store-records-the-policy-each-landing-declares --json`
  answers `state: all_done`: all 19 tasks are ticked, 4.7 among them.
- `openspec validate timbers-store-records-the-policy-each-landing-declares --strict`
  answers "Change 'timbers-store-records-the-policy-each-landing-declares' is
  valid" and exits 0.
- The three claims of tasks 3.4 and 4.5 are proposed in Boom (`boom show`):
  `timbers-policy-event-is-recorded-under-the-publishs-permission-with-no-envelope`
  (c371d4b822da), `timbers-keeper-holds-a-policy-once-where-its-newest-read-from-its-source-declares-the-same`
  (71e442f4ae6c) and `a-publish-records-its-landings-policy-after-its-root-and-before-its-components`
  (48cddba33560). No version of any is accepted yet. Accepting them is
  the person's act.

## The specs against the work

| delta | requirement | where the work holds it |
|---|---|---|
| drive-store | one schema with `Declared` | `schema/v1/Declared.schema.json`, closed, every property required; `cli:schema-generated` passes |
| drive-store | each policy is a `Declared` event | `keeper.rs` `declared`, `applied_by` written `{ by, name }` or null; keeper test `applied_by_is_written_as_by_and_name_and_read_back` |
| drive-store | the publish's permission | `Declared` names `timber.publish` in `x-permission`, as `Published` does |
| drive-store | a row of `policies` per event | `open.rs` `POLICIES`; `the_tables_write_a_row_for_each_event_by_its_sequence`, `a_store_written_before_the_policies_table_opens_with_it` |
| seam-contracts | the keeper records a policy | `Record::Policy`, `DeclaredPolicy::of`; seams `a_declared_policy_is_made_from_the_policys_answers`; a record the store cannot take answers unreadable with its words |
| seam-contracts | held once where the newest declares the same | `keeper.rs` compares with the newest row only while `read()` answers from the source; the fake compares only while reachable; keeper, fake and conformance tests for each of the four scenarios |
| seam-contracts | the keeper answers its policies | `Keeper::policies` in sequence order, absent where none, unreadable where a row cannot be read or the source was never read; `each_repositorys_policies_are_its_own`; the fake's never-read check |
| seam-fakes | the fake keeper keeps policies | `LedgerState::policies`, `Recording::Policy`, `LedgerOp::Policies`, `policies_recorded`; the five module tests, `a_policys_record_scripted_unreadable_holds_no_policy_and_a_publish_goes_through` among them |
| conformance-suite | the keeper's group holds the records | the four policy scenarios in `seams/ledger.rs`, run over the fake and over `DriveRig` |
| conformance-suite | publish's refusals, channels declared or not | `channels_declared_or_not` compares the components, names each world's channels, asks no chain and no target; `only_publishes_and_policies_recorded` |
| conformance-suite | the publish group holds the policy | the five scenarios in `core/publish.rs`, citing 57, 58, 61, 65, 131 and 136; `conformance:coverage` passes |
| publishing | a publish records the policy | `publish.rs` `policy` runs after `carry::root` and before any component is derived; the core tests for each of the five scenarios |
| publishing | a policy that cannot be read or held stops no component | `policy` answers apart and records no refusal; `environments_that_cannot_be_read_stop_no_component`, `a_policy_the_keeper_cannot_hold_stops_no_component` |
| publishing | the answer names the policy | `Publish::policy`, serialized as `policy` through `answer_json`; the end-to-end `a_publish_records_the_policy_its_landing_declares` |
| command-line | the exit is the worst of every part | `commands/publish.rs` `exit` chains the policy's answer; `a_policy_that_cannot_be_read_prints_its_words_and_exits_unreadable` |
| command-line | publish prints the policy | `policy at <revision>: <n> environments, <m> channels`, or `policy:` and its answer; `the_text_names_the_policy_before_the_components` |

The publishing scenario "The policy in the answer" (`eu` bound to `us`
and after `us`, read as JSON) has no test of its own. It holds through
`a_declared_policy_is_made_from_the_policys_answers`, which makes `eu`
bound to `us` and after `us`, and through the answer's serialization of
the policy as made, which the end-to-end test reads as JSON.

A publish that names a component the policy does not declare records the
policy and is then refused whole, naming no policy. This agrees with
"whatever it then publishes" and with "A publish refused whole SHALL name
no policy".

## What waits

- The person accepts the claims of tasks 3.4 and 4.5 in Boom.
- boomdrive-cloud pins timber's version 1 with `Declared` and reads a
  repository's newest policy event, in its units
  `the-cloud-keeps-each-drives-timber-store` and
  `the-cloud-starts-a-deploy-through-the-repositorys-binding`.
- `every-publish-signs-a-link-to-its-landing` signs the `Declared` event too.
