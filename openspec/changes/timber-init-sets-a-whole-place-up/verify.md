# Verify

Read at `f46f0bb031`, against `bolt/timber-next`. The change is not archived:
one requirement is not met in full.

## Checks

| check | outcome |
|---|---|
| `sluice exec bolt/timber-next` | not run: ended by hand while it waited for room, before any check began, since the operator moved test runs off this computer |
| tasks, by `openspec instructions apply --json` | 35 done, none open |
| `openspec validate --strict` | valid |
| requirements and scenarios | judged by reading the code, the tests and the documents; no test was run |

## Found

**A sign-in that two installations share is named wrongly where it could not be
kept.** `installation-making`, "What was made and not kept is named", asks that
it be named "as its provider lists it".

`made_sign_in` (`commands/init/setup/plan.rs:1000`) makes one sign-in for a
place and where it is kept, and gives the same one to each later installation.
Its name at the provider holds the first installation. `put_sign_in` (`:1063`)
and `sign_in_left` (`:1095`) build the name again from the installation at hand.
With `api/live` and `site/live` both in GitHub Actions at one address:

- The put for `api/live` ends well and the one for `site/live` fails. The setup
  says to delete `timber <repository> site/live on GitHub`, which the provider
  does not list. The one that it does list is in use by `api/live`.
- The put for `api/live` fails and the one for `site/live` ends well. The setup
  says to delete the sign-in that `site/live` now uses, and `made` in the JSON
  gives it a name that the provider does not list.

What meets the requirement: the name kept with the sign-in as it is made, and
"delete it there" said only where no installation of the run kept it. No test
covers a shared sign-in whose put fails for one of the two; both orders need one.

## Met, by reading

- `adapter-definitions`, `cloudflare-workers-adapter`, `onepassword-adapter`,
  `command-line`, `trust-domain`, `installation-setup`: each requirement has its
  code, and no gap was found.
- `installation-making`: each requirement but the one above.
- A pasted key that no program can be had to try is stored and said to be
  untried. The requirement on trying a key does not name this case; `design.md`,
  decision 3, does.

## Runs owed

- The gate's checks and the whole tests, on the bolt's newest head on the Mac
  Studio, those that the tasks name among them.
- By a person, with their own sign-in: `command:setup-onepassword` and
  `command:setup-cloudflare`. Until the second passes, nothing shows that
  Cloudflare's `cf` makes the key.
