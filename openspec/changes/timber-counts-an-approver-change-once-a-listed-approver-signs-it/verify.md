# Verify: timber-counts-an-approver-change-once-a-listed-approver-signs-it

The verify stage checked
`change/timber-counts-an-approver-change-once-a-listed-approver-signs-it` at
`a2afadbc`, which is cut from `bolt/timber-counts-a-signed-approver-change`.

**Verdict: the whole checks pass, but the work does not meet two
requirements of the counted-policy spec where a policy declares more than
one channel. The change is not archived. It goes back to its apply stage.**

## The whole checks

Each layer ran once, inside `devenv shell`, on the branch as it stands.

| Layer | Command | Outcome |
|---|---|---|
| `check-static` | `moon run ':#check-static'` | Passed: 19 tasks (2 replayed from cache), 24 s |
| `check-fast` | `moon run ':#check-fast'` | Passed: 50 tasks (2 replayed from cache), 86 s; `core:test` 263 passed |
| `check-tools` | `moon run ':#check-tools'` | Passed: `cli:tools`, 46 tests passed, 0 failed, 8 filtered out, 74 s |

`check-tools` filters out the 8 `live::` tests. Its script skips them by
design.

## OpenSpec

- `openspec instructions apply --change timber-counts-an-approver-change-once-a-listed-approver-signs-it --json`
  gives `state: all_done`: all 26 tasks are done.
- `openspec validate timber-counts-an-approver-change-once-a-listed-approver-signs-it --strict`
  answers that the change is valid.
- Tasks 7.1 and 7.2: `boom show` names each claim accepted by chuck in
  entry 4611:
  `the-counted-policy-starts-at-the-first-policy-that-lists-a-member@a2b19fe5c881`,
  `timber-works-out-the-counted-policy-at-each-check@77fb3957b5e1`,
  `a-signed-policy-is-a-policy-change-claim-over-the-policy-file-and-its-roots@08ae8968ca44`
  and
  `timber-policy-shows-the-change-that-waits-and-records-a-signed-policy-only-where-it-counts@1384bc6f9dbd`,
  which amends `@f7e8d5704916` with the record's refusal of a signed policy
  over a revision before one that counted as it landed.

## The finding that blocks the archive

**A signed policy that is stale for one channel still counts for it, where
it is held for another channel.** Task 4.8 refuses, at the record, a signed
policy over a revision before one that counted as it landed. It does so
channel by channel, but it holds the signed policy whole where any other
channel moves. Each check then counts the held signed policy for every
channel, the stale one among them.

This departs from two requirements of `specs/counted-policy/spec.md`:

- "A record counts a revision that counted as it landed": a signed policy
  SHALL count for no channel where a landed revision after its revision,
  up to the head, names that channel's counted approvers.
- "A held signed policy counts as of its record": as of its record, the
  signed policy counted for the other channel alone.

The case, with two channels, `stable` and `edge`:

1. F is the first policy: `stable`'s approvers are `[chuck]`, and `edge`'s
   are `[chuck]`.
2. A lands: `stable` adds `alice`, and `edge` adds `dana`. Both changes
   wait. `chuck` signs A's statement but does not record it yet.
3. B lands: `stable` removes `alice` again, and `edge` keeps `dana`. B is
   the head. `stable`'s approvers at B equal the counted `[chuck]`, so B
   counts for `stable` as it lands. `edge`'s change still waits.
4. `chuck`'s signed policy over A is then recorded.

The code does this:

- `recording` (`crates/timber-core/src/counted.rs`) works out each
  channel. For `stable`, `landed_as_counted` (`:248`) finds B, so `stable`
  is left out of the channels (`:657`). For `edge`, nothing after A names
  `[chuck]`, so `edge` is among them. The channels are not empty (`:670`),
  so the signed policy is held (`:677`), answering `edge` alone.
- `SignedPolicy` (`crates/timber-seams/src/ledger.rs:394`) holds the
  branch, the revision, the policy's digest and the envelope, and no
  channels.
- `counted_from` (`counted.rs:149`) folds every held signed policy for
  each channel (`:171`). For `stable`, the signed policy over A counts,
  since A comes after F, B reaches it, and `chuck` is a counted approver.

After the record, `stable`'s counted policy is at A, with `alice` and
`chuck` as approvers, and B's removal of `alice` waits. A move of `stable`
that `alice` signs counts. This is the case that the last verify found,
reached through a second channel.

This throwaway test, appended to `crates/timber-core/tests/core/counted.rs`,
showed the case. It was run once with
`devenv shell -- cargo test -p timber-core --test core zz_probe -- --nocapture`,
and the file was then restored:

