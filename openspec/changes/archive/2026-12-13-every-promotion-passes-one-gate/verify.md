# Verify: every-promotion-passes-one-gate

The verify stage read `change/every-promotion-passes-one-gate` at
`04bd8c8a` against `bolt/timber-gates-and-chains-every-promotion` at
`e932f667`, its merge base. The work holds, and the change is archived.

## The repository's checks

`sluice exec bolt/timber-gates-and-chains-every-promotion` ran the checks
for what the branch touched since `e932f66` once, and passed all 16 tasks
in 47s, recorded under their keys for `04bd8c8`:

| project | tasks |
|---|---|
| cli | lint, typecheck, schema-generated |
| conformance | lint, typecheck |
| core | lint, typecheck |
| fakes | lint, typecheck |
| seams | lint, typecheck |
| verify | lint, typecheck |
| nix | typecheck |
| root | format, lint-biome |

## OpenSpec

- `openspec instructions apply --change every-promotion-passes-one-gate --json`
  answers `state: all_done`: the ten tasks, 1.1 to 1.4, 2.1 to 2.5 and
  3.1, are each done.
- `openspec validate every-promotion-passes-one-gate --strict` answers
  `Change 'every-promotion-passes-one-gate' is valid`.

## The requirements against the work

### drive-store

- **A Declared channel names its gate.** `schema/v1/Declared.schema.json`
  gives the channel item `policy`, `require` and `approvers` in the
  gate's words; `keeper.rs`'s `declared()` writes them and `policy_of()`
  reads them back, each claim's kind mapped with no wildcard.
  - *A manual stable and an auto beta*: `keeper::tests::gate_is_written_and_read_back`
    holds the event's JSON and the row of `policies`; the core test
    `publish::a_publish_records_each_channels_gate` holds the verdict
    first and then the review, with `mbr_7Q2`.
  - *A manual channel that names no approver*: `DeclaredPolicy::of`
    maps `Approvers::NoneNamed` to no approvers, held by `edge` in
    `ledger::tests::a_declared_policy_is_made_from_the_policys_answers`,
    and an empty list is left out of the JSON.
  - *The channel a manual installation makes* and *A channel an after
    makes*: the keeper records what the policy seam answers for each
    channel in force; the policy file's tests already hold `prod`'s
    approvers written on its installation and
    `a_channel_an_after_makes_requires_a_report_of_each_installation_in_order`,
    and the unit test holds `eu`'s report of `us` by `deployer` recorded.
  - *The policies table keeps each channel's gate*:
    `gate_is_written_and_read_back` compares the row's `channels` column
    with the event's.
- **A Declared channel's gate may be left out.** None of the three keys
  is in the item's `required`; `gate_left_out_of_an_event_written_before_reads_as_none`
  commits a `v1.Declared` with no gate and reads each channel with none.
  The design rests the change in place on
  `a-released-schema-version-never-changes`: only beta releases carry
  timber's version 1, as drive-store's "Version 1 names what follows a
  channel an installation" says.
- **A Declared channel's gate holds to limits both ends check.**
  `open::tests::gate_outside_version_1_is_refused` refuses `"sometimes"`,
  the kind `"vibe"` and the approver `""` naming `v1.Declared`, and the
  commit holding the empty approver leaves no event;
  `gate_of_every_claim_kind_is_written_and_read_back` passes the check
  with each of the eleven kinds. The generated `DeclaredChannelsItemPolicy`
  and `DeclaredChannelsItemRequireItemKind` have no word outside the
  schema's enums.

### seam-contracts

- **The keeper records each channel's gate with its policy.**
  `PolicyChannel` carries `policy`, `require` and `approvers`, each left
  out of its JSON where none and defaulted on read;
  `each_record_and_answer_round_trips_through_json` holds *A declared
  policy's JSON* and *A channel recorded with no gate*; the keeper group's
  "a policy's gates recorded and read back" holds the first scenario over
  the fake keeper and timber's store.
- **A policy that changes a channel's gate is another policy.**
  `declares_the_same` compares channels whole, gates among them.
  `gate_made_auto_by_a_later_landing_writes_the_policy_again`,
  `gate_with_an_approver_added_writes_the_policy_again`,
  `gate_recorded_after_a_policy_from_before_writes_the_policy_again` and
  `gate_kept_by_a_later_landing_writes_nothing` hold its four scenarios,
  and `two_policies_of_two_revisions_declare_the_same` holds the same at
  the seam.

### publishing

- **A publish hands the keeper each channel's gate.** `publish.rs`'s
  `policy()` reads the acceptance, an absent one requiring no claim, and
  each channel's policy at the landed revision.
  `a_publish_records_each_channels_gate` and
  `a_publish_with_no_acceptance_records_beta_requiring_nothing` hold its
  scenarios.
- **A channel's policy that cannot be read stops no component.** An
  unreadable acceptance or channel policy, or an absent channel policy,
  is the publish's policy answer and records nothing;
  `a_declared_policy_answers_a_channels_policy_that_cannot_be_read` and
  the publish group's "a gate's policy that cannot be read" hold it, the
  version published.

### conformance-suite

- **The keeper's group holds each channel's gate.**
  `crates/timber-conformance/src/seams/ledger.rs` adds "a policy's gates
  recorded and read back", citing 60, 61 and 63, and "a gate changed by a
  later landing", citing 61 and 63, run over the fake keeper and over
  `timber_local`.
- **The publish group holds each channel's gate.**
  `crates/timber-conformance/src/core/publish.rs` adds "a landing's gates
  recorded" and "a gate's policy that cannot be read", citing 61, 65 and
  136.

## Boom

`timbers-policy-record-names-each-channels-gate-in-the-gates-words` is
proposed at `33c2ce88689a`, citing
`a-stores-gate-records-use-the-gates-words` and
`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`;
`timbers-store-for-each-drive` has the proposed version `7e8ad50f7b3a`
that includes it. Both wait on the person's acceptance.

## The site

`site/src/content/docs/guides/integrations/ledgers.mdx` names each
channel's gate in the row of `Declared` and says what the cloud reads of
it, that an event written before names none, and that the next publish
records the policy again.
