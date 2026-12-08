# Verify: timbers-records-live-in-its-store-for-each-drive

Verified on 2026-12-07 against
`change/timbers-records-live-in-its-store-for-each-drive` at `67f11dac`,
which sits on main's tip `af8d57b0` (#3). Every task is done and the
change is valid under `--strict`. The change is not archived, for two
reasons. First, the whole checks fail: `root:compile-server` fails on
the host's settings, and moon then cancelled the Rust lints, typechecks
and tests, `nix:test`, `site:build` and the binary tier. Second, the
work does not meet every requirement of its specs. Seven scenarios or
requirements are not met, and several more are met only in part. Each
is listed below.

## The whole checks

The three layers that CLAUDE.md names ran once, in one moon run, inside
`devenv shell`:

```
devenv shell -- moon run ':#check-static' ':#check-fast' ':#check-tools' --summary
```

The run exited 1. moon reported one failure:

```
check-compile-server: a session's shell sets RUSTC_WRAPPER to
/nix/store/6yl7z7656y4bnpsvpsm3pbsca5dlsbjk-boomdrive-sccache-places, and
the host's compile server declares
/nix/store/p30yvdhbsc0gcjsanh268r5imgc2y12x-sccache-0.15.0/bin/sccache

  × Task root:compile-server failed to run.
  ╰─▶ Process sh failed: exit code 1
```

The failure is not in this change. `check-compile-server.sh`,
`devenv.nix` and `devenv.lock` are as they are on main. The session's
shell exports the places' wrapper, a `flock` around the same sccache.
The host's `~/.config/sluice/config.toml`, a link into the store last
written on 2026-12-07 at 15:35, declares the bare sccache in its
`[[caches]]` entry. Either the host's settings or the check must accept
the other's wrapper. That decision belongs to the host's owner, not to
this change's code.

When the task failed, moon cancelled every task still running and
started none after it. Out of the 45 tasks of the three layers:

| outcome | tasks |
|---|---|
| failed | `root:compile-server` |
| passed | `root:format`, `root:lint-actionlint`, `root:lint-biome` (2 infos), `root:lint-shellcheck`, `root:toolchain`, `root:versions`, `root:release`, `root:targets`, `root:targets-cases`, `root:changes`, `root:changes-cases`, `root:specs` (52 passed), `root:hooks`, `root:marketplace`, `nix:lint`, `nix:typecheck`, `seams:test` (104 passed), `fakes:test`, `conformance:coverage` (145 clauses: 131 cited, 14 pending), `plugin-herdr:test-sh` (29 passed), `plugin-herdr:test-dash` (29 passed), `site:toolchain`, `site:install`; replayed from the cache: `plugin-herdr:manifest`, `plugin-claude-code:validate`, `plugin-claude-code:hooks` |
| cancelled before an answer | `seams:lint`, `seams:typecheck`, `fakes:lint`, `fakes:typecheck`, `core:lint`, `core:typecheck`, `core:test`, `conformance:lint`, `conformance:typecheck`, `conformance:test`, `cli:lint`, `cli:typecheck`, `cli:test`, `cli:schema-generated`, `cli:tools`, `nix:test`, `root:next-version` (it had printed `fatal: 65bd463bee4932790a169a1b5dec091c632ad176 is not a valid object`) |
| never started | `site:build` |

So this run says nothing about whether the Rust crates lint, typecheck
or pass their unit, seam or binary tests. It also says nothing about
the flake module's tests or the site's build.

## OpenSpec

- `openspec instructions apply --change timbers-records-live-in-its-store-for-each-drive --json`:
  `state: all_done`, 32 of 32 tasks done.
- `openspec validate timbers-records-live-in-its-store-for-each-drive --strict`:
  "Change 'timbers-records-live-in-its-store-for-each-drive' is valid".
- `root:changes` passed: "1 open, each valid under openspec validate
  --strict and archiving to specs that are" valid.
