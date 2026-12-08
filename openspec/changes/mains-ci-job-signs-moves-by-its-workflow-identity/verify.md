# Verify: mains-ci-job-signs-moves-by-its-workflow-identity

Verified on 2026-12-08 at `6f5feec5`, on the branch
`change/mains-ci-job-signs-moves-by-its-workflow-identity`, cut from
`bolt/timber-keeps-each-drives-releases-in-its-store`.

**Verdict: the whole checks fail, and the change is not archived.** One
test of the binary tier fails: `promote::an_approvers_asking_moves_the_channel`.
The change validates strictly and every task is ticked. The code meets
each requirement of the delta specs, but some scenarios have no test, or
a test that asserts less than the scenario says. The change goes back to
its code stage.

## The whole checks

The three layers that CLAUDE.md names ran once, in one moon run, inside
`devenv shell`, on a clean tree:

```
devenv shell -- moon run ':#check-static' ':#check-fast' ':#check-tools' --summary
```

The run exited 1 with `Task cli:tools failed to run. Process cargo
failed: exit code 101`. moon stopped the run when `cli:tools` failed.

| task | outcome |
|---|---|
| `cli:tools` | **failed**: 180 passed, 1 failed, 14 filtered out (`live::`) |
| `seams:test` | passed, 116 |
| `nix:test` | passed: "every case holds" |
| `root:specs` | passed, 51 |
| `root:changes` | passed: "1 open, each valid under openspec validate --strict" |
| `conformance:coverage` | passed, read at boomdrivedev/blueprints `fecf4d9` |
| the lint tasks of seams, core, fakes, conformance and cli | passed |
| the typecheck tasks of seams, core, fakes and conformance | passed |
| `root:format`, `root:lint-*`, `root:hooks`, `root:versions`, `root:release`, `root:toolchain`, `root:targets`, `root:compile-server`, `nix:lint`, `nix:typecheck`, the plugins' tasks | passed |
| `core:test`, `cli:test`, `conformance:test`, `fakes:test`, `cli:typecheck`, `cli:schema-generated` | **not run**: stopped by moon while they waited on cargo's build lock, with no test result printed |
| `site:build` | **not run**: never started |

The failure, in its own words:

```
---- promote::an_approvers_asking_moves_the_channel stdout ----

thread 'promote::an_approvers_asking_moves_the_channel' panicked at crates/timber/tests/end_to_end/promote.rs:536:5:
assertion `left == right` failed: the signer (host key) could not read the key the policy lists for the signer ci
Base64 encoding error: invalid Base64 encoding
drive local

  left: 3
 right: 0
```

Its cause, from reading the code: the test's policy (`rc_asked_by`,
`promote.rs:491`) lists `ci` by
`ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv ci@desk`, a key cut short.
Before this change, promote never read `ci`'s key, because `desk` signs
the move. Now `ledger::moved` tells its own signed move through
`check::signed` before the append (`ledger.rs:530`, decision 6). That
check verifies through the approvers `["ci", desk]` in order, and the
host key profile answers unreadable for `ci`'s listing
(`a-listed-signer-that-cannot-be-read-is-unreadable`). The branch does
not touch `promote.rs`. The code stage decides the fix: a key that parses
in the fixture, or a different reading of a listed signer that cannot be
read.

