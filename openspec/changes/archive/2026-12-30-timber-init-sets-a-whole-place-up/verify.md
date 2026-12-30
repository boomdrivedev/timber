# Verify

Read at `04ce99559c`, against `bolt/timber-next`. The work meets the change, by
reading: no check of the gate and no test was run at this commit.

## Checks

| check | outcome |
|---|---|
| `sluice exec bolt/timber-next` | not run: ended by hand while it waited for room, before any check began, since the operator moved test runs off this computer |
| tasks, by `openspec instructions apply --json` | 46 done, none open |
| `openspec validate --strict` | valid |
| requirements and scenarios | judged by reading the code, the tests and the documents |

## Met, by reading

- `installation-making`: each requirement. A sign-in that installations share
  keeps the name that it was made under (`SignInMade`,
  `commands/init/setup/plan.rs`), and is said to be deleted only where no
  installation of the run kept it. The tests `not_kept_shared_` hold both orders
  of a put that fails, and the case where each fails.
- `installation-setup`: each requirement, the removal of a GitHub place only
  after the yes and the refusal of a file that git could commit among them.
- `adapter-definitions`, `cloudflare-workers-adapter`, `onepassword-adapter`,
  `command-line`, `trust-domain`: each requirement has its code and its tests.
- The guide and the two skills do not say that timber makes a key of
  Cloudflare's.
- A pasted key that no program can be had to try is stored and said to be
  untried. The requirement on trying a key does not name this case; `design.md`,
  decision 3, does.

## Runs owed

- The gate's checks and the whole tests, on the bolt's newest head on the Mac
  Studio, those that the tasks name among them. Until they pass, nothing shows
  that this commit builds.
- By a person, with their own sign-in: `command:setup-onepassword` and
  `command:setup-cloudflare`. Until the second passes, nothing shows that
  Cloudflare's `cf` makes the key.
