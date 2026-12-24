# Verification

Read at `dfe29f482`, against the bolt
`bolt/a-landing-is-published-accepted-and-applied-under-its-judging-revision`.

**Outcome: not archived.** The repository's checks fail: three standing
tests in two tasks do not hold with this change. The code itself was read
against each requirement, and no requirement was found unmet.

## The repository's checks

`sluice exec bolt/a-landing-is-published-accepted-and-applied-under-its-judging-revision`,
run once, exited 1: `failed: cli:test, conformance:test`. Every other task
it ran passed.

### `conformance:test`: 41 passed, 1 failed

`fakes::a_target_that_reads_a_key_not_its_own_fails_the_target_group`
(`crates/timber-conformance/tests/suite/fakes.rs:258`):

```text
left:  ["a table with a key the target does not read", "the settings that name outputs"]
right: ["a table with a key the target does not read"]
outputs answered Unreadable(... what: "setting files of installation-1", said: Some("the fake target reads no setting files"))
```

The test sets the fake target's keys to `at` and `token` alone, which
takes away `files` and `archive`, the keys that `FakeTargetRig::new` now
says name outputs. Adding the two keys is not enough: the new scenario
also asks `outputs` of the foreign table, which a target that reads
`token` does not refuse naming `token`. So the group rightly fails in
both scenarios, and the test's expected list has to name both.

### `cli:test`: 1047 passed, 2 failed (`--lib`)

- `commands::apply::tests::an_installation_applied_prints_it_its_channel_the_version_its_index_and_the_report`
  (`crates/timber/src/commands/apply.rs:596`):

  ```text
  left:  [Outputs, Desired, Current, Apply, Report]
  right: [Desired, Current, Apply, Report]
  ```

  The helper `ops` of these tests (near line 545) lists `TargetOp::Outputs`,
  which the core's and the conformance suite's helpers leave out.

- `commands::apply::tests::a_site_deployed_exits_0_with_its_report_signed_and_is_not_deployed_again`
  (`crates/timber/src/commands/apply.rs:892`): exit 4 in place of 0.

  ```text
  absent: output swancloud-srv.tar.gz in version 0.4.0 of swancloud-srv, which the installation live names in archive at 78a870cf00de48f84f63eb589384873d3591d002
  ```

  The answer is the one the spec asks for: the test's version holds no
  file of the default archive, since its artifact is of the ecosystem
  `eco`. The test's version has to hold the file `swancloud-srv.tar.gz`,
  or the file of an output that its table names in `archive`.

## OpenSpec

- `openspec instructions apply --change ... --json`: `all_done`, 24 of 24
  tasks.
- `openspec validate ... --strict`: the change is valid.
- Each MODIFIED requirement keeps every scenario of its standing spec.

## The requirements

Read in the code and its tests. The unit tests named ran in the checks
above and passed.

| spec | requirement | held by |
|---|---|---|
| installation-apply | output settings at the judging revision | `output_settings.rs` `read`; six tests `output_settings_*` |
| installation-apply | the head where the judging revision has none | `judged`, and the required key kept; four tests `head_settings_*` |
| installation-apply | settings that cannot be read stop the apply | `unread_at`; two tests `unread_settings_*` |
| installation-apply | absent where the version lacks a named output | `Handed::held`; three tests `lacking_output_*` |
| seam-contracts | a target answers its output settings | `Target::outputs` of the adapter, Dash0 and the clan push, with a test for each; for `alchemy`, whose settings are all strings, the adapter's test of a definition with no output setting |
| seam-fakes | the fake target's output settings | three tests in `timber-fakes`' `target.rs` |
| conformance-suite | the target's group, and the apply group | the scenario "the settings that name outputs", and three in `core/apply.rs`; the groups pass over the fakes |
| adapter-definitions | the type `output`, its default, form, placeholder and missing file | `definition.rs`, `table.rs`, `Adapter::holds_outputs`, and their tests and snapshots |
| cloudflare-workers-adapter | `archive` names one output | `cloudflare_workers.toml` and three tests |
| nix-cache-target | `list` is an `output`; the script takes settings as arguments | `nix_cache.toml` and its unit tests; the shell's words in `build` by an `end_to_end` test |

## Not run here

The checks named for this head run no `end_to_end` test. So
`a_build_holding_a_shells_words_runs_none_of_them` and the three `a_list_`
tests of `nix_cache_script.rs` were read and not run, and the three live
rigs were only linted.

## Beside the failures

The docs of `FakeTargetRig` and of its `READS`
(`crates/timber-conformance/src/fakes.rs`) still say that the fake target
reads `at` and no other key. It now reads `archive` and `files` too.
