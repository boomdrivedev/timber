# Verify: timbers-records-live-in-its-store-for-each-drive

Verified on 2026-12-07 against
`change/timbers-records-live-in-its-store-for-each-drive` at `f82b7479`.
The whole checks pass. Every task is done, the change is valid under
`--strict`, and the work meets each requirement and scenario of its
specs. The change is archived.

## The whole checks

The three layers that CLAUDE.md names ran once, in one moon run, inside
`devenv shell`, on a clean tree:

```
devenv shell -- moon run ':#check-static' ':#check-fast' ':#check-tools' --summary
```

The run exited 0: "Actions: 57 completed, 4 skipped". No task replayed
from the cache. The four skipped actions are moon's own setup
(`SetupProto`, `SetupToolchain(rust)`, `SetupEnvironment(rust)`,
`InstallDependencies(rust)`); every task ran and passed.

| task | tests |
|---|---|
| `cli:test` | 872 unit, 29 seam, passed |
| `cli:tools` | 190 passed, the 13 of `live::` skipped as the task names them |
| `core:test` | 538 and 24 passed |
| `conformance:test` | 37 and 35 passed |
| `seams:test` | 104 passed |
| `fakes:test` | 3 passed |

The other tasks passed: each format, lint and typecheck task,
`cli:schema-generated`, `conformance:coverage`, `root:changes`,
`root:changes-cases`, `root:specs` (52 passed), `root:compile-server`,
`root:compile-server-cases`, `nix:test`, `nix:typecheck`,
`plugin-herdr:test-sh`, `plugin-herdr:test-dash`,
`plugin-claude-code:hooks` and `site:build`. `root:lint-biome` reported
2 infos, and `plugin-claude-code:validate` reported 1 plugin directory
warning, `ICON_MISSING`. Neither causes its task to fail.

Among the passing tests are the ones the change's last tasks name:
`serve::a_process_ends_at_its_next_idle_once_the_served_layout_is_removed`,
`serve::an_idle_process_ends_and_lets_the_lock_go`,
`commands::serve::tests::the_lock_is_let_go_as_it_is_dropped_while_a_copy_of_its_descriptor_is_held`,
`the_keepers_group_over_timber_local` and
`the_keepers_group_over_a_store_whose_sync_answers_no_connection`.

## OpenSpec

- `openspec instructions apply --change timbers-records-live-in-its-store-for-each-drive --json`:
  `state: all_done`, 57 of 57 tasks done.
- `openspec validate timbers-records-live-in-its-store-for-each-drive --strict`:
  "Change 'timbers-records-live-in-its-store-for-each-drive' is valid".
- `root:changes`, which archives each open change to a scratch copy of
  the specs and validates what it writes, passed in the run above.

## The work against the specs

The verifies at `8cd1caaa` and `452ae0eb` traced each requirement and
scenario of the 18 delta specs to the code and its tests. This verify
read the commits after `452ae0eb`, `b76783d6` and `f82b7479` (tasks
7.12 and 7.13), against the requirements they meet, by reading the code
and its tests. No delta spec changed after `452ae0eb`.

- **serving-process, "One lock keeps the host's process one"**: the
  process lets the lock go as it exits. `serve_with` holds the lock it
  took as `Taken`, which unlocks it, not only closes it, as it is
  dropped on each return (`crates/timber/src/commands/serve/mod.rs`). A
  process another thread spawned while the lock was held shares the
  lock's open file description until it runs, so the unlock lets the
  lock go for that copy too. The unit test takes the lock, holds a copy
  of its descriptor, drops `Taken`, and takes the lock again from a new
  descriptor. The binary tier's `an_idle_process_ends_and_lets_the_lock_go`
  and `a_process_ends_at_its_next_idle_once_the_served_layout_is_removed`
  ask the lock once after the process answers `Idle`, and pass.
- **seam-contracts, "The keeper says how it reads its store"**, both
  scenarios, with **seam-fakes, "The fake keeper keeps publishes,
  reports and refusals"**: the fake keeper answers its `published` and
  `refusals` unreadable with the source's words where it is unreachable
  and never answered from the source, as its `read` does
  (`crates/timber-fakes/src/ledger.rs`, `LedgerState::never_read`). The
  keeper's group (`crates/timber-conformance/src/seams/ledger.rs`) plays
  "a keeper read from its source, then cut off", whose read answers as
  last read with the source's words, and "a keeper never read from its
  source", whose read, publishes of any component and of `lib`, and
  refusals answer unreadable with the source's words. Both play over the
  fake keeper (`tests/suite/fakes.rs`) and over the drive's keeper on
  `d1` (`crates/timber/src/profiles/ledger/drive/conformance.rs`), and
  are inapplicable to the drive `local`, which never syncs.

### Scenarios no test exercises as written

The code meets each of these as read; no test plays it as the scenario
words it:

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
