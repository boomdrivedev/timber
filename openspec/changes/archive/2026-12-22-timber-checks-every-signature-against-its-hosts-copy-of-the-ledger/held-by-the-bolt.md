# What the ledger's bolt holds of this change

Each requirement of this change's specs, read against the bolt at
`d35b28d24`: its spec, the code and the tests. The change has 91
requirements: 76 that stand and 15 that it removes.

- **Held as written**: 65 stand word for word in `openspec/specs/`, and
  the 15 removed are gone.
- **Held by another rule, signed since**: 11.
- **Lacking**: one part of one requirement, the last group.

One rule says which heads count, the bolt's (`store-heads`,
`timber_core::domain`, and `profiles/keys/account.rs` for an account's
copy). This change's own rule, which took each head as written, is gone.

## Held as written

| spec | requirement | a test that holds it |
|---|---|---|
| account-ledger-copy | The copy's head is taken at a command's first ask | `a_connection_answers_from_one_read_and_the_next_names_the_revocation` |
| account-ledger-copy | A head that does not extend the last is refused | `a_head_that_does_not_extend_the_last_is_unreadable_until_one_is_taken` |
| account-ledger-copy | A copy that has taken no head is unreadable | `a_copy_that_has_taken_no_head_is_unreadable_saying_why` |
| account-ledger-copy | The ledger is read through weir's one reader | `a_key_event_whose_signature_does_not_verify_is_unreadable_naming_it` |
| account-ledger-copy | An answer past an event timber does not know is unreadable | `past_an_event_weir_does_not_know_only_a_settled_answer_stands` |
| account-ledger-copy | A command asks the serving process for the ledger | `an_accounts_domain_starts_the_serving_process_where_none_answers` |
| account-ledger-copy | A command that checks no person's signature opens no ledger | `a_ci_signature_under_a_policy_that_lists_a_person_asks_no_ledger` |
| account-ledger-copy | A pinned domain the host holds no ledger of is unreadable | `a_domain_that_no_ledger_of_the_host_holds_is_unreadable_naming_it` |
| act-standing | An act whose head is not in the ledger counts on its host | `an_act_no_head_holds_waits_while_its_key_stands` |
| act-standing | An act whose key the ledger never held counts for nothing | `an_act_whose_key_the_ledger_did_not_hold_there_counts_for_nothing` |
| act-standing | The signer is the principal who holds the key | `the_name_an_envelope_gives_decides_nothing` |
| act-standing | An act is found by its number in its store | `an_envelope_held_twice_is_placed_at_its_first_event` |
| act-standing | One rule counts a move and a signed policy | `an_approver_is_settled_once_the_policy_that_brought_them_counts_for_good` |
| act-standing | A record on a host with no sync waits | `an_owners_moves_wait_until_a_head_that_a_machines_key_signed_holds_them` |
| channel-status | Each channel shows the chain that put it there | `a_persons_move_is_shown_by_the_key_its_signature_carries_and_no_ledger_is_reached` |
| clause-coverage | The clauses the statement added through 143 wait named | the task `conformance:coverage` |
| command-line | Promote records a signed move given as a DSSE envelope | `promote_signed_records_chucks_move_and_prints_the_cores_answer` |
| command-line | Policy records a signed policy given as a DSSE envelope | `policy_signed_records_a_counted_approvers_signed_policy_and_exits_0` |
| command-line | A signed file is DSSE's JSON as the cloud's page writes it | `a_signed_answer_is_read_with_the_key_its_signature_carries` |
| command-line | The asks give the bytes to sign | `each_change_that_waits_gives_the_bytes_to_sign` |
| command-line | A command says how a person's act stands | `a_recorded_move_says_it_waits_and_then_the_entry_it_counts_for_good_at` |
| conformance-suite | The signer group tells a person's signature under a pinned domain | `a_persons_own_key_keeps_the_signers_contract` |
| conformance-suite | The keys' seam has its own group | `the_keys_group_over_an_accounts_copy` |
| conformance-suite | The core group plays a person's move that waits | `a_persons_move_that_waits_and_then_counts_for_good` |
| consumer-layouts | A layout counts a person's promotion by the host's copy of the ledger | `a_persons_promotion_of_a_key_revoked_since_counts_only_where_the_store_holds_it` |
| consumer-layouts | A layout that needs a ledger the host lacks is unreadable | `a_layout_that_needs_a_ledger_the_host_lacks_is_unreadable` |
| counted-policy | A signed policy whose key was revoked first counts for nothing | `a_signed_policy_whose_key_was_revoked_before_its_head_is_passed_over` |
| counted-policy | A signed policy by a revoked key is not recorded | `a_signed_policy_by_a_revoked_key_is_refused_and_nothing_is_held` |
| counted-policy | A move settles the signed policies it rests on | `an_approver_is_settled_once_the_policy_that_brought_them_counts_for_good` |
| counted-policy | A later policy counts as it lands where its approvers are the counted ones | `an_approver_listed_by_another_principal_or_under_another_root_waits` |
| counted-policy | A change of a channel's approvers counts once a counted approver signs it | `a_root_file_replaced_unsigned_is_refused_under_the_counted_root` |
| domain-ledger | The ledger takes only events of its pinned schema | `an_event_its_check_refuses_is_refused_whole_naming_the_event` |
| drive-store | A place is the event's number once its object took it | `a_write_that_waits_has_no_place_until_its_object_took_it` |
| drive-store | The store opens as the cloud speaks it | `the_events_spoken_are_the_generated_ones_and_none_names_its_maker` |
| host-bindings | Every host binds the profile of a person's key for verify | `every_command_binds_the_profile_of_a_persons_key_last_and_reads_nothing_for_it` |
| host-bindings | The binding holds the keys of the host's ledgers | `a_host_of_no_account_binds_the_keys_of_its_own_ledger_alone` |
| host-bindings | Every host binds every signer profile for verify | `the_profile_signing_is_bound_first_and_the_other_verify_only` |
| installation-apply | Apply runs a person's move only once it counts for good | `a_head_that_waits_is_refused_and_applied_once_it_counts_for_good` |
| installation-apply | Apply verifies a person's head under the root at the landed head | `a_person_head_whose_members_root_pins_another_domain_is_refused` |
| installation-apply | Apply's answer names who moved the channel | `the_answer_serializes_in_the_one_form_every_surface_renders` |
| move-checks | A person's move counts only through a member's signature | `a_persons_move_a_host_key_signed_is_refused_and_asks_no_ledger` |
| passkey-signer | The profile reads a person listed under a pinned domain | `reads_a_person_under_a_pinned_domain_and_no_other_listing` |
| passkey-signer | A person's signature is an sshsig in timber-claim | `a_signature_that_is_no_persons_is_refused_asking_nothing` |
| passkey-signer | verify asks the ledger's keys and no other service | `a_kind_that_no_listed_person_may_claim_asks_the_keys_nothing` |
| passkey-signer | verify names the principal who holds the key | `a_key_of_another_person_or_of_no_one_is_refused_naming_it` |
| passkey-signer | A person's signature is never told expired by a time | `a_key_revoked_since_still_names_its_person_not_expired` |
| passkey-signer | The profile never signs | `sign_is_absent_saying_that_a_person_signs_with_their_own_key` |
| policy-file | A person is listed by their principal's id under a pinned domain | `a_person_is_named_with_the_domain_their_root_pins` |
| policy-file | A person's listing outside its form is unreadable | `a_person_listed_outside_the_form_is_unreadable_naming_their_table_and_what_is_wrong` |
| policy-file | `passkey` is no key of a signer's table | `a_passkey_is_refused_saying_how_a_person_is_listed`; one refusal's words departed from it, below |
| policy-file | A root is named by a file the repository holds | `a_root_changed_in_the_checkout_alone_is_read_as_the_revision_holds_it` |
| policy-file | The profile answers what a signature of the policy is over | `a_file_with_one_root_is_signed_over_its_digests_and_its_members` |
| promotion | A person's move is recorded where its key stands | `a_move_of_a_revoked_key_or_one_never_held_appends_nothing` |
| promotion | The store follows a person's move once it counts for good | `a_move_that_waits_is_recorded_and_the_store_follows_it_once_for_good` |
| promotion | A signed move given again is answered, not refused | `a_signed_move_given_again_is_answered_and_one_further_back_is_refused` |
| promotion | A move that counts for nothing is signed again | `a_head_that_counts_for_nothing_is_signed_again_to_its_own_version` |
| promotion | The store is rewritten from the promotion chain | `a_move_that_waits_below_a_later_head_is_attached_only_once_for_good` |
| promotion | The channel's name in the store is moved after the append | `a_channel_moves_only_from_its_head_and_its_chain_reads_back_each_move_after_the_one_before` |
| promotion | A signed move is recorded as its member made it | `promote_signed_records_chucks_move_and_prints_the_cores_answer` |
| seam-contracts | The drive store answers where it holds an act | `a_store_with_no_backend_places_an_act_at_once` |
| seam-contracts | The refusals of an act that does not count for good | `each_refusal_of_an_act_reads_back_naming_what_it_names` |
| seam-contracts | A member's listing carries its root | `a_members_principal_is_its_listing_before_its_root` |
| seam-contracts | verify names the member a signature was made by | `a_members_answer_names_its_principal_its_key_and_its_touch` |
| seam-fakes | The fake drive store places each envelope it holds | `each_event_takes_the_next_number_and_an_envelope_is_placed_at_its_first` |
| seam-fakes | The fake signer tells a scripted identity as a member | `a_scripted_member_is_told_by_their_principal_and_their_key` |

