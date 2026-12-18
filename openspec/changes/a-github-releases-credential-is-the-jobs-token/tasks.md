# Tasks

## 1. The job's token

- [x] 1.1 `timber_core::actions` answers each installation's credentials
  apart: those its secret holds a line for, and those that are the job's
  token, the credentials of a `github_release` target. The text writes
  them after the secret's line, in order by name. Cases in
  `tests/core/actions.rs`. Check: `moon run core:test`.
- [x] 1.2 `timber init actions`'s words name a credential that is the
  job's token. Cases in `command_line.rs` and the end-to-end test.
  Check: `moon run cli:test`, and the end-to-end test of init actions.
- [x] 1.3 Write `timber.yml` again as design 2 of the archived change
  `timber-holds-only-the-pool-and-timber-workflows` says, keeping the
  hand-written `registry` line. Check: `moon run root:release
  root:release-cases root:lint-actionlint`.

## 2. The gate

- [ ] 2.1 `openspec validate a-github-releases-credential-is-the-jobs-token --strict`,
  then archive it.
