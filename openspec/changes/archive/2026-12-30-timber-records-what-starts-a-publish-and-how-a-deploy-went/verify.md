# Verification

Judged at `bc25c5ba49`, by reading the code, the tests and the documents. No test
of this change was seen to pass here. By reading, every requirement is met, so the
change is archived.

## The checks

| Check | Outcome |
|---|---|
| `sluice exec bolt/timber-next` | Not passed: started once, and ended before its end on the person's word that no test runs on this computer. Up to then `conformance:lint` passed and nothing had failed |
| `openspec instructions apply --json` | 49 of 49 tasks done |
| `openspec validate --strict` | valid |

**Runs that are owed**, on the Mac Studio on the bolt's newest head: every check that
`sluice exec bolt/timber-next` names, format, lint and type check among them, and
with them each test that a task names. Each named test exists.

## The core's own git in a run

After its begin a run asks the repository's remote for its roots.

| Asked | By reading |
|---|---|
| that git ends at the run's hour, with what it started | Met. `bindings/mod.rs` hands the core `GitCommand::run_by(profiles::run::git)`, for the shared history and for merges. `started` runs it through `within_the_hour`, in a process group of its own |
| that git ends with timber, however timber ended | Met. `Leads::start` gives it a `Watcher`, as each other program of a run |
| the run's end names the hour, and the target is handed nothing | Met. `Under::ended` answers each unreadable of a run by `in_time` first |

`GitCommand::default`, which waits for git's own end, is left to `History::open`,
which `timber apply` calls only where nothing was bound, and so where no run begins.
Apart from the serving process, which outlives a command by design, no other program
of timber's starts past `profiles/run.rs`. SecretSpec reads in timber's own binary,
which that module starts.

## The capabilities

| Capability | Judgement |
|---|---|
| `apply-runs` | Met: one function records a run's end, a begin that does not count changes nothing, and one run goes on over every branch |
| `apply-starts` | Met: an ask that names itself counts once where no start is held, and never under a pattern |
| `command-line` | Met: `--start`, `--again`, the line `nothing:`, and the members `start`, `run` and `nothing` |
| `installation-status` | Met |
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
  looks at it, exits 3, though another run is at work (`Apply::kept`).
- On a drive with the cloud, an event that timber doesn't know is read again for 30
  seconds before the answer, though no wait changes it (`Apply::settled`).
- No test has a target's program exit 3 after it was handed a key and reads the
  exit code in the end, as that scenario says. The code carries it.
