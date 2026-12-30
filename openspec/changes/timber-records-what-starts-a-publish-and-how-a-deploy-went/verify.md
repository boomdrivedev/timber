# Verification

Judged at `28d51f37ae`, by reading the code, the tests and the documents. The work
falls short in five places, so the change is not archived.

## The checks

| Check | Outcome |
|---|---|
| `sluice exec bolt/timber-next` | Stopped by hand, on the operator's word that no test runs on this computer. It gives no result. |
| Its static tasks before that | All 15 completed: format, commit messages, and each lint of the parts that changed. 12 came from the cache, and Sluice had recorded no result for them, so it was about to run them again. |
| `openspec instructions apply --json` | `all_done`, 17 of 17 tasks |
| `openspec validate --strict` | valid |

**Runs that are owed**, on the Mac Studio on the bolt's newest head: every test of
the change, the check that each task names among them. Each named test exists.
None was seen to pass here.

## What falls short

### 1. With a given start, the question comes after the begin

Requirement: *The question of an apply comes before its start*. "The question SHALL
read no key and ask no target", and "A no SHALL write no event."

`timber apply --start <id>`, or `--params` without `--yes`, at a terminal goes
`Apply::given` → `under` → `begun` (`crates/timber-core/src/runs.rs`). The begin is
recorded first. `converge` (`crates/timber-core/src/apply.rs`) then reads the keys
and asks the target what runs, and only then asks the person. So:

- the run holds the start while the person thinks;
- a no records an end `refused`, and no timer tries that start again.

`params_without_yes_ask_at_a_terminal` holds the command to this: it expects a
run's line after a no. Decision 11 of the design allows a `refused` end for a move
that the run meets, and not for the first question.

Needed: ask by `How::Asked` before the begin of a given start too, and test that a
no there leaves no begin and no end.

### 2. The status does not ask the rule what a stopped deploy waits for

Requirement: *The status says what a stopped deploy waits for*. "SHALL give when the
rule of when tries again, or, where only a new fact starts it, name … `--again`."

`Starts::newest` (`crates/timber-core/src/runs.rs`) takes `next` from the start's
answer and its `wait_until`, and drops `judged.answer`. Once a new fact came after
the end, such as a move of the channel, the rule makes a start at once
(`a_move_after_a_refusal_starts_the_new_version`). The status still says that only
`--again` tries a refused deploy, or gives the old wait's end for an unreadable one.

Needed: take it from the rule's answer. No test covers `Starts::newest`: the one of
the status gives the rendering a start made by hand.

### 3. The status shows no start of an installation that follows a pattern

Requirement: *The status shows each installation's newest start*, "beneath each
installation that has one".

`installations` (`crates/timber-core/src/status.rs`) asks the rule about the
channel as declared, such as `alpha/*`. The rule takes a channel and never a
pattern, and counts a start only on the subject's own channel. So each start that
the cloud makes for `alpha/x` is passed over, and the JSON's `start` is null. The
proposal leaves out only the *start* of such an installation on a host.

Needed: ask for the channels that its starts name and show the newest, with a test.

### 4. An end of a run past its hour does not always name the hour

Requirement: *A host's run ends itself one hour after its begin*. "SHALL then sign no
report and record an end `unreadable` that names the hour."

`converge` looks at the hour before and after `target.apply`. Where the hour ends
the target's program in `target.report` after that, `reported` returns that error
before its own `in_time`. The end then says that a program was ended when its time
was over, or, once a key was handed, only that its words are in the run's output.
Neither names the hour. The report is unsigned, as asked.

Needed: put the hour's words in place of the target's in that step too, with a test.

### 5. An answer after the start leaves out the start's id

Requirement: *An apply takes the start that it runs under*. "The answer of each apply
that had a start SHALL name the start's id and the run's."

On a host, a begin that the store does not take, or that the cloud does not take in
30 seconds, returns an error from `begun`. `run` makes it a `Went` with `under`
none, so neither the text nor the JSON names the start that the host just wrote.
With `--start` the given id is printed.

Needed: carry the start, and the run where its begin was written, into that answer.

## What holds, by reading

| Capability | Judgement |
|---|---|
| `apply-runs` | Each other requirement is met: starts that count, the host's start, the wait for the cloud, unknown events, jobs, the begin, the head after it, one end on each way out, no key in an end, upkeep with no run, an end not recorded, the lapse with no cloud |
| `command-line` | Met but for 5 |
| `drive-store` | Met: five events in the published form, the table `starts`, one commit of an end with its report or refusal, protocol 19 |
| `seam-contracts`, `seam-fakes`, `conformance-suite` | Met |
| `installation-status` | Falls short in 2 and 3 |
| `actions-workflow` | Met: the input `start` and `timeout-minutes: 60`, in the writer, its snapshots, this repository's `timber.yml` and the guide |

## Smaller things, which hold nothing back

- No test has a target's program exit 3 after it was handed a key and reads the
  exit code in the end, as that scenario says. The code carries it.
- On a drive with the cloud, an event that timber doesn't know is read again for 30
  seconds before the answer, though no wait changes it (`Apply::settled`).
- In `drive/live.rs` the comment of `source_seam` now stands above
  `source_written`.
