# Verify: timber-checks-each-moves-signer-with-no-gate

Verified on 2026-12-08 at `f2504885`, on the branch
`change/timber-checks-each-moves-signer-with-no-gate`.

**Verdict: the work falls short. The change is not archived.** The whole
checks pass, every task is ticked, and the change validates. But five
scenarios of the change's own specs are unplayed, or are played by an
assertion that cannot fail, and `timber follow` records no refusal for
some of the refusals it answers.

## The whole checks

Each layer ran once, as the repository's instructions name it, inside
`devenv shell`.

| layer | command | outcome |
|---|---|---|
| `check-static` | `moon run ':#check-static'` | passed: 17 tasks, 1 from the cache |
| `check-fast` | `moon run ':#check-fast'` | passed: 45 tasks, 1 from the cache. seams 111, core 540 + 24, fakes 3, conformance 37 + 36, cli 880 + 29 tests |
| `check-tools` | `moon run ':#check-tools'` | passed: `cli:tools`, 180 tests. The 13 tests filtered out are `live::`, which the task skips by design |

## OpenSpec

- `openspec validate timber-checks-each-moves-signer-with-no-gate --strict`:
  the change is valid.
- `openspec instructions apply --change timber-checks-each-moves-signer-with-no-gate --json`:
  `state: all_done`, and each of the 37 tasks is done.
- Task 10.1, Boom: each claim is proposed, in entries 3519 to 3527.
  - New versions of `a-promotion-is-asked-only-through-the-gate`,
    `timbers-keeper-appends-a-promotion-in-one-commit-of-its-stores-leader`
    and `a-host-with-no-bindings-file-is-bound-to-the-givens`.
  - `a-move-brings-a-channels-attached-chain-before-its-first-append`
    supersedes `timbers-gate-brings-a-channels-attached-chain-before-its-first-append`.
  - `mains-ci-job-runs-timber-follow-after-its-publish` supersedes
    `the-host-names-what-tells-its-gate`.
  - Four claims of their own, each caused by
    `a-channel-move-is-signed-by-whoever-makes-it@ca6fc90fd943`:
    `each-check-of-a-move-works-out-the-acceptance`,
    `a-moves-kind-names-the-list-its-signer-counts-through`,
    `the-policy-file-names-no-acceptance` and
    `a-given-layout-admits-what-a-counted-move-reached`.

## The specs against the work

Every requirement of the 20 delta specs was read against the code and
its tests. Each REMOVED requirement is gone: there is no `gate.rs`, no
`ToldBy`, no `AcceptAsk` and no `OfferedByGate`. Nothing writes
`Act::Accept`, apply moves no channel, and `[gate]` is unreadable in the
bindings file and fails evaluation in the flake module. The move-checks,
seam-contracts, attestation-verification, environment-apply,
environment-reports, host-record, promotion, publishing and
consumer-layouts deltas are met, each with a test.

### What falls short

These are for the code stage to fix.

1. **The suite's "nothing is signed" checks cannot fail**
   (conformance-suite delta).
   - Each move runs over seams that have a second fake signer bound
     first: `seams_as`, `crates/timber-conformance/src/core/follow.rs:270-276`,
     and `world.rs:1046-1056`.
   - The core signs with the signer bound first,
     `crates/timber-core/src/ledger.rs:507-511`.
   - The sign counts compare only the world's own signer:
     `signs`/`check_signs`, `crates/timber-conformance/src/core/check.rs:255`,
     and `promotion.rs:252`.
   - So `assert_eq!(check_signs(world), signs, "a refusal signed")` holds
     whatever the core signs. This affects these scenarios:
     - S5
     - both refusals of S9 over the fakes (`follow.rs:482,496`, `526,546`)
     - the person's move of "One judgment for three callers"
     - "An asker the approvers do not name"
     - "A claim each version requires wanting"
     - "A host that is not the promoter"
2. **"The given admits what a counted move reached over the fakes" is
   played only in half** (conformance-suite delta, The layouts over the
   fakes).
   - No layout scenario pins a version whose index carries only an
     acceptance by `ci`. `crates/timber-conformance/src/core/layouts.rs`
     names no `Acceptance`.
   - So "the second is refused naming the promotion, its acceptance
     counting for nothing" is not played over the fakes.
   - The core's own test is `crates/timber-core/tests/core/render.rs:608`.
