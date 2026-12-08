# Verify: timbers-records-live-in-its-store-for-each-drive

Verified on 2026-12-07 against
`change/timbers-records-live-in-its-store-for-each-drive` at `8cd1caaa`.
The whole checks pass, every task is done and the change is valid under
`--strict`. The work falls short of its specs in three places, so the
change is not archived:

1. channel-status's "Everything kept deleted answers the same" says the
   environments answer the same right after the rebuild; the build, the
   conformance suite and host-record's S12 answer them empty until the
   gate brings each chain.
2. A rebuild over a keeper answered as last read records every publish
   where the policy declares no environment, where host-record says it
   is unreadable and records nothing.
3. A publish from a moved repository reads the bound chain before the
   keeper is handed its roots, so through the bindings the carry is
   refused as a fork, where publishing says it carries and appends
   nothing.

## The whole checks

The three layers that CLAUDE.md names ran once, in one moon run, inside
`devenv shell`:

```
devenv shell -- moon run ':#check-static' ':#check-fast' ':#check-tools' --summary
```

The run exited 0: 57 actions completed, 4 skipped (moon's setup of the
toolchain and its dependencies), none failed and none replayed from the
cache. `root:compile-server` passed against the places' server.

| task | tests |
|---|---|
| `cli:test` | 870 unit, 29 seam, passed |
| `cli:tools` | 190 passed, the 13 of `live::` skipped as the task names them |
| `core:test` | 535 and 24 passed |
| `conformance:test` | 37 and 35 passed |
| `seams:test` | 104 passed |
| `fakes:test` | 2 passed |

Every format, lint and typecheck task passed, with `cli:schema-generated`,
`conformance:coverage`, `root:changes`, `root:changes-cases`,
`root:specs`, `nix:test`, `nix:typecheck`, `plugin-herdr:test-sh`,
`plugin-herdr:test-dash` and `site:build` among them.
`root:lint-biome` reported 2 infos, and `plugin-claude-code:validate`
warned that the plugin has no icon (`ICON_MISSING`); neither fails its
task.

## OpenSpec

- `openspec instructions apply --change timbers-records-live-in-its-store-for-each-drive --json`:
  `state: all_done`, 50 of 50 tasks done.
- `openspec validate timbers-records-live-in-its-store-for-each-drive --strict`:
  "Change 'timbers-records-live-in-its-store-for-each-drive' is valid".
- `root:changes`, which archives each open change to a scratch copy of
  the specs and validates what it writes, passed in the run above.

## The work against the specs

Each requirement and scenario of the 18 delta specs was traced to the
code and tests at `8cd1caaa` by reading them. The three findings below
were read in the code by this stage; none of them is exercised by a test,
which is why the passing checks do not show them.

### Not met

**channel-status, "Everything kept deleted answers the same"**
(`specs/channel-status/spec.md:3-18`). The requirement says "status
SHALL answer the same record and environments once rebuilt from the
store and git", and its scenario "The reports' copy deleted" says that
after `timber_local` is deleted and the record rebuilt, "the
environments' part of both answers is equal". The rebuild appends no
promotion, so each promoted channel is empty, and each environment
following it answers absent saying its channel is empty
(`crates/timber-core/src/status.rs`, `runs` and `empty`). The conformance
test `s12_the_environments_answered_again_from_the_keepers_reports`
(`crates/timber-conformance/src/core/status.rs:1508-1560`) asserts exactly
that, and the environments equal only once the gate promotes `stable`
again. host-record's S12 (`specs/host-record/spec.md:84-87`), amended by
task 7.2, says the same. channel-status was not amended with it, so the
two delta specs contradict each other and channel-status contradicts the
build. The requirement and its scenario need the words of host-record's
S12: the record the same once rebuilt, the channels and environments the
same once the gate has brought each chain.

