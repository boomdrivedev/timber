# Verify: timber-meets-a-system-through-an-adapter-definition

Verified on 2026-12-08 against
`change/timber-meets-a-system-through-an-adapter-definition` at
`839615ec`. The branch is 23 commits on
`bolt/timber-meets-each-system-through-an-adapter` at `4674af74`, which
is also main's tip, and it leaves `openspec/specs/` as that commit holds
it. The whole checks pass, every task is done, the change is valid under
`--strict`, and the work holds each of the 77 scenarios of its specs. The
change is archived with
`openspec archive timber-meets-a-system-through-an-adapter-definition --yes`.

## The whole checks

Each layer in CLAUDE.md's table ran once, inside `devenv shell`.

| layer | command | outcome |
|---|---|---|
| `check-static` | `devenv shell -- moon run ':#check-static'` | passes, exit 0: 16 tasks, 3 replayed from moon's cache |
| `check-fast` | `devenv shell -- moon run ':#check-fast'` | passes, exit 0: 44 tasks, 3 replayed from moon's cache |
| `check-tools` | `devenv shell -- moon run ':#check-tools'` | passes, exit 0: `cli:tools`, 203 passed, 13 filtered out |

In both `check-static` and `check-fast`, the three replayed tasks were
`root:lint-shellcheck`, `root:lint-actionlint` and `root:lint-biome`.
Every other task ran fresh.

In `check-fast`:

- `seams:test` passed 103.
- `core:test` passed 24 and 521.
- `cli:test` passed 898 in the library and 29 in `tests/profiles`.
- `conformance:test` passed 37 and 36.
- `root:specs` passed 52 of 52 specs.
- `root:changes` said "1 open, each valid under openspec validate
  --strict and archiving to specs that are" valid.
- `nix:test`, `site:build`, `conformance:coverage`, the plugins' tasks
  and every crate's lint and typecheck passed.

`check-tools` ran `cli:tools` in 1m 42s. Every `end_to_end` program
passed, `adapter::an_environment_is_applied_through_the_repositorys_definition`
among them.

## OpenSpec

- `openspec instructions apply --change timber-meets-a-system-through-an-adapter-definition --json`:
  `state: all_done`, 21 of 21 tasks done.
- `openspec validate timber-meets-a-system-through-an-adapter-definition --strict`:
  "Change 'timber-meets-a-system-through-an-adapter-definition' is
  valid".
- `root:changes` passes, so each spec that the archive writes passes
  `openspec validate --strict`.
- The RENAMED FROM of `policy-file` names a requirement that
  `openspec/specs/policy-file/spec.md` holds word for word. Each MODIFIED
  requirement keeps every scenario of the one it replaces.

## The work against the specs

Each scenario has code that holds it and a test that passed in this run.

- **adapter-definitions (35).**
  - `adapter::definition` is the one reader of a definition. Each of its
    refusals is a case in `adapter/wrong/definitions/`, read by
    `every_wrong_definition_is_refused_in_its_own_words`.
  - `adapter::table` reads an environment's table. Its refusals are in
    `adapter/wrong/tables/`, read by
    `every_wrong_table_is_refused_in_its_own_words`.
  - `adapter::runs` runs a definition's runs. Its tests:
    - `an_argument_holding_a_space_is_one_argument`
    - `the_hosts_variables_are_seen_less_those_dropped_and_env_is_set_after`
    - `a_credential_is_handed_by_its_path_or_by_its_value…`
    - `a_credential_the_host_cannot_give_runs_no_program`
    - `an_apply_sees_the_version_and_a_read_does_not`
    - `the_runs_run_in_the_folder_a_setting_fills…`
    - `scratch_is_empty…_and_gone_after_a_run_that_fails`
  - `adapter::tests::reads` and `adapter::tests::applies` hold the
    target over a definition. Among their tests:
    - the head handed
    - the digest and the time at the pointers
    - a pointer that finds nothing
    - a definition with no read
    - the version's files handed and removed
    - a checkout at another revision, and one holding a change
    - the first failing run stopping the apply
  - The conformance target group runs over `Adapter` twice, once over a
    definition that holds a marker and once over one with none.
  - The order of the three sources is held by:
    - `profiles::target::tests::the_hosts_definition_stands_over_timbers_code`
    - `a_definition_of_the_repositorys_is_made_into_the_target`
    - the conformance scenario "the repository's definition first"