- Tasks 3.5, 4.11 and 5.7: `boom show` answers each claim they name with
  its newest version proposed:
  `timbers-keeper-is-its-store-for-the-drive-alone`,
  `timber-takes-its-drive-from-drive-timber-drive-or-local`,
  `timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers`,
  `timbers-store-is-read-from-its-source-only-while-its-sync-is-connected-with-nothing-waiting`,
  `timbers-keeper-appends-a-promotion-in-one-commit-of-its-stores-leader`,
  `timber-records-a-report-before-it-attaches-it`,
  `timbers-gate-brings-a-channels-attached-chain-before-its-first-append`,
  and new versions of `every-record-is-readable-with-no-timber-process-running`,
  `status-reads-what-an-environment-runs-from-its-reports` and
  `a-host-with-no-bindings-file-is-bound-to-the-givens`.

## The work against the specs

Each requirement and scenario of the 18 delta specs was traced to the
code and tests of `af8d57b0..67f11dac` by reading them. No test ran for
this trace. The cancelled run above could not stand for one. Most
scenarios are met: the schema and its generated Rust, the store's
folder, its drive and its sync, the serving process's lead on
`keeper.sock` and a command's store opened alone with its 30-second
wait, the keeper's append, chain and records, the events by repository,
status from the keeper with the drive's sync, the report recorded
before it is attached, rebuild writing publishes and reports, the
bindings' `[ledger]` unreadable, the module's `ledger` option refused,
and the herdr plugin's frames. The git ref and store ledger profiles,
`published.rs`, `reports.rs` and `ledger_git_ref.rs` are gone, and
nothing reads under the common git directory's `timber/`.

### Not met

1. **promotion: the gate's own promotion of a following channel never
   brings the attached chain.** "The gate brings a chain the store lacks
   before its first append" holds only in `ledger::moved`
   (`crates/timber-core/src/ledger.rs:361-366`), which serves
   `timber promote` and the moves on reports. The gate's move of a
   channel that follows each publish, `Judging::promote`
   (`crates/timber-core/src/gate.rs:937-1012`), reads `held()`, finds
   the chain empty, and appends a claim with no predecessor. It never
   walks `attached::walk`. After the drive's store is lost, or on a host
   from before this change, a following channel therefore starts a new
   chain, and its attached claims never come back. Task 4.6 names
   `gate::`, but no gate test covers this. The S12 and binary-tier tests
   bring the chain through `timber promote` only.
2. **host-bindings, "A checkout with no remote and no ledger table":**
   the scenario says `timber promote` appends to the chain in the
   drive's store. The keeper is unreadable instead (`Keeping::of`,
   `crates/timber/src/profiles/ledger/drive/keeper.rs:82-95`;
   `repository_named`, `crates/timber/src/bindings/mod.rs:1125-1131`),
   and `a_checkout_whose_remote_names_no_repository_binds_a_keeper_answering_unreadable`
   asserts that. drive-store's "An event names its repository by its
   remote" requires the code's behaviour, so the two delta specs
   contradict each other. One of them must change.
3. **host-bindings, "A written landing with no remote":** with
   `[landing] branch = {}` in a checkout whose remote is `origin`, the
   landing has no remote (`profiles::landing::remote` gives `None`). The
   keeper is then unreadable, so "the chains are the drive's store's"
   does not hold. "Status needs only what it asks", for a file naming a
   landing and no ledger, falls short the same way. No test binds status
   with `[landing]` alone. `status_binds_a_store_that_cannot_be_opened_answering_its_words`
   says "The chains are the drive's store's" in its comment but asserts
   an unreadable keeper.
4. **conformance-suite, "The keeper's group holds the records":** it
   says a refusal is "answered held and read back as given". The
   `Ledger` trait (`crates/timber-seams/src/ledger.rs:300-347`) has no
   read of refusals. `a_publish_a_report_and_a_refusal_held_and_read_back`
   (`crates/timber-conformance/src/seams/ledger.rs:395-425`) records the
   refusal, then reads back only the publish and the report.
5. **command-line, "Each command that records or reads takes its
   drive":** each of the five commands answers its drive "last in its
   text". `publish`, `promote`, `apply` and `rebuild` end with
   `render::drive_line`. `status` does not call it.
   `crates/timber/src/commands/status.rs:291-316` prints the drive and
   its store between the channels and the environments, and the text
   ends with "published from this host".
