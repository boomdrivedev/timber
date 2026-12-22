# Verify: timber-checks-every-signature-against-its-hosts-copy-of-the-ledger

The work on `change/timber-checks-every-signature-against-its-hosts-copy-of-the-ledger`
at `48ad8192` holds the change: the checks pass, OpenSpec reads every
task done and the change valid, and each requirement of its eighteen
delta specs is met by the code, as read here against the code and its
tests.

## The checks

`sluice exec bolt/timber-keeps-each-accounts-ledger-of-keys`, run once on
the branch as it stood, exited 0: `passed: 22 tasks`, recorded under
their keys for `48ad819`. It ran the checks that the branch's own changes
since `db13ffb` affect.

| project | tasks |
|---|---|
| `root` | `commits`, `format`, `lint-actionlint`, `lint-biome`, `lint-cargo-deny`, `lint-shellcheck` |
| `nix` | `lint`, `typecheck` |
| `seams`, `fakes`, `verify`, `core`, `conformance` | `lint`, `typecheck` each |
| `cli` | `lint`, `typecheck`, `schema-generated`, `ledger-generated` |

None of these tasks runs a test. This stage ran no test, no
`conformance:coverage` and no build of the site: the tests named below
were read here, and their runs are the apply stage's, one for each task.

## For the landing: the branch conflicts with the bolt

The same run says that the branch would conflict with the bolt at
`ae1cd92`, which took #77
(`timber-writes-its-stores-signed-head-into-the-ledger`) and #81
(`timber-keys-shows-who-signed-each-change`) after this branch was cut.
It names 36 files, `timber-core`'s `domain.rs`, `promotion.rs` and
`apply.rs`, the seams' `domain.rs`, `drive_store.rs` and `signer.rs`, and
the specs `command-line` and `host-bindings` among them. The checks above
are of the branch alone, not of the two together.

Three points of that merge are of meaning and not of text:

- Both sides read `v1.HeadWritten` of `ledger_local` into a `KeyEvent` of
  their own: `StoreHead { store, drive, size }` here, `Head(StoreHead)`
  with its checkpoint on the bolt. The bolt counts a head only by its
  checkpoint and its signer; here each head is taken as written. An act
  must count for good only by a head that the bolt's rule counts.
- With the bolt's writer, a move in the drive `local` no longer waits for
  want of a head on a host whose domain holds its machine's key. The end
  to end tests `promote` and `policy_signed`, which write their own head
  or rely on none, and the site's sentence that timber writes no head
  there yet, rest on its absence.
- The bolt still holds the signer profile `passkey`, which this change
  removes.

## OpenSpec

- `openspec instructions apply --change timber-checks-every-signature-against-its-hosts-copy-of-the-ledger --json`:
  state `all_done`, 46 of 46 tasks complete, none remaining.
- `openspec validate timber-checks-every-signature-against-its-hosts-copy-of-the-ledger --strict`:
  `Change 'timber-checks-every-signature-against-its-hosts-copy-of-the-ledger' is valid`.

## Requirements and scenarios

