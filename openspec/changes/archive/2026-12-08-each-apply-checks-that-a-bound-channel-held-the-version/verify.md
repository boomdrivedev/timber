# Verify: each-apply-checks-that-a-bound-channel-held-the-version

This report checks the work on
`change/each-apply-checks-that-a-bound-channel-held-the-version` at
`929ef07d` against this change's proposal, design, three delta specs and
tasks. The branch was cut from
`bolt/timber-keeps-each-drives-releases-in-its-store` at `249f18a5`,
which is still the bolt's head.

**The work holds, and the change is archived.** The whole checks pass,
every task is ticked, and every requirement and scenario of the three
delta specs is met in the tree and held by a test.

## The checks

Run once each, on the branch as it stood at `929ef07d`, the tree clean,
as `CLAUDE.md`'s layers name them. `check-fast` holds every task that
`check-static` tags.

| check | answer |
|---|---|
| `devenv shell -- moon run ':#check-fast'` | exit 0. 45 tasks completed, 7 of them replayed from moon's cache (`nix:lint`, `root:lint-actionlint`, `root:lint-biome`, and the lint and typecheck of `fakes` and `seams`, whose inputs this change does not touch). Run afresh among the rest: `root:format`, `root:specs`, `root:changes`, every crate's typecheck and test, `core:lint`, `cli:lint`, `conformance:lint`, `conformance:coverage`, the plugins' tasks and `site:build`. 11 test binaries ran 1735 tests: 1735 passed and 0 failed (`core:test` 576 and 24, `cli:test` 888 and 54, `conformance:test` 37 and 37, `seams:test` 116). |
| `devenv shell -- moon run ':#check-tools'` | exit 0. 1 task completed, `cli:tools`, run afresh in 1m 56s: 182 tests passed and 0 failed, 14 filtered out by the task as the tier names them. |
| the coverage check, `conformance:coverage` | 145 clauses: 124 cited and 21 pending, read at boomdrivedev/blueprints `fecf4d9`. 37 is cited. |
| `devenv shell -- openspec instructions apply --change each-apply-checks-that-a-bound-channel-held-the-version --json` | `state: all_done`, 6 of 6 tasks done |
| `devenv shell -- openspec validate each-apply-checks-that-a-bound-channel-held-the-version --strict` | valid |

## The tasks

Tasks 1.1 to 2.4 are all ticked, 6 of them, and each one's Verify holds:

- 1.1: `check::held_by(ledger, listed, index)` is in
  `crates/timber-core/src/check.rs`, beside `moves_from`. It answers `Ok`
  before any read where `listed.bound_to()` is none; otherwise it reads
  the bound channel's chain, an absent chain holding nothing and one
  answered as last read serving, and answers refused `Why::NeverHeld`
  sourced at `Source::new(Seam::Ledger, BOUND)`, as `moves_from` is. Its
  doc comment names `a-channel-is-its-component-and-its-name`. The
  private `held_by` is gone from `ledger.rs`, and `ledger::moved` calls
  `check::held_by` where it called it, after the version is resolved and
  before its build record (design 2).
