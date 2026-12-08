# Verify: a-promotion-that-names-no-askers-kind-counts-for-no-move

Verified on 2026-12-08 at `268ddcd1`, on the branch
`change/a-promotion-that-names-no-askers-kind-counts-for-no-move`.

**Verdict: the whole checks fail, and the change is not archived.** Two
fixtures still give a check a promotion that names no asker's kind, which
design decision 6 says a fixture that checks a move must not do. The
change goes back to its code stage. OpenSpec passes, and the code and the
tests that the change added meet its delta specs.

## The whole checks

Each layer ran once, as the repository's instructions name it, inside
`devenv shell`.

| layer | command | outcome |
|---|---|---|
| `check-static` | `moon run ':#check-static'` | passed: 17 tasks, 3 from the cache |
| `check-fast` | `moon run ':#check-fast'` | **failed**: `cli:test`, 886 passed and 2 failed. moon stopped `core:test`, `fakes:test`, `conformance:test` and `conformance:coverage` before they reported. `seams:test` (116), `root:specs` (52) and `site:build` passed |
| `check-tools` | `moon run ':#check-tools'` | **failed**: `cli:tools`, 180 passed and 2 failed. The 14 tests filtered out are `live::`, which the task skips by design |

### The failures

1. **`cli:test`, `crates/timber/src/commands/command_line.rs`:**
   - `sync_with_a_version_refused_prints_the_cores_answer_and_exits_1`
     (line 579): `left: [("pkg", "refused"), ("lib", "refused"), ("left-pad", "absent")]`,
     `right: [("pkg", "ok"), ("lib", "refused"), ("left-pad", "absent")]`.
   - `sync_whose_layout_cannot_be_refreshed_prints_what_it_holds_and_the_stores_words_and_exits_3`
     (line 645): the output begins "no passing verdict of 28fb4dd… names
     a build", not the text that the test expects.

   The cause: the test helper that pins a served version attaches the
   promotion for `pkg` with the body `Value::Null` (line 504, in the
   `if promoted` branch). A layout now counts a promotion only where its
   body is a promotion about the index that names its asker's kind
   (consumer-layouts delta). So `pkg 1.1.0` is refused. Task 3.2 changed
   the same fixtures in `sync.rs` and `serving_process.rs`, but not this
   one in `command_line.rs`.

2. **`cli:tools`, `surfaces::the_command_line_answers_from_the_one_core`
   and `surfaces::the_served_page_answers_from_the_one_core`:** the
   scenario `S11 the command line and the page answer each environment`
   (`crates/timber-conformance/src/core/surfaces.rs`) fails over both
   profiles with this refusal:

   ```
   the apply of srv answered Refused(Refusal { source: Source { seam: Policy, profile: "bound" }, why: NoAskersKind { channel: ChannelId { component: None, name: ChannelName("stable") }, claim: Digest("sha256:d891c0c4525fa5f7eef2b2147faef20c8c032eb5c4564f8e61f728a27b3f58cd"), signer: Some(SignerId("gate")) }, said: None, unrecorded: None })
   ```

   The cause: `FakeWorld::promote_fake`
   (`crates/timber-conformance/src/world.rs`, `asker: None` at line
   1208) appends a promotion by `gate` that names no asker's kind. S11
   then applies `srv` on that head. The refusal is the behaviour this
   change specifies. The fixture is the problem. `promote_fake` is also
   called from `core/after.rs`, `core/status.rs` and `core/surfaces.rs`.
   A caller that only reads a chain can keep the kind out, as decision 6
   says. A caller whose world then applies or moves from that head
   needs a promotion that names its kind.

Neither failure is in a test that the change wrote. Both are fixtures
that the change's own rule (design 6) covers and that no task named.
Each layer ran once, so `core:test`, `fakes:test`, `conformance:test`
and `conformance:coverage` have no result in this run.

## OpenSpec

- `openspec validate a-promotion-that-names-no-askers-kind-counts-for-no-move --strict`:
  the change is valid.
- `openspec instructions apply --change a-promotion-that-names-no-askers-kind-counts-for-no-move --json`:
  `state: all_done`, 13 of 13 tasks done.
- Task 5.1, Boom:
  `a-promotion-that-names-no-askers-kind-reads-as-written-and-every-check-refuses-it@9177d6d2f312`
  is proposed in entry 3608, with no version accepted yet.

## The specs against the work

The delta specs of the six capabilities were read against the code and
its tests:

- **seam-contracts:** `Why::NoAskersKind` and its words are in
  `timber-seams/src/error.rs`, and are read back in
  `the_refusals_of_a_promotion_name_what_their_clauses_say_through_json`,
  with a signer and with none. A body that names no kind reads and is
  written back with the same payload
  (`a_body_that_names_no_askers_kind_reads_and_writes_back_the_same`).
- **move-checks:**
  - `check::kind` refuses a promotion that names no kind. `signed` calls
    `kind` before `signers_for` and before the signer seam.
  - `signers_for`, `may_sign`, `not_on` and `ran` take `Asker`, not
    `Option<Asker>`.
  - `a_move_that_names_no_askers_kind_is_refused_naming_its_claim_and_signer_before_it_is_told`
    checks that the signer seam is asked to verify nothing.
- **environment-apply:** apply takes the kind from `signed`. Two tests
  check that the head is refused, the target is asked nothing and the
  refusal is recorded as the act `apply`:
  - `a_move_made_before_the_kinds_is_refused_naming_its_claim_and_the_target_asked_nothing`,
    with `gate`
  - `a_promoters_move_that_names_no_kind_of_a_channel_that_waits_on_a_person_is_refused`,
    with `main` on `stable`, which waits on `desk`
- **promotion:** both walks refuse a claim that names no kind, and
  nothing is appended:
  - `ledger::kept`, with the refusal recorded as `promote`
    (`an_attached_chain_whose_claims_name_no_askers_kind_refuses_the_promotion_naming_the_first`)
  - `timber follow`
    (`an_attached_claim_that_names_no_askers_kind_refuses_the_move_and_brings_nothing`)

  Status still reads a chain of claims that name no kind
  (`tests/core/status.rs`, `sealed_to`).
- **consumer-layouts:** `render::judge` reads each attached claim of the
  promotion's kind as a promotion about the index, and its kind by
  `check::kind`, before it tells it. It names each promotion that names
  no kind in the words of `VersionWanting`. Two tests check that the
  signer seam is asked nothing:
  - `a_promotion_that_names_no_askers_kind_leaves_the_version_refused_naming_it`
  - `a_claim_of_the_promotions_kind_whose_body_is_no_promotions_leaves_the_version_refused`
- **conformance-suite:** these scenarios are in place, but no result was
  given in this run (see above):
  - `each_kind_counted_through_its_own_list` checks its third head
    through `check::signed`.
  - "a promotion that names no kind, met by every check" covers the
    apply, the promote walk, the follow walk and the layout.
  - "a promotion that names no kind over the fakes" is in the layouts'
    group.

### Met, but untested or tested in part

- **move-checks**, "A host's move whose signer the policy no longer
  names": no test. The code meets it because `kind` runs before the
  policy's list is read. The apply test of the same head runs with `gate`
  still named.
- **move-checks**, "One refusal for every check": the core tests use
  `gate` for the apply and the promote walk, but `ci` for the layout. The
  conformance scenario uses `ci` for every check.

### Note for the archive

`bolt/timber-keeps-each-drives-releases-in-its-store` has moved past
this branch's base (`249f18a5`). Its tip `414c87e7` landed
`each-apply-checks-that-a-bound-channel-held-the-version`, which changes
`check.rs`, `apply.rs` and `openspec/specs/`.
