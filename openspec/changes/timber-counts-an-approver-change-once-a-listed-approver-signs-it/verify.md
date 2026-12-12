# Verify: timber-counts-an-approver-change-once-a-listed-approver-signs-it

The verify stage checked
`change/timber-counts-an-approver-change-once-a-listed-approver-signs-it` at
`6f71d427`, which is cut from `bolt/timber-counts-a-signed-approver-change`.

**Verdict: the whole checks pass, but the work does not meet one requirement
of the counted-policy spec. The change is not archived. It goes back to its
apply stage.**

## The whole checks

Each layer ran once, inside `devenv shell`, on the branch as it stands.

| Layer | Command | Outcome |
|---|---|---|
| `check-static` | `moon run ':#check-static'` | Passed: 19 tasks (2 replayed from cache), 112 s |
| `check-fast` | `moon run ':#check-fast'` | Passed: 50 tasks (2 replayed from cache), 138 s |
| `check-tools` | `moon run ':#check-tools'` | Passed: `cli:tools`, 46 tests passed, 0 failed, 8 filtered out, 233 s |

`check-tools` filters out the 8 `live::` tests. Its script skips them by design.

## OpenSpec

- `openspec instructions apply --change timber-counts-an-approver-change-once-a-listed-approver-signs-it --json`
  gives `state: all_done`: all 24 tasks are done.
- `openspec validate timber-counts-an-approver-change-once-a-listed-approver-signs-it --strict`
  answers that the change is valid.
- Task 7.1: `boom show` names each of the four claims as proposed, with no
  version accepted:
  `the-counted-policy-starts-at-the-first-policy-that-lists-a-member@a2b19fe5c881`,
  `timber-works-out-the-counted-policy-at-each-check@77fb3957b5e1`,
  `a-signed-policy-is-a-policy-change-claim-over-the-policy-file-and-its-roots@08ae8968ca44`
  and
  `timber-policy-shows-the-change-that-waits-and-records-a-signed-policy-only-where-it-counts@f7e8d5704916`.

## The finding that blocks the archive

**A signed policy over a revision before a policy that counted as it landed
still counts.** This departs from two requirements of
`specs/counted-policy/spec.md`:

- "A later policy counts as it lands where its approvers are the counted
  ones". A later policy SHALL count as it lands where its approvers are the
  counted approvers.
- "Signed policies count in the order the keeper holds them". A signed
  policy SHALL count only where its revision "comes after the counted
  policy's revision on the head's line". Its scenario "A signed policy over
  a revision before the counted one" says that the signed policy over A is
  passed over, and that the counted policy stays at B.

The case:

1. F is the first policy, with `stable`'s approvers `[chuck]`.
2. A lands and adds `alice`. The change waits. `chuck` signs A's statement
   but does not record it yet.
3. B lands and removes `alice` again. B is the head. Its approvers equal
   the counted `[chuck]`, so B counts as it lands. `counted` answers B, with
   no change waiting.
4. `chuck`'s signed policy over A is then recorded.

