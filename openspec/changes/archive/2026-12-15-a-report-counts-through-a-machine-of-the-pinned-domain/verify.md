# Verify

The change `a-report-counts-through-a-machine-of-the-pinned-domain`, verified on
`change/a-report-counts-through-a-machine-of-the-pinned-domain` at `a1b26439`,
against `bolt/timber-keeps-each-accounts-ledger-of-keys`. Verdict: the work
holds, and the change is archived.

## The checks

`sluice exec bolt/timber-keeps-each-accounts-ledger-of-keys`, run once with no
command, ran the checks for what the branch touched since `bf3940f`. It exited
0, with 17 tasks passed and their results recorded for `a1b2643`:

- `root:format`, `root:lint-cargo-deny`
- `nix:typecheck`
- `cli:lint`, `cli:typecheck`, `cli:ledger-generated`, `cli:schema-generated`
- `conformance:lint`, `conformance:typecheck`
- `core:lint`, `core:typecheck`
- `fakes:lint`, `fakes:typecheck`
- `seams:lint`, `seams:typecheck`
- `verify:lint`, `verify:typecheck`

The gate runs no test, so this stage ran none. The tests named below were
read against the code. They were not run here.

## OpenSpec

- `openspec instructions apply --change a-report-counts-through-a-machine-of-the-pinned-domain --json`
  gives `state: all_done`. All 11 tracked tasks, 1.1 to 5.4, are done.
- `openspec validate a-report-counts-through-a-machine-of-the-pinned-domain --strict`:
  `Change 'a-report-counts-through-a-machine-of-the-pinned-domain' is valid`.

## Requirements and scenarios

### policy-file

| Requirement / scenario | Work |
|---|---|
| A signer names every machine of a pinned domain: every machine of the local domain; a pin changed in the checkout alone | `every_machine` in `crates/timber/src/profiles/policy/file/mod.rs` reads the key `machines`. It answers the table's name as `id`, the root as `verified_by`, and `Machines { root, domain }` from the pinned domains of the revision it reads. Tests: `a_signer_of_every_machine_names_every_machine_of_the_local_domain_for_a_report_alone`, `a_signer_of_every_machine_names_the_machines_of_the_landed_revisions_domain` |
| A signer of every machine names a root that pins a domain: a root no table names; a root of a trusted root's file | Refused when no root of `domains` has that name. The refusal says either that no `[roots]` table holds the root or that the root's table names a trusted root's file. Tests: `..._under_a_root_no_table_names_is_unreadable`, `..._under_a_trusted_roots_file_is_unreadable` |
| A signer of every machine claims a report alone: a promotion; a check | Refused for `checks`, and for any kind that is not `report`, naming the kind. Tests: `..._given_a_promotion_is_unreadable_naming_it`, `..._given_a_check_is_unreadable_naming_checks` |
| No require names a signer of every machine | `claims_of` refuses a held signer that has `machines`, naming the table and the signer. Test: `..._named_by_a_require_is_unreadable_naming_its_table` |

### installation-reports