- 1.2: `tests/core/check.rs` holds the five cases:
  `a_version_the_bound_channel_moved_to_and_has_since_left_counts`,
  `a_version_no_promotion_of_the_bound_channel_moved_to_is_refused_naming_both`
  (the refusal's seam and words checked),
  `a_bound_channel_the_ledger_holds_no_chain_of_holds_nothing`,
  `a_bound_channels_chain_answered_as_last_read_serves` and
  `a_channel_bound_to_none_counts_with_no_chain_read`, which checks
  that no `LedgerOp::Chain` call is made. All passed.
- 2.1: `apply.rs` calls `check::held_by(seams.ledger.as_ref(), &listed,
  &index)` after `check::moves_from` and before `check::Judging::read`,
  with `refusing` already naming the version and the index. Step 4's
  comment, the doc comment of `applying` and the module's doc comment
  say so and name `a-reconciler-verifies-before-every-apply` and
  `a-channel-is-its-component-and-its-name`.
- 2.2: `tests/core/apply.rs` holds the five cases, each head appended
  to the fake ledger directly:
  `a_head_its_bound_channel_never_held_is_refused_naming_both_and_recorded`
  (the target asked nothing, one refusal of `Act::Apply` naming the
  environment, the channel, the version, the index and the refusal's
  words), `a_head_its_bound_channel_held_and_has_since_left_is_handed_the_target`,
  `the_head_of_a_channel_an_after_makes_its_bound_channel_never_held_is_refused_naming_both`,
  `a_head_that_moves_from_elsewhere_to_a_version_never_held_is_refused_for_where_it_moves_from`
  (refused `Why::MovesFrom` with no chain read for `beta`) and
  `an_environment_on_a_channel_bound_to_none_reads_no_chain_but_its_own`.
  All passed.
- 2.3: `crates/timber-conformance/src/core/apply.rs` plays `a head its
  bound channel never held stops the apply`, citing 37, below the
  group's other scenarios. `stopped` checks the refusal's `Why`, that
  the target was asked nothing, and that the keeper's last refusal is of
  `Act::Apply`. The group's doc comment names the new case and
  `a-channel-is-its-component-and-its-name`.
  `fakes::the_core_applies_over_the_fakes` passed.
- 2.4: `how-it-works.mdx`, `design.mdx`, `roadmap.mdx`,
  `guides/integrations/ledgers.mdx` and
  `guides/integrations/surfaces.mdx` each list, where they list what an
  apply checks, that for a bound channel the channel it is bound to held
  the version, after where the head moves from and before the claims its
  version carries. `site:build` passed.

## The specs

### move-checks

- **A bound channel's move is to a version its bound channel held**
  (added). The one function `check::held_by` is called by the move
  (`ledger::moved`, which `timber promote` and `timber follow` run) and
  by each apply.
  - *A head to a version the bound channel never held*:
    `apply::a_head_its_bound_channel_never_held_is_refused_naming_both_and_recorded`
    and the conformance scenario.
  - *A head to a version the bound channel has since left*:
    `check::a_version_the_bound_channel_moved_to_and_has_since_left_counts`,
    and at apply
    `apply::a_head_its_bound_channel_held_and_has_since_left_is_handed_the_target`.
  - *The head of a channel an after makes*:
    `apply::the_head_of_a_channel_an_after_makes_its_bound_channel_never_held_is_refused_naming_both`.
    The fake policy's `after` binds the channel with its `after` list,
    as an `after` in the policy file makes it.
  - *A person's move to a version the bound channel never held*:
    `ledger::a_version_the_bound_channel_never_held_is_refused_naming_it`
    (no write, no chain of `stable`) and the conformance scenario
    `a_bound_channel_takes_what_its_bound_channel_held` in
    `src/core/promotion.rs` (nothing written or signed). Both passed
    with the call now in `check.rs`.
  - A chain read as last read serves:
    `check::a_bound_channels_chain_answered_as_last_read_serves` and
    `ledger::a_version_the_bound_channel_held_and_left_moves_the_channel_from_a_chain_read_as_last_read`.

### environment-apply

- **Apply checks that a bound channel held the head's version**
  (added). The order in `applying` is the signer, the run, where the
  head moves from, what the bound channel held, then the version's
  claims, as the requirement says.
  - *A head stable's bound channel never held*, *A head beta held and
    has since left*, *The head of a channel an after makes*, *Where the
    head moves from is checked first* and *A channel bound to none reads
    no other chain*: each is the test of task 2.2 with its name, listed
    above.
- **Apply judges the head's claims before it hands over the version**
  (modified to "once every other check of its move is made"): the
  judgment comes after `held_by` in `applying`. Its two scenarios are
  the existing tests, unchanged, and passed.
- **Apply checks the head moves from where its predecessor moved to**
  (modified): the sentence that apply checks no bound channel's history
  goes, and its three scenarios are unchanged. The code no longer
  checks the head alone, as the added requirement asks.

### conformance-suite

- **Apply over the fakes** (modified): the group cites 37 among 9, 31,
  35, 40, 42, 88, 90 and 136, and plays *A head its bound channel never
  held stops the apply* as task 2.3 reads above. The group's four other
  scenarios are unchanged. The separate requirement "The register after
  the Nix cache target" is not touched by the delta and stays.

## Notes

- The claim `each-apply-checks-the-whole-move-it-runs@cca870a90b18`,
  proposed when the design was written, is now accepted (entry 3603).
  The code's comments name only the claims that were accepted then, as
  design 5 says, and they hold: the new claim's bound-channel part is
  the check this change makes. Naming it in a comment is not a
  requirement of this change.
- The check of a person's move's passkey and the narrative's paragraph
  stay out of scope, as the proposal says.
