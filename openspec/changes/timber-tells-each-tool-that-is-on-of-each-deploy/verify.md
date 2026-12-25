# Verification

The repository's checks and OpenSpec's pass, and both findings of the report
at `468b3f310` are mended. The work falls short in two other ends of an
apply, so the change is not archived. The code verified is that of
`246eb1619`, which holds
`bolt/timber-tells-other-tools-of-its-versions-and-deploys` at `1334fbf1b`
and `origin/main` at `84d49ec5f`. Neither had moved.

## Found

### 1. A report that is signed and not attached is told as never signed, for good

`reported` (`crates/timber-core/src/apply.rs`) signs the report, records it in
the drive store and then attaches it. Where the store refuses the attach:

- The tools are told `failed` with "the deploy ended with no signed report".
  The report is signed and recorded, so the line is false.
- The next apply finds the version running, attaches the recorded report and
  answers `signed: false`, for which `applying` tells nothing. So GitHub shows
  a failure of a version that runs and has its report, until a later deploy.

Shown by a throwaway test over the fakes, with one refused attach: the first
apply told `started` and `failed`, with one report signed and one recorded;
the second answered its report and told nothing more. The case itself is
known: `a_report_the_store_refused_to_hold_is_attached_again_by_the_next_apply_and_signed_once`
holds it with no tool.

This breaks "A deploy that is refused or fails is told as failed", whose line
is for a deploy that signs no report. The specs name neither what is told of a
signed report that was not attached, nor what the apply that attaches it
tells. The design's table has no line for it either.

### 2. One end after the judging is told to no tool

`applying` opens the version's store again (`stored::reopened`) after
`check::head` judged the version and before it makes `Told`. Where that open
fails, the apply ends with the store's answer and no tool is told. The same
test, with the second open of the store failing: the apply was unreadable, and
no state was told. "Once its version is judged, an apply that is refused or
fails … SHALL tell `failed`" does not hold there, and the closed list has no
step of that name.

## Each end after the judging

| the end | told |
|---|---|
| the version's store does not open again | nothing: finding 2 |
| the settings, the channel's version, the keys, the files or the target's apply stops it | `failed`, with that step and its end |
| deployed, and the target's report is not read or names another index | `failed`, no signed report |
| deployed, and the signer or the drive store refuses | `failed`, no signed report |
| deployed, signed and recorded, and the attach refused | `failed`, no signed report: finding 1 |
| deployed, and the report attached | `succeeded` |
| running already, and a missing report signed | `succeeded` |
| running already, and its report held | nothing, as specified |
| running already, and a recorded report attached again | nothing: finding 1 |
| running already, and no report could be made | nothing, as specified |

No end tells two last states.

## What a tool can be told

- **`DeployState`** holds no text but `Failure`'s, which is made from the
  installation and a step with its end. No word of a target or a tool reaches
  it.
- **From the policy's tables**, by design: the installation, its component,
  the channel and the address. The address is one `https` URL with no user,
  password, space or control character, read at the landed head.
- **`TIMBER_RUN`** and GitHub's log address are made from timber's own
  variables `GITHUB_SERVER_URL`, `GITHUB_REPOSITORY` and `GITHUB_RUN_ID`, as
  its job gives them. No program that timber runs can change them.
- **The others**, the drive, the index, the version, its tag and the moment,
  are timber's own.

So neither `TIMBER_ADDRESS` nor `TIMBER_RUN` can come from a target's or a
tool's program.

## The apply's answer

How a program ended is in `Unreadable`, in a field that its JSON skips and its
text does not print, so the answer is word for word the target's in both. The
binary test holds the JSON over seven targets; the text was read in the code.

## The checks

- `sluice exec bolt/timber-tells-other-tools-of-its-versions-and-deploys`,
  once with no command after it, on a clean tree at `fa070e1e5`:
  exit 0, "passed: 28 tasks (23 replayed)". It left out the three `cli:dist-*` archives and `site:release`, which run
  only in the forge.
- `… -- moon run command:test-files -- --features tools --test end_to_end integrations::tells_`,
  once by hand: 4 passed, 0 failed, the targets that print their key among
  them.
- The live test on GitHub was not run, since it needs a person's token.

## OpenSpec

- `openspec instructions apply --json`: 31 of 31 tasks, `all_done`.
- `openspec validate --strict`: the change is valid.

## To know of

Neither is a shortfall against the specs.

- A tool that fails at once is tried six times in about 31 seconds, by the
  design's decision 5.
- A tool's own key is taken out of its last words where they hold the whole of
  it as text. One line of a key of several lines, or the key in another form,
  would stay in the run's output.
