# Verify: a-promotion-that-names-no-askers-kind-counts-for-no-move

Verified on 2026-12-08 at `bb5808a6`, on the branch
`change/a-promotion-that-names-no-askers-kind-counts-for-no-move`. The
branch holds the tip of `bolt/timber-keeps-each-drives-releases-in-its-store`,
`414c87e7`, which landed #13,
`each-apply-checks-that-a-bound-channel-held-the-version`.

**Verdict: the whole checks pass and the work meets the change's specs.
The change goes to OpenSpec's archive.**

## The whole checks

Each layer ran once, as the repository's instructions name it, inside
`devenv shell`.

| layer | command | outcome |
|---|---|---|
| `check-static` | `moon run ':#check-static'` | passed: 17 tasks, 3 from the cache |
| `check-fast` | `moon run ':#check-fast'` | passed: 45 tasks, 3 from the cache |
| `check-tools` | `moon run ':#check-tools'` | passed: `cli:tools`, 182 passed and 0 failed. The 14 tests filtered out are `live::`, which the task skips by design |

The `check-fast` tasks that report counts:

| task | outcome |
|---|---|
| `seams:test` | 116 passed |
| `fakes:test` | 3 passed |
| `core:test` | 582 and 24 passed |
| `cli:test` | 888 and 54 passed |
| `conformance:test` | 37 and 37 passed |
| `conformance:coverage` | 145 clauses: 124 cited, 21 pending, read at blueprints `fecf4d9` |
| `root:specs` | 52 passed |
| `root:changes` | 1 open change, valid under `openspec validate --strict` and archiving to specs that are valid |
| `root:changes-cases` | every case holds |
| `site:build` | 18 pages built, every internal link valid |

## OpenSpec

- `openspec validate a-promotion-that-names-no-askers-kind-counts-for-no-move --strict`:
  the change is valid.
- `openspec instructions apply --change a-promotion-that-names-no-askers-kind-counts-for-no-move --json`:
  `state: all_done`, 16 of 16 tasks done.
- Task 5.1, Boom:
  `a-promotion-that-names-no-askers-kind-reads-as-written-and-every-check-refuses-it@9177d6d2f312`
  is proposed in entry 3608. No version is accepted. Acceptance is a
  person's act.

## The specs against the work

- **seam-contracts:**
  - `Why::NoAskersKind { channel, claim, signer }` is in
    `crates/timber-seams/src/error.rs`. Its words are "the promotion
    <claim> of <channel>, signed by <signer> | no one signer, names no
    asker's kind and counts for no move".
    `the_refusals_of_a_promotion_name_what_their_clauses_say_through_json`
    reads it back, once with a signer and once with none.
  - A body that names no kind reads with no kind and no cause, and is
    written back with the same bytes
    (`a_body_that_names_no_askers_kind_reads_and_writes_back_the_same`,
    `crates/timber-seams/src/ledger.rs`).
- **move-checks:**
  - `check::kind` (`crates/timber-core/src/check.rs`) answers the
    promotion's `Asker`, or refuses `NoAskersKind` from the policy seam
    at `BOUND`.
  - `signed` calls `kind` before `signers_for` and before the signer
    seam, and answers the kind beside the `Made`.
  - `signers_for`, `may_sign`, `not_on` and `ran` take `Asker`, so no
    list is asked for a move that names no kind.
  - `a_move_that_names_no_askers_kind_is_refused_naming_its_claim_and_signer_before_it_is_told`
    checks that the signer seam is asked to verify nothing.
  - The requirement #13 added, "A bound channel's move is to a version
    its bound channel held", stands beside this change's: `check::held_by`
    is the one check that apply (`crates/timber-core/src/apply.rs`) and
    a move (`crates/timber-core/src/ledger.rs`) call for it.
- **environment-apply:** apply takes the kind from `signed`, which runs
  before `check::moves_from` and `check::held_by`, so a head that names
  no kind is refused before the bound channel's chain is read. Two tests
  in `tests/core/apply.rs` check that the head is refused naming its
  claim, its signer and that it names no kind, that the target is asked
  nothing, and that the refusal is recorded as the act `apply`:
  - `a_move_made_before_the_kinds_is_refused_naming_its_claim_and_the_target_asked_nothing`,
    with `gate`
  - `a_promoters_move_that_names_no_kind_of_a_channel_that_waits_on_a_person_is_refused`,
    with `main` on `stable`, which waits on `desk`

  A bound channel's chain is read for the versions its promotions moved
  to, as status reads it, so a promotion there that names no kind still
  holds its version
  (`a_head_its_bound_channel_held_by_a_move_that_names_no_kind_is_handed_the_target`,
  task 2.7). This meets "A claim that names no asker's kind SHALL still
  be read" in `move-checks`: the move counted is the applied channel's
  head, which names its own kind. The design's Risks section records
  this reading.
- **promotion:** both walks of an attached chain refuse a claim that
  names no kind, and nothing is appended:
  - `ledger::kept`, with the refusal recorded as `promote`
    (`an_attached_chain_whose_claims_name_no_askers_kind_refuses_the_promotion_naming_the_first`)
  - `timber follow`
    (`an_attached_claim_that_names_no_askers_kind_refuses_the_move_and_brings_nothing`)

  Status still reads a chain whose claims name no kind
  (`FakeWorld::promote_fake`, kept for worlds that only read the chain).
- **consumer-layouts:** `render::judge` reads each attached claim of the
  promotion's kind as a promotion about the index (`Promotion::of`). It
  reads the claim's kind by `check::kind` before the claim is told. A
  claim that is no promotion counts for nothing, and so does one that
  names no kind. The `VersionWanting` refusal's words name each
  promotion that names no kind. Two tests in `tests/core/render.rs`
  cover this:
  - `a_promotion_that_names_no_askers_kind_leaves_the_version_refused_naming_it`
  - `a_claim_of_the_promotions_kind_whose_body_is_no_promotions_leaves_the_version_refused`
- **conformance-suite:** these scenarios pass in `conformance:test` and
  in `cli:tools`:
  - `each_kind_counted_through_its_own_list` checks its third head
    through `check::signed`.
  - "a promotion that names no kind, met by every check"
    (`crates/timber-conformance/src/core/check.rs`) covers the apply,
    the promote walk, the follow walk and the layout.
  - "a promotion that names no kind over the fakes"
    (`crates/timber-conformance/src/core/layouts.rs`) is in the layouts'
    group.

The change's modified requirements and #13's are disjoint. In
`environment-apply` this change modifies "Apply checks the head's signer
for its kind", and #13 modified the judgment's and the head's move-from
requirements and added "Apply checks that a bound channel held the
head's version". In `move-checks` #13 added a requirement and modified
none. In `conformance-suite` #13 modified the apply group, and this
change the checks' group. The archive replaces no requirement that #13
wrote.

### Met, but untested or tested in part

- **move-checks**, "A host's move whose signer the policy no longer
  names": no test. The code meets it, because `kind` refuses before
  `signers_for` reads the policy's list. The apply test of the same head
  runs with `gate` still named.
- **move-checks**, "One refusal for every check": the core tests use
  `gate` for the apply and the promote walk, but `ci` for the layout.
  The conformance scenario uses one of each channel's promoters. The
  refusal comes from `check::kind`, which does not read the signer, so
  the outcome does not change with the signer.

Neither gap stops the archive. Each is a gap in a test, and the
behaviour holds through the one function that every check calls.

## The archive

The change is archived with
`openspec archive a-promotion-that-names-no-askers-kind-counts-for-no-move --yes`,
onto specs that already hold #13's landing.
