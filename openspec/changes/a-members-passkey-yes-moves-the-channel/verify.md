# Verify: a-members-passkey-yes-moves-the-channel

Verified on `change/a-members-passkey-yes-moves-the-channel` at
`aeec2af5`, 2026-12-10.

**Verdict: not archived.** The binary tier fails seven tests that this
change breaks, two scenarios are not met by the code, and several of the
change's deltas state scenarios or requirements the work does not hold.
The change goes back to its code stage.

## The whole checks

Each layer ran once, `devenv shell -- moon run ':#<layer>'`.

| layer | outcome |
|---|---|
| `check-static` | passed, 17 tasks |
| `check-fast` | passed, 46 tasks |
| `check-tools` | **failed**: `cli:tools`, 179 passed, 7 failed |

The seven failures are all in `crates/timber/tests/end_to_end`, in
modules outside the five that task 8.2's check filters
(`cli`, `laptop`, `promote`, `one_host`, `follow`). Each one fails on
this change's rules: an approver is a member, and promote binds no
signer.

- `adapter::an_environment_is_applied_through_the_repositorys_definition`
  (`adapter.rs:194`): `timber promote <version> --to beta` is refused
  `no_member` for `beta`, since the scratch policy lists no member; the
  test expects exit 0 and then applies the move.
- `herdr_documents::the_environments_the_plugin_renders_are_the_binarys_own`
  (`herdr_documents.rs:565`): the fixture's policy is unreadable,
  "[environments.desk] names the approver ops, which [signers.ops] lists
  by no passkey" (`herdr_documents.rs:499-502` lists `ops` by `ssh`).
- `policy_file::the_policy_group_over_the_policy_file`: 2 of 17 scenarios
  fail, `environments declared` (136) and `a channel's promoters and
  approvers` (82, 32, 33), each unreadable because an approver is listed
  by `key` (the rig writes every signer as `key = …`,
  `policy_file.rs:77` and `:191`). The scenario itself,
  `crates/timber-conformance/src/seams/policy.rs:703-767`, still asserts
  the old rule: a non-member `desk` as a named approver, and
  `NoneNamed([desk, main])` where a channel names none, which holds a
  promoter. It passes over the fake policy only.
- `status_across_machines::` four tests
  (`a_machine_cut_off_from_its_remote_shows_every_channel_and_says_when`,
  `a_machine_that_never_published_answers_every_channel_as_the_one_that_promoted`,
  `a_machine_that_never_published_reads_the_same_environments_from_one_store`,
  `everything_kept_deleted_answers_the_same_record_once_rebuilt_and_each_chain_at_its_next_move`),
  all at `status_across_machines.rs:208`: the test binds `For::Promote`
  and signs provenance with `binding.seams.signers[0]` as `desk`, which
  answers absent, "no identity is at hand, since this host binds no
  key", since promote now binds no signer to sign.

## OpenSpec

- `openspec instructions apply --change a-members-passkey-yes-moves-the-channel --json`:
  state `all_done`, 28 of 28 tasks ticked.
- `openspec validate a-members-passkey-yes-moves-the-channel --strict`:
  "Change 'a-members-passkey-yes-moves-the-channel' is valid".
- Task 7.1's four claims are proposed in Boom (`boom show`):
  `a-members-signature-is-a-sigstore-bundle-with-its-passkey-assertion`
  (51c297af6362, naming the OID 1.3.6.1.4.1.68056.1),
  `a-persons-move-counts-only-through-a-members-signature`
  (b5c2a6f9f1b1),
  `a-persons-move-is-asked-then-recorded-as-its-member-signed-it`
  (289453ae89cb) and `a-signers-name-names-one-key-and-never-moves`
  (64607c376edd); none is accepted yet.

## Requirements and scenarios

Every requirement and scenario of the twelve delta specs was read
against the code and its tests. All but those below are met, among them
every check of the passkey profile's `verify` (`EXTENSION` is
`1.3.6.1.4.1.68056.1`, `passkey/mod.rs:74`; the client data's type, the
challenge over the certificate's SubjectPublicKeyInfo, the relying
party's hash, the user-present and user-verified flags and the ES256
signature, `passkey/mod.rs:228-273`; `sign` absent, `:289-297`), and
143 cited by the signer group's rotated root and out of the register.

