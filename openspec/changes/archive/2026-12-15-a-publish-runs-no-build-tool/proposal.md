# Proposal

## Why

A repository publishes through timber's action on a GitHub-hosted runner
that has no moon and no repository shell, but timber's moon build profile
reads moon's version at the start of every operation, and a publish asks
it to ensure the outputs even where the landing's verdicts name every
build. So a publish of a landing with verdicts, and a publish whose
components declare no outputs, fail on that runner before they offer
anything. The accepted claim `a-publish-runs-no-build-tool@425b9e23a77d`
says such a publish runs no build tool, and
`a-publish-with-verdicts-asks-the-build-seam-for-nothing@46d5e8f58815`
chose how: no ensure where the landing carries verdicts.

## What Changes

- The moon build profile runs moon only in ensure, the one operation that
  makes or replays an output. Opening the profile reads the repository's
  common git directory alone and no version of moon. Report and left read
  where a task's files land from the archive of its task hash in the
  checkout, and run no `moon task`.
- The build seam gains a fifth operation, restore: given an output, its
  task and a build identity whose cache entry a projection rendered on
  the host, it writes the output's files from that archive into the
  revision's checkout and answers the build identity, a pass and where the
  files are. It runs no build tool.
- Where the landing carries verdicts, a publish asks the build seam for no
  ensure and no report. It takes each output's task from the policy's
  `[build.outputs]` table, finds the passing verdict of that check and its
  build identity, renders that cache entry from the store, asks the build
  to restore the output from it, and packs what was restored. Only the
  entries of the outputs' build identities are rendered.
- **BREAKING** (answers): where the landing carries verdicts, an output
  whose task no verdict of the landing is of is refused with a new reason,
  `unchecked`, naming the output, its task and the checks the verdicts
  are of. It takes the place of `unnamed`, which named a build identity
  that the publish no longer reads from a build.
- A component that declares no outputs asks the build seam nothing and
  renders no cache entry.
- The fake build, the conformance suite's build group and its publish
  scenarios follow: the fake world declares a task for each output, and
  its verdicts are of those tasks.
- Tests run the built binary's `timber publish` with no moon on `PATH`:
  for a repository that declares no outputs, and for timber's two
  archives from the cache entries a pool's run job pushed.
- The site's page of build profiles says what the moon profile runs.

Out of scope:

- Moving the timber tag that `ci.yml`'s `publish` job and `sluice.yml`'s
  run job name to the first version that carries this change. `v0.16.1`,
  which those jobs run, still reads moon's version, so that version's
  publish waits on this change's landing and on ops, who publish it and
  then move the tag.
- timber-action's own form, and sluice's publish job, which already
  install no moon. Each takes the version that carries this change by its
  own change once that version is released.
- A key of `[build.outputs]` naming an output's files. The table names the
  task alone; design.md says why.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `moon-build`: opening runs no moon; only ensure reads moon's version;
  report and left read files from the archive in the checkout; restore
  takes an output from its rendered archive with no moon.
- `seam-contracts`: the build seam has restore beside ensure, report and
  left, and its contract says what restore answers.
- `publishing`: a publish with verdicts asks no ensure or report, joins
  each output to its verdict by its task, renders the entries of the
  outputs' build identities and restores each output; a component with no
  outputs asks the build nothing; the refusal of an output whose task no
  verdict is of.
- `conformance-suite`: the build group holds restore, and ensure alone to
  an unreachable tool; the publish refusals follow the join by task.
- `seam-fakes`: the fake build answers restore.
- `host-bindings`: the scenario of a bindings file that names no build
  says when publish asks moon to ensure.

## Impact

- `crates/timber-seams/src/build.rs` (the `Build` trait),
  `crates/timber-seams/src/error.rs` (`Why::Unchecked` in place of
  `Why::Unnamed`).
- `crates/timber/src/profiles/build/moon/` (`mod.rs`, `report.rs`, a
  module that reads and restores archives).
- `crates/timber-core/src/publish.rs` (the component's build and judging).
- `crates/timber-fakes/src/build.rs`,
  `crates/timber-conformance/src/seams/build.rs`,
  `crates/timber-conformance/src/world.rs`,
  `crates/timber-conformance/src/core/` (publish and the scenarios that
  land verdicts through `passing`).
- `crates/timber/tests/end_to_end/` (`build_moon.rs`,
  `pool_run_publish.rs`, a test of a publish with no outputs).
- `site/src/content/docs/guides/integrations/builds.mdx`.
- No dependency is added: `tar` and `flate2` are the crate's already.
