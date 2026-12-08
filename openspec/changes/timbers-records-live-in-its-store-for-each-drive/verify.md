# Verify: timbers-records-live-in-its-store-for-each-drive

Verified on 2026-12-07 against
`change/timbers-records-live-in-its-store-for-each-drive` at `452ae0eb`.
The whole checks fail: `cli:tools` fails one test,
`serve::a_process_ends_at_its_next_idle_once_the_served_layout_is_removed`.
Every task is done and the change is valid under `--strict`. The work
falls short of its specs in one place. So the change is not archived:

1. `cli:tools`: `serve::a_process_ends_at_its_next_idle_once_the_served_layout_is_removed`
   panicked at `crates/timber/tests/end_to_end/serve.rs:694:21`, "the
   lock was let go: \"WouldBlock\"".
2. The fake keeper answers its publishes and its refusals as held, or
   absent, where it was never read from its source and the source cannot
   be reached. seam-contracts' "A keeper never read from its source"
   says they answer unreadable with the source's words, and seam-fakes
   says the fake keeper answers its records as the keeper's contract
   says.

## The whole checks

The three layers that CLAUDE.md names ran once, in one moon run, inside
`devenv shell`:

```
devenv shell -- moon run ':#check-static' ':#check-fast' ':#check-tools' --summary
```

The run exited 1 with moon's `task_runner::run_failed`, "Task cli:tools
failed to run. Process cargo failed: exit code 101". No task replayed
from the cache. `cli:tools` is the one task that failed:

```
cli:tools | ---- serve::a_process_ends_at_its_next_idle_once_the_served_layout_is_removed stdout ----
cli:tools | thread 'serve::a_process_ends_at_its_next_idle_once_the_served_layout_is_removed' (569303785) panicked at crates/timber/tests/end_to_end/serve.rs:694:21:
cli:tools | the lock was let go: "WouldBlock"
cli:tools | test result: FAILED. 189 passed; 1 failed; 0 ignored; 0 measured; 13 filtered out; finished in 179.26s
```

The test removes the served layout, waits for `serve_with` to answer
`Served::Idle`, and then takes `serve.lock` once, at once. The lock was
still held. The test passed in the run at `8cd1caaa`, and no commit since
then changes `crates/timber/src/commands/serve/` or the test.
`serve_with` (`crates/timber/src/commands/serve/mod.rs:157-178`) says that
a process spawned as the last holder lets go can hold a copy of the
lock's descriptor until it runs, and asks again for `HELD` before it
answers `Held`. The test asks once. Other tests of the same binary spawn
processes at the same time, so the test can fail when it races with one
of them. This stage did not run it again. The code stage finds whether
the test or the serving process's end needs the fix.

| task | tests |
|---|---|
| `cli:test` | 871 unit, 29 seam, passed |
| `cli:tools` | 189 passed, 1 failed, the 13 of `live::` skipped as the task names them |
| `core:test` | 538 and 24 passed |
| `conformance:test` | completed after `cli:tools` failed; moon printed no test output for it |
| `seams:test` | 104 passed |
| `fakes:test` | 3 passed |

Every other task in the run completed with no failure. Among them are
each format, lint and typecheck task, `cli:schema-generated`,
`conformance:coverage`, `root:changes`, `root:changes-cases`,
`root:specs`, `root:compile-server`, `nix:test`, `nix:typecheck`,
`plugin-herdr:test-sh`, `plugin-herdr:test-dash` and `site:build`.
`root:lint-biome` reported 2 infos, and `plugin-claude-code:validate`
reported 1 plugin directory warning. Neither causes its task to fail.

## OpenSpec

- `openspec instructions apply --change timbers-records-live-in-its-store-for-each-drive --json`:
  `state: all_done`, 55 of 55 tasks done.
- `openspec validate timbers-records-live-in-its-store-for-each-drive --strict`:
  "Change 'timbers-records-live-in-its-store-for-each-drive' is valid".
- `root:changes`, which archives each open change to a scratch copy of
  the specs and validates what it writes, passed in the run above.

## The work against the specs

The verify at `8cd1caaa` traced each requirement and scenario of the 18
delta specs to the code and tests, and found three unmet and three
partly met. This verify read each of the commits since, `d502cf52` to
`452ae0eb` (tasks 7.7 to 7.11), against the requirements they meet and
the ones they amend, by reading the code and its tests.

### Met since the last verify

- **channel-status, "Everything kept deleted answers the same"**
  (`specs/channel-status/spec.md:3-21`), amended by task 7.7 to
  host-record's S12: each promoted channel empty and each environment
  following one saying so after the rebuild, and the same environments
  once the gate brings the chain.
  `s12_the_environments_answered_again_from_the_keepers_reports`
  (`crates/timber-conformance/src/core/status.rs`) asserts those words.
- **host-record, "A keeper as last read"** and its new scenario "A
  keeper as last read under a policy of no environment"
  (`specs/host-record/spec.md:190-198`): `rebuild` asks the keeper's
  `read` after its reads and before any record, and answers
  `Read::Kept` unreadable with its words
  (`crates/timber-core/src/record.rs:215-228`), whatever environments
  the policy declares. Tested by
  `a_keeper_answered_as_last_read_with_no_environment_declared_records_nothing`
  (`crates/timber-core/tests/core/record.rs`).
