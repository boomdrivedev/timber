# Verify: each-signed-record-names-its-repository-and-component

At `6ead418206` the work holds the change, as read in the code, the tests,
the site and the specs. No test ran here. The whole tests are owed on the
Mac Studio, on the bolt's newest head.

## The checks

- `sluice exec bolt/timber-keeps-each-accounts-ledger-of-keys` was started
  once and ended by its own process ID before its verdict (exit 143), on the
  person's word that a bolt's tests run on the Mac Studio. Up to there
  `seams:lint`, `fakes:lint`, `verify:lint`, `core:lint`, `conformance:lint`,
  `command:lint`, `nix:typecheck`, `root:lint-biome`, `root:format`,
  `root:commits` and `root:lint-cargo-deny` had passed, the crates' lints
  from Moon's cache. `cli:lint` was still running and has no verdict.
- After the archive, `root:specs` and `root:format` pass.

Owed on the Mac Studio: the tests of `timber-seams`, `timber-fakes`,
`timber-verify`, `timber-core`, `timber-conformance` and `timber-command`,
the binary's with `--features tools --test end_to_end`; the site's build and
the check of its pages; and `cli:lint`.

## OpenSpec

- `openspec instructions apply --change … --json`: state `all_done`, 55 of
  55 tasks complete, none remaining. A task whose check is a test is done as
  written; its test did not run here.
- `openspec validate … --strict`: the change is valid.
- `openspec archive … --yes`: 44 requirements added, 12 modified, none
  removed, over 13 specs, `claim-names` new among them.

## Requirements and scenarios

Read in the code, with the tests that play them:

| spec | where the code holds it | tests |
|---|---|---|
| claim-names: what a claim names | `timber_seams::{address, naming}`, `timber_core::names::sign`, the one place where the core signs a claim | `names_address_*`, `names_signed_*`, `names_catalogued_*`, `names_own_*`, `names_fetch_of_no_repository_and_two_repositories_hold_it` |
| claim-names: what counts | `timber_verify::names` (`Own`, `ReadFor`, `tell_for`, `held`), `timber_seams::{taken, misnamed}`, `Judging::addressed` | `crates/timber-verify/src/names/tests.rs`, `names_head_*`, `names_missing_*`, `names_renamed_*`, `names_refusal_*`, and in the binary `names_of_one_repositorys_claims_count_for_nothing_in_another` |
| seam-contracts | `timber_seams::{envelope, catalogue, claim, moment, taken}`, `Roots::address`, `DriveStore::taken` | `envelope_*`, `names_lasting_*`, `names_taken_*`, the bindings' `names_*`, three scenarios of the drive store's suite |
| publishing, version-notes | `timber_core::publish`, `timber_verify::provenance` | `names_lasting_policy_*`, `names_lasting_notes_are_signed_in_slsas_layout`, `names_repeat_*`, `claim_form_reads_an_outputs_provenance_with_each_verdict`, `a_provenance_reads_back_from_its_envelope_carrying_each_verdict_byte_for_byte` |
| installation-reports | `timber_core::apply`, `timber_seams::moment` | `names_lasting_converged_at_*` |
| consumer-layouts | `timber_core::render::Publisher` | `names_hold_a_layouts_claims_to_the_indexs_repository`, `names_of_a_layouts_claims_*`, `names_missing_from_a_layouts_claims_count_by_the_drives_records` |
| attestation-verification | `timber_core::verify`, the command's rendering | `names_of_another_repository_are_told_with_both_in_the_answer`, `names_that_count_for_nothing_are_told_on_the_claims_line` |
| export-verification | `timber_verify::export::held_to_their_repositories` | `names_of_each_step_are_its_events`, `names_of_a_step_are_held_to_its_events_repository`, `envelope_forms_both_hold_in_an_export` |
| followed-moves | `timber_verify::followed` | `names_*` in `followed/judged/tests.rs`, the examples `a-chain-that-gains-the-names` and `another-repositorys-move` |
| host-key-signer, registry-store, serving-process | the host key's `keyid`, `names_of` in the layout and the registry store, protocol 14 | `envelope_as_a_store_holds_it_opens_in_a_public_library`, `envelope_of_*` in the layout, `reads_what_was_pushed_under`, `envelope_bytes_reach_the_serving_process_as_they_were_written`, `the_hello_names_protocol_14_*` |
| site | `site/src/content/docs/claims.mdx`, the redirects of `site/astro.config.mjs` | each redirect's anchor has its heading on the page, compared by reading; the page check is owed |

The work keeps `each-claim-that-timber-signs-names-its-repository-and-its-component@073e6f40211d`,
`absent-refused-and-unreadable-are-three-answers@828b967a760f`,
`a-reader-of-a-signed-claim-passes-over-a-member-it-does-not-know@a6f95c918d8f`,
`a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec` and
`timbers-claims-move-to-the-catalogued-kinds@97eec1b4b961`, as read.
