# Verification

The repository's checks and OpenSpec's pass, and both findings of the report
at `7481810bf` are mended. The work falls short of its specs in two other
places, so the change is not archived. The code verified is that of
`5d07f0236`, which holds
`bolt/timber-tells-other-tools-of-its-versions-and-deploys` at `1334fbf1b`
and `origin/main`. Neither had moved.

## Found

### 1. An installation with no address is not named where GitHub's key lacks

`Told::opened` (`crates/timber-core/src/telling.rs`) reads the tool's key
before the binding's `open`, and only `Github::over`
(`crates/timber-command/src/profiles/tools/github/mod.rs`) looks at the
address. So on a host, with `[integrations.github]` naming
`deployments = true` alone and an installation with no address, the run says:

> timber apply: github was told nothing of the deploy of 0.4.0 to
> swancloud-srv/cache: [integrations.github] names no credential, the name of
> the key that its tool is told with

- `command-line`, "An installation that GitHub does not show", has these
  conditions and wants a line that says that GitHub shows no deploy of it
  since it names no `address`.
- `github-deployments`, "Only an installation that anyone can open is shown on
  GitHub", wants the same said for any such installation, with no condition on
  the key.
- An address that is not public reaches the same order of steps.
- Where a credential is named, the place is read for a key that nothing uses.
  A reader who adds the missing key then learns that GitHub shows nothing of
  this installation anyway.

Shown by the command's own test
`untold_tool_with_no_key_is_named_once_with_what_is_missing`: its installation
names no address, and it expects the line on the credential. In a job the
token is there, and the address is named as specified.

### 2. The read of the version's files spends the tool's minute, and is not ended with it

`Program::told` (`crates/timber-command/src/profiles/tools/program.rs`) reads
and writes the version's files inside the first try, and gives that read no
limit. The registry's client is configured with none either.

- **A tool that is up is not told.** Where the files take longer than the
  minute, the program is started with no time left and is ended at once, and
  no further try fits. The state is named as untold, though the tool never had
  a chance to take it. The next state finds the files and is told.
- **The apply waits past the minute.** A read that is slow or hangs holds it
  for as long as the read lasts.

Shown by a throwaway test whose store takes 70 seconds to open: the telling
ended after 70 seconds, with the program run with a limit of 0. The stand-in
ignores its limit; a real run ends its child at once with no time left.

This breaks "timber tries for a minute to tell a tool of a state": "A try that
still runs when the minute ends SHALL be ended". The design's decision 6 has
the files written before the first try. Neither says what bounds that read
where it is no part of a try, so the mend must say it.

## The findings of the report before

- **A refused attach** tells `succeeded` once, and the next apply, which
  attaches the same report, tells nothing and signs no second one.
- **A version's store that does not open again** tells `failed` with "the
  read of the version's store was refused", and the target is asked nothing.
- **The apply's answer is that of the base.** The store is still opened first
  after the judging, before the judging revision, the settings and all that
  follows. Between them stand only the making of `Judged` and of `Told`,
  neither of which asks or fails.
- **A missing report made again for a version that ran already**, recorded and
  not attached, tells `succeeded`. The row "running already, a missing report
  recorded and its attach refused" of
  `tells_each_end_after_the_judging_by_its_row` holds it.
- `git diff 7481810bf..HEAD`, read whole, holds the mend, its tests and the
  change's own documents, and nothing else.

## The checks

- `sluice exec bolt/timber-tells-other-tools-of-its-versions-and-deploys`,
  once with no command after it, on a clean tree at `5d07f0236`: exit 0,
  "passed: 28 tasks (23 replayed)". It left out the three `cli:dist-*`
  archives and `site:release`, which run only in the forge.
- `… -- moon run command:test-files -- --features tools --test end_to_end integrations::tells_`,
  once by hand: 4 passed, 0 failed.
- The two throwaway edits that show the findings were taken out again.
- The live test on GitHub was not run, since it needs a person's token.

## OpenSpec

- `openspec instructions apply --json`: 39 of 39 tasks, `all_done`.
- `openspec validate --strict`: the change is valid.

## To know of

Neither is a shortfall against the specs.

- A tool that fails at once is tried six times in about 31 seconds, by the
  design's decision 5.
- A tool's own key is taken out of its last words where they hold the whole of
  it as text. One line of a key of several lines, or the key in another form,
  would stay in the run's output.
