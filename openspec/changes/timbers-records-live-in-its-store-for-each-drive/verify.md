# Verify: timbers-records-live-in-its-store-for-each-drive

Verified on 2026-12-07 against
`change/timbers-records-live-in-its-store-for-each-drive` at `794d27eb`,
which sits on main's tip `af8d57b0` (#3). Every task is done and the
change is valid under `--strict`. Read against its specs, the work meets
every requirement and scenario. The change is not archived, because the
whole checks fail: `root:compile-server` fails on the host's settings,
and moon then cancelled the Rust lints, typechecks and tests, `nix:test`,
`site:build` and the binary tier. No test of this change's code ran.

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
shell exports the places' compile server: `RUSTC_WRAPPER` is
`boomdrive-sccache-places`, a shared `flock` around the same sccache,
with `SCCACHE_SERVER_UDS` at `sccache-places.sock` and
`SCCACHE_LOCAL_RW_MODE=READ_ONLY`. The host's
`~/.config/sluice/config.toml`, a link into the store last written on
2026-12-07 at 15:35, declares in its `[[caches]]` entry the bare sccache
at `sccache-queue.sock`, `READ_WRITE`. The check requires a session's
shell to carry the host's declared server exactly. Either the host's
settings or the check must accept the places' server. That decision
belongs to the host's owner or the family's design, not to this change's
code.

When the task failed, moon cancelled every task still running and
started none after it. Of the 44 tasks of the three layers (moon's run
report, `.moon/cache/runReport.json`):

| outcome | tasks |
|---|---|
| failed | `root:compile-server` |
| passed | `root:lint-biome` (2 infos), `root:lint-actionlint`, `nix:lint`, `site:toolchain` |
| replayed from the cache | `plugin-herdr:manifest`, `plugin-claude-code:validate`, `plugin-claude-code:hooks` |
| started, then cancelled before an answer | `root:format`, `root:lint-shellcheck`, `root:changes`, `root:changes-cases`, `root:release`, `seams:test`, `nix:test`, `nix:typecheck`, `plugin-herdr:test-sh`, `plugin-herdr:test-dash` |
| never started | `cli:lint`, `cli:schema-generated`, `cli:test`, `cli:tools`, `cli:typecheck`, `conformance:coverage`, `conformance:lint`, `conformance:test`, `conformance:typecheck`, `core:lint`, `core:test`, `core:typecheck`, `fakes:lint`, `fakes:test`, `fakes:typecheck`, `root:hooks`, `root:marketplace`, `root:next-version`, `root:specs`, `root:targets`, `root:targets-cases`, `root:toolchain`, `root:versions`, `seams:lint`, `seams:typecheck`, `site:build` |

So this run says nothing about whether the Rust crates lint, typecheck
or pass their unit, seam or binary tests, whether the generated schema
Rust matches `schema/v1`, whether the flake module's tests pass, or
whether the site builds.

## OpenSpec

- `openspec instructions apply --change timbers-records-live-in-its-store-for-each-drive --json`:
  `state: all_done`, 46 of 46 tasks done.
- `openspec validate timbers-records-live-in-its-store-for-each-drive --strict`:
  "Change 'timbers-records-live-in-its-store-for-each-drive' is valid".
- `root:changes`, which archives each open change to a scratch copy of
  the specs and validates what it writes, was cancelled in the run
  above, so whether the archive would refuse is unknown.

## The work against the specs

Each requirement and scenario of the 18 delta specs was traced to the
code and tests of `af8d57b0..794d27eb` by reading them. No test ran for
this trace, and the cancelled run above cannot stand for one. Every
requirement and scenario is met by what was read. These were read
closely:

- **promotion, the gate brings a chain the store lacks:** `kept`
  (`crates/timber-core/src/ledger.rs`) walks and counts the attached
  chain, and `Kept::bring` appends it only once the gate's own
  promotion is to be appended, or the channel is at the index already.
  `timber promote` (`ledger::moved`), the gate's move of a channel that
  follows each publish (`Judging::promote`,
  `crates/timber-core/src/gate.rs`) and the move on reports all read
  the chain through `kept`. Tests:
  `the_gates_own_promotion_of_a_following_channel_brings_its_attached_chain_first`,
  `an_attached_claim_no_promoter_made_holds_the_gates_move_and_brings_nothing`,
  `a_following_channel_whose_attached_chain_is_at_the_version_is_there_and_brought`,
  `a_promotion_refused_or_absent_after_the_walk_brings_nothing_into_the_keeper`
  and
  `a_promotion_to_where_the_attached_chain_is_answers_there_and_brings_the_chain`.
  An attached claim counts through a signer the policy names among the
  channel's promoters, as `may_promote` counts the gate's own, and the
  design says so.
- **promotion, a refused promotion is recorded:** `promote` records the
  component it resolved. The gate's refusals of a following channel name
  the branch, the policy's revision (the branch's landed head) and the
  index. The gate's refused moves on reports are recorded through
  `recorded` in `after::follow`.
- **drive-store, publishing and environment-apply, a refusal's branch
  and index:** `v1.Refused` and `schema/v1/Refused.schema.json` carry
  `branch` and `index`, each or none. A refused publish names its
  branch, and a refused apply its version and index, each asserted on
  the fake keeper's refusal.
- **seam-contracts, the keeper answers the refusals it holds, and
  conformance-suite, the keeper's group:** `Ledger::refusals` answers
  them in the order recorded, absent where none is held. The drive's
  keeper reads the `refusals` table across its roots by `seq`.
  `a_publish_a_report_and_a_refusal_held_and_read_back` reads the
  refusal back as given.
- **seam-fakes, a record scripted unreadable:** the fake keeper faults
  a record by its act (`Recording`), and a refusal recorded meanwhile
  is held.
- **host-bindings and drive-store, a landing with no remote:** the
  keeper is unreadable naming the landing's remote, and
  `status_bound_by_a_landing_alone_reads_each_chain_from_the_drives_store`
  binds status by a `[landing]` whose remote names the repository.
- **host-record, S12:** `s12_the_environments_answered_again_from_the_keepers_reports`
  plays the environments through the rebuild, each promoted channel
  empty, and then through the gate's bring.
- **environment-reports, the gate on a chain as last read:**
  `reports_the_keeper_answers_as_last_read_hold_the_channel_unreadable_naming_the_keeper`.
- **command-line:** status's text ends with its drive's line, and
  rebuild answers `recorded` in its JSON as in its text. The installed
  binary's status carries the landing's refusal in the channels' part
  and the environments' part alike.

### Stale words outside the specs

- `plugins/herdr/tests/docs/kinds/agentplot/alpha/status.json:357` and
  `plugins/herdr/tests/docs/kinds/agentplot/gamma/status.json:42` still
  give status's `published` value a `record` field naming
  `/srv/<repo>/.git/timber/published`. Status's `Status` no longer has
  that field. The herdr plugin reads no `record`, so no frame changes.
