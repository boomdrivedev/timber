# Verify: timber-keys-shows-who-signed-each-change

The work on `change/timber-keys-shows-who-signed-each-change` at
`e259b2c3` holds the change: the checks pass, OpenSpec reads every task
done and the change valid, and each requirement and scenario of its
delta spec is met by code and a test that names it.

## The checks

`sluice exec bolt/timber-keeps-each-accounts-ledger-of-keys`, run once
on the branch as it stood, read the bolt at `fd21940`, ran the checks
that the branch's changes since `fd21940` affect, and exited 0:
`passed: 8 tasks`, recorded under their keys for `e259b2c`.

| project | tasks |
|---|---|
| `root` | `format` |
| `nix` | `typecheck` |
| `core` | `lint`, `typecheck` |
| `conformance` | `lint`, `typecheck` |
| `cli` | `lint`, `typecheck` |

## OpenSpec

- `openspec instructions apply --change timber-keys-shows-who-signed-each-change --json`:
  state `all_done`, 4 of 4 tasks complete, none remaining.
- `openspec validate timber-keys-shows-who-signed-each-change --strict`:
  `Change 'timber-keys-shows-who-signed-each-change' is valid`.

## Requirements and scenarios

### principal-keys

#### timber keys lists each change of a key with its time and its signer

Met by `commands/keys.rs`: `key_line` prints the key's type, fingerprint
and a KMS key's `aws kms` and ARN, with no entry and no trailing space,
and `change_line` prints each change beneath it: four spaces, the change
padded to `registered`'s width, `entry` and its number padded to the
width of the ledger's head's number, the entry's `at`, and `signed by`
and the fingerprint, each two spaces apart (design 5). The module's
example prints design 5's listing.

| scenario | tests |
|---|---|
| A key registered and revoked | `a_revoked_key_is_listed_with_the_entry_that_revoked_it`: `deneb` registered at entry 3 by `owner` at `AT_3`, revoked at entry 5 by `spare` at `AT_5`, the two lines beneath its key, exit 0 |
| A standing key | `a_standing_key_is_listed_with_its_registration_alone`: `spare`'s one registration line, then the next principal, and no `revoked` anywhere |

`timber_keys_lists_the_owner_and_each_machine_with_every_key` checks the
whole listing of four keys and that no line ends in a space;
`an_entry_is_padded_to_the_width_of_the_ledgers_head` checks `entry  1`
and `entry 10` over a ledger of ten entries.

#### timber keys --json names each change of a key

Met by `timber-core`'s `HeldKey`, which serializes `changes` beside
`registered` and `revoked`, each a `KeyChange` of `change` (snake case),
`entry`, `at` and `signed_by` (design 1, 4). `timber init --json`,
`timber keys add --json` and `timber keys revoke --json` serialize the
same `HeldKey`.

| scenario | tests |
|---|---|
| The changes of a revoked key | `the_json_names_the_changes_of_a_revoked_key`: `registered` 3, `revoked` 5, and the two changes in entry order with their `at` and `owner`'s then `spare`'s fingerprint |
| The changes of a standing key | `the_json_names_the_one_change_of_a_standing_key`: the owner's key of a made domain, `registered` 1, `revoked` null, one change at entry 1 |

`timber_keys_answers_one_document_naming_every_principal_and_key` and
`the_printed_json_is_the_cores_answer_value_for_value` keep `registered`
and `revoked` read as numbers and the printed JSON the core's value.

#### A change's signer is the standing key its signature counted by

Met by `timber-core`'s `domain.rs`: `by_an_owner` answers the fingerprint
of the standing owner key whose signature verified, its refusal's words
unchanged; `counts` answers it with the `Change`; `apply` writes the
change with the entry's number and the `at` its event writes; `read`
writes the first entry's registration signed by its own key (design 2,
3). A person's later key's own signature over `holds` is verified and
never named.

| scenario | core tests (`tests/core/domain.rs`) | command tests (`commands/keys.rs`) |
|---|---|---|
| The domain's first entry | `the_first_entrys_key_names_its_own_fingerprint_and_the_first_entrys_at` | `the_first_entrys_key_names_itself_as_its_signer` |
| A person's later key | `a_persons_later_key_names_the_owner_key_that_signed_it_and_not_the_new_key` | `a_persons_later_key_names_the_owner_key_that_signed_it`, through `timber keys add --security-key spare --key owner` |
| A key that signs its own revocation | `a_key_that_signs_its_own_revocation_names_itself` | `a_key_that_signs_its_own_revocation_names_itself`, through `timber keys revoke <spare> --key spare` |
| A machine's key registered by the owner's second key | `a_machines_key_names_the_owner_key_that_signed_each_change`, registered by `spare` and revoked by `owner` | `a_machines_key_registered_by_the_owners_second_key_names_it`, through `timber keys add --machine deneb --ssh-key … --key spare` |
| An entry that counts for nothing | `an_entry_signed_by_no_owner_key_leaves_no_key_with_a_change_at_its_number` | `an_entry_that_counts_for_nothing_is_listed_with_why`: no `  entry 2  ` line, and no change at entry 2 in the JSON |

`each_changes_at_is_its_entrys_byte_for_byte` checks that each change's
`at` is the one its entry writes.

### The site and the README

`site/src/content/docs/guides/integrations/signers.mdx`, "The domain's
keys", says what each change line names and whose key signs, and its
`timber keys` example prints design 5's lines for the page's four
registrations, each signed by `SHA256:Ab1…`. `README.md`'s **keys.**
bullet names each change's entry, time and signer.

## Boom

Task 3.1's decision stands proposed, at the version that design.md's
decision 6 names:

- `a-key-changes-signer-is-the-standing-key-its-signature-counted-by@6283b2e6f5e5`

Its sources are `every-member-sees-every-public-key-and-each-change@dc58b156d026`,
`who-signed-is-read-from-the-key@8f5b7f6df2db` and
`a-key-event-counts-only-with-its-domains-proof@6f92d06faf1e`. It is
not accepted yet; accepting it is the person's.

## Outcome

The checks pass and the work holds; the change is archived with
`openspec archive timber-keys-shows-who-signed-each-change --yes`.