```rust
let both = |s: &[NamedSigner], e: &[NamedSigner]| {
    vec![(stable(), naming(s, vec![])), (edge(), naming(e, vec![]))]
};
let line = Line::new();
let f = line.landing(&both(&[chuck()], &[chuck()]), &[chuck()]);
line.world.fakes.policy.first_policy(&f);
let a = line.landing(
    &both(&[chuck(), alice()], &[chuck(), dana()]),
    &[chuck(), alice(), dana()],
);
let signed_at_a = line.signed(&a, CHUCK);
let b = line.landing(&both(&[chuck()], &[chuck(), dana()]), &[chuck(), dana()]);
let before = line.counted_of(&b, &stable()).unwrap();    // revision b, no change waits
let held = line.record(signed_at_a);                      // Ok, channels [edge]
let after = line.counted_of(&b, &stable()).unwrap();      // revision a, [alice, chuck], waits
let alice_moves = line.moves(&stable(), &after, &b, ALICE); // Ok
```

```
PROBE stable_before_at_b=true stable_before_waits=false held=Ok([ChannelId { component: None, name: ChannelName("edge") }]) stable_after_at_a=true stable_after_approvers=["alice", "chuck"] stable_after_waits=true edge_after_at_a=true edge_after_approvers=["chuck", "dana"] alice_moves_stable=true
```

The probe printed `edge_after_at_a` as true where `edge`'s counted
revision is A or B. `edge` rightly counts B, whose approvers are the ones
that A's signed policy makes counted.

The tests of task 4.8 each declare `stable` alone, so none covers this
case. The apply stage decides the fix and, if it needs one, the change to
design 1 and 7 and to the claim
`timber-policy-shows-the-change-that-waits-and-records-a-signed-policy-only-where-it-counts`.
Two fixes are open:

- The record refuses the signed policy whole where it is stale for any
  channel it would move. A member then signs the head's statement, which
  `timber policy` shows.
- The signed policy carries the channels it counted for at its record,
  and each check counts it for those channels alone. This changes the
  `PolicySigned` event and the `signed_policies` table.

## Requirements and scenarios

Every requirement has code, and every scenario of the counted-policy delta
that task 4.8 adds has a test in `tests/core/counted.rs`. The departure
above is the only one found. Since the last verify at `6f71d427`, the code
changed only in the record (`counted.rs`) and in `History::line_after`.
These scenarios, read at `6f71d427` in code that has not changed since,
are tested only in part, and none of them blocks the archive:

- **counted-policy**
  - *A root file replaced, unsigned* asserts the `NotApprover` refusal. It
    does not assert that nothing is appended, or the change that waits.
  - *The first policy that lists a member*: the head is the first policy,
    so the revision assertion holds trivially. The file profile's
    `members_added_by_a_later_commit_count_from_that_commit` covers the
    real choice.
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
    keeper record. The `For::Policy` arm of the unreaching binding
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
  - The counted scenarios cite 9 and 143. The decision is named only in
    doc comments, since `Scenario.cites` holds numbers.
  - Three of the four counted scenarios are in the group `promotion`,
    where the spec says the ledger's and apply's groups.
- **seam-contracts and policy-file**
  - The first policy along a merged branch runs over a stand-in git whose
    `rev-list` output is fixed. No real-git rig asks from a revision after
    the first policy.
  - *A checkout's edit is not read* runs over an in-memory repository.
- **seam-fakes and conformance-suite**: *Signed policies as last read*
  holds one signed policy, not two.
- **drive-store**
  - *The event's permission* has no test. `PolicySigned.schema.json` names
    `timber.promote` in `x-permission`, as `Promoted.schema.json` does.
  - *A store made before the table* checks the other events by row count.
  - *A signed policy refused* is not checked as a `Refused` event in the
    store through the command.

## Other findings

- **The decision this change carries has a newer accepted version.**
  `a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it@c3f9917647ac`
  was accepted in entry 4550. It amends `@1452dbd57da6`, which the
  proposal and the four claims of tasks 7.1 and 7.2 cite, and `boom show`
  marks that source out of date. In the new version, timber checks the
  signature of a change of approvers against the keys that the drive's
  timber store holds
  (`each-drives-timber-store-holds-the-keys-that-sign-in-it@1b97e817799d`).
  This change still checks Sigstore bundles under the policy's roots, as
  every person's move on main does. Moving to keys in the drive's store is
  work for every move, not this change alone.
- **The cloud and the new event.** `v1.PolicySigned` is added to version 1
  of timber's store, which `drive/mod.rs` lists as spoken. No delta or
  design says whether the cloud's pin of the store knows the event.