6. **host-record, "S12, everything kept is deleted and rebuilt":** it
   says status then answers "the same record and environments as
   before". Rebuild appends no promotion (design 8;
   `crates/timber-core/src/record.rs:28-29`), so each promoted channel
   is empty until the gate's next act on it. An environment following it
   answers "its channel … is empty" (`crates/timber-core/src/status.rs:962`).
   The binary-tier test confirms `rc` is empty after the rebuild. No S12
   test combines a promotion and a report and then compares the
   environments. The scenario must say what the design does, or the
   code must do what the scenario says.
7. **publishing, "A refused publish is recorded", and environment-apply,
   "A refused apply is recorded":** the first requirement names the
   branch, and the second the index the apply was to apply. `ActRefused`
   and `schema/v1/Refused.schema.json` carry neither one: design 3's
   `Refused` has no `branch` and no `index`. The branch appears only in
   the words, and no test asserts it.
   `a_revision_the_branch_has_not_landed_is_refused_and_nothing_is_read`
   does not check the record.

### Met in part

- **promotion, the bring before the judgment:** `moved` appends the
  brought chain before it resolves the version (`ledger.rs:395`) and
  before it judges (`ledger.rs:468`). A promotion then refused or
  answered absent leaves the brought claims in the keeper. The
  promotion spec says nothing but the refusal's record is written for a
  refused promotion. No test covers this.
- **promotion, "A refused promotion is recorded":** `promote` records
  `component: ask.component` (`ledger.rs:224`), which is none when
  `--component` is not given. When the gate moves a channel on reports
  (`crates/timber-core/src/after.rs:480-555`), it records no refusal.
  The gate's refusals for a following channel record the tag's
  revision (`gate.rs:438`), not the policy's.
- **environment-reports, "The gate on a chain as last read":** the
  answer is unreadable naming the keeper (`Seam::Ledger`,
  `after.rs:281`), where the scenario says "naming the store". The test
  calls `newest()` directly, not through the gate's follow.
- **command-line, "Rebuild takes a landed revision":** the requirement
  says rebuild answers each publish "as recorded or held". The text
  prints `recorded`, but `--json` prints `"wrote"` (`RecordedAs::Wrote`,
  `record.rs:48`), and `command_line.rs:858` asserts `"wrote"`.
- **command-line, "Status from the installed binary":** the scenario
  says the environments' part is unreadable. `cli.rs:465` asserts
  `"refused"`. The assertion is older than this change, but the
  restated scenario does not match it.
- **host-record, "An entry written before notes":** the entry reads
  back with no notes and is held once. Nothing answers "held", though,
  because `Ledger::record` returns `()` either way.
- **host-bindings, `[ledger]` with status:** the binding is unreadable,
  as the spec requires. Status then falls back to `keeper_alone`
  (`crates/timber/src/commands/status.rs:191-195`), which creates
  `stores/timber_local` on its first read.
- **seam-fakes, "A record scripted unreadable":** the fake faults by
  operation (`LedgerOp::Record`), not by act. No test makes a publish's
  record unreadable while another record goes through.
- **conformance-suite, "The drive store's group":** over `timber_local`,
  three unreachable scenarios answer not applicable and run over
  `timber_d1` instead. `timber_d1`'s sync fails in its key store
  (`NoKeys`, `crates/timber/src/profiles/ledger/drive/conformance.rs:80-92`)
  before any connection is tried, so its words are the key store's.
  The spec says a backend "that answers no connection".
- **store-ledger and git-ref-ledger, the REMOVED requirements'
  migration notes:** four of them say `timber rebuild` walks the
  attached claims and writes the `Promoted` events the store lacks, and
  "rebuild refuses a fork it walks". Rebuild appends no promotion. The
  gate brings the chain (design 8 and 9; `record.rs:28-29`,
  `crates/timber-core/src/attached.rs:132`).

### Stale words outside the specs

- `README.md:54` says promote appends "to a chain held in a git ref or
  in the store".
- `crates/timber-core/tests/core/carry.rs:164` cites "the git ref
  ledger's refs".
- `crates/timber-core/src/status.rs:776` says reports are "fetched once
  per index into `copy`".
- `plugins/herdr/tests/docs/kinds/agentplot/beta/status.json` names
  `/srv/beta/.git/timber/published` as a source.
