# Verification

The repository's checks pass, OpenSpec's pass, and the work meets each
requirement of the twelve specs. Verified at `246eb1619`, which holds
`bolt/timber-tells-other-tools-of-its-versions-and-deploys` at `1334fbf1b`.

## The checks

`sluice exec bolt/timber-tells-other-tools-of-its-versions-and-deploys`, run
to its end once with no command after it, on a clean tree at `246eb1619`:
exit 0, "passed: 28 tasks (23 replayed)". It left out the three `cli:dist-*`
archives and `site:release`, which run only in the forge.

Not run here, since that run does not name them:

- The binary tier, `check-tools`, with the tests of `integrations::tells_`
  among it. The tasks record its runs by the build. Its tests were read.
- The live test on GitHub, which needs a person's token. Its code was read.

## OpenSpec

- `openspec instructions apply --json`: 31 of 31 tasks, `all_done`.
- `openspec validate --strict`: "Change
  'timber-tells-each-tool-that-is-on-of-each-deploy' is valid".

## Requirements read against the work

Each was read against the code and its tests.

- **Why a deploy failed holds no word of a program.** `DeployState::Failed`
  holds a `Failure`, which is made from the installation and a step with its
  end, or from the installation alone. Its constructors take no text, and it
  leaves out a control character of the installation's name. A program's
  `TIMBER_WHY` and GitHub's description are both that line.
  `failure_is_a_line_of_a_closed_list_and_no_word_of_the_answer` holds each
  step with each end, and
  `tells_no_word_of_a_target_of_any_kind_that_is_handed_a_key` is written to
  hold it over seven targets that print their key plain and in base64.
- **Each end after the judging is told once.** `applying` matches what
  `converge` came to: a step that stopped it is `failed`; a deploy with no
  signed report is `failed` with that line; a report signed now is
  `succeeded`; a version that ran already with its report held, or whose
  report could not be made, is told nothing.
- **The apply's answer keeps the target's words.** The end of a program is
  beside them in `Unreadable`, in a field that is left out of its JSON.
- **No tool changes the deploy.** `Telling::tell` answers `Ok` or the tool's
  last words, which go to `untold` alone.
- **The landed head names the tools.** They are read with the policy at the
  landed head, and from no judging revision or checkout.
- **A tool's key is its own.** It is read into a `Given` apart from the
  deploy's, so neither the report nor the target has it.
- **GitHub's deployments, the policy's reading, the workflow and the setup**
  do as their specs say, each scenario with a test or a refusal's snapshot.

## To know of

Neither is a shortfall against the specs.

- A tool that fails at once is tried six times in about 31 seconds, since the
  waits are 1, 2, 4, 8 and 16 seconds. That is the design's decision 5.
- A tool's own key is taken out of its last words where they hold the whole
  of it as text. One line of a key of several lines, or the key in another
  form, would stay in the run's output. It goes to no tool.
