# Verify

**Verdict: holds.** Every check that ran passes, OpenSpec holds the change
valid with every task done, and reading the work against the specs found no
requirement that it misses. The change can be archived.

## The checks

`sluice exec bolt/timber-checks-a-repositorys-policy-before-it-lands`, run
once at 21b78e629 against the bolt at c3c7a5faa: 18 tasks passed and none
failed, exit 0. `cli:test` ran, 1033 library tests and 63 others passed.
sluice ran `site:build` and `plugin-claude-code:validate` a second time
itself, since moon had replayed them with no result that sluice recorded.

It left out `cli:dist-*` and `site:release`, which run only in the pool
`forge`, so no archive was built here. `check-tools` is in no gate and was
not run.

## OpenSpec

- `openspec instructions apply --json`: 9 of 9 tasks done.
- `openspec validate --strict`: the change is valid.

## The requirements

Each was read against the code and its tests. The tests named are in
`crates/timber/src/commands/check.rs` and `check/`, and passed in the run
above.

| Requirement | Finding |
|---|---|
| timber check reads other workflows only when asked | Met: `read_named` opens the files by path and lists no folder, `read_in` runs only with the flag, and each scenario has its test |
| No other workflow runs a check by steps of its own | Met: each scenario, and each row of the list once. The list is the one of sluice's 77af8fe46, with moon's words as a row |
| timber check reads the checkout alone | Met: unchanged but for which workflows are read. The binary's run with an empty `PATH` and home is `end_to_end/policy_check.rs`, of `check-tools`, not run here |
| timber check refuses each rule of a release that a checkout breaks | Met: three refusals beside a bad installation, with the flag |
| No other workflow publishes, deploys or builds a site | Met: held only with the flag, and read through `scripts.rs`, the one reader left |
| No step of a workflow installs Nix | Met: held only with the flag, in `timber.yml` too |
| `the-gate`: `cli:policy` in a task of its own | Met: the task runs the flag, its one tag is `check-timber`, and its inputs hold every workflow. The binary that the task had built, run by hand with the flag, exits 1 with one refusal, `.github/workflows/timber.yml: jobs.timber.env`. The scenarios on moon's cache were read from the inputs, not run |
| `claude-code-plugin`: setting-up-timber teaches what the flag is for | Met by the skill's text. No fresh session was run for its scenarios |

The site's guide gives the list as the code holds it.
