# Verify: a-members-passkey-yes-moves-the-channel

Verified on `change/a-members-passkey-yes-moves-the-channel` at
`1870494c`, 2026-12-10, cut from
`bolt/a-members-passkey-yes-moves-a-channel`.

**Verdict: the work holds, and the change is archived.** Each layer of
the whole checks passes, every task is done, the change validates
strictly, and the work meets each requirement and scenario of its twelve
deltas.

## The whole checks

Each layer ran once, as the repository's CLAUDE.md names them, each
through `devenv shell -- moon run ':#<layer>'`, on the branch as it
stood with a clean tree.

| layer | exit | outcome |
|---|---|---|
| `check-static` | 0 | passes: 17 tasks, 1 replayed from moon's cache (`nix:lint`) |
| `check-fast` | 0 | passes: 46 tasks, `nix:lint` replayed; `seams:test` 129, `fakes:test` 8, `core:test` 24 and 627, `conformance:test` 37 and 40, `cli:test` 970 and 73, `root:specs` 55, each with none failed; `plugin-herdr:test-sh` and `test-dash` 29 each; `conformance:coverage`, `site:build` and `root:changes` pass |
| `check-tools` | 0 | passes: `cli:tools`, 186 passed; the 14 `live::` tests are skipped by the task, as the binary tier does |

The seven binary-tier tests the earlier verify found failing pass: the
`adapter::` test of the repository's definition, the `herdr_documents::`
test of what the plugin renders,
`policy_file::the_policy_group_over_the_policy_file` and the four
`status_across_machines::` tests, with
`promote::a_persons_move_the_desks_host_key_signed_is_refused_at_its_record`.

`conformance:coverage` reads the statement at `boomdrivedev/blueprints
fecf4d9`: 145 clauses, 126 cited and 19 pending. 143 is cited and in no
register entry (`register.rs:174-190`), and 41, 97 and 125 are cited and
in none. `root:changes` answers the change open and valid under
`--strict`, archiving to specs that are valid.

## OpenSpec

- `openspec instructions apply --change a-members-passkey-yes-moves-the-channel --json`
  answers `state: all_done`, every task ticked, 9.1 to 9.7 among them.
- `openspec validate a-members-passkey-yes-moves-the-channel --strict`
  answers "Change 'a-members-passkey-yes-moves-the-channel' is valid"
  and exits 0.
- The claims of tasks 7.1 and 9.7 are proposed in Boom (`boom show`),
  none accepted yet:
  `a-members-signature-is-a-sigstore-bundle-with-its-passkey-assertion`
  (51c297af6362),
  `a-persons-move-counts-only-through-a-members-signature`
  (b5c2a6f9f1b1),
  `a-persons-move-is-asked-then-recorded-as-its-member-signed-it`
  (aae4b8f8b5a2, amending 289453ae89cb with the record's refusal of a
  filled body and apply naming who asked) and
  `a-signers-name-names-one-key-and-never-moves` (64607c376edd).

## Requirements and scenarios

Every requirement and scenario of the twelve delta specs was read
against the code and its tests. Each is met. What the earlier verify
found short now holds:

- **move-checks, "A member's move of stable"; the apply's delta, "Apply's
  answer names who moved the channel".** `Applied` carries `asker`,
  `signer` and `member` (`timber-core/src/apply.rs:94-97`, filled at
  `:427-429`); `timber apply` prints "a person's move by chuck, the
  member mbr_7Q2" beneath its first line (`commands/apply.rs:131-138`);
  the JSON form is asserted at `tests/core/apply.rs:946-948`, the core's
  answer at `:2008-2016`, and the suite's apply group at
  `timber-conformance/src/core/apply.rs:285-287`.
- **promotion, "A host the policy does not let promote".**
  `Why::NotApprover`'s words end "a person's move is signed by a
  member" (`timber-seams/src/error.rs:713`); the binary tier's desk, a
  host key the policy lets claim a promotion, is refused at its record
  in those words (`end_to_end/promote.rs:526-533`).
- **promotion, "A promotion is a person's move" and "A signed move whose
  body names its asker is refused".** `recording` refuses a body naming
  a cause or an `asked_by`, `Why::PersonsMoveFilled`, before the channel
  is found (`timber-core/src/ledger.rs:448-460`); each of the three
  combinations is refused with nothing written
  (`tests/core/ledger.rs:727-767`), and the refusal reads back
  (`error.rs:1724`, `the_refusals_of_a_persons_move_and_its_member_read_back`).
- **promotion, "A person's move asked to where the channel is brings its
  chain".** The ask brings the kept chain and mirrors the store, signing
  nothing (`ledger.rs:326-339`), asserted at `tests/core/ledger.rs:2417`.
- **conformance-suite, "The register after this unit".** S16 cites 41
  and 97 and neither is pending (`register.rs:229-245`); 125 is cited.
- **command-line, "Policy shows the policy in force".** "No given held
  off" (`command_line.rs:2800-2840`), "The givens held off, beneath the
  table" with `canary` and `extended` (`:2368-2424`), and "alpha and its
  approvers shown" with `alpha` following each publish with prereleases
  (`:2426`).
- **host-bindings.** "A host with no bindings file follows a publish" is
  refused on the version's build record, as `end_to_end/follow.rs`
  asserts; "A table the file leaves out is bound to its given profile"
  records with `--signed`, and "Apply binds the host's signer to sign
  its report" binds as publish and follow, so no main-spec requirement
  says promote signs or appends unasked.
- **passkey-signer, "The same member under another root".** The refusal
  names `chuck` and the root `acme` (`tests/profiles/passkey_signer.rs:257-266`).
- **policy-file and conformance-suite, the policy group over members.**
  `desk` is a member under the rig's root, a channel naming no approvers
  answers the members alone, and no member is among the promoters
  (`timber-conformance/src/seams/policy.rs:711-783`), passing over the
  fake policy and over the policy file in the binary tier.

### Thinner than the scenario, not counted as gaps

- command-line, "A given switched on leaves the held part": no test
  renders a channels answer with `canary` in force and `extended` alone
  held; the in-force rows and the held part render from separate lists,
  each tested.
- A laptop-built version moved by a person is refused only at
  `Judging::built_for` (`tests/core/check.rs:1055`); no test drives a
  record of an unbound channel into `Why::BuildRecord`.
- "A policy landed between the ask and the record" re-scripts the fake
  policy rather than landing a revision (`tests/core/ledger.rs:663`).
- No apply-level test has a member who is no approver, an `after`
  channel's person's move, or a policy that drops `gate`.
- herdr's "any member that may claim a promotion"
  (`plugins/herdr/lib/words.jq:226`) has no test in
  `plugins/herdr/tests/run.sh`.
