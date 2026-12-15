# Verify

The change `timber-lists-adds-and-revokes-every-key-of-every-principal`
on `change/timber-lists-adds-and-revokes-every-key-of-every-principal`
at `565dfd34`, cut from `bolt/timber-keeps-each-accounts-ledger-of-keys`
at `ffe9c5fa`, which the branch holds.

## The checks

`sluice exec bolt/timber-keeps-each-accounts-ledger-of-keys`, run once
with no command, ran the checks that the branch's changes affect since
`ffe9c5f`: `nix:typecheck`, `root:format`, and the lint and typecheck of
`core`, `cli`, `fakes`, `seams`, `verify` and `conformance`.

```
passed: 14 tasks
recorded 14 results under their keys for 565dfd3
```

## OpenSpec

- `openspec instructions apply --change timber-lists-adds-and-revokes-every-key-of-every-principal --json`:
  state `all_done`, each of the 11 tasks done (1.1 to 3.5).
- `openspec validate timber-lists-adds-and-revokes-every-key-of-every-principal --strict`:
  `Change 'timber-lists-adds-and-revokes-every-key-of-every-principal' is valid`.

## The requirements

Each requirement of the delta specs, and the work that meets each of
its scenarios. `keys.rs` is `crates/timber/src/commands/keys.rs`'s unit
tests, `core` is `crates/timber-core/tests/core/domain.rs`, `e2e` is
`crates/timber/tests/end_to_end/keys.rs`, and `kms` is
`crates/timber/src/profiles/signer/kms/tests.rs`.

### principal-keys

