# Verification

The repository's checks and OpenSpec's pass, but the work falls short: what
GitHub shows of a deploy that failed can hold a credential of the deploy. The
change is not archived. Verified at `3c8ae720a`, which holds
`bolt/timber-tells-other-tools-of-its-versions-and-deploys` at `1334fbf1b`,
merged with no conflict. The guide and the live test keep both the checksum
files and the deploys.

## Found

### 1. A key of the deploy can reach GitHub in the line of why

- `Told::failed` (`crates/timber-core/src/telling.rs:75`) tells each tool the
  first line of the apply's answer.
- That answer carries the target program's standard error as written:
  `Tool::failed` (`crates/timber-command/src/profiles/run.rs`) puts it after
  the command that ran, as "it said: …".
- Nothing takes the deploy's own keys out of it. `without`
  (`crates/timber-command/src/profiles/tools/mod.rs:137`) takes out the
  tool's own key alone, and only of what the tool answered.
- `Github::told` then sends the first 140 characters as the deployment's
  description, and a program gets the whole line in `TIMBER_WHY`. GitHub
  masks a secret in a job's log, and not in a call of its API.

So a target whose program prints its key on the first line of its standard
error shows that key to every reader of the repository. This breaks
`no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`, and "The key that
tells a tool is no key of the deploy" states only the other direction. By
kind of target, as read, with no run made to show it:

| target | what guards the line |
|---|---|
| `alchemy` | nothing: about 40 of the 140 characters are left for the program's words |
| `cloudflare_workers` | nothing at `bun install`, whose command is short; the long commands after it leave little or no room, by chance |
| `github_release` | nothing: `gh`'s words follow the command |
| `dash0` | the CLI is handed a file's path and no value, but its words are not checked |
| `nix_cache` | chance: the command holds a line's end before the program's words |
| `nix_fleet` | it takes no credential |
| a repository's own adapter | nothing, by `value` or by `path` |

No test covers it: the tests hold the tool's own key out of its words, and
none gives the target a key and has it print that key.

### 2. The line of why can hold control characters

`str::lines` splits at a line feed alone, so a carriage return by itself or a
terminal's escape codes in a program's first line stay in the description
and in `TIMBER_WHY`. The untold lines on standard error pass through
`one_line`, and this one does not.

## Read and holding

- **No tool changes the deploy.** `Telling::tell` answers `Ok` or the tool's
  last words, which go to `untold` alone. `applying` makes `Applied`, the
  report and the exit from `converge`, which gives a tool nothing but
  `started`. `tells_a_tool_that_takes_nothing_and_answers_the_same` and
  `untold_states_are_on_standard_error_and_the_answer_and_exit_as_with_no_tool`
  hold it.
- **A tool is read from the landed head alone.** `applying` reads the tools
  through `Stated::at(at_head.revision())`, and the judging revision is read
  for output settings alone.
  `tells_the_landed_heads_tool_and_not_the_judging_revisions_or_the_checkouts`
  holds it.
- **140 characters at most.** `Github::told` takes the first 140 characters
  of the first line; `deployment_that_failed_says_why_in_140_characters`
  holds it.

## The checks

`sluice exec bolt/timber-tells-other-tools-of-its-versions-and-deploys`, run
to its end once with no command after it, on a clean tree at `3c8ae720a`:
exit 0, "passed: 28 tasks (16 replayed)". No task is red. It left out the three
`cli:dist-*` archives and `site:release`, which run only in the forge. An
earlier run, at `f96cc0669`, was stopped while it waited for room, before any
check began, so that the merge could be made.

Nothing was run on GitHub. The live test is a person's to run; its code was
read here. The binary tier, `check-tools`, is no part of that run, and was
not run here.

## OpenSpec

- `openspec instructions apply --json`: 25 of 25 tasks, `all_done`.
- `openspec validate --strict`: "Change
  'timber-tells-each-tool-that-is-on-of-each-deploy' is valid".

## Requirements read against the work

Each requirement of the twelve specs was read against the code and its
tests, and no other shortfall was found. One reading to know of: a tool that
fails at once is tried six times in about 31 seconds, since the next wait
would pass the minute. That is the design's decision 5.
