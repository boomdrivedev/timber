# Verify: timber-writes-its-stores-signed-head-into-the-ledger

The work on `change/timber-writes-its-stores-signed-head-into-the-ledger`
at `39369b35` holds the change: the checks pass, OpenSpec reads every
task done and the change valid, and each requirement and scenario of its
eight delta specs is met by code and a test that names it.

## The checks

`sluice exec bolt/timber-keeps-each-accounts-ledger-of-keys`, run once
on the branch as it stood, ran the checks that the branch's changes
since `db13ffb` affect, and exited 0: `passed: 17 tasks`, recorded under
their keys for `39369b3`.

| project | tasks |
|---|---|
| `root` | `format`, `lint-cargo-deny` |
| `nix` | `typecheck` |
| `seams` | `lint`, `typecheck` |
| `fakes` | `lint`, `typecheck` |
| `verify` | `lint`, `typecheck` |
| `core` | `lint`, `typecheck` |
| `conformance` | `lint`, `typecheck` |
| `cli` | `lint`, `typecheck`, `schema-generated`, `ledger-generated` |

## OpenSpec

- `openspec instructions apply --change timber-writes-its-stores-signed-head-into-the-ledger --json`:
  state `all_done`, 19 of 19 tasks complete, none remaining.
- `openspec validate timber-writes-its-stores-signed-head-into-the-ledger --strict`:
  `Change 'timber-writes-its-stores-signed-head-into-the-ledger' is valid`.

## Requirements and scenarios

Each requirement, where the work meets it and the test that shows it.

### store-heads

| requirement | met by | tests |
|---|---|---|
| A head is written after each write to timber's store | `heads::after` called once after each write of the drive store in `publish.rs`, `apply.rs`, `ledger.rs`, `refused.rs`, `record.rs` of `timber-core` | `tests/core/heads.rs` `after_each_write::`: a publish, a member's signed move in `d1`, the policy's move of two channels, a refusal, a record held already writing no head |
| Each head is a v1.HeadWritten | `KeyEvent::Head(StoreHead)` mapped to `v1.HeadWritten` in `profiles/domain/map.rs`, `v1.HourlyHeadWritten` left unmapped | `a_head_names_the_store_timber_its_drive_size_root_and_moment`; `the_hourly_head_is_unmapped_and_the_published_head_reads_as_a_head` |
| A store's head is its log's size and root | the drive store's `tree`, each leaf by `timber_verify::export::leaf`, the root by `tree_root`; an empty store answers absent | `the_tree_of_a_publish_and_a_refusal_is_the_export_checks_root_over_its_log`; `tree_root_over_the_first_leaves_is_the_chains_root_at_their_size`; `an_empty_store_writes_nothing` |
| A head's checkpoint is a signed note of its store's origin | `checkpoint_text` signed by `sign_note` under `domain::origin` | `the_checkpoint_of_a_drive_of_the_host_is_of_its_origin`; `the_checkpoint_of_the_drive_local_names_the_host_in_its_origin` |
| The host's machine key signs each head | `heads::once` writes only where `note_key` stands for a machine, else warns naming the fingerprint and `timber keys add --machine` | `a_head_signed_by_a_machines_key_verifies_under_it`; `a_host_whose_key_no_machine_holds_writes_none_and_warns_naming_it`; `a_host_whose_machine_key_was_revoked_writes_none_and_warns_naming_the_key` |
| A head names its host by its signing key | `heads::host_id`, `hst-` and 32 hex digits of the SHA-256 of the key's 32 bytes | `a_heads_host_is_hst_and_the_sha256_of_its_signing_keys_32_bytes` |
| A host with no trust domain writes no head | `heads::read` answers none where no first entry counts; the ledger's read makes no folder | `a_host_with_no_trust_domain_writes_nothing_and_warns_of_none`; end to end `a_publish_on_a_host_with_no_domain_warns_of_no_head_and_makes_no_ledger` |
| A host that attached writes no head into its ledger | `LocalLedger::append` refuses a head naming the account's `host.toml`; the core renders it as the act's warning | `a_host_that_attached_writes_no_head_and_warns_naming_its_attach`; `a_head_after_the_hosts_attach_is_refused_naming_its_host_toml` |
| A head that cannot be written leaves the act as recorded | `Wrote::Warning` kept by the binding's heads, the act's answer and exit unchanged, the next write covering it | `a_head_left_out_by_a_held_ledger_is_covered_by_the_next_write`; `a_ledger_moved_before_the_append_is_read_again_and_written_once_more` |
| A head signed by no host key is none | a signer whose key kind is not `ssh-ed25519` warns that only an `ssh-ed25519` host key signs a head | `a_key_services_signer_writes_no_head_and_warns_that_only_a_host_key_signs_one` |
| A head counts only by its checkpoint and its signer | `timber-core` `domain::read` counts a head by `read_head` under a standing machine key | `a_head_signed_by_a_machines_standing_key_counts_and_changes_no_principal`; `a_head_whose_checkpoint_is_of_another_root_counts_for_nothing_naming_it`; `a_head_signed_by_a_key_revoked_before_it_counts_for_nothing_naming_the_revocation` |
| timber ledger stores lists each store's newest head | `commands/ledger.rs`, binding nothing and opening `ledger_local` itself | `two_drives_each_print_their_newest_head_after_the_domain`; `a_head_that_counts_for_nothing_is_printed_with_why` |
| timber ledger stores answers as JSON on request | the same answer as one JSON document | `one_head_as_json_names_the_domain_and_the_store` |
| timber ledger stores with no domain is absent | absent naming `timber init`, exit 4 | `a_ledger_of_no_entry_is_absent_naming_timber_init_and_makes_no_store`; end to end `ledger_stores_on_a_host_with_no_domain_exits_4_naming_timber_init` |