| Requirement | Scenario | Met by |
|---|---|---|
| timber keys lists every key of every principal | The owner and two machines | keys.rs `timber_keys_lists_the_owner_and_each_machine_with_every_key`: the digest, the owner's two keys, `deneb`, `deploy` with its ARN, each with its type, fingerprint and entry, exit 0 |
| | A revoked key | keys.rs `a_revoked_key_is_listed_with_the_entry_that_revoked_it`: `entry 3, revoked at entry 5` |
| timber keys answers every key as JSON on request | The document | keys.rs `timber_keys_answers_one_document_naming_every_principal_and_key`, `the_printed_json_is_the_cores_answer_value_for_value` |
| timber keys with no domain is absent | A host with no domain | keys.rs `timber_keys_with_no_domain_is_absent_naming_timber_init`; e2e `keys_on_a_host_with_no_domain_exits_4_naming_timber_init` |
| A principal's id is its first key event's leaf | The owner's id | core `the_owners_id_is_the_domains_digest_and_stands_across_its_keys`; keys.rs JSON test |
| | A machine's id across its keys | core `a_machines_id_stays_the_leaf_of_its_first_key_event_across_its_keys`; keys.rs `keys_add_registers_a_new_machine_and_a_later_key_of_it` |
| Each key event names its principal's previous key event | An entry signed against an older key event | core `an_entry_that_names_an_older_key_event_of_its_principal_counts_for_nothing`, naming the owner's last key event; `check` holds a signed entry to the same rule before an append |
| A key event counts only with the domain's proof | An entry written with no owner's signature | core `an_entry_signed_by_a_machines_key_that_registers_a_machines_key_counts_for_nothing`; keys.rs `an_entry_that_counts_for_nothing_is_listed_with_why` |
| | An entry whose signature is not over its fields | core `an_entry_whose_signature_is_over_other_fields_counts_for_nothing` |
| timber keys warns while fewer than two keys sign as an owner | One owner key; Two owner keys | keys.rs `timber_keys_warns_while_one_key_signs_as_an_owner_and_not_once_two_do` |
| timber keys add registers a person's later security key | The owner's second key | keys.rs `keys_add_registers_the_owners_second_key_signed_by_both_keys`: `owner` then `spare` asked in `timber-key`; core `the_owners_second_key_is_asked_after_the_head_and_registered_signed_by_both_keys` |
| | A third owner key | keys.rs `keys_add_refuses_a_third_owner_key_asking_no_key`; core `keys_add_refuses_a_third_owner_key_saying_two_keys_sign_as_an_owner` |
| A key that stands for no person adds no person's key | A machine's key signs for a person's key | keys.rs `a_machines_key_signs_for_no_persons_key`; core `a_key_that_stands_for_no_person_adds_no_persons_key` |
| A person's key is a security key | A key with no touch for a person | keys.rs and core `a_key_with_no_touch_is_refused_for_a_person_naming_its_type`; e2e `keys_add_of_a_plain_security_key_exits_1_naming_its_type_before_any_key_signs` |
| A key the ledger has held is never registered again | A revoked key added again | keys.rs `a_revoked_key_added_again_is_refused_naming_its_entries`; core `a_key_the_ledger_has_held_is_refused_naming_its_principal_and_entries` |
| An owner adds a machine's SSH key | A new machine; A machine's later key | keys.rs `keys_add_registers_a_new_machine_and_a_later_key_of_it`; core `an_owner_adds_a_new_machine_and_a_later_key_of_it` |
| An owner adds a machine's key in a cloud key service | A KMS key | keys.rs `keys_add_registers_a_kms_keys_public_half_with_its_arn`, through the KMS stand-in; kms `a_p256_keys_public_half_is_read_as_an_openssh_ecdsa_key` |
| | A KMS key of another spec | keys.rs `a_kms_key_of_another_spec_is_refused_and_kms_out_of_reach_is_unreadable`: exit 1 naming the ARN and `RSA_2048`, no key asked; kms `a_key_of_another_spec_or_usage_is_refused_naming_the_key_and_its_spec` |
| | KMS out of reach | the same keys.rs test: exit 3, the ledger as it was; kms `kms_out_of_reach_is_unreadable_with_the_sdks_words` |
| A machine's key is a key with no touch | A security key for a machine | keys.rs and core `a_security_key_is_refused_for_a_machine` |
| Only an owner adds or revokes a machine's key | A machine's key signs for a machine | keys.rs `a_machines_key_signs_for_no_machine_and_kms_is_not_reached`, the add and the revoke; core `only_an_owner_adds_or_revokes_a_machines_key` |
| timber keys revoke revokes a key by its fingerprint | The owner revokes a lost key; An owner revokes a machine's key | keys.rs `the_owner_revokes_a_lost_key_and_a_machines_key`; core `the_owner_revokes_a_lost_key_and_a_machines_key_by_their_fingerprints` |
| No revocation is refused for the owner keys it leaves | The last owner key revoked | keys.rs `the_last_owner_key_revoked_is_taken_and_says_no_key_signs_as_an_owner`; core `the_last_owner_key_revoked_by_itself_is_taken_and_warns` |
| A revocation names a key the ledger holds | A key revoked twice; A fingerprint the ledger never held | keys.rs `a_key_revoked_twice_names_its_revocation_and_one_never_held_is_absent`: exit 0 naming the revoking entry, exit 4 naming `SHA256:none`, nothing written; core `a_key_revoked_twice_answers_its_revocation_and_one_never_held_is_absent` |
| Each entry is signed in timber-key with the signer present | A signature in another namespace; A signature with no user-presence flag | keys.rs `a_signature_with_no_one_present_is_refused_and_one_in_boom_counts_for_nothing`; core `an_entry_signed_in_another_namespace_or_with_no_one_present_counts_for_nothing`, `a_signature_in_another_namespace_counts_for_nothing`, `a_signature_made_with_no_one_present_counts_for_nothing` |
| A key change is appended only after the head its signer read | The ledger moved while a key signed | keys.rs `a_change_over_a_ledger_that_moved_is_refused_naming_its_head`: the fake cuts an entry in after the read, and the add exits 1 naming that entry, the ledger holding it alone. The test reads head 2 and the cut-in entry is 3, one short of the scenario's numbers, the same behaviour |
| A key change writes no secret | After a security key and a machine's key | keys.rs `a_security_key_and_a_machines_key_write_no_byte_of_a_keys_file_but_its_public_half`, over `ledger_local` itself |

### seam-fakes

| Requirement | Scenario | Met by |
|---|---|---|
| The fake ledger takes an entry a test writes as held | An entry with no owner's signature | `FakeDomainLedger::holds` in `crates/timber-fakes/src/domain.rs`, as the init unit landed it, which `entries` answers as held; core and keys.rs tests write such entries through it and the core counts them for nothing |

## The design

- Decision 3: no file under `crates/timber-seams/src/ledger.rs` or
  `crates/timber/src/profiles/ledger/` changes on the branch.
- Decision 2: the pin of `boomdrivedev/schemas` stays the init unit's;
  `devenv.yaml` and `devenv.lock` do not change, and the profile maps
  the four version 2 events (`crates/timber/src/profiles/domain/map.rs`,
  its tests in `tests.rs`).
- Decision 7: `public_half` in `crates/timber/src/profiles/signer/kms/mod.rs`
  is the one read of a KMS key's public half, refusing a key that is not
  `ECC_NIST_P256` for `SIGN_VERIFY`. The signer's own read calls it, and
  so does `Kms::public_key`, which answers the `ecdsa-sha2-nistp256` line
  that `timber keys add --kms` registers.
- Decision 8: `README.md` names `timber keys`, and the signers guide
  gains "The domain's keys" after the section on `timber init`.

## Outcome

The checks pass and the work meets every requirement and scenario of
the change's specs. The change is archived with `openspec archive`.
