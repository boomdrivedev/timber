# Proposal

## Why

A GitHub Actions job runs timber's publish and follow on main, and
timber's action runs an apply, and each needs the drive's timber store.
A job is no host: it has no `host.toml` and no host key, so on a new
runner the store has no backend, a chain reads empty, and every event
the job records is lost with the runner. The cloud now trades a job's
forge identity token for a short-lived sync token of the drive's timber
store, at `/ci/v1/sync-token`, and weir now opens a store with a sync
that its tool gives in place of `host.toml`
(`a-store-syncs-with-the-sync-its-tool-gives`). timber makes the trade
and syncs with it.

Source: `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`.

## What Changes

- **A job syncs its drive's store by its identity.** In a process where
  `GITHUB_ACTIONS` is `true`, the store of a drive other than `local`
  syncs with its object at the cloud's address, as the job's principal,
  with sync tokens that timber trades for the job's identity token.
  timber reads no `host.toml`, reads and makes no host key, and keeps
  each token in memory alone. The drive comes from `--drive`, else
  `TIMBER_DRIVE`, as on a host.
- **The cloud's address.** `TIMBER_CLOUD` names it, else
  `https://app.timber.dev`. An address that is not an `https` origin, or
  an `http` origin on a loopback host, refuses the command naming it.
- **The trade.** timber asks the job's ID token with the cloud's origin
  as its audience, and sends it as the bearer of
  `POST <origin>/ci/v1/sync-token` with `{ "store": "timber_<drive>" }`.
  It trades when weir asks, where it holds no token or the one it holds
  is due, and asks a new identity token for each trade.
- **The cloud's refusal is the command's end.** A refusal of the trade is
  kept as the store's token refusal with the cloud's words verbatim. A
  command in a job that writes to the store reaches the store before it
  acts, and exits 3 naming the store and the cloud's words where the
  cloud refuses, before anything is pushed or tagged.
- **A job's command holds its store alone, and waits for its push.** In
  a job, a command opens its drive's store alone with the job's sync and
  neither asks nor starts the serving process. It waits up to 60 seconds
  for the store to be read from its source, and each write waits up to 60
  seconds for the store's object to take its events, since the runner
  ends with the job.
- **A job that gives no ID token reaches no store.** Without
  `ACTIONS_ID_TOKEN_REQUEST_URL` and `ACTIONS_ID_TOKEN_REQUEST_TOKEN`, each
  act on a store of a drive other than `local` is unreadable naming the
  setting, and no store is opened.
- **weir's pin moves** to `966eb7f1`, the revision boom takes, whose
  weir-resident takes a sync of the tool's own.
- The site's ledgers and self-hosting pages say how a job syncs, and a
  decision claim of the job's sync is proposed to Boom.

Out of scope, each waiting on another change:

- timber's action, `boomdrivedev/timber-action`, granting `id-token:
  write` and passing the drive and the cloud's address: timber-action's
  change that installs and runs timber, not yet launched.
- The cloud's dispatch naming the drive, and `timber.publish` carried
  only for a push of main's own workflow: boomdrive-cloud's, under the
  same claim. timber sends the trade's body as the cloud's spec
  `job-sync-tokens` gives it, and nothing about permissions.
- A signal that a new store's first pull has reached its object's head:
  weir's, no change yet. Until it comes, a job's first read takes the
  store as read from its source once its sync is connected with nothing
  waiting, the rule a host's serving process reads by
  (`timbers-store-is-read-from-its-source-only-while-its-sync-is-connected-with-nothing-waiting`).
- The signer a job binds: its bindings name `[signing]` with
  `workflow = "github-actions"`
  (`timber-signs-in-a-ci-job-by-its-workflow-identity`). No change.
- A forge other than GitHub Actions: the cloud trades GitHub's identity
  tokens alone.

## Capabilities

### New Capabilities

- `ci-job-sync`: how a CI job reaches its drive's timber store: what
  makes a process a job, the cloud's address, the trade of the job's
  identity token for a sync token, the cloud's refusal, a job with no
  identity token, and how a job's command holds its store and waits for
  its source and its push.

### Modified Capabilities

- `drive-store`: a store syncs while an account's `host.toml` names its
  drive, and a command asks the serving process, outside a job alone; in
  a job the store syncs and is held as `ci-job-sync` says.

## Impact

- Code: `crates/timber/src/profiles/ledger/drive/` (a new `job` module,
  `open.rs`, `client.rs`), `crates/timber/src/bindings/mod.rs`
  (`KeeperPlace`, the binding's reach of a job's store), and
  `crates/timber/src/profiles/signer/workflow/mod.rs` (the job's ID token
  for a given audience). The end-to-end program gains a module for a
  job's refused trade.
- Dependencies: weir's crates at `966eb7f1` in `Cargo.toml`,
  `Cargo.lock` and `nix/git-crates.nix`. No new crate.
- Site: `guides/integrations/ledgers.mdx`, `guides/self-hosting.mdx`.
- Boom: a proposed decision claim of the job's sync, which stays
  proposed until the person accepts it.
- No event, schema, table or protocol of the serving process changes.
