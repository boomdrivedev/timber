# Verify: each-environments-policy-names-what-runs-its-apply

Verified on 2026-12-08 against
`change/each-environments-policy-names-what-runs-its-apply` at
`f585ec42`, which holds `bolt/timber-meets-each-system-through-an-adapter`'s
tip `a9024cce`. The whole checks pass, every task is done, the change is
valid under `--strict`, and the work holds each scenario of its specs.
The change is archived with
`openspec archive each-environments-policy-names-what-runs-its-apply --yes`.

## The whole checks

Each layer ran once, as CLAUDE.md names it, inside `devenv shell`.

| layer | command | outcome |
|---|---|---|
| `check-static` | `devenv shell -- moon run ':#check-static'` | passes, exit 0: 16 tasks, 4 replayed from moon's cache, 25s |
| `check-fast` | `devenv shell -- moon run ':#check-fast'` | passes, exit 0: 44 tasks, 4 replayed from moon's cache, 30s |
| `check-tools` | `devenv shell -- moon run ':#check-tools'` | passes, exit 0: `cli:tools`, 203 passed, 13 `live::` tests skipped by the task's own `--skip live::`, 1m 26s |

`check-static` ran fresh the format, lint and typecheck of `seams`,
`fakes`, `core`, `conformance` and `cli`, `root:format` and
`nix:typecheck`; `nix:lint` and the `root:lint-actionlint`,
`root:lint-shellcheck` and `root:lint-biome` linters replayed.

In `check-fast`, every task but those four linters ran fresh.
`seams:test` passed 104, `fakes:test` 0, `core:test` 523 and 24,
`conformance:test` 37 and 36, and `cli:test` 903 and 29. `site:build`,
`conformance:coverage`, `root:specs`, `root:release`, `root:toolchain`,
`root:hooks`, `root:targets` and `root:changes-cases` passed.
`root:changes` said "changes: 1 open, each valid under openspec validate
--strict and archiving to specs that are" valid.

## OpenSpec

- `openspec instructions apply --change each-environments-policy-names-what-runs-its-apply --json`:
  `state: all_done`, 12 of 12 tasks done.
- `openspec validate each-environments-policy-names-what-runs-its-apply --strict`:
  "Change 'each-environments-policy-names-what-runs-its-apply' is
  valid", exit 0.
- `root:changes` passes, so each spec that the archive writes passes
  `openspec validate --strict`.

## The bolt taken in (task 4.3)

`a9024cce`, the bolt's tip, is an ancestor of `f585ec42`, and
`openspec/specs/` at `f585ec42` is the bolt's, byte for byte. Against
the bolt, the branch's code adds this change's work and drops nothing
of the bolt's: its only removed lines are doc comments reworded to name
both sides and `use` lists reflowed to take `AppliedBy`. The bolt's
`definition` and this change's `applied_by` stand side by side; the
makers each side added take the other's field (`applied_by: None` in
`crates/timber-seams/src/policy.rs`, `definition: None` in
`crates/timber-core/tests/core/publish.rs`), and the bolt's scenarios
and tests stand before this change's below each marker.

The deltas apply over the bolt's specs as written. The bolt changed
`policy-file`'s "An environment's target is one adapter's table" and
added the `[adapters]` requirements, neither of which this change
modifies; the two `policy-file` requirements it modifies, "The
environments' words are read" and "An environment's words outside C.10
are unreadable", are at the bolt as the deltas take them, with each of
their scenarios kept. `seam-contracts` and `environment-apply`, which
the bolt changed, take only added requirements, none there already.

## The work against the specs

Each scenario of the five delta specs has a test that holds it or, where
noted, the one code path that a tested case shares. Each test named here
passed in this run.

- **seam-contracts.** `AppliedBy` (`Ci`, `Kind`, `Schedule`, snake case)
  and `DeclaredEnvironment::applied_by` (`serde(default,
  skip_serializing_if)`) in `crates/timber-seams/src/policy.rs`.
  `an_environments_applied_by_is_written_as_the_file_writes_runs` holds
  "Written and read back" (`production` writes `{ "ci": "github-actions" }`
  and each variant round-trips) and "An answer written before" (JSON with
  no `applied_by` reads as none and writes none back). "An environment
  applied by a kind" and "An environment that names nothing" are held by
  the conformance policy group's "environments declared".