The 15 removed requirements, each of a Sigstore bundle, a certificate or a
listing under a certificate's root, stand in no spec: two of
`command-line`, one of `conformance-suite`, one of `host-bindings`, nine of
`passkey-signer` and two of `policy-file`.

## Held by another rule, signed since

| spec | requirement | what the bolt holds in its place |
|---|---|---|
| account-ledger-copy | The serving process keeps a copy of each attached account's ledger | The copy lies in `ledger/<account>/`, not `stores/` (`a-history-that-only-its-host-holds-lives-in-the-data-folder`). `a_first_ask_of_a_ledger_opens_its_copy_and_writes_nothing_into_it` |
| act-standing | An act counts for good once its head is in the ledger before a revocation | Only a head of the store's own tree holds an act (`an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation`). `an_act_counts_for_good_where_a_head_that_holds_it_comes_before_its_keys_revocation` |
| clause-coverage | Clause 143 is cited by the member's scenarios | The same, its scenario naming the check and not a command |
| conformance-suite | The register after the workflow identity | The same, its scenario naming the check and not a command |
| domain-ledger | The local ledger's heads of a store are read | Only a head that a machine's standing key signed holds an act (`each-store-writes-its-signed-head-into-the-ledger`). `an_owners_moves_wait_until_a_head_that_a_machines_key_signed_holds_them` |
| move-checks | A gate counts a person's move only once it counts for good | The signed policy that brought the signer counts for good too, in `status` and `verify` as well (`a-release-moves-only-on-a-yes-that-counts-for-good`). `a_persons_move_of_the_bound_channel_opens_a_version_only_once_for_good` |
| passkey-signer | The signer group passes over software keys | A plain key in software signs, since no test makes a touch (`no-gate-task-signs-with-a-persons-key`). `a_persons_own_key_keeps_the_signers_contract` |
| seam-contracts | The keys of the host's ledgers are a seam of their own | `unheld` stands beside `holder` and `standing`, so a check tells a host with no ledger from a key held by no one. `each_value_of_the_keys_reads_back_as_written` |
| seam-contracts | holder answers who holds a key | It says too whether the holder is an owner, a member, a machine or a host (`who-signed-is-read-from-the-key`). `only_an_owners_or_a_members_key_makes_a_persons_act` |
| seam-contracts | standing answers how an act stands | It is given what tells the store's own heads. `each_of_the_four_answers_is_told_apart` |
| seam-fakes | The fake keys answer what a test sets | The heads that a test sets, and `unheld`, too. `an_act_told_nothing_of_stands_as_its_key_does` |

