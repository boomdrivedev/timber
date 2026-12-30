# Verification

Judged at `c39a24d142`, by reading the code, the tests and the documents. The work
falls short in one place, so the change is not archived.

## The checks

| Check | Outcome |
|---|---|
| `sluice exec bolt/timber-next` | Not run, on the person's word that no test runs on this computer |
| `openspec instructions apply --json` | 45 of 45 tasks done |
| `openspec validate --strict` | valid |
| `openspec archive` in a scratch copy of `openspec/` | applies: 43 requirements added, 4 modified, 1 renamed. All 97 items then pass `openspec validate --specs --strict` |

**Runs that are owed**, on the Mac Studio on the bolt's newest head: every check that
`sluice exec bolt/timber-next` names, format, lint and type check among them, and
with them each test that a task names. Each named test exists. None was seen to
pass here.

## What falls short

### The core's own git in a run keeps neither the hour nor timber's end

Two requirements of `apply-runs`:

- *No program of a run outlives timber*: "the programs of a run SHALL end when timber
  ends, however timber ended".
- *A host's run ends itself one hour after its begin*: "a run SHALL end its adapter's
  program, and each program that it started, one hour after the begin".

After the begin, `applying` (`crates/timber-core/src/apply.rs`) calls
`carry::hand_known_roots`. Where the landing was read from its source and the branch
names a remote, that reaches `History::root_record`, which runs `git ls-remote` and
`git fetch`. `GitCommand::run` (`crates/timber-core/src/shared.rs`) starts each with
`Command::output`, past `profiles/run.rs`: no process group, no `Watcher`, no hour
and no limit. `bindings/mod.rs` binds that `GitCommand` for `timber apply`.

- A remote that never answers keeps timber waiting past the hour, so the run writes no
  end at its hour.
- Where timber is killed, that git goes on, with the ssh or the credential helper that
  it started.

No target is reached by it: `in_time` stops the run before the target's apply.

Needed: the git of the shared history held to the run's hour and watched as each other
program of a run is, or not started after the begin, and a test of it.

## What holds, by reading

The three faults found at `d33c44be16` are mended:

| Fault | Now |
|---|---|
| a begin after its start's lapse exits 0 | `Apply::no_run` answers it by the rule, as before a begin: 3 with the next try, and 0 where another branch's run is at work |
| a program with a limit outlives timber | `hour::Leads` watches each program that `profiles/run.rs` starts in a run, and timber starts the registry's credential helper itself |
| an end found at a second look is not said to wait | `Under::is_recorded` answers `Stood::Waits` with the sync's words, and the end is waited for |

| Capability | Judgement |
|---|---|
| `apply-runs` | Each requirement but the two above is met |
| `apply-starts` | Met: an ask that names itself counts once where no start is held, and never under a pattern |
| `command-line` | Met: `--again` where no start is held records the ask, its start, the begin and the end |
| `installation-status` | Met, by the bolt's `Governed` too |
| `drive-store`, `seam-contracts`, `seam-fakes`, `conformance-suite` | Met |
| `actions-workflow` | Met: the input `start` and `timeout-minutes: 60`, in the writer, its snapshots and `timber.yml` |

The branch holds the head of `bolt/timber-next`, `65f0cd2bea`, so nothing conflicts.

## Smaller things, which hold nothing back

- A bolt's preview whose deploys came before timber recorded starts, and whose target
  lost the version: `timber apply` names `--again`, and `--again` answers the same,
  since an ask counts for nothing under a pattern. A move of its channel mends it.
- In `crates/timber-command/src/commands/apply.rs` the comment of
  `an_apply_in_a_job_with_no_start_applies_nothing` stands above
  `an_end_that_is_tried_again_says_what_is_live_and_what_ctrl_c_leaves`.
- An installation that is only kept up to date, where a run begins between the two
  looks at it, exits 3 beside its line `nothing:`, though another run is at work
  (`Apply::kept`).
- On a drive with the cloud, an event that timber doesn't know is read again for 30
  seconds before the answer, though no wait changes it (`Apply::settled`).
- No test has a target's program exit 3 after it was handed a key and reads the
  exit code in the end, as that scenario says. The code carries it.
