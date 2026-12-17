# Verify: timber-publishes-where-sign-in-names-and-records-the-registry

Verified on `change/timber-publishes-where-sign-in-names-and-records-the-registry`
at `14509b3c`, against `bolt/timber-publishes-to-the-registry-sign-in-names`
at `88c6fcd7`.

## Outcome

The work holds. The checks pass, every task is done, the change
validates strictly, and every requirement and scenario of its ten delta
specs is met by the code. No MODIFIED requirement drops a scenario of
its main spec. The change is archived.

## The checks

`sluice exec bolt/timber-publishes-to-the-registry-sign-in-names`, run
once with no command, outside the devenv shell with the host's sluice
0.133.0, ran the checks the worktree's changes affect since `88c6fcd`:
`root:format`, `nix:lint`, `nix:typecheck`, `cli:schema-generated`, and
lint and typecheck of `seams`, `fakes`, `core`, `verify`, `conformance`
and `cli`. **Passed: 16 tasks, exit 0.** The results are recorded under
their keys for `14509b3`.

## OpenSpec

- `openspec instructions apply --change timber-publishes-where-sign-in-names-and-records-the-registry --json`:
  state `all_done`, 16 of 16 tasks done.
- `openspec validate timber-publishes-where-sign-in-names-and-records-the-registry --strict`:
  `Change 'timber-publishes-where-sign-in-names-and-records-the-registry' is valid`.
- Each MODIFIED requirement, its renamed ones read under their old names,
  keeps every scenario of `openspec/specs/<capability>/spec.md`:
  `host-bindings` (7 of 7, one added; 1 of 1), `drive-store` (1, one
  added), `host-record` (4), `move-checks` (4), `promotion` (2; 1),
  `installation-apply` (2, one added), `github-release-target` (2, one
  added; 1; 2) and `attestation-verification` (2). The archive drops
  none.
- Task 5.3: `boom show timber-binds-a-jobs-registry-from-its-trade-and-reads-each-version-by-its-record`
  answers the decision proposed (`709bd305e8c3`, in entry 6397), binding
  timber, naming `a-published-version-stays-where-it-was-published@34e1ca977684`,
  `timber-binds-the-registry-of-the-checkouts-drive@172500e05fa2` and
  `an-outside-registry-is-reached-with-the-callers-own-credential@3432175d8f90`.
  No version is accepted: it waits on the person.

## Requirements and scenarios

Each scenario was traced to the code that does it and the test that
asserts its THEN. Each one below is met.

