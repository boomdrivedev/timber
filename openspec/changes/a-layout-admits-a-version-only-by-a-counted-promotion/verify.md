# Verify: a-layout-admits-a-version-only-by-a-counted-promotion

The verify stage checked `change/a-layout-admits-a-version-only-by-a-counted-promotion` at
`ee6bfe3f`, which is cut from `bolt/a-members-passkey-yes-moves-a-channel` and
holds that bolt at `ed2c6c2a` (2.10).

**Verdict: the work holds. The change is ready to archive.**

## The whole checks

Each layer ran once, inside `devenv shell`, on the branch as it stands.

| Layer | Command | Outcome |
|---|---|---|
| `check-static` | `moon run ':#check-static'` | Passed: 19 tasks (10 replayed from cache), 108 s |
| `check-fast` | `moon run ':#check-fast'` | Passed: 50 tasks (10 replayed from cache), 249 s |
| `check-tools` | `moon run ':#check-tools'` | Passed: `cli:tools`, 45 tests passed, 0 failed, 208 s |

`check-tools` filters out 8 tests: the `live::` tests. Its script skips them by
design (`--skip live::`). The binary-tier modules that this change touches all
ran and passed: `cli::`, `serve::` and `cargo_served::`.

## OpenSpec

- `openspec instructions apply --change a-layout-admits-a-version-only-by-a-counted-promotion --json`
  gives `state: all_done`: all 16 tasks are done.
- `openspec validate a-layout-admits-a-version-only-by-a-counted-promotion --strict`
  answers that the change is valid.

## Tasks

| Task | Where the work is |
|---|---|
| 1.1 | `check::member` in `crates/timber-core/src/check.rs`. `check::signed` calls it. Its test is `the_member_test_refuses_a_persons_move_by_a_host_key_and_passes_a_members_and_the_policys` in `tests/core/check.rs`. |
| 1.2 | `check::build_record` and the free function `unbuilt` in `check.rs`. `Judging::built` calls it. Its test is `the_build_record_over_two_artifacts_refuses_the_second_made_in_a_run_on_another_branch`. |
| 2.1 | `RenderAsk::branch` is filled from `CheckoutAsk::branch` in `layouts` and from `MissAsk::branch` in `miss`. `Located::artifacts` is filled by `locate`. |
| 2.2 | `render::judge` takes the governed branch. For a promotion, it calls `check::kind`, `tell_run` through the required claim's signers, `check::member`, `check::ran` and, for `ci`, `check::build_record` at the promotion's claim's revision. It reads the claims of the other artifacts only at that step (`index_claims`). It renames `kindless` to `uncounted`. The `counted` helper is in `tests/core/render.rs`. |
| 2.3 to 2.5 | The `ci`, `person`, two-promotion, unnamed-signer and host's-trust tests in `tests/core/render.rs`. |
| 2.6 | Counted fixtures in `commands/sync.rs`, `serve/serving_process.rs` and `command_line.rs`. |
| 2.7 | The counted fixture of the promoted publish in the binary tier's `serve.rs`. `cli.rs` is the bolt's, which keeps no `published` fixture and holds no version by a promotion (2.10). |
| 2.8 | `cargo_served.rs` signs each promotion as a member's `person` move through the keyless stand-in's device. It refuses the version that only the host key moved. |
| 2.9 | `site/src/content/docs/guides/integrations/projections.mdx`. |
| 2.10 | The merge `5877db14`. `render.rs` keeps 2.1's and 2.2's work on the bolt's tests, and 2.3 to 2.5's tests whole. The 1.1 test in `tests/core/check.rs` uses the bolt's world. |
| 3.1 | `attach_counted_promotion` in `crates/timber-conformance/src/world.rs`. The layouts' group attaches through it. |
| 3.2 | The scenarios "a ci promotion counted as its move over the fakes" and "a person promotion counted as its move over the fakes" in `core/layouts.rs`. Each cites 47 and 9. |
| 3.3 | The scenario "one move refused alike by an apply and a layout" in `core/check.rs`. It cites 9 and 47. |
| 4.1 | `a-layout-counts-a-move-on-the-branch-its-sync-runs-for@bcf578380946`. `boom show` answers it as proposed. It waits for a person to accept it. |

