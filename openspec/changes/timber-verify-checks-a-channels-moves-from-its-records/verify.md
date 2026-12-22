# Verify: timber-verify-checks-a-channels-moves-from-its-records

Verified on `change/timber-verify-checks-a-channels-moves-from-its-records`
at `63d99fdff`, against `bolt/timber-checks-a-followed-version-from-signed-records`
at `3cf64e7`.

## Outcome

The work falls short, and the change is not archived. Two things go back
to the apply stage:

1. The check `conformance:test` fails.
2. A layout's admission counts a promotion whose claim names another
   revision than its version's, which the move-checks delta's "A move names
   its version's revision" refuses.

## The checks

`sluice exec bolt/timber-checks-a-followed-version-from-signed-records`,
run once with no command: **35 tasks completed, 1 failed, exit 1.**
`failed: conformance:test`. sluice left out the three `cli:dist-*` and
`site:release`, which run only in the forge.

`fakes::the_core_answers_status_over_the_fakes` failed, and the suite's
other 40 tests passed: "the status group over the profile `fake`: 9 of 21
scenarios failed". Each of the nine gives the one reason:

    the apply of srv answered Refused(Refusal { source: Source { seam: Policy,
    profile: "bound" }, why: MoveRevision { named: Revision("6e5db1a5..."),
    revision: Revision("aa72690b...") }, said: None, unrecorded: None })

(the apply of `desk` or of `first` in two of them). The scenarios:

- `an installation running what it should`
- `an installation behind, with the notes between`
- `an installation waiting on a person`
- `an installation after another`
- `a report by a signer the policy lets claim none`
- `an installation whose chain cannot be read, beside another`
- `S10 the installations as the drive store holds them, the store unreachable`
- `one installation of each state, counted on the part and the row`
- `S11 each installation with what it should run and what it runs`

The new refusal works as the delta asks. The suite's own world signs a
move that breaks it: `promote_fake_naming`
(`crates/timber-conformance/src/world.rs:1532`) signs every promotion with
`self.head` as its revision, whatever revision the version was published
at. No task of `tasks.md` runs the conformance suite, so task 3.4's checks
did not meet it.

## OpenSpec

- `openspec instructions apply --change timber-verify-checks-a-channels-moves-from-its-records --json`:
  state `all_done`, 22 of 22 tasks done.
- `openspec validate timber-verify-checks-a-channels-moves-from-its-records --strict`:
  `Change 'timber-verify-checks-a-channels-moves-from-its-records' is valid`.

## Requirements and scenarios

Read in the code and in the tests that assert them. `core:test`,
`seams:test`, `verify:test`, `verify:module` and `cli:test` passed.

| delta | requirements | outcome |
|---|---|---|
| `followed-moves` | all 14 | met: `followed/{policy,order,judged}`, their tests, and `timber-core/tests/core/followed.rs` for the last |
| `move-checks` | The check of a move is one | met for an apply and a follower: both call `check::head` |
| `move-checks` | A move names its version's revision | **not met at a layout**; both scenarios, an apply's, are met |
| `policy-file` | `policy_landing` is no kind a signer claims or a require names | met: two wrong cases and their snapshots |
| `seam-contracts` | A policy's landing is a kind of claim | met: three tests in `claim.rs` |
| `verify-module` | all 3 | met: `module.rs`'s tests, and the ten example channels replayed natively and in bun |

"An answer that differs" of `verify-module` was read in both replays,
which name the case and the first line that differs. It was not run with a
changed example.

### The layout's admission

The delta says that each check counts a move only where the revision its
claim names is its version's: its tag's, or its index's where the check
has no repository. The proposal says "Every check of a move also refuses
one whose claim names another revision than its version's", and names
layouts among the checks.

`render::judge` (`crates/timber-core/src/render.rs:861`) counts a
promotion by its kind, member, run and build record, and never compares
its claim's revision with the index's:

- a `person` promotion's revision is not read at all;
- a `ci` promotion's is used only to look for the build record
  (`&claim.revision`), so one that names a revision at which the same
  artifacts were also built counts.

`check::names_revision` is called in two places alone: `check::head` and
the record of a signed move (`promotion.rs:544`). An apply therefore
refuses a move that a layout still admits a version by. That also breaks
the standing requirement "A layout's admission counts a promotion through
the checks of a move" (a promotion "counts, and is refused in words, alike
at an apply and at a layout") and the claim
`a-given-layout-admits-what-a-counted-move-reached`.

A throwaway test in `tests/core/render.rs`, since removed, gave a layout a
member's promotion naming `7b0e3d9` for a version whose other claims name
`p1b11s4`. It answered `Ok([])`: admitted. That fixture's index names no
revision, so the test shows that the claim's revision is not read, and the
reading of `render::judge` shows that an index's would not be compared.

What the apply stage settles: the comparison in `render::judge` where the
index names a revision, its words beside the refusal as the other
uncounted promotions have, and a test of a `ci` and a `person` promotion.
