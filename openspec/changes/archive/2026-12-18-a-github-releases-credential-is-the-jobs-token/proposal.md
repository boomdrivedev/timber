## Why

timber's installation `github` makes timber's GitHub release in timber's
own repository, through `github_release` with the credential
`timber-releases`. The job that applies it, `timber.yml`'s one job, is
granted `contents: write`, so its own token can make that release. Design
and ops ruled on 2026-12-18: "the github installation's credentials take
timber-releases=${{ github.token }}, written by timber init actions, with
contents: write on its job. The 'github' environment holds no secret."

## What Changes

- **A GitHub release's credential is the job's token.** For each
  installation applied in `github-actions` whose target is
  `github_release`, `timber init actions` writes each credential the
  target names as a line `<name>=${{ github.token }}` of the step's
  `credentials`, after the line of the secret `TIMBER_CREDENTIALS`. Where
  no such credential is named, the step keeps its one line
  `credentials: ${{ secrets.TIMBER_CREDENTIALS }}`. The header says so.
- **The answer names it apart.** Each installation applied in CI names
  the credentials its secret holds a line for, and apart the credentials
  that are the job's own token; the command's words say which.
- `timber.yml` is written again: `timber-releases=${{ github.token }}`.

## Capabilities

### Modified Capabilities

- `actions-workflow`: the step gives a GitHub release's credential from
  the job's token; the file is made from those credentials too.
- `command-line`: init actions names a credential that is the job's
  token.

## Impact

- `crates/timber-core/src/actions.rs` and its tests,
  `crates/timber/src/commands/init.rs`, `command_line.rs`, the end-to-end
  test of init actions.
- `.github/workflows/timber.yml`, and the self-hosting guide's words on
  each installation's credentials.
