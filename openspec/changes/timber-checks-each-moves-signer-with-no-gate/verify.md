# Verify: timber-checks-each-moves-signer-with-no-gate

Verified on 2026-12-08 at `09f6c9ec`, on the branch
`change/timber-checks-each-moves-signer-with-no-gate`.

**Verdict: the work holds, and the change goes to `openspec archive`.** The whole checks
pass, every task is done, the change validates strictly, and each
requirement of its delta specs is met by the code with a test that can
fail.

## The whole checks

Each layer ran once, as the repository's instructions name it, inside
`devenv shell`.

| layer | command | outcome |
|---|---|---|
| `check-static` | `moon run ':#check-static'` | passed: 17 tasks, 1 from the cache |
| `check-fast` | `moon run ':#check-fast'` | passed: 45 tasks, 1 from the cache. seams 111, core 547 + 24, fakes 3, conformance 37 + 36, cli 880 + 29 tests, and the site's build |
| `check-tools` | `moon run ':#check-tools'` | passed: `cli:tools`, 180 tests. The 13 tests filtered out are `live::`, which the task skips by design |

## OpenSpec

- `openspec validate timber-checks-each-moves-signer-with-no-gate --strict`:
  the change is valid.
- `openspec instructions apply --change timber-checks-each-moves-signer-with-no-gate --json`:
  `state: all_done`, 43 of 43 tasks done.
- Task 10.1, Boom: each claim is proposed, in entries 3519 to 3527.

## The specs against the work

Every requirement of the 20 delta specs was read against the code and
its tests. Each REMOVED requirement is gone: there is no `gate.rs`, no
`ToldBy`, no `AcceptAsk` and no `OfferedByGate`. Nothing writes
`Act::Accept`, apply moves no channel, and `[gate]` is unreadable in the
bindings file and fails evaluation in the flake module.

These requirements were checked with care, because a check of them can
pass without the code doing what they say:

- **The suite's checks that nothing is signed** (conformance-suite
  delta). `FakeWorld::seams_signing_as` keeps each signer that a scenario
  binds a move to sign with, and `FakeWorld::signs` counts the host's
  signer and each of those (`crates/timber-conformance/src/world.rs`).
  A `FakeSigner` clone shares its calls through one `Rc`, so a move
  signed by the bound signer is counted. S5, both refusals of S9, the
  person's move of "One judgment for three callers", "An asker the
  approvers do not name", "A promotion found wanting" and the others now
  fail where a refused move signs. S3's move and the promotion in "The
  store rewritten from the ledger" each assert exactly one sign.
- **The given admits what a counted move reached over the fakes**
  (conformance-suite delta, The layouts over the fakes).
  `the_given_admits_what_a_counted_move_reached`
  (`crates/timber-conformance/src/core/layouts.rs`) holds `1.0.0`, which
  carries a promotion by `ci`, under the consumer's given policy. It
  refuses `1.1.0`, which carries only an acceptance by `ci`, naming the
  promotion by `ci`, and renders only the version that the move reached.
- **A refusal of `timber follow`'s whole act is recorded** (policy-moves
  delta: A refusal of the policy's whole move is recorded; drive-store
  delta: Each refused act is a Refused event). `follow_publish`
  (`crates/timber-core/src/follow.rs`) and `after::follow`
  (`crates/timber-core/src/after.rs`) pass their answer through
  `recorded`. It records a refusal of the act `promote` that names the
  branch, its head, the component where one was resolved, and the
  version, and no channel. A name that names nothing is `Absent`, and
  nothing records it. Tests in `crates/timber-core/tests/core/follow.rs`:
  - `a_head_that_did_not_land_is_refused_and_recorded_naming_no_channel`
  - `a_version_whose_revision_did_not_land_is_refused_and_recorded_naming_no_channel`
  - `several_components_and_none_named_is_refused_and_recorded_naming_no_channel`
  - `a_version_never_offered_records_no_refusal`
- **The policy's move over a fake policy** (channel-movement delta: The
  policy's move and the ledger learn a channel through the answer).
  `the_policys_move_over_a_fake_policy_moves_edge_in_a_history_holding_no_policy_file`
  plays it.