- **publishing, "A move read across its roots"**
  (`specs/publishing/spec.md:3-15`): `carry::history` hands the bound
  keeper the record's roots and the bound one before it writes the mark
  or reads a chain (`crates/timber-core/src/carry.rs`, `to.ledger.across(roots)`).
  `a_carry_through_a_keeper_bound_with_no_roots_reads_the_head_left_and_appends_nothing`
  (`crates/timber-core/tests/core/carry.rs`) carries through a keeper
  that reads the bound root alone until handed roots, and the binary
  tier's `carried_between` binds its keeper with no roots, as the
  bindings do (`crates/timber/tests/end_to_end/registry/mod.rs:861-870`).
- **promotion, "A refused promotion is recorded"**, with the new
  scenario "A refused move back" (`specs/promotion/spec.md:117-129`):
  `moved` sets the `Refusing`'s version once the chain names it
  (`crates/timber-core/src/ledger.rs`), tested by
  `a_refused_promotion_back_is_recorded_naming_the_version_it_was_to_move_back_to`.
- **channel-status, "Status answers the drive and its store's sync"**,
  with the new scenario "A bindings file that cannot be read"
  (`specs/channel-status/spec.md:83-99`): status names the drive of the
  keeper it bound alone (`crates/timber/src/commands/status.rs`, `ask`),
  tested as text and JSON by
  `cli::a_broken_bindings_file_is_the_channels_answer_and_the_record_still_answers`.
- **drive-store, "A read says whether it was read from the source"**
  (`specs/drive-store/spec.md:245-251`): the drive's keeper answers its
  `read` by design 5's rule through the serving process (`Ask::Read`)
  and through a store opened alone, and its `published` and `refusals`
  ask it first (`crates/timber/src/profiles/ledger/drive/keeper.rs:542-620`).
  `a_store_never_read_from_its_source_answers_its_read_publishes_and_refusals_unreadable`
  (`crates/timber/src/profiles/ledger/drive/conformance.rs`) tests it.

### Not met

**seam-contracts, "The keeper says how it reads its store", scenario "A
keeper never read from its source"** (`specs/seam-contracts/spec.md:89-104`),
with **seam-fakes, "The fake keeper keeps publishes, reports and
refusals"** (`specs/seam-fakes/spec.md:3-11`): "WHEN the keeper never
read its store from the source, and the source cannot be reached THEN
its read, its publishes and its refusals answer unreadable with the
source's words". The fake keeper's `read` answers so
(`crates/timber-fakes/src/ledger.rs:408-436`), but its `published`
(`ledger.rs:327-342`) and `refusals` (`ledger.rs:388-400`) never look at
`unreachable`: a fake keeper made unreachable before it answered
anything answers each publish and refusal it holds, and absent where it
holds none. seam-fakes says the fake keeper answers its records "as the
keeper's contract says", so the fake and the drive's keeper answer this
case apart, and a core test over the fakes sees a record where the
drive's keeper answers unreadable. Task 7.8 asked the fake for `read`
alone, which is why the checks pass. The keeper's group
(`crates/timber-conformance/src/seams/ledger.rs`) has no scenario of
this requirement, so it holds neither keeper to it; the drive's keeper
meets it through its own unit test above. Answering `published` and
`refusals` unreadable where the fake is unreachable and its `read`
would be, and a scenario of the keeper's group that plays "A keeper
never read from its source" over both keepers, would meet the words.

### Scenarios no test exercises as written

These stand as the last verify listed them; the code meets each as
read:

- command-line's "A drive from the environment" and "A drive named on
  the command line": no test runs status with `TIMBER_DRIVE` or with
  `--drive d1` beside another `TIMBER_DRIVE` and checks it read
  `timber_d1`; precedence is tested in `open.rs`, the JSON members with a
  hand-set binding.
- drive-store's "A promotion's event" and "The events of a publish and a
  promotion": no test compares a `Promoted` event's envelope with the
  attached claim byte for byte.
- serving-process's "An event waiting at the idle time": only
  `Leading::waiting()` is tested, not `serve_with` past its idle time.
- host-bindings' "Status with a ledger table": the nearby test uses a
  malformed file, not `[ledger]`.
- environment-reports' "Apply on a chain as last read": tested at
  `newest()` only, not through apply.

### Words outside the specs

- `crates/timber/tests/end_to_end/cli.rs:726` says the promotion is on
  origin's ledger refs; the test appends it to the drive's store.
- `plugins/herdr/tests/docs/kinds/agentplot/alpha/status.json:357` and
  `.../gamma/status.json:42` give status's `published` a `record` field
  naming `/srv/<repo>/.git/timber/published`, which `Status` no longer
  has; the plugin reads no `record`, so no frame changes.
- `crates/timber/src/commands/status.rs:536` and timber-core's
  `status.rs:683` (the `Runs` doc) say an environment's reports are read
  "from the host's copy as last fetched"; the keeper answers them as
  last read from the drive's store.