**host-record, "A rebuild records the reports the store holds", scenario
"A keeper as last read"** (`specs/host-record/spec.md:190-193`): "the
keeper answers as last read and the record is rebuilt → the rebuild is
unreadable with the keeper's words, and nothing is recorded". `rebuild`
(`crates/timber-core/src/record.rs:113-241`) learns how the keeper was
read only through `acted_reports`, which it calls once per environment
the policy declares (`record.rs:181-185`). `Ledger::published` carries no
`Read`, and the drive keeper's `published` never asks how the store was
read (`crates/timber/src/profiles/ledger/drive/keeper.rs:545-568`). So
where the policy declares no environment, a rebuild over a keeper as last
read (a synced store cut off, or opened alone with no serving process)
records every publish it finds. The one test,
`a_keeper_answered_as_last_read_makes_the_rebuild_unreadable_and_records_nothing`,
declares an environment, so it never reaches this case.

**publishing, "A moved repository's chains are read across its roots",
scenario "A move read across its roots"** (`specs/publishing/spec.md:3-13`).
The keeper is bound with no roots
(`crates/timber/src/bindings/mod.rs:980-987`, `Client::of(..., &[], ...)`),
so it reads the bound root alone. The publish's carry
(`crates/timber-core/src/carry.rs`, `root`) runs `self::history` before
it hands the keeper its roots (`seams.ledger.across(&roots)` comes after,
at the end of `root`), and `publish` calls no `hand_roots` before it.
`carry_channel` reads the bound chain through `from_source(to.ledger, …)`
and refuses as a fork unless that chain holds the head the left root
holds. With the head appended under `acme/app` and the bound keeper
reading `acme/site` alone, a publish after a move refuses every channel
with a chain as a fork, where the spec says the carry appends nothing and
the gate's next promotion names that head as its predecessor. The tests
hide it: the fakes copy the chains into the bound ledger
(`crates/timber-conformance/src/world.rs:340-360`, `chains_copied`), the
fake keeper ignores its roots, and the binary tier's `carried_between`
builds its `Client` with both roots handed
(`crates/timber/tests/end_to_end/registry/mod.rs:860-867`). Handing the
keeper the recorded roots before the carry reads a chain would meet the
words; a test through the bindings would show it.

### Partly met

- **promotion, "A refused promotion is recorded"**
  (`specs/promotion/spec.md:117-122`, "naming the channel, its component,
  the version"): `promote` sets the refusal's version to none for
  `To::Back` (`crates/timber-core/src/ledger.rs:221-232`), and `moved`
  resolves the version from the chain without handing it to the
  `Refusing`, so a refused `--back` is recorded with no version. No test
  covers it.
- **channel-status, "Status answers the drive and its store's sync"**
  (`specs/channel-status/spec.md:81-91`, "Status SHALL name the drive it
  read and its store"): with a bindings file that cannot be read, status
  still reads the record and the sync through the keeper it binds alone
  (`crates/timber/src/commands/status.rs:186-195`), but names the drive
  only from the binding (`status.rs:99`), so its text has no drive line
  and its JSON no `drive` or `store`. command-line's "where its binding
  was made" allows this; channel-status has no such words.
- **drive-store, "A read says whether it was read from the source"**
  (`specs/drive-store/spec.md:245-251`): `Keeper::published` and
  `Keeper::refusals` (`keeper.rs:545-614`) never call `read()`, so a
  synced store cut off and never read from the source answers its
  publishes and refusals absent, not unreadable with the sync's words.
  The same cause as the rebuild finding above.

### Scenarios no test exercises as written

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

- `crates/timber/src/commands/status.rs` (its module doc and the
  environment's doc) and the `Runs` doc of timber-core's `status.rs`
  still speak of the host's copy and reports in the store.
- `crates/timber/tests/end_to_end/cli.rs:707-708` says the promotion is
  on origin's ledger refs; the test appends it to the drive's store.
- `plugins/herdr/tests/docs/kinds/agentplot/alpha/status.json:357` and
  `.../gamma/status.json:42` give status's `published` a `record` field
  naming `/srv/<repo>/.git/timber/published`, which `Status` no longer
  has; the plugin reads no `record`, so no frame changes.
