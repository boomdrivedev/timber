# Verify: mains-ci-job-signs-moves-by-its-workflow-identity

Verified on 2026-12-08 at `27ad0151`, on the branch
`change/mains-ci-job-signs-moves-by-its-workflow-identity`, cut from
`bolt/timber-keeps-each-drives-releases-in-its-store`.

**Verdict: the whole checks fail, and the change is not archived.**
Three unit tests of the `timber` crate fail in `cli:test`. Each is a
`timber follow` over the fakes whose host signs in no run, so the build
record now refuses its move. The change validates strictly and every
task is ticked. Each scenario that the last verify found untested now
has a test, and every one of those tests that ran passed. The change
goes back to its code stage.

## The whole checks

The three layers that CLAUDE.md names ran once, in one moon run, inside
`devenv shell`, on a clean tree:

```
devenv shell -- moon run ':#check-static' ':#check-fast' ':#check-tools' --summary
```

The run exited 1 with `Task cli:test failed to run. Process cargo
failed: exit code 101`. moon stopped the run when `cli:test` failed.

| task | outcome |
|---|---|
| `cli:test` | **failed**: the library's unit tests, 885 passed, 3 failed. cargo stopped after the library, so the crate's other test programs, `profiles` (with `workflow_signer::`) among them, did not run |
| `cli:tools` | **not finished**: stopped by moon with 180 of 182 tests passed and none failed. Every `follow::`, `promote::` and `one_host::` test passed |
| `core:test` | passed, 24 and 566 |
| `seams:test` | passed, 116 |
| `fakes:test` | passed, 3 |
| `conformance:test` | passed, 37 and 37 |
| `nix:test`, `nix:typecheck` | passed: "every case holds" |
| `root:specs` | passed, 51 |
| `root:changes` | passed: "1 open, each valid under openspec validate --strict" |
| `conformance:coverage` | passed, read at boomdrivedev/blueprints `fecf4d9` |
| `site:build` | passed (replayed from the cache) |
| the lint and typecheck tasks of seams, core, fakes, conformance and cli, and `cli:schema-generated` | passed |
| `root:format`, `root:lint-*`, `root:hooks`, `root:versions`, `root:next-version`, `root:release`, `root:toolchain`, `root:targets`, `root:compile-server`, `root:marketplace`, the cases tasks, `nix:lint`, the plugins' tasks | passed |

The failures, in their own words:

```
---- commands::command_line::follow_of_a_publish_moves_beta_naming_its_index_and_claim_in_json_and_exits_0 stdout ----
thread '…' panicked at crates/timber/src/commands/command_line.rs:1248:5:
assertion `left == right` failed: { … "channels": [ { "answer": "refused",
  "refused": { "source": { "seam": "policy", "profile": "bound" },
  "why": { "build_record": { "artifact": "sha256:5904c54d…", "branch": "main",
  "revision": "28fb4dd8…", "why": { "no_run": { "signer": "host" } } } } },
  "channel": { "name": "beta" } } ] … }
  left: 1
 right: 0

---- commands::command_line::follow_prints_a_line_for_each_channel_and_exits_1_where_one_is_refused stdout ----
thread '…' panicked at crates/timber/src/commands/command_line.rs:1292:5:
  beta:
    the policy (bound) refused: the artifact sha256:5904c54d… has no build record made in a run on main at 28fb4dd8…: host's provenance was made in no run
  edge:
    the policy (bound) refused: host may not promote edge; its promoters are release

---- commands::command_line::follow_on_the_reports_moves_second_after_srvs_report_naming_it stdout ----
thread '…' panicked at crates/timber/src/commands/command_line.rs:1341:5:
assertion `left == right` failed: { … "channels": [ { "answer": "refused",
  "why": { "build_record": { … "why": { "no_run": { "signer": "host" } } } },
  "channel": { "name": "second" } } ] … }
  left: 1
 right: 0
```

Their cause, from reading the code: the tests in
`crates/timber/src/commands/command_line.rs` follow with the fake signer
`host`, which is scripted in no run. Under this change a `ci` move
counts only where each artifact's provenance was made in a run on the
governed branch (move-checks delta: A move the policy makes counts only
on the version's build record). The branch does not touch
`command_line.rs`. Tasks 3.4 and 3.6 brought the core's and the
conformance suite's movers to a run on the world's branch, and 6.2
brought `one_host.rs`. No task brings the command line's follow tests.
The last verify did not see them fail, because moon stopped `cli:test`
then before it printed a result.

## OpenSpec

- `openspec validate mains-ci-job-signs-moves-by-its-workflow-identity --strict`:
  "Change 'mains-ci-job-signs-moves-by-its-workflow-identity' is valid".
- `openspec instructions apply --change mains-ci-job-signs-moves-by-its-workflow-identity --json`:
  `state: all_done`, 32 of 32 tasks done.
- Task 7.1: the four claims stand proposed in Boom, as the last verify
  read them, entries 3534 to 3537.

## The specs against the work

The code meets each requirement of the 12 delta specs, as the last
verify read it, and the six commits since then change only tests and the
one THEN of workflow-identity-signer's "A stand-in instance". Each
scenario that the last verify found untested now has a test that asserts
its THEN:

| scenario | test | ran |
|---|---|---|
| move-checks, S9 "A promoter's key away from main's workflow" | core `apply::a_promoters_key_away_from_mains_workflow_at_the_head_is_refused_naming_the_promoters` | passed |
| move-checks, "main's workflow runs the policy's move on another branch" | end-to-end `follow::mains_workflow_following_in_a_run_on_dev_moves_nothing_naming_betas_promoters` | passed |
| policy-moves, "main's workflow signs beta's move"; host-bindings, "Main's CI job publishes and follows" | end-to-end `follow::mains_ci_job_publishes_and_follows_moving_beta_by_its_workflow_identity`, now with the log's entry and an apply of `srv` on `beta` that signs its report through the workflow identity | passed |
| host-bindings, a workflow beside `kms`, a `[sigstore]` file that cannot be read, a signing configuration that does not parse | `bindings::tests::each_wrong_bindings_file_answers_as_its_snapshot`, three new cases | passed |
| workflow-identity-signer, "A stand-in instance" | `workflow_signer::an_envelope_a_job_signed_under_the_public_good_instance_is_refused_under_the_stand_ins_root` | **not run** |
| workflow-identity-signer, "A certificate from another authority" | `workflow_signer::a_certificate_from_another_authority_is_refused_with_the_verifiers_words_on_the_chain`, under a root that keeps the stand-in's logs | **not run** |
| workflow-identity-signer, "main's workflow listed" (its issuer) | `workflow_signer::a_certificate_another_issuer_issued_is_refused_naming_github_actions_issuer` | **not run** |
| promote's approvers, told before the append | end-to-end `promote::an_approvers_asking_moves_the_channel`, `ci` listed by a key that parses | passed |

The three `workflow_signer::` tests are in the `profiles` program, which
did not run because cargo stopped at the library's failures. This verify
does not say whether they pass.

## What goes back to the code stage

- The three failing tests in `crates/timber/src/commands/command_line.rs`:
  `follow_of_a_publish_moves_beta_naming_its_index_and_claim_in_json_and_exits_0`,
  `follow_prints_a_line_for_each_channel_and_exits_1_where_one_is_refused`
  and `follow_on_the_reports_moves_second_after_srvs_report_naming_it`.
  Each is refused at the build record because `host` signs in no run.
- A whole run of the three layers in which every task runs to its end,
  `cli:test`'s `profiles` program and the rest of `cli:tools` among them.
