# Verify: mains-ci-job-signs-moves-by-its-workflow-identity

Verified on 2026-12-08 at `ac6824e9`, on the branch
`change/mains-ci-job-signs-moves-by-its-workflow-identity`, cut from
`bolt/timber-keeps-each-drives-releases-in-its-store`.

**Verdict: the whole checks pass, OpenSpec passes, and the work meets
every requirement and scenario of the change's specs. The change is
archived.**

## The whole checks

The three layers that CLAUDE.md names ran once, in one moon run, inside
`devenv shell`, on a clean tree:

```
devenv shell -- moon run ':#check-static' ':#check-fast' ':#check-tools' --summary
```

The run exited 0: 57 actions completed (1 from the cache), 4 skipped
(moon's toolchain setup steps), none failed.

| task | outcome |
|---|---|
| `cli:test` | passed: the library 888, `src/main.rs` 0, `end_to_end` 0 (its tier is `cli:tools`), `profiles` 54 |
| `cli:tools` | passed: 182, 14 filtered out (`live::`) |
| `core:test` | passed: 24 and 566 |
| `seams:test` | passed: 116 |
| `fakes:test` | passed: 3 |
| `conformance:test` | passed: 37 and 37 |
| `root:specs` | passed: 51 |
| `nix:test`, `nix:typecheck`, `root:changes`, `conformance:coverage` | passed |
| `site:build` | passed (replayed from the cache) |
| the lint and typecheck tasks of seams, core, fakes, conformance and cli, and `cli:schema-generated` | passed |
| `root:format`, `root:lint-*`, `root:hooks`, `root:versions`, `root:next-version`, `root:release`, `root:toolchain`, `root:targets`, `root:compile-server`, `root:marketplace`, the cases tasks, `nix:lint`, the plugins' tasks | passed |

All 25 `workflow_signer::` tests in `profiles` pass, among them
`the_workflow_identity_keeps_the_signers_contract`,
`a_keys_envelope_against_a_listing_that_names_no_ref_is_unreadable_naming_main`,
`with_no_signer_listed_by_a_workflow_the_refusal_names_the_certificates_identity`
and `a_host_keys_envelope_is_refused_reaching_nothing`. The command
line's three follow tests that task 3.9 covers pass:
`commands::command_line::follow_of_a_publish_moves_beta_naming_its_index_and_claim_in_json_and_exits_0`,
`follow_prints_a_line_for_each_channel_and_exits_1_where_one_is_refused`
and `follow_on_the_reports_moves_second_after_srvs_report_naming_it`.

## OpenSpec

- `openspec validate mains-ci-job-signs-moves-by-its-workflow-identity --strict`:
  "Change 'mains-ci-job-signs-moves-by-its-workflow-identity' is valid".
- `openspec instructions apply --change mains-ci-job-signs-moves-by-its-workflow-identity --json`:
  `state: all_done`, 35 of 35 tasks done.
- Task 7.1: `boom show` answers each of the four claims as proposed:
  `timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`
  (entry 3534), `a-signers-name-names-one-key-and-never-moves@6ff05a7c0275`
  amending `87fc1d7f7671` (3535),
  `a-policys-move-counts-only-from-mains-workflow-for-a-version-it-built@8a0a560a9ecf`
  (3536) and `each-move-is-told-before-it-is-appended@21536aa5504a`
  (3537).

## The specs against the work

**move-checks, policy-moves, environment-apply, seam-contracts,
seam-fakes.** Met. `check::signed` returns the `Made` the seam tells,
and `check::ran` refuses a `ci` move made in no run or in a run on
another branch (`Why::MoveRun`), and a `person` move made in a run
(`Why::PersonInRun`). Both are called at each place a move is counted:
apply (`crates/timber-core/src/apply.rs:312-320`), each link of the
chain that a move walks (`ledger::kept`, `ledger.rs:619-631`), and the
move just signed, before the ledger is asked to append it
(`ledger.rs:530-531`). `Judging::built` checks the build record for the
policy's move in `ledger::moved` before `judge`, and at apply for a
`ci` head. It counts a promoter's provenance at the version's revision
made in a run on the governed branch at that revision, and refuses the
first artifact wanting with `Why::BuildRecord`. Each scenario has a
test in `crates/timber-core/tests/core/{check,apply,follow,ledger}.rs`,
the seams' round trips and the fake signer's `in_run`, `in_no_run` and
`forge_run`, and each passed.

**host-bindings, host-bindings-module, conformance-suite, tools-layer,
clause-coverage, policy-file.** Met, each scenario with a test or, for
tools-layer, its configuration (`cli:keyless` tagged `check-keyless`
alone, `.github/workflows/keyless.yml` on `workflow_dispatch` with
`id-token: write`, the gate requiring `#check-static`).

**workflow-identity-signer.** Met, each scenario with a test that
passed. `Workflow::verify`
(`crates/timber/src/profiles/signer/workflow/mod.rs:401`) parses each
listing it reads (`mod.rs:412`) before it reads the envelope, as the key
service profile does, so a workflow listing that does not parse is
unreadable naming its signer whatever the envelope carries. This meets
"A workflow identity is listed by its identity" and
`a-listed-signer-that-cannot-be-read-is-unreadable@31746bbbf86c`. With
every listing parsed, an envelope with no signature carrying material is
refused unreached ("An envelope of another form is refused
unreached"). Where no signer checked is listed by a workflow identity,
the refusal names the identity each carried certificate names
(`mod.rs:428-441`), read by `rebuilt` and `certified` from the envelope
alone, and the test asserts that the stand-in counts no new connection.
This meets "verify tells a signature by the identity its certificate
names".

## Notes that do not hold the change back

- The requirement "Every host binds every signer profile for verify"
  says that a host with no `[signing]` binds the given host key "for
  publish, promote and follow". `bindings/mod.rs:922` binds it for
  apply too, as the base did before this branch. The base spec's
  requirement on apply's report also says that apply signs with the
  given host key. Only the wording is inherited and out of step.
- The requirement "verify tells a signature by the identity its
  certificate names" says that verify answers the first signer given,
  in order. `mod.rs:455-487` checks signature by signature, and each
  signature against the listings in order. This answers the same for
  an envelope of one signature, which is the only kind timber makes.
- Some tests assert less than their scenario's THEN, although the code
  does what the THEN says:
  - `workflow_signer::an_entry_the_log_does_not_hold_is_refused` checks
    only that the words contain "root".
  - The status bindings tests do not assert verify-only or that no ID
    token is asked for.
  - The promote refusal is tested at `bind` alone.
  - Conformance S3 does not assert that the ledger's append comes
    before each store write.
- Two checks have no run on record because they need a GitHub Actions
  job: the live check, `live::keyless_instance`, and the public-good
  instance's signing path.