- **policy-file.** `applied_by_of` in
  `crates/timber/src/profiles/policy/file/mod.rs` reads `runs` in design
  D1's order. The three bindings: `an_environment_applied_by_ci_names_its_service`,
  `an_environment_applied_by_a_kind_names_it_as_written` (`timber/apply`
  and `acme/apply@2`, the channels answer the givens alone, so the
  environment makes no channel) and
  `an_environment_applied_by_a_scheduler_names_it_as_written` (`dagu` and
  `systemd`). "A file from before `runs`":
  `an_environment_applied_by_nothing_writes_no_runs`. Each refusal of
  "A `runs` outside its form is unreadable" and "A `ci` binding names a
  CI service the cloud starts" is a case under `wrong/` with its
  snapshot, held by `each_wrong_policy_file_answers_as_its_snapshot`:
  `runs-that-is-a-string`, `runs-naming-no-binding`,
  `runs-naming-two-bindings` (`runs.ci and runs.kind`),
  `runs-naming-a-workflow` (`runs.workflow`),
  `runs-whose-binding-is-a-table` (`runs.ci`),
  `runs-naming-an-empty-scheduler` (`runs.schedule`) and
  `runs-naming-a-ci-the-cloud-does-not-start` (`gitlab`, "bound as a
  schedule"). Each names `[environments.site]`, makes the channels and
  the environments unreadable, and ends in `RUNS_FORM`'s words. "A host
  as the binding" (`runs.host`) takes the unknown-key path that
  `runs.workflow` holds. "A workflow named beside the environment's
  words" takes the other-key refusal that
  `a-targets-key-on-an-environment.toml` holds, whose snapshot names
  `runs` among an environment's words; the refusal of another key comes
  before `runs` is read.
- **conformance-suite.** The policy group's "environments declared"
  declares `cache` applied by `Kind("timber/apply")` and `prod` applied by
  none, and passed over the fake (`the_fake_policy_keeps_the_policys_contract`)
  and over the policy file (`policy_file::the_policy_group_over_the_policy_file`
  in `check-tools`, whose `environments_file` writes `runs`). Both
  scenarios cite 136, which had already left the register. The apply
  group's "an environment applied by CI", citing 88 and 136, passed in
  `the_core_applies_over_the_fakes`.
- **environment-apply.** "Apply is the same whatever runs it": the apply
  group's "an environment applied by CI" asserts the target's calls
  (desired, current, apply, report), the head's version handed to it and
  the same answer and report as for `cache` naming nothing. Outside the
  policy file profile, the seam, status and the CLI's status line, every
  mention of `applied_by` under `crates/` is a maker passing
  `applied_by: None`, so apply reads nothing of it. "No command starts
  what runs an apply": `a_publish_applies_no_environment_whatever_runs_it`;
  no command and no core crate starts a job, offers a launch or holds a
  timer.
- **environment-status.** `EnvironmentStatus::applied_by` is copied from
  the declared environment alone. `status_carries_what_runs_each_environments_apply`
  holds both scenarios of "Status shows what runs each environment's
  apply": `srv` by `Ci("github-actions")`, `desk` by none, no target
  asked; `the_core_answers_status_over_the_fakes` passed with it.
  `what_runs_an_environments_apply_prints_on_its_line_and_in_its_json`
  holds "Two environments, as text and JSON": `srv`'s line ends with
  `; applied by kind timber/apply`, `desk`'s carries none, and the JSON
  carries `{ "kind": "timber/apply" }` for `srv` and no `applied_by` for
  `desk`.

The site's pages, `guides/integrations/targets.mdx` ("What runs an
environment's apply") and `guides/integrations/surfaces.mdx` (the status
line and `--json`), say what tasks 2.4 and 3.3 ask, and `site:build`
passed.

Task 2.5's decision is in Boom as proposed, no version accepted:
`timber-reads-an-environments-runs-as-one-of-three-bindings@9902546da8d2`,
citing `an-apply-runs-wherever-the-operator-binds-it`, accepted at
`e3342ec21808`, and `the-core-starts-nothing-after-an-offer-or-a-landing`.
It waits on the person.