## Lacking

- policy-file, `passkey` is no key of a signer's table: the policy
  refuses the key, and at `d35b28d24` one refusal still told a person to
  write it: that of a move back whose earlier move was made by a person whom
  the landed head has dropped. This branch mends it. The refusal gives
  `key = "<principal id>@<root>"`, by
  `a_signer_to_list_again_is_written_in_the_form_the_policy_reads`
  (`crates/timber-core/src/moves.rs`) and a scenario of `move-checks`.

## The tests of this change that do not stand

| test of this change | on the bolt |
|---|---|
| `a_security_key_a_passkey_and_a_plain_key_each_name_their_person` | `a_plain_key_names_its_person_and_no_touch`; a touch is read from a signature that a person makes once, and no gate makes one (`no-gate-task-signs-with-a-persons-key`) |
| `a_stores_head_reads_back_at_its_entry_and_the_hourly_one_is_not_mapped` | `the_hourly_head_is_unmapped_and_the_published_head_reads_as_a_head` |
| `an_owners_moves_wait_until_the_hosts_ledger_holds_a_head_and_then_move_the_name` | `an_owners_moves_wait_until_a_head_that_a_machines_key_signed_holds_them` and `an_owners_move_counts_for_good_with_its_record_where_the_hosts_key_is_a_machines` |
| `the_events_spoken_are_the_generated_ones_of_the_versions_marked_stable` | `the_events_spoken_are_the_generated_ones_of_the_versions_marked_stable_or_beta` |
| `the_hello_names_protocol_8` | the same test of the protocol's present version |
| `the_pages_vector_is_read_with_the_key_its_signature_carries` | `a_signed_answer_is_read_with_the_key_its_signature_carries` |

## Outside this change

The change leaves out which members a team holds. A channel whose
`approvers` names a team still counts no person's yes, by this change and
on the bolt: a person's move counts today on a channel that names no
`approvers`, through the members its policy lists.