## Requirements and scenarios

### consumer-layouts

- **A layout counts a `ci` promotion only from a run on its governed branch.**
  Met by `check::ran` as `judge` calls it with `RenderAsk::branch`.
  - *main's workflow moved the version*: `a_ci_promotion_made_in_a_run_on_main_with_the_build_record_holds_the_version`.
  - *A host key's move*: `a_host_keys_ci_promotion_is_refused_its_move_made_in_no_run`. It is also refused at sync in `cargo_served`.
  - *A promoter's run on another branch*: `a_ci_promotion_made_in_a_run_on_dev_is_refused_naming_the_run_and_main`.
  - *A consumer whose governed branch is another*: `a_ci_promotion_on_main_is_refused_where_the_sync_runs_for_trunk`.
- **A layout counts a `ci` promotion only on the version's build record.**
  Met by `check::build_record` over every artifact of `Located::artifacts`,
  in the index's order.
  - *A version built on a laptop*: `a_version_built_on_a_laptop_is_refused_naming_its_first_artifact`.
  - *The notes without the build record*: `notes_without_the_build_record_are_refused_naming_the_notes`.
  - *A build record made at another revision*: `a_build_record_made_at_another_revision_is_refused_naming_the_first_artifact_and_its_run`.
- **A layout counts a `person` promotion only by a member's signature.**
  Met by `check::member` and by `check::ran`, which refuses a person's move
  made in a run with `PersonInRun`. Neither asks for a build record.
  - *A member's move*: `a_members_person_promotion_holds_the_version_reading_no_other_artifacts_claims`.
    The test asserts that the store is asked nothing more.
  - *A person's move by a host key*: `a_host_keys_person_promotion_is_refused_naming_it_and_that_a_member_signs`.
  - *A member's signature told as made in a run*: `a_members_signature_told_as_made_in_a_run_is_refused_naming_it_and_the_run`.
- **A promotion that counts for nothing is named beside the refusal.**
  Met by `uncounted`, which joins each refusal's `Why` into the words of
  `VersionWanting`.
  - *Two promotions, each counting for nothing*: `two_promotions_each_counting_for_nothing_are_both_named_and_why`.
  - *A promotion by a signer the claim does not name*: `a_promotion_by_a_signer_the_claim_does_not_name_goes_unnamed`.
- **Modified: the publisher's policy, the held versions, the given, and the asker's kind.**
  The tests that hold a version by a promotion now attach it through
  `counted`, a move that each apply counts. The tests in the `check-fast` run
  above pass.
  - *A host reads what it moved itself* and *A host's own key moves nothing a layout admits*: `under_the_hosts_trust_its_own_workflows_move_is_held_and_its_keys_is_refused`.
  - The scenarios for the asker's kind keep their tests. The held case attaches through `counted`.

### move-checks

- **A layout's admission counts a promotion through the checks of a move.**
  `judge` and each apply call the same `check::member`, `check::ran` and
  `check::build_record`, and a layout's words are the `Why` of those checks.
  - Both scenarios are met by "one move refused alike by an apply and a
    layout". The apply's refusal of a head made on `dev` and the layout's words
    are asserted equal. The refusal of the follow names the notes, the branch
    and the revision, and the layout's words are asserted equal to it.

The conformance world of the checks' group names its promoter `ci`, where the
scenario names it `main`. The test still covers the scenario's substance: a
`ci` move by one of `beta`'s promoters, made in a run on `dev`, is refused
naming that signer, the branch `main` and the run on `dev`.

### conformance-suite

- **The layouts' group holds a promotion counted as its move.** Met by
  `attach_counted_promotion` and the two new scenarios. In the `ci` scenario,
  1.0.0 is held. 1.1.0, 1.2.0 and 1.3.0 are refused, and the words name the
  artifact with no build record, the move made in no run and the run on `dev`.
  In the `person` scenario, `chuck`'s version is held. `desk`'s version is
  refused as no member's.

## Findings

None block the archive.