| Spec | What holds it |
|---|---|
| version-stores, a version read in the store its record names | `timber-core/src/stored.rs`: `of_version`, `of_index` and `of_tag` find the record in `drive_store.published` and open its store through `seams.stores`. `check::locate` reads through them, and `apply` reopens the judged store. Tests: `a_version_is_judged_in_the_store_its_record_names_and_not_in_the_bound_one`, `a_persons_move_to_a_version_recorded_in_first_reads_its_claims_in_first_alone`, `the_head_recorded_in_first_is_judged_there_and_handed_over_naming_first`, and the conformance scenarios "a version published before the registry changed" and "an apply of a version in another store". |
| version-stores, a record's store opened for the checkout's repository | `profiles/store/recorded.rs`: `Recorded::open` binds `registry <host>/<root>` for the repository, `layout <path>` with `Layout::open`, never made, and answers any other text unreadable naming it. Tests: `a_recorded_registry_is_read_under_its_root_for_the_checkouts_repository` (`r1/acme/site`, no repository made), `a_recorded_layout_that_is_not_there_is_unreadable_naming_it_and_made_nowhere`, `a_store_of_no_form_is_unreadable_naming_it` (`tape /dev/st0`, `registry, ghcr.io/acme/app`), and the conformance scenarios of the same names. |
| version-stores, a version with no record | `stored::resolved` resolves the name in the bound store, its absent answer naming the name, so `unbound` answers absent naming the tag. Tests: `a_version_with_no_record_resolves_its_name_in_the_bound_store`, `an_unbound_store_answers_absent_naming_the_tag`, `a_version_with_no_record_reads_the_bound_store_as_before`, and the conformance scenarios "a drive of no account" and "an account's drive". |
| version-stores, a recorded store that no longer serves the version | `check::served` answers `Why::Unserved { store, index }` where a recorded store reads the index absent, and the move, the policy's move and the apply go through `refused::recorded`. Tests: `a_move_whose_recorded_store_serves_no_index_is_refused_naming_both_and_recorded`, `a_channel_is_refused_naming_a_recorded_store_that_serves_no_index`, `a_recorded_store_that_serves_no_head_refuses_the_apply_and_asks_the_target_nothing`, and the conformance scenarios "an owner deleted the version" and "an apply of a version the store lost". |
| version-stores, a later claim only in its version's store | `promotion::mirror` attaches beside `to.index` in `of_index`'s store; apply attaches its report and the re-attached one in `c.store`. Tests: `a_promotions_claim_is_attached_in_its_versions_store_and_no_other`, `the_heads_report_is_attached_in_first_alone`, `a_recorded_store_that_takes_no_write_leaves_the_promotion_in_the_chain_with_its_refusal`, and the conformance scenarios "a promotion's claim", "a report" and "a store that takes no write". |
| version-stores, a channel's name moved in its version's store | `repair::follow` moves the name in the head's version's store. Tests: `a_channel_moved_across_two_stores_is_named_in_each_versions_own`, `an_accounts_drive_with_no_chain_and_an_unbound_store_walks_nothing`, and the conformance scenario "a channel moved across two stores". |
| ci-job-sync, a job's trade names its drive's registry | `job.rs`: `JobRegistry::of` reads `Named` where `Registry::new` takes the string, `None` for `null`, and `Unnamed` with the value otherwise; `JobSync` keeps the newest answer's in a shared cell. Tests over the loopback cloud, each trade given its token: `a_trades_registry_is_kept_as_the_jobs_and_names_no_failure` (the four scenarios) and `a_second_trades_registry_replaces_the_firsts`. |
| host-bindings, the file's store binds a drive of no account | `bind_in` reads `[store]`, else the given layout, only where the drive is no account's or the command is sync. Tests: `a_jobs_publish_of_local_binds_the_files_store_and_makes_no_trade`, `a_host_with_no_host_toml_binds_its_files_layout_for_a_publish_of_d1`, and the file's earlier tests, kept. |
| host-bindings, an account's drive in a job | `signed_in_registry` binds `JobRegistry::Named` as `[store] registry` binds one, after `client.reach()` for publish, rebuild, push, `push --left` and prune. Tests: `a_jobs_publish_of_an_accounts_drive_binds_its_trades_registry_and_not_the_files` (the store `registry localhost:5000/acme/shop`, the root bound for `Acme/Site`), `a_jobs_push_of_an_accounts_drive_reaches_its_store_in_binding` (one trade made before anything). |
| host-bindings, no registry; the cloud names none | `None` binds an `Unopened` store and roots refused `Why::NoRegistry { drive }`; publish meets it at `carry::root`'s `roots.bound()`, after the landing check and before any build, and `publish` records the refusal. `Unnamed` is unreadable naming the cloud's origin and the value. Tests: `a_job_whose_account_names_no_registry_binds_a_store_refusing_each_put` (the put and `roots.bound()` refused naming `d1` and the account's settings), `a_job_whose_cloud_names_no_registry_is_unreadable_naming_the_cloud`. |
| host-bindings, an attached host | Outside a job, `Accounts::naming(drive)` answers the `host.toml`, and the five writing commands are unreadable naming the drive and the host's sign-in before anything is opened. Test: `an_attached_hosts_publish_of_an_accounts_drive_is_unreadable_naming_the_drive`, over all five commands, the layout never made. |
| host-bindings, a reader of an account's drive; a consumer's layout | promote, follow, apply, verify and status bind an `Unopened` store named `unbound`; sync binds the file's store whatever the drive. Tests: `a_jobs_promote_of_an_accounts_drive_binds_the_store_unbound_and_opens_no_file_store`, `an_attached_hosts_sync_of_an_accounts_drive_binds_the_files_layout`. |
| host-bindings, timber reads no registry variable | No variable is read for a store. Test: `a_jobs_timber_registry_changes_no_binding`. |
| drive-store, host-record | The `Published` event's and the record's `store` is the binding's `store`, now `registry <host>/<path>` for an account's drive in a job; no schema changes (`cli:schema-generated` passed). |
| move-checks, promotion, attestation-verification | `check::locate`, the policy's moves (`follow`, `after`) and `verify` take the index and store from the record first. Tests: `timber_follow_names_the_index_its_record_names_and_reads_it_in_that_store`, `a_move_on_reports_judges_the_reported_index_in_its_recorded_store`, `a_signed_move_judges_its_index_in_the_store_the_indexs_record_names`, `a_version_recorded_in_first_names_its_index_and_reads_its_artifacts_there`. |
| installation-apply | `Verified` carries `store: Source`, filled from the judged record. Test: `the_head_recorded_in_first_is_judged_there_and_handed_over_naming_first`. |
| github-release-target | `profiles::target::bound` takes the binding's `Recorded`; each target and adapter opens `verified.store()`; `running` finds the latest release's version with `stored::of_tag_in`. Tests: `apply_reads_the_version_in_the_store_it_is_handed_and_asks_the_bound_one_nothing`, `the_latest_releases_version_recorded_in_first_is_read_there`, `a_tag_recorded_nowhere_and_named_in_no_store_is_unread_naming_it`. |

The site's `guides/integrations/stores.mdx` ("Which store a drive
binds", "Where a version is read") and `guides/self-hosting.mdx` say
each point that task 5.1 names, and the self-hosting publish workflow
that sets `TIMBER_DRIVE` writes no `[store]`. `nix/modules/options.nix`'s
`settings.store` says it binds the drives of no account.

## Notes

- The gate's layer, `check-static`, is what `sluice exec` ran: no test
  ran in this stage. The tests above are read, not run.
- The record of a publish refused for `Why::NoRegistry` rests on
  `publish`'s `recorded`, which already records every refusal of
  `publishing`. No test asserts that record for this refusal alone; the
  binding's test asserts the refusal at `roots.bound()`, which
  `carry::root` reads first.
