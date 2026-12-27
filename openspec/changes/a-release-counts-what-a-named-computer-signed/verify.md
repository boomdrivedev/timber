# Verify: a-release-counts-what-a-named-computer-signed

Verified on 2026-12-26 against
`change/a-release-counts-what-a-named-computer-signed` at `08c15f924`, on
`bolt/timber-next` at `3ff550b54`. The checks pass, every task is done and
the change is valid, but **one scenario of `move-checks` is not met**, so
the change is not archived.

## What falls short

`move-checks`, "An earlier pass counts only through a listed signer's
replay", scenario "A replay by no listed signer": the pass must not count.
Through a publish it does.

- `Run::by_task` in `crates/timber-core/src/publish.rs` gives the provenance
  every verdict of the build, counted or not.
- `Carried::from_landing` in `crates/timber-verify/src/provenance.rs` drops
  the verdict's `replays`.
- `Recorded::from(&Carried)` in `crates/timber-verify/src/told.rs` then has
  no replay to ask about, so `stands` answers yes in every check of a move,
  in a layout and in `verify`.

Design 7 rests on the publish saying which of its passes count for its
version. It does not say so today.

Shown by a test written for this and then removed, over the world of
`counted.rs`, with real keys and the landing's own reader:

- The policy lists `studio` and `mini` for `cli:dist`, and `[acceptance]`
  requires it of `mini` alone.
- `studio` ran and passed `cli:dist` for the landing. `mini` passed it on
  the same key and system for another commit.
- With no replay recorded, `beta` is refused: "the requirement in the policy
  at aa72690b does not name the signer that made it".
- With a replay by a key that the policy does not list, and nothing else
  changed, `beta` moves to 0.2.0.

So anyone who can write a run record can bring an earlier pass that meets a
requirement. The pass must be a genuine one by the required signer, on the
same key, check and system, beside another pass of that build that counts.

The existing tests miss it. `an_earlier_pass_meets_a_check_only_through_a_listed_signers_replay`
asks a channel's required check, which reads the landing, and
`result_by_counts_a_replayed_pass_through_a_listed_signers_replay` hands the
replays in. None goes through a provenance.

## The checks

`sluice exec bolt/timber-next`, run once: exit 0, 25 tasks passed, one of
them replayed, and 24 results recorded for `08c15f9`. Tests passed:
`verify` 380 and 3, `seams` 136, `fakes` 46, `conformance` 43 and 11,
`command` 1544 and 64, `site` 42, `verify:module` 25. `core:test` passed too.

Not run here:

- `cli:dist-*` and `site:release`, which sluice left out since they run only
  in `forge`.
- `check-tools`, which no gate requires. Task 6.4's assertions are in it.

## OpenSpec

- `openspec instructions apply --change ... --json`: `all_done`, 32 of 32.
- `openspec validate ... --strict`: valid, exit 0.
- `openspec archive`: not run.

## The other requirements

Read against the code and the tests that the checks ran; no other gap found.

| capability | held by |
|---|---|
| host-key-signer | `signing_name_*`, `listing_of_*`, `fingerprint_of_*`, `a_verdict_that_timber_signs_is_no_result`, `sluices_example_is_kept_as_sluice_signed_it` |
| seam-contracts | `told_as_*`; the seam's defaults for a listing and a fingerprint, which no test asks of the workflow's profile |
| seam-fakes | `signed_as_*` |
| sluice-landing | the replay tests of `records.rs` |
| attestation-verification | `told_as_*`, `own_key_is_not_counted_by_verify`; a provenance by no listed signer is held by the `Vouching` that a move asks too, and no test asks `verify` for it |
| consumer-layouts | `a_layout_holds_a_version_only_on_a_result_that_says_its_check_passed` |
| version-checks | `a_computers_pass_*`, `uncounted_pass_*`, `an_earlier_pass_meets_a_check_only_through_a_listed_signers_replay` |
| publishing | `a_computers_files_*`, `uncounted_files_*`, `a_publish_takes_the_archive_of_the_pass_that_counts`, `refused_*` |
| move-checks, the rest | `a_listed_computers_result_is_released`, `refused_*`, `moves_nothing_*`, `own_key_*`, `judging_*`, `uncounted_*`, `result_by_*`, `an_apply_holds_a_result_that_its_move_names_to_the_judging_policy`, `a_result_counts_only_in_a_provenance_that_a_listed_signer_made` |