Outside the layers, task 4.1's own check, `nix build .#default
--no-link`, passed: the flake's package builds with sigstore-rust's
crates.

## OpenSpec

- `openspec validate mains-ci-job-signs-moves-by-its-workflow-identity --strict`:
  "Change 'mains-ci-job-signs-moves-by-its-workflow-identity' is valid".
- `openspec instructions apply --change mains-ci-job-signs-moves-by-its-workflow-identity --json`:
  `state: all_done`, 27 of 27 tasks done.
- Task 7.1: `boom show` gives each claim as proposed, in entries 3534 to
  3537: `timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`,
  `a-signers-name-names-one-key-and-never-moves@6ff05a7c0275` (amends
  `87fc1d7f7671`),
  `a-policys-move-counts-only-from-mains-workflow-for-a-version-it-built@8a0a560a9ecf`
  and `each-move-is-told-before-it-is-appended@21536aa5504a`.

## The specs against the work

The 12 delta specs were read against the code and its tests. Each
requirement is met in the code, and the checks run in the order the
specs name:

- `ledger::moved`: the signer for its kind, then the index read and its
  landing, then the build record (the policy's move alone), judge, sign,
  the told move and its run, then the append.
- apply: the signer, then the head's run, where it moves from, the read,
  the build record (`ci` alone), judge, then the target.

The build record counts through any promoter that is given the kind
`provenance`. A person's move asks no build record. The core reads no
signature material.

These scenarios have no test, or a test that asserts less than their
THEN. Each is code-stage work: a test, or a spec that says what is
tested.

### move-checks

1. **S9, "A promoter's key away from main's workflow": no test.** No apply
   test puts at the head an envelope that names a listed promoter
   (`main`) but is signed by a host key. The only uses of the stray
   signer (core `follow.rs:2007`, `ledger.rs:1918`) are on follow and
   promote, where nothing is appended. The code refuses it
   (`check.rs:293-294`).
2. **"main's workflow runs the policy's move on another branch": the test
   asserts another refusal.** The THEN says it is refused "naming the
   signer and that no listed promoter made it". Core
   `follow.rs:2022` asserts `Why::MoveRun { signer: HOST, branch: main,
   ran: Some(dev) }`. With the workflow profile, the `dev` identity does
   not verify against a `@refs/heads/main` listing, so the answer would
   name no listed promoter. That path is tested only in pieces
   (`workflow_signer.rs:356`, core `follow.rs:2005`). No `timber follow`
   on `dev` runs end to end.

### policy-moves and host-bindings

3. **"main's workflow signs beta's move" and "Main's CI job publishes and
   follows": the apply and the log entry are not tested.**
   `mains_ci_job_publishes_and_follows_moving_beta_by_its_workflow_identity`
   (`end_to_end/follow.rs:283`) runs `follow` and `verify` and no
   apply. Its policy declares no environment. Both THENs end with an
   apply of an environment on `beta` counting the move. The test also
   reads only `material.certificate` and never the log's entry, which
   policy-moves' THEN names. The host-bindings requirement says "apply
   each report as its signer through the workflow identity profile",
   and nothing tests that with a workflow signature.
4. **Wrong forms in host-bindings' requirements with no case in
   `bindings/wrong/`:** `[signing]` with `workflow` beside `kms`
   (`signer/mod.rs:242`). A `[sigstore]` file that cannot be read, with
   the operating system's words. A signing configuration that does not
   parse: the one parse case sets both paths to `/dev/null`, so the root
   fails first.

### workflow-identity-signer

5. **"A stand-in instance": the second half is not tested.** The THEN
   says "an envelope it signed under the public-good instance is refused
   under the stand-in's root".
   `the_given_instance_and_another_stand_in_refuse_the_stand_ins_signature`
   (`workflow_signer.rs:445`) tests the other way round: the stand-in's
   envelope is refused under the public-good root and under another
   stand-in.
6. **"A certificate from another authority" does not isolate the
   chain.** `workflow_signer.rs:303` verifies under a second stand-in
   whose root differs in every key: its authority, its log and its
   certificate log. sigstore-verify checks the log's entry before the
   chain, so the refusal comes from the unknown log, not from the chain.
   The identity it asserts comes from `certified()`, which reads the
   certificate whether or not verification passes. The scenario asks for
   "the verifier's words on the chain". A root that keeps the stand-in's
   log keys and names another authority would test it.
7. **The issuer of "main's workflow listed" is not tested.** The stand-in
   always issues for GitHub Actions' issuer (`keyless/mod.rs:296`,
   `:655`), so a verify that ignored the issuer would pass every test.

These hold in the code, but no test would fail if they broke. They are
recorded here and are not counted against the change:

- The build record is checked before judge, but each refusal test's
  version holds every required claim, so a swap would pass.
- The build record counts through any promoter, but each test's
  provenance is made by the move's own signer.
- "No ID token is asked for" at status, sync and promote holds because
  only `Workflow::sign` asks one. No test watches a token endpoint.
- Where the host names no `[signing]`, the binding reads
  `signing.key.pub` before `[sigstore]` is read. So publish, promote,
  follow and apply read one file before they answer that `[sigstore]` is
  unreadable. verify, the scenario's command, is unaffected.

## What goes back to the code stage

- The failing test, `promote::an_approvers_asking_moves_the_channel`,
  so that `check-tools` passes, and a whole run of the three layers in
  which every task runs.
- The test gaps 1 to 7 above.