### Not met by the code

1. **move-checks, "A member's move of stable".** The scenario says the
   apply "names `chuck` and the member `mbr_7Q2` as who asked". It
   names neither: `Applied` (`timber-core/src/apply.rs:84-97`) has no
   asker or member, `apply.rs:336-344` passes the told `Made` only to
   `check::ran` and drops it, `commands/apply.rs` prints neither, and
   `tests/core/apply.rs:1974` asserts only the version handed over.
2. **promotion, "A host the policy does not let promote".** The
   scenario says a host key's signed person's move is refused "saying a
   person's move is signed by a member". Over the policy file it is
   not: the file never makes a key an approver, so the host key's
   envelope matches no listing, `tell_run` tells no `Made`, and
   `check::signed` answers `NotApprover` (`check.rs:367-370`), "desk may
   not ask for rc; ask one of …", with no word of a member. Only the
   fakes, whose policy puts the key among the approvers
   (`tests/core/ledger.rs:907`), give `NotAMember`. The binary tier's
   `promote.rs:485-520` asserts "desk may not ask for rc" alone, and its
   `desk` claims `provenance` only, not a promotion as the scenario sets
   up.
3. **promotion, requirement "A promotion is a person's move".** It says
   a recorded claim names `person`, no cause and no one who asked. The
   record checks only the asker's kind (`ledger.rs:437`): a member's
   signed body that carries a `cause` or an `asked_by` is recorded as
   given, and status then shows that `asked_by`. No test covers it.

### Delta text the work does not hold

Each of these is in a MODIFIED or ADDED requirement of this change, so
the archive would write it into `openspec/specs` as it stands.

4. **conformance-suite, "Promotion over the fakes", scenario "The
   register after this unit"**: says 41 and 97 are pending with the first
   target and 125 with `the-policy-seam-lists-the-channels`. None of
   them is in the register: S16 cites 41 and 97
   (`register.rs:229` asserts it), and 125 is cited at
   `core/promotion.rs:89` and elsewhere. The delta copies the main
   spec's stale text (`openspec/specs/conformance-suite/spec.md:851-854`).
5. **command-line, "Policy shows the policy in force"**: the scenarios
   "The givens held off, beneath the table" and "A given switched on
   leaves the held part", and the `alpha` half of "alpha and its
   approvers shown", describe givens that hold `alpha` and `lts` off.
   The shipped givens hold no channel off (`givens.toml:8-10`, asserted
   at `profiles/policy/file/tests.rs:2077`), and a bare `[channels.alpha]`
   moves by promotion alone (`file/mod.rs:976`); the command-line test
   holds only because the fake scripts it (`command_line.rs:2431`).
6. **host-bindings, "`timber follow` binds the host's signer to sign each
   move", scenario "A host with no bindings file follows a publish"**:
   says `beta`'s move, signed by the given host key, is appended. The
   unit ahead's build-record rule refuses a host key's follow of any
   version with artifacts (`check.rs:622-650`), as
   `end_to_end/follow.rs:374-401` asserts.
7. **promotion, "A person's move is asked before it is signed"**: says
   the ask "SHALL sign, append and write nothing but a refusal's
   record". The ask to the version the channel is at appends the walked
   chain and mirrors the store (`ledger.rs:326-339`, asserted at
   `tests/core/ledger.rs:2373`), as the unchanged "A walked chain is
   appended only with the move's own promotion" and the proposed claim
   `a-persons-move-is-asked-then-recorded-as-its-member-signed-it` say.
   The delta's text needs that case.
8. **passkey-signer, "The same member under another root"**: says the
   refusal carries "the verifier's words on the chain". A second
   stand-in has its own log key, so `sigstore-verify` refuses at the
   log's entry ("unknown transparency log") before the chain; the test
   (`passkey_signer.rs:257-266`) asserts only "under the root acme".

### Main-spec requirements this change contradicts and leaves

9. `openspec/specs/host-bindings/spec.md`: "Apply binds the host's signer
   to sign its report" says "as publish and promote bind it"
   (`:501-503`), and "A promote with no ledger table" says `timber
   promote` appends (`:400-403`); this change makes promote bind no
   signer and append only with `--signed`. The delta modifies neither.

### Thinner than the scenario, not counted as gaps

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
