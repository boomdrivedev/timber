# Verify: timber-counts-an-approver-change-once-a-listed-approver-signs-it

The verify stage checked
`change/timber-counts-an-approver-change-once-a-listed-approver-signs-it` at
`30ad4ae1`, which is cut from `bolt/timber-counts-a-signed-approver-change`.

**Verdict: the whole checks pass and the work holds, so the change is
archived.** Every task is done, the change validates strictly, and the work
meets each requirement and scenario of its eleven delta specs.

## The whole checks

Each layer ran once, inside `devenv shell`, on the branch as it stands with
a clean tree. Nothing was fixed, and no layer ran a second time. The tree
was still clean after the three runs.

| Layer | Command | Outcome |
|---|---|---|
| `check-static` | `moon run ':#check-static'` | Passed: 19 tasks (2 replayed from cache), 66 s |
| `check-fast` | `moon run ':#check-fast'` | Passed: 50 tasks (2 replayed from cache), 78 s. `core:test` 12 and 264 passed, the 25 tests of `counted::` among them. `cli:test` 643 and 59. `conformance:test` 11 and 40. `verify:test` 92 and 1. `seams:test` 36. `fakes:test` 7. 0 failed |
| `check-tools` | `moon run ':#check-tools'` | Passed: `cli:tools`, 46 passed, 0 failed, 8 filtered out, 49 s |

`check-tools` filters out the 8 `live::` tests. Its script skips them by
design (`--skip live::`).

## OpenSpec

- `openspec instructions apply --change timber-counts-an-approver-change-once-a-listed-approver-signs-it --json`
  gives `state: all_done`: all 28 tasks are done (1.1 to 1.2, 2.1 to 2.3,
  3.1 to 3.4, 4.1 to 4.9, 5.1 to 5.6, 6.1 and 7.1 to 7.3).
- `openspec validate timber-counts-an-approver-change-once-a-listed-approver-signs-it --strict`
  answers "Change 'timber-counts-an-approver-change-once-a-listed-approver-signs-it'
  is valid" and exits 0.
- Tasks 7.1 to 7.3 in Boom. The four claims of 7.1 are accepted by chuck
  in entry 4611:
  `the-counted-policy-starts-at-the-first-policy-that-lists-a-member@a2b19fe5c881`,
  `timber-works-out-the-counted-policy-at-each-check@77fb3957b5e1`,
  `a-signed-policy-is-a-policy-change-claim-over-the-policy-file-and-its-roots@08ae8968ca44`
  and
  `timber-policy-shows-the-change-that-waits-and-records-a-signed-policy-only-where-it-counts@1384bc6f9dbd`,
  which is 7.2's version. 7.3's version of that decision,
  `@e2417bc28496`, amends `@1384bc6f9dbd` and is proposed in entry 4653.
  Its outcome 4 refuses whole a signed policy stale for any channel that it
  moves. Its outcome 10 does not take the option of holding with each
  signed policy the channels that it counted for. Accepting it is the
  person's act.

## The record of a signed policy stale for one channel of two

Task 4.9 and the fix `1316b018` make the record refuse whole a signed
policy over a revision before one that counted as it landed, for any
channel whose counted policy it would move. `recording`
(`crates/timber-core/src/counted.rs`) works out each channel in force at
the head. For each channel whose counted revision moves, it asks
`landed_as_counted` and sets `stale` where any channel answers true. It
refuses `Why::CountsForNoChannel` where `stale` is set or no channel moves.

Each check counts a held signed policy for every channel (`counted_from`).
So a held signed policy now counts at each check only for channels where it
counted as it was recorded, with none of them stale. This meets "A record
counts a revision that counted as it landed" and "A held signed policy
counts as of its record" with more than one channel.

The test
`a_signed_policy_over_a_revision_before_one_that_counted_as_it_landed_for_one_channel_of_two_is_refused`
(`tests/core/counted.rs`) is the scenario "A signed policy over a revision
before one that counted as it landed for one channel of two", with
`stable` and `edge` declared. The signed policy over A is refused, naming
`edge` with `chuck` as who may sign. Nothing is held. `stable` stays at B
with `chuck` alone, and `alice`'s move of it is refused. `chuck`'s signed
policy over B is then held, naming `edge` alone. `stable` stays at B, and
`edge` counts `chuck` and `dana`. The test ran and passed in `check-fast`.