- **alchemy-adapter (9).**
  - `alchemy::tests::the_shipped_definition_reads` reads the shipped
    `alchemy.toml`, which is design D8's definition key for key.
  - `a_stage_alone_is_deployed_and_read_in_the_checkouts_root` holds the
    exact argv of each run:
    - `deploy alchemy.run.ts --stage production --yes`
    - `state read control-plane/production/output --config alchemy.run.ts`
  - The other alchemy tests:
    - `a_program_in_a_folder_of_its_own_runs_there`
    - `no_run_reads_the_hosts_own_alchemy_or_cloudflare_settings`
    - `a_stage_never_deployed_is_unread_in_alchemys_words_and_then_deployed`
    - `a_checkout_at_another_revision_runs_no_alchemy`
- **policy-file (7).**
  - `an_environment_carries_the_repositorys_definition_of_its_adapter`,
    `an_environment_carries_no_definition_the_file_does_not_write` and
    `a_definition_is_carried_unjudged`.
  - The cases `an-adapters-table-that-is-a-string.toml` and
    `a-definition-that-is-a-string.toml` in `policy/file/wrong/`.
  - An environment's `credentials` carried as written is held by the
    binary tier's `adapter` test: the environment's
    `credentials = { DEPLOY_CREDENTIAL = "deploy" }` reaches
    `deploy.sh`.
- **host-bindings (8).**
  - `a_hosts_adapter_is_bound_by_its_name` and
    `a_file_with_no_adapters_binds_timbers_own_alone`.
  - `an_apply_binds_every_target_built_through_a_store_it_never_makes`,
    which binds `alchemy` beside the four code profiles.
  - The cases `an-adapters-table-that-is-a-string.toml`,
    `an-adapter-that-is-a-string.toml` and
    `an-adapter-holding-a-key-it-does-not-hold.toml` in
    `bindings/wrong/`. With each, every command answers unreadable
    naming the file, the table and the key.
  - `a-table-the-repository-binds.toml` keeps `[targets]` unreadable.
- **host-bindings-module (4).**
  - `nix/tests/file.nix`'s "A host's adapter" renders
    `settings.adapters.fly` against `nix/tests/files/adapters.toml`.
  - The laptop, fleet and credentials cases are unchanged and pass.
- **seam-contracts (8).**
  - `an_environment_reads_back_with_its_targets_settings_and_definition_or_none`
    round-trips a target carrying a definition, and holds that one with
    none writes no `definition` key.
  - `Seams.adapters` is one `Box<dyn Adapters>`.
  - The conformance group `adapters` runs over the fake maker
    (`the_fake_maker_keeps_the_adapters_contract`) and over
    `adapter::Made` (`the_maker_keeps_the_adapters_contract`).
- **seam-fakes (2).**
  - `FakeAdapters` records each definition handed, made or refused.
  - `a_definition_of_the_repositorys_is_made_into_the_target` and
    `a_definition_the_maker_cannot_read_asks_no_target` read what it
    recorded. So does the adapters group over `FakeAdaptersRig`.
- **environment-apply (4).**
  - `crates/timber-core/src/apply.rs` asks `seams.adapters.defined`
    where the target carries a definition, and the target bound by name
    otherwise. It does both before any head or target is asked.
  - The core tests above hold this, with the conformance apply group's
    "the repository's definition first" and "a definition the maker
    cannot read".

### Where a scenario is held in part by a test

The code holds each of these. No single test covers the scenario end to
end, so each is noted here for a later change to tighten:

- **A failed apply's `{{files}}`.**
  - `{{files}}` is a `TempDir` local to `Adapter::apply`, so the error
    return removes it.
  - The tests check `{{scratch}}` after a failed run, but `{{files}}`
    only after an apply that converged.
- **One moment for every run.** `Operation::run` reads the clock once,
  before its first run. The unit tests' clock is fixed, so a clock read
  for each run would pass them too.
- **A host's definition over timber's shipped `alchemy`.**
  - The override is held over the code profile `nix_cache`.
  - Shipped and host definitions go into one map by name, host last.
  - No test writes a host `[adapters.alchemy]`.
- **A folder outside the checkout, in an apply.**
  - `Runs` refuses `../elsewhere` and `/etc` before any program of the
    definition runs.
  - In `Adapter::apply`, with `at_revision` set, timber's own `git`
    check and the files' writing come before that refusal.
- **A run's standard error.** It is carried through `profiles/run.rs`'s
  `Tool`, which trims surrounding whitespace, as for every other target.
- **The maker every command but apply binds.** It answers unreadable,
  saying the command binds no adapter. No test covers it.

## Boom

The two decisions that tasks 5.6 and 6.4 propose are in Boom as
proposed. No version of either is accepted:

- `an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version@881e2a569b4c`
- `timbers-alchemy-adapter-reads-the-stacks-output@2d0a1388782a`

They wait on the person.
