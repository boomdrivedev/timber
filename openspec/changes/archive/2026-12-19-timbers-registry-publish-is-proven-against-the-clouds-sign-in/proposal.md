# Proposal

## Why

A CI job's publish for an account's drive writes to the registry that the
cloud's answer to the job's trade names
(`timber-binds-the-registry-of-the-checkouts-drive@91e962547a77`). timber
reads that answer at `POST /ci/v1/sync-token`, as one string,
`<host>/<path>`. The cloud's main, in staging and in production since
2026-12-19, names the registry only at `POST /ci/v2/sync-token`, as
`registry: { name, path, hosted }` or `null`. Version 1 of the trade
names no registry. So every job's publish for an account's drive is
unreadable today, naming the cloud. timber moves to the cloud's form,
and a check run by hand proves the publish against staging's sign-in.

## What Changes

- A job's trade posts `/ci/v2/sync-token` in place of
  `/ci/v1/sync-token`, with the same body, and takes the same token,
  store and end from the answer.
- The trade's answer's `registry` is read as the cloud writes it: an
  object of the registry's `name`, the drive's `path` in it, and
  `hosted`, with no other field, or `null`. The job binds
  `<name>/<path>` as `[store] registry` binds a registry, and its
  records name `registry <name>/<path>`, as they name a registry now.
  `hosted` is kept with the job's registry. It changes no act of this
  change.
- A `registry` of any other form, a string among them, is the cloud
  naming no registry, kept with its value. A job's command answers it
  unreadable, naming the cloud and the value, as it does now.
- A live check, `cli:sign-in-registry`, tagged `check-sign-in-registry`,
  runs by hand and in no gate. It pushes a policy and the workflow
  `timber init actions` writes to the default branch of a repository
  that is registered with a staging drive. It then reads, from the push's
  run, the publish's answer, and reads the version's index in the
  registry that the drive's account names. The check refuses to run
  before anything reaches GitHub. Its refusal names each setting that is
  missing: the repository, the account's registry and the token that may
  push to the repository.
- The site's pages on ledgers and stores name version 2 of the trade and
  the registry's form.

Out of scope:

- The run of the live check. It runs timber by timber's action at a
  version, as every workflow does
  (`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@2b1b322c2671`,
  `a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@d0b19605ecdb`).
  This change's build is a version only once its bolt lands on main and
  timber publishes it. Ops run the check, with its three settings, once
  timber's action at a version carries this change. That run waits on
  this bolt's landing, on timber's publish of it, and on the version of
  timber's action that installs it.
- A job's sign-in to the cloud's own registry. A job reaches a registry
  with the credential that Docker's configuration gives for the
  registry's host, read at use. Nothing in timber yet gives a job a
  credential for the cloud's own registry, so `hosted` changes no act.
  That waits on a change of its own.
- An attached host's sign-in, which still names no registry. That waits
  on weir's reading of version 6 of a host's calls.
- timber's action. It logs in to the host of its `registry` input. The
  workflow that `timber init actions` writes names no `registry`, so the
  check adds that line by hand, as timber's own `timber.yml` does. A
  version of the action that logs in to the registry that the sign-in
  names is a change to timber-action.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ci-job-sync`: a trade posts `/ci/v2/sync-token`; its answer's
  `registry` is `{ name, path, hosted }` or `null`; a check run by hand
  proves a job's publish against staging's sign-in.
- `host-bindings`: an account's drive in a job binds the registry's
  `name` followed by the drive's `path`; a `registry` of no form is any
  value other than that object or `null`.

## Impact

- `crates/timber/src/profiles/drive_store/drive/job.rs`: `TRADE`,
  `JobRegistry` and its reader, and their unit tests.
- `crates/timber/src/bindings/mod.rs`: `signed_in_registry`, and its
  tests in `bindings/tests.rs`.
- `crates/timber/tests/end_to_end/ci_job.rs`: the stand-in cloud's path.
- `crates/timber/tests/end_to_end/live/sign_in_registry.rs`, new, with
  its module in `main.rs` and the task `sign-in-registry` in
  `crates/timber/moon.yml`.
- `site/src/content/docs/guides/integrations/ledgers.mdx` and
  `stores.mdx`.
- No schema, event or record changes. A record written before this
  change names its store as one written after it does.