The design (decision 7 and its risk) and `signers.mdx` say that the signed
policy is refused whole, and that a member then signs the head's
statement. The doc comments of `landed_as_counted`, `record` and
`Why::CountsForNoChannel` say the same.

## Requirements and scenarios

Since the last verify, at `a2afadbc`, the code changed only in
`recording`, the doc comments named above and the test above. The other
code is as that verify read it, and meets each requirement as it found.

- **counted-policy.** Each of its 28 scenarios has a test. The 25 tests of
  `tests/core/counted.rs`, from
  `the_first_policy_is_the_first_that_lists_a_member` to
  `a_signed_move_given_as_a_signed_policy_is_refused_naming_its_kind`,
  cover 27 of them: `each_check_names_the_change_that_waits_and_none_where_none_does`
  covers "The ask names the change" and "No change waits", and
  `a_signed_policy_by_a_signer_who_is_no_counted_approver_is_refused_and_recorded`
  covers its record's scenario and "A refusal recorded". "Signed policies
  read as last read at an apply" is
  `signed_policies_read_as_last_read_make_an_apply_unreadable` in
  `tests/core/apply.rs`.
- **move-checks, installation-apply and promotion.** Each person's move is
  counted through `Counted::required`: in the ask, the record, the walk of
  an attached chain and each apply. The tests are in `tests/core/apply.rs`
  and `ledger.rs`, and the conformance scenarios are
  `a_counted_approvers_move_while_a_change_waits` and
  `a_signed_policy_by_an_approver_of_the_head_alone`.
- **command-line.** `timber policy` and `timber policy --signed` are tested
  in `commands/command_line.rs`. The binary tier's `policy_signed::` ran in
  `check-tools`.
- **seam-contracts, seam-fakes, policy-file, drive-store and
  export-verification.** These are tested in `timber-seams`,
  `timber-fakes`, `profiles/policy/file/tests.rs`,
  `profiles/ledger/drive` and `timber-verify`. `PolicySigned.schema.json`
  names `timber.promote` in `x-permission`.
- **conformance-suite.** The keeper's group holds
  `a_signed_policy_recorded_twice`, `two_signed_policies_in_order` and
  `signed_policies_as_last_read`. The policy group holds the digests and
  the first policy, over the fake and the file's rig.

These scenarios are tested only in part. None of them blocks the archive:

- **counted-policy**
  - *A root file replaced, unsigned* asserts the `NotApprover` refusal. It
    does not assert that nothing is appended.
  - *The first policy that lists a member*: the head is the first policy.
    The file profile's
    `members_added_by_a_later_commit_count_from_that_commit` covers the
    real choice.
- **move-checks and installation-apply**
  - *A counted approver's move while a change waits* does not assert that
    the target is handed the head's version.
  - *The policy's move while a change waits*: the promoters of `stable` are
    the same at the first policy and at the head.
- **promotion**: the record's walk of an attached chain has no test of its
  own. The ask's walk is tested.
- **command-line**
  - *Policy asks nothing else*: "writes nothing" is checked only as no
    keeper record.
  - *A file that is no bundle*: the parser's words are not asserted.
    `--signed` with `--json`, `--branch` or `--drive` has no test.
- **conformance-suite**
  - The counted scenarios cite 9 and 143. The decision is named only in
    doc comments, since `Scenario.cites` holds numbers.
  - Three of the four counted scenarios are in the group `promotion`. The
    spec says the ledger's and apply's groups.
- **seam-contracts and policy-file**: the first policy along a merged
  branch runs over a stand-in git whose `rev-list` output is fixed.
- **seam-fakes and conformance-suite**: *Signed policies as last read*
  holds one signed policy, not two.
- **drive-store**: *The event's permission* has no test of its own.

## Other findings

- **The decision that this change carries has a newer accepted version.**
  `a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it@c3f9917647ac`
  is accepted. It amends `@1452dbd57da6`, which the proposal and the claims
  of tasks 7.1 to 7.3 cite, and `boom show` marks that source out of date.
  In the new version, timber checks the signature of a change of approvers
  against the keys that the drive's timber store holds
  (`each-drives-timber-store-holds-the-keys-that-sign-in-it`). This change
  still checks Sigstore bundles under the policy's roots, as every person's
  move on main does. Moving to keys in the drive's store is work for every
  move, not for this change alone.
- **The cloud and the new event.** `v1.PolicySigned` is added to version 1
  of timber's store, which `drive/mod.rs` lists as spoken. No delta or
  design says whether the cloud's pin of the store knows the event.