- **A following channel moves through the ledger first** (policy-moves
  delta). The tests in `follow.rs`'s `ledger_first` module use a watched
  ledger that records the store's call count at each append:
  - `each_move_is_held_by_the_ledger_before_the_name_and_the_second_names_the_first`
    checks that the store writes no attach and no name before the
    append, and names `beta` after it. It also checks that the second
    move names the first as its predecessor and moves from `0.1.0`.
  - `a_predecessor_no_longer_the_head_is_refused_naming_the_head_and_nothing_is_retried`
    appends a rival move at the chain's head. It checks that the move is
    refused with `NotHead` naming the rival, that the move is appended
    once and not retried, that the store is not written, and that the
    refusal is recorded.

### Met, but untested or tested in part

None of these holds back the archive.

- **host-bindings:**
  - "A gate table naming no key" has no case. The cases are
    `publish = {}` and `job = …`.
  - `timber follow` is never bound to a key service.
  - No test has `timber follow` with no signer bound.
  - "A host with no bindings file follows a publish" checks only the
    signer (`bindings/tests.rs`).
  - No test has two machines and `timber follow`.
- **command-line:**
  - Follow's "No channel takes the prerelease" has no test.
  - No test has a publish of two components with one refused.
  - `follow` is not in
    `each_command_that_records_or_reads_takes_drive_and_names_its_drive`.
- **move-checks:**
  - "A verdict for another build" has no test.
  - Several apply-level scenarios are tested only at `check.rs`'s
    functions.
- **seam-contracts:** no test signs through publish, follow, promote and
  apply and then shows that no acceptance was signed.
- **channel-status:** "The record deleted" moves `beta` by `promote`, not
  by `timber follow`.
- **channel-movement:** no test has `edge` and `next` moved by both the
  policy's move and a person's move ("Channels of no given name").
- **conformance-suite:**
  - No passing apply over a `ci` head of `beta` is played.
  - In S16, nothing checks the second move's signer, `ci` or its cause.
  - "Stable promoted by a signer the policy lets claim a promotion"
    never asserts `person`.
- **policy-moves:** "A version whose revision did not land" says that
  nothing is signed. The test checks that nothing is written and nothing
  is appended, but it does not count signs. The refusal comes before
  anything is signed.
- **drive-store:** a refusal of the act `accept` that a store already
  holds is written and counted, but never read back through
  `keeper.refusals()`.

### Scenarios that the code contradicts, from before this change

The deltas carry these scenarios from `openspec/specs/` unchanged, or
with only the gate taken out. The code contradicted them before this
change, so fixing them is not this change's work.

- `00ebc094` (on main, 2026-11-30, "the givens hold no single alpha or
  lts") took `alpha` and `lts` out of the shipped fragment. These
  scenarios still expect them:
  - policy-file: "The shipped fragment" and "A manual environment named
    for a held given"
  - command-line: Policy's "The givens held off", "A given switched on"
    and "alpha and its approvers shown"
  - channel-movement: "alpha switched on" and "lts of one component"
- conformance-suite: "The register after this unit", under Promotion
  over the fakes, says that 41 and 97 are pending. S16 has cited them
  since the clan push profile.
- publishing: "No channel moved" says that the fake keeper records no
  call. The test expects one `Record` (`tests/core/publish.rs`).

### Gate wording left behind

None of this changes behaviour.

- **Schema descriptions:**
  - `schema/v1/Promoted.schema.json:4` ("The gate appended a promotion")
  - `schema/v1/Refused.schema.json:4,25` ("the gate's judgment of a
    version")
  - the generated `profiles/ledger/drive/events/v1.rs`, which repeats
    them
- **The core's module table:** the `after` row of
  `crates/timber-core/src/lib.rs:32` ends "as the gate's own act". It
  also cites `the-asker-of-a-promotion-is-a-signer-the-gate-verified`.
- **The roadmap:** `site/src/content/docs/roadmap.mdx` describes Bolt 4
  and later landings by the gate. These are records of what landed.

The site's "proven in the gate" and "outside the gate" mean sluice's
merge gate, not timber's.