3. **`timber follow` records no refusal of the whole act**
   (drive-store delta: Each refused act is a Refused event).
   - `follow_publish` (`crates/timber-core/src/follow.rs:131-148`) and
     `after::follow` (`crates/timber-core/src/after.rs:411-414`) return
     with `?`, outside any `recorded`, when they refuse any of these:
     - the branch's head that is not landed
     - the version's tag revision that is not landed
     - several components and no `--component`
   - None of these refusals is a `Refused` event. `promote`
     (`ledger.rs:221-235`) and `apply` (`apply.rs:213-223`) record the
     same refusals.
   - The policy-moves delta (A refused policy's move is recorded) speaks
     only of a channel's move. The drive-store delta speaks of each
     refusal that a move answers. Either the code records these
     refusals, or the two deltas are made to agree.
4. **"The policy's move over a fake policy" is unplayed**
   (channel-movement delta: The policy's move and the ledger learn a
   channel through the answer, ADDED).
   - The base's test,
     `a_gate_over_a_fake_policy_moves_edge_in_a_history_holding_no_policy_file`
     (`tests/core/gate.rs:2076` at `f69cfd12`), went with `gate.rs`.
   - No test of `follow` took its place, although task 3.1 says
     `tests/core/gate.rs` goes "once its still-true tests are in
     `tests/core/follow.rs`".
5. **"A following channel moves through the ledger first" has no check
   that can fail** (policy-moves delta).
   - `the_ledger_holds_the_move_before_the_name_and_a_second_names_its_predecessor`
     (`crates/timber-core/tests/core/follow.rs:1323`) asserts
     `append < calls.len()`. That holds of any position in the list.
   - Its second run answers `There`, so no second move names its
     predecessor.
   - "A predecessor that is no longer the head" has no test of
     `follow`. The shared `ledger::moved` is tested through `promote`
     alone: `ledger.rs:362`, `ledger.rs:888`.

### Met, but untested or tested in part

None of these alone holds the archive back.

- **host-bindings:**
  - "A gate table naming no key" has no case. The cases are
    `publish = {}` and `job = …`.
  - `timber follow` is never bound to a key service.
  - No test has `timber follow` with no signer bound.
  - "A host with no bindings file follows a publish" checks the signer
    alone (`bindings/tests.rs:697`), with the layout made first.
  - No test has two machines and `timber follow`.
- **command-line:**
  - Follow's "No channel takes the prerelease" has no test.
  - No test has a publish of two components with one refused.
  - `follow` is left out of
    `each_command_that_records_or_reads_takes_drive_and_names_its_drive`
    (`commands/command_line.rs:2596`).
- **move-checks:**
  - "A verdict for another build" has no test (`check.rs:542-545`).
  - Several apply-level scenarios are tested only at `check.rs`'s
    functions.
- **seam-contracts:** no test signs through publish, follow, promote and
  apply and then shows that no acceptance was signed.
- **channel-status:** "The record deleted" moves `beta` by `promote`, not
  by `timber follow`.
- **channel-movement:** no test has `edge` and `next` moved by the
  policy's move and a person's move ("Channels of no given name").
- **conformance-suite:**
  - S3 never asserts that the ledger's append comes before every store
    write.
  - No passing apply over a `ci` head of `beta` is played.
  - In S16, nothing checks the signer, `ci` or the cause of the second
    move.
  - "Stable promoted by a signer the policy lets claim a promotion"
    never asserts `person`.
- **drive-store:** an `accept` refusal that a store already holds is
  written and counted, but never read back through `keeper.refusals()`.

### Scenarios that the code contradicts, from before this change

The deltas carry these scenarios from `openspec/specs/` unchanged, or with
only the gate taken out. The code has contradicted them since before
this change, so they are not this change's work.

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
  since the clan push profile
  (`register.rs::the_clan_push_profile_leaves_the_register_with_s16_citing_41_and_97`).
- publishing: "No channel moved" says that the fake keeper records no
  call. The test expects one `Record` (`tests/core/publish.rs:1975`).

### Gate wording left behind

These do not affect behaviour.

- **Comments that still say the gate acts:**
  - `crates/timber-core/src/attached.rs:7` ("The gate brings it")
  - `carry.rs:105` ("the gate's next promotion")
  - `record.rs:29` ("the gate alone appends")
  - `crates/timber-conformance/src/lib.rs:30`, whose table still lists
    `the gate | [core::gate]` and has no row for `follow` or `check`
- **Descriptions:** `schema/v1/Promoted.schema.json:4` and
  `Refused.schema.json:4,25` still describe the gate, and so does the
  generated `profiles/ledger/drive/events/v1.rs`.
- **Site:** `site/src/content/docs/guides/herdr.mdx:70` says "A rule that
  follows each publish is the gate's".
- **Tests:**
  - test names such as `a_given_stable_is_promoted_by_a_signer_named_only_for_acceptance`
  - `// Requirement:` headings that name removed requirements
    (`tests/core/follow.rs:601,712,773`, `tests/core/ledger.rs:565,1642`)
  - a fixture that still attaches the gate's acceptance
    (`crates/timber-conformance/src/core/after.rs:186`)