| Requirement / scenario | Work |
|---|---|
| A machine's report counts by its standing key for its instance: own key; another machine's key; revoked; entry counting for nothing; owner's key; KMS key | `machines::listings` in `crates/timber-core/src/machines.rs` replays the host's ledger with `domain::read`. It finds the principal of kind machine with the given id and lists each key that stands. `newest_of` in `after.rs` tells each report by those listings when it is given a machine. Tests in `tests/core/machines.rs` `count::`: `the_machines_own_key_...`, `another_machines_key_...` (stays attached), `a_revoked_keys_report_...` (stays attached), `a_key_whose_entry_counts_for_nothing_...`, `an_owners_key_...`, `a_machines_key_in_a_key_service_...` (KMS half with no client); `listings::` covers each listing case |
| A report counted through every machine names its machine | `Counted.machine` (`CountedMachine { name, id }`), omitted from JSON when it is none, and carried by status's `Runs.machine`. Test: `the_machines_own_key_counts_its_report_through_every_machine_naming_it` checks the name, the id (the leaf of the machine's first key event) and the JSON |
| An installation no roster gives a machine counts no machine's report: a machine's report of srv; another reporter beside | When no machine is given, `newest_of` reads no ledger. When every reporter is a signer of every machine, it answers absent, saying "no roster gives `<installation>` a machine". Otherwise `tell` sets those signers aside. Apply, status, the policy's move and `check.rs` hand `None`. Tests: `a_machines_report_of_an_installation_no_roster_gives_it_is_absent_and_no_ledger_is_read`, `another_reporter_beside_every_machine_counts_with_no_ledger_read`; both check that `fakes.domain.calls()` is empty |
| A count with no copy of the pinned domain's ledger is unreadable: another domain; no ledger | `listings` answers unreadable naming the signer, the root and the pinned digest. It adds the ledger's own words, says that the host holds no copy, or names both digests. Tests: `count::a_host_of_another_domain_...`, `count::a_host_with_no_ledger_...`, and the three `listings::` tests of unreadable answers |
| Every other check passes over a signer of every machine: acceptance beside; an after channel | `tell_run` in `verify.rs` sets aside each listing for which `every_machine` is true, before any profile is asked. Tests: `other_checks::a_provenance_laptop_made_is_accepted_beside_every_machine`, `other_checks::an_after_channel_only_every_machine_may_report_for_refuses_naming_the_report`; both check that no profile was asked about the root's listing |

### key-service-signer

| Requirement / scenario | Work |
|---|---|
| A listing that carries its key's public half is told by it: told with no service; a half of another key; a half that is no P-256 key | `told_by_carried` in `crates/timber-verify/src/profiles/signer/kms.rs` reads the carried `ecdsa-sha2-nistp256` line as a P-256 key and checks the DER signatures over the PAE. A key of the wrong type is unreadable, naming the listing. When every listing carries a half and none made the envelope, verify is refused. The binary's profile in `crates/timber/src/profiles/signer/kms/mod.rs` tells a carried half before it opens a KMS session, and opens none for such a listing. Tests: `a_carried_public_half_tells_with_no_service`, `a_carried_half_of_another_key_is_refused`, `a_carried_half_of_no_p256_key_is_unreadable`, and `a_carried_public_half_reaches_no_kms` over the KMS stand-in |

### seam-contracts

| Requirement / scenario | Work |
|---|---|
| The seams define a signer of every machine: read back; a key's listing keeps its bytes | `NamedSigner.machines: Option<Machines>` and `ListedMachine` in `crates/timber-seams/src/claim.rs`, each omitted when it is none, with values in `arbitrary.rs`. Tests: `a_signer_of_every_machine_reads_back_as_written`, `a_keys_listing_writes_no_machines` |
| The binding holds the host's trust domain's ledger: opens no ledger; makes none | `Seams.domain: Box<dyn domain::Ledger>`. `bind_in` binds `LocalLedger::at(&place.state)`, which is opened at its first read. The fakes and the conformance world bind `FakeDomainLedger`. Tests: `a_binding_for_status_opens_no_ledger_another_process_holds`, `a_binding_for_apply_makes_no_ledger_in_its_state_folder` |

### command-line

| Requirement / scenario | Work |
|---|---|
| Policy shows each signer of every machine under its root: every machine of local shown; a pinned root no signer names | `domains` in `crates/timber/src/commands/policy.rs` writes `every machine of it reports through <signer>` under each root. It takes the signers of the layout whose `machines.root` matches that root. The JSON is the core's answer. Tests: `policy_shows_every_machine_of_a_root_beneath_it`, `policy_shows_nothing_beneath_a_root_no_signer_of_every_machine_names` |

## Docs and Boom

- `site/src/content/docs/guides/integrations/signers.mdx` has a section on a signer of every machine. `root:format` passed over it in the gate.
- `boom show a-machines-report-is-told-by-its-own-keys-in-the-hosts-ledger` gives version `730d1e6cf1c9`, proposed in entry 5336. Its source is `a-policy-signer-names-every-machine-of-its-domain-for-reports@899f6acd1d7e`, and its origin is this change's `design.md`. It waits for the person to accept it.