The render of each act's warnings, `warning: the head of timber_<drive>
is not in the ledger: <why>`, in text and in JSON, is in `render.rs` and
the commands publish, apply, follow, promote and rebuild, with
`a_heads_warning_is_written_after_the_answer_as_text_and_as_json`.

### domain-ledger

| requirement | tests |
|---|---|
| A store's head is a v1.HeadWritten of the ledger | `a_head_appended_reads_back_as_written_once_the_ledger_is_opened_anew` |
| A head's write holds the ledger only from its read to its append | `an_acts_ledger_is_held_for_each_read_and_each_append_alone`; the binding hands each act `LocalLedger::each_call` |
| The ledger takes no head after the host's attach | `a_head_after_the_hosts_attach_is_refused_naming_its_host_toml` |
| A read of a ledger that is not there makes none | `a_read_of_a_ledger_that_is_not_there_answers_none_and_makes_none` |

### seam-contracts

| requirement | tests |
|---|---|
| The drive store answers its tree | `a_stores_tree_of_two_writes`, `an_empty_stores_tree` in the drive store's group, run over the fake and the profile |
| The signer answers the key it signs a note with | `the_note_key_is_the_key_files_public_half_with_no_comment` |
| The signer signs a note | `a_note_signed_as_the_host_verifies_by_a_c2sp_verifier_of_its_first_line`; `a_note_is_refused_naming_the_key_as_ecdsa_and_reaches_no_service` |
| A store's head is an event of the trust domain's ledger | `a_stores_head_reads_back_with_its_checkpoint_byte_for_byte` and the arbitrary values' property test |

### host-key-signer

| requirement | tests |
|---|---|
| The host key signs a note as the host's own identity alone | `a_note_signed_as_the_host_verifies_by_a_c2sp_verifier_of_its_first_line`; `a_note_asked_as_another_reads_no_key` |
| The host key answers its note key from the key file | `a_note_key_of_a_key_others_may_read_is_refused_naming_its_mode` |
| A note's sign makes no host key | `the_given_key_never_made_signs_no_note_and_makes_no_key` |

### seam-fakes

| requirement | tests |
|---|---|
| The fake drive store answers its tree | `a_stores_tree_of_two_writes` over the fake: size 2, a record held already leaving it, size 3 and another root after a third write |
| The fake signer signs a note with a key made in software | `a_note_signed_or_refused_by_its_keys_kind` in the signer group |
| The fake ledger of a trust domain holds a store's head | `a_stores_head_after_a_machines_key_event` in the domain group |

### principal-keys

| requirement | tests |
|---|---|
| timber keys passes over each store's head | `timber_keys_lists_no_head_counted_or_not` |

### host-bindings and command-line

| requirement | tests |
|---|---|
| Each command that writes the drive's store binds the host's signer for its head | `a_rebuild_with_no_file_signs_its_head_by_the_given_host_key` |
| Promote binds the host's signer to sign its store's head alone | `a_promote_with_no_file_signs_no_claim_and_its_heads_make_no_host_key`; `a_promote_with_no_file_and_an_unreadable_given_key_binds_and_makes_no_host_key` |
| Promote is bound by the drive's store and signs nothing but its store's head | `a_ci_jobs_promote_binds_no_signer_to_sign_and_its_follow_signs_as_main`, a `[signing]` signer binding no claim's signer; the `promote_signed_*` tests of `command_line.rs` |

## Boom

Task 8.1's two decisions stand proposed, at the versions that design.md's
decision 12 names:

- `timber-writes-its-stores-head-into-the-hosts-ledger-after-each-write@bb6253ae7163`
- `a-head-written-before-a-hosts-first-attach-names-the-host-by-its-signing-key@f8de26c97eb3`

Each has the sources `each-store-writes-its-signed-head-into-the-ledger@60e1bff1b9eb`
and `a-hosts-ledger-joins-once-and-is-kept-whole-and-frozen@140ba14943e6`.
Neither is accepted yet; accepting them is the person's.

## Outcome

The checks pass and the work holds; the change is archived with
`openspec archive timber-writes-its-stores-signed-head-into-the-ledger --yes`.
