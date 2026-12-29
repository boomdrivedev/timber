# Verification

Head read: `46543d85af`, against `origin/bolt/timber-next` at `f236d05a7a`.

**Outcome: the work holds by reading, and the checks that the gate names
pass. No test was run here: the tests are owed on the Mac Studio.**

## Checks

| Check | Outcome |
|---|---|
| `sluice exec bolt/timber-next`, once | exit 0: `passed: 11 tasks`, `recorded 11 results under their keys for 46543d8`. They are lint and type checks, `root:commits` and `nix:typecheck` among them, and no test. |
| `openspec instructions apply --change a-policy-says-what-starts-a-publish --json` | 18 of 18 tasks done |
| `openspec validate a-policy-says-what-starts-a-publish --strict` | valid, exit 0 |

**Owed, on the Mac Studio, on the bolt's newest head:** the whole tests, among
them each test run and site build that `tasks.md` names as a check. By
boomdrive-ops' direction, tests of a next bolt run there and not on this
computer. The ticks in `tasks.md` are no evidence that those runs passed.

What follows comes from reading the code, the tests and the documents.

## Requirements read

| Spec | Reading |
|---|---|
| `policy-file` | Met. `codebuild` is a `ci`, and `setup_of` takes a setup for `github-actions` alone. Each scenario has a test or a snapshot. |
| `release-binding`, the tables | Met. `release_of` and `codebuild_of` refuse each wrong form, with a file and a snapshot for each. |
| `release-binding`, `timber policy` | Met, as text and as JSON |
| `release-binding`, a publish with no revision | Met. `release::run` takes the newest landing from its source, publishes, and then makes each move. A component counts as touched since its own last release tag, so one that only an earlier merge touched is published too. |
| `release-binding`, a second start | Met. `follow_once` leaves out a channel that held the version and was moved from it. |
| `release-binding`, no build started in AWS | Met. Both commands refuse before a signer, a store, a target or a person is asked. |
| `release-binding`, the policy of the newest landing | Met. `at_newest` in `in_aws.rs` reads the newest landing, then the checkout's landed head, then the revision named. Tests hold an unlanded head, no local branch, a checkout that is behind and a newest landing that can't be read. |
| `seam-contracts`, `seam-fakes`, `conformance-suite` | Met. The policy's group has the scenario, and both rigs declare it. |
| `command-line` | Met. With a revision the answer has its earlier form, and no channel moves. |
| `actions-workflow` | Met. A publish elsewhere leaves the dispatch alone, and only the installations of GitHub's own service are served. |
| `policy-check` | Met |

## Noted, and no requirement broken

In a checkout whose local branch is behind, `timber publish` with no revision
publishes the newest landing, and its moves read the policy at the local
branch's head, as `timber follow` does. So a channel or a component that only
the newer landing declares gets its move once the checkout is brought up to
date. No test publishes from such a checkout with a policy that lets it, and
the guide does not say to update the checkout first.