Under the spec, A comes before the counted revision B. So the signed policy
counts for nothing, and its record is refused ("A signed policy is recorded
only where it would count"). The code does this instead:

- `counted_from` (`crates/timber-core/src/counted.rs:149`) folds the signed
  policies from the first policy F (`:171`). It compares with the head's
  approvers only after the fold (`:179`).
- `counts` (`:198`) checks a signed policy's revision against that fold's
  revision (`:208`), never against a revision that counted as it landed.
- `record` (`:520`) holds the signed policy over A, since the counted
  revision moves from B to A (`:604`).

After the record, the counted policy is at A, with `alice` and `chuck` as
approvers, and B's removal of `alice` waits. A stale signature brings back an
approver that the landed head removed, and `alice` may sign a person's move
of `stable`.

This throwaway test, appended to `crates/timber-core/tests/core/counted.rs`,
showed the case. It was run once with
`cargo test -p timber-core --test core zz_probe`, and the file was then
restored:

```rust
let line = Line::new();
line.first(&[chuck()]);
let a = line.at(&[chuck(), alice()]);
let signed_at_a = line.signed(&a, CHUCK);
let b = line.at(&[chuck()]);
let before = line.counted(&b);          // revision b, no change waits
let held = line.record(signed_at_a);    // Ok([stable])
let after = line.counted(&b);           // revision a, [alice, chuck], waits
```

```
PROBE before_at_b=true before_waits=false held=Ok([ChannelId { component: None, name: ChannelName("stable") }]) after_at_a=true after_at_b=false approvers=["alice", "chuck"] waits=true
```

The code follows design 1's pseudocode, which starts the fold at the first
policy (`R = first`) and compares with the head only at the end. So the
design and the spec disagree here. The apply stage decides the fix and, if
it needs one, design 1's change. One fix: a signed policy does not count
where a revision between it and the head counted as it landed. The test that
`a_signed_policy_over_a_revision_before_the_counted_one_is_passed_over`
holds reaches B only through a signed policy, so it does not cover this case.

## Requirements and scenarios

All 37 requirements have code, and 84 of the 85 scenarios have a test. The
departure above is the only one found. These scenarios are tested only in
part, and none of them blocks the archive:

- **counted-policy**
  - *A root file replaced, unsigned* asserts the `NotApprover` refusal. It
    does not assert that nothing is appended, or the change that waits.
  - *The first policy that lists a member*: the head is the first policy, so
    the revision assertion (`tests/core/counted.rs:290`) holds trivially. The
    file profile's `members_added_by_a_later_commit_count_from_that_commit`
    covers the real choice.
  - Where no first policy is found, `counted_from` returns before it reads
    the signed policies. So an act there is not made unreadable by signed
    policies read as last read. No person's move counts there anyway.
- **move-checks and installation-apply**
  - *A counted approver's move while a change waits* does not assert that
    the target is handed the head's version.
  - *The policy's move while a change waits* uses `stable`, whose promoters
    are the same at the first policy and at the head. So counting through
    the head's promoters is not shown apart.
- **promotion**: the record's walk of an attached chain has no test of its
  own. The ask's walk is tested.
- **command-line**
  - *Policy asks nothing else*: "writes nothing" is checked only as no
    keeper record. The new `For::Policy` arm of the unreaching binding
    (`bindings/mod.rs`) has no test.
  - *A file that is no bundle*: the parser's words are not asserted, and
    `--signed` with `--json`, `--branch` or `--drive` has no test.
  - *The statement in JSON*: the subject digest is asserted only through
    the comparison with the core's answer.
- **export-verification**: *A signed policy as signed* lists `chuck` with
  `policy_change` among its kinds, which no trusted root can give, since
  `trust.rs` refuses that kind. This matches design 9: a member's step is
  told only once an export's trusted root names roots.
- **conformance-suite**
  - The counted scenarios cite 9 and 143. The decision is named only in doc
    comments, since `Scenario.cites` holds numbers.
  - Three of the four counted scenarios are in the group `promotion`, where
    the spec says the ledger's and apply's groups.
- **seam-contracts and policy-file**
  - The first policy along a merged branch runs over a stand-in git whose
    `rev-list` output is fixed. No real-git rig asks from a revision after
    the first policy.
  - *A checkout's edit is not read* runs over an in-memory repository.
- **seam-fakes and conformance-suite**: *Signed policies as last read* holds
  one signed policy, not two.
- **drive-store**
  - *The event's permission* has no test. `PolicySigned.schema.json` names
    `timber.promote` in `x-permission`, as `Promoted.schema.json` does.
  - *A store made before the table* checks the other events by row count.
  - *A signed policy refused* is not checked as a `Refused` event in the
    store through the command.

## Other findings

- **The decision this change carries has a newer accepted version.**
  `a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it@c3f9917647ac`
  was accepted in entry 4550, after this change's design. It amends
  `@1452dbd57da6`, which the proposal cites. In the new version, a change
  of approvers or of a `[roots]` table's `domain` counts once a counted
  approver signs it, and timber checks the signature against the keys that
  the drive's timber store holds
  (`each-drives-timber-store-holds-the-keys-that-sign-in-it@1b97e817799d`).
  `a-yes-that-moves-a-channel-is-the-members-signed-ask@e5657f17aa33` was
  accepted with it. This change still checks Sigstore bundles under the
  policy's roots, as every person's move on main does. Moving to keys in
  the drive's store is work for every move, not this change alone. The
  four proposed claims of task 7.1 cite the superseded versions, and
  `boom show` marks those sources out of date.
- **The cloud and the new event.** `v1.PolicySigned` is added to version 1
  of timber's store, which `drive/mod.rs` lists as spoken. No delta or
  design says whether the cloud's pin of the store knows the event.