| spec | met by | tests |
|---|---|---|
| `account-ledger-copy` | `profiles/keys/account.rs`: weir's opening, its take of a head within 10 seconds, its one reader; `profiles/keys/mod.rs`: the domain found, the serving process started, a CI job unreadable; `commands/serve/drive_store.rs`: a copy for each account and one read for each connection, protocol 8 | `profiles::keys::account::`, `profiles::keys::tests::` and `commands::serve::drive_store::`, a test for each scenario; that a CI signature asks no ledger in `check::a_ci_signature_under_a_policy_that_lists_a_person_asks_no_ledger` |
| `act-standing` | `timber_core::standing`, the one rule for a move and a signed policy; `Domain::standing` for `ledger_local`, weir's `counts` for an account | `standing::`, `domain::an_act_*` and the property that an act for good stays so under a longer ledger; the first of two events in `live::an_envelope_held_twice_is_placed_at_its_first_event` |
| `promotion` | `promotion::recording`, `prepare` with `head_counts`, `mirror` | `promotion::a_move_that_waits_is_recorded_and_the_store_follows_it_once_for_good`, `a_move_of_a_revoked_key_or_one_never_held_appends_nothing`, `a_signed_move_given_again_is_answered_and_one_further_back_is_refused`, `a_head_that_counts_for_nothing_is_signed_again_to_its_own_version`, `a_move_that_waits_below_a_later_head_is_attached_only_once_for_good` |
| `counted-policy` | `counted::counts`, `Counted::settled`, `Counted::for_good`, `counted::recording`; approvers compared by principal, root and domain | `counted::a_signed_policy_whose_key_was_revoked_*`, `an_approver_is_settled_once_the_policy_that_brought_them_counts_for_good`, `a_signed_policy_by_a_revoked_key_is_refused_and_nothing_is_held`, `an_approver_listed_by_another_principal_or_under_another_root_waits` |
| `move-checks` | `check::signed`, which answers how a person's move stands and asks no ledger for the policy's | `check::a_members_move_*`, `a_persons_move_a_host_key_signed_*`; `apply::a_head_whose_key_was_revoked_first_*`, `the_policys_head_is_applied_where_no_ledger_can_be_read` |
| `installation-apply` | `apply::applying`, the gate before the target is asked | `apply::a_head_that_waits_is_refused_and_applied_once_it_counts_for_good`, `a_person_head_whose_members_root_pins_another_domain_is_refused`; `commands::apply::` for its text and JSON |
| `consumer-layouts` | `render::judge` | `render::a_persons_promotion_of_a_key_revoked_since_*`, `a_layout_that_needs_a_ledger_the_host_lacks_is_unreadable` |
| `channel-status` | the fingerprint of the key that the signature carries | `status::a_persons_move_is_shown_by_the_key_its_signature_carries_and_no_ledger_is_reached` |
| `passkey-signer` | `profiles/signer/person_key`, verify-only | `profiles::signer::person_key::`, a test for each scenario; the signer group over four kinds of software key in `tests/profiles/person_key_signer.rs` |
| `policy-file` | `timber_verify::trust` and `profiles/policy/file` | `trust::a_person_is_listed_*`, `a_passkey_is_refused_*`, `a_key_of_another_form_*`; `profiles::policy::file::` with the files of `wrong/` |
| `command-line` | `commands/signed_file.rs`, `promote.rs`, `policy.rs`, `apply.rs`; `Statement::signs` | `commands::signed_file::` with the page's committed vector; `commands::promote::`, `policy::`, `apply::`; end to end `promote::` and `policy_signed::`, which sign the bytes that the ask gives |
| `host-bindings` | `bindings/mod.rs`, the profile bound last and `Seams.keys` | `bindings::every_command_binds_the_profile_of_a_persons_key_last_and_reads_nothing_for_it`, `an_attached_hosts_apply_binding_opens_no_ledger_and_starts_no_process`, `a_ci_jobs_publish_binding_holds_no_accounts_ledger` |
| `seam-contracts` | `timber_seams::keys`, `DriveStore::place`, `Member`, `Root` and the three refusals | the property tests of `keys::`, `error::`, `signer::` and `claim::` |
| `seam-fakes` | `timber_fakes::keys`, `drive_store`, `signer` | a test for each scenario in each module |
| `drive-store` | `live::place`, a number given only while the store is read from its source; the generated `NAMES` spoken | `live::a_store_with_no_backend_places_an_act_at_once`, `a_write_that_waits_has_no_place_until_its_object_took_it`; `open::the_events_spoken_are_the_generated_ones_*` |
| `domain-ledger` | `v1.HeadWritten` mapped in `profiles/domain/map.rs`, kept in the core's fold apart from the keys | `profiles::domain::a_stores_head_reads_back_*`; `domain::a_stores_head_between_two_key_events_changes_no_key` |
| `conformance-suite`, `clause-coverage` | the keys' group over the fake, `ledger_local` and an account's copy; the signer group's two scenarios of a pinned domain; the core group's three of a person's move | `the_keys_group_*`; the host key's rig reports both signer scenarios not applicable; 143 is cited by `a domain the policy does not pin` and is in no register entry, nor is 142 |

Two scenarios have no test of their own and hold by construction. In
`act-standing`, "A claim that names an earlier time": no code of the rule
reads a time. In `command-line`, "Signed at the machine" with
`ssh-keygen` itself: the end to end tests sign the same bytes with a
security key in software, and task 8.1 ran the guide's commands once by
hand.

## Noted

`head_counts` and `mirror` tell a head through the approvers counted now.
So a person's move that counted for good, whose signer has since left the
channel's approvers, is asked to be signed again, and an apply of it is
refused. The spec's words cover a move that counts for nothing by the
ledger and do not name this case; both answers agree with each other, and
no scenario says otherwise.
