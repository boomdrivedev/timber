# Proposal

## Why

On a host that is attached to an account, `timber push` binds no registry:
each command that writes the drive's store answers unreadable, saying that
the host's sign-in names none. So a run on a host cannot end with the push
of its cache entries (`a-run-ends-with-the-push-of-its-cache-entries`).
The cloud now gives a host's key a token of 5 minutes for one repository,
which writes new cache entries alone, and weir signs the statement that
the host sends for it
(`a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token`,
`a-host-pushes-only-the-cache-entries-of-its-own-tasks`). timber's docs
still tell a reader to push from a `[tests] release` command that fetches
main.

## What Changes

- **An attached host binds its drive's registry.** Publish, rebuild, push
  and prune ask the host's serving process for the registry that the cloud
  names with the store's sync token, and bind it. This finishes the held
  fix `bb9bd00f2`
  (`fix/main--an-attached-host-binds-its-drives-registry`).
- **A host signs in to the cloud's registry with its own key.** The serving
  process answers a registry statement, which weir signs, and timber
  trades it at the cloud's token service for each repository's token. No
  Docker configuration is read for that registry, so no person's token and
  no login in the host's keychain is used.
- **A host's push to an account's outside registry is refused**, naming the
  registry, before anything is written
  (`an-outside-registry-is-reached-with-the-callers-own-credential`).
- **A pool's run pushes with the run's own grant.** `timber push <folder>`
  reads the registry's address in `SLUICE_REGISTRY`, and its credential in
  the Docker configuration that the run's `DOCKER_CONFIG` names, by the
  registry's host. It runs no credential helper, and is refused where that
  folder holds no login for the host, is no absolute path or lies in the
  checkout, or where its `config.json` is no plain file. In a job, an empty
  address is refused. No other command reads the variable, and a computer
  that is attached to an account binds none that it names: outside a job it
  is ignored, and in a job a push of a folder is refused.
- **The serving process answers its own user alone**, on a socket and in a
  folder that no other user reaches, and signs for its own cloud alone. A
  command speaks to its own user's process alone, and starts one without
  its own `TIMBER_CLOUD`.
- **A `host.toml` that does not read is unreadable, by name**, and nothing
  is pushed.
- **Each token is asked for the one repository of its request**, a read's as
  a write's.
- **The docs name one push**: `[cache] push = "timber push {folder}"` in
  `.config/sluice.toml`, which the merge queue runs at the end of each run.

Out of scope, each waiting on other work:

- The run's credential on a pool: one login for both `cache/<build>` and
  `cache/runs`, and the folder that `DOCKER_CONFIG` names. The cloud's and
  sluice's units make them.
- A host's reads of versions at the cloud's registry in promote, follow,
  apply, verify and status, which keep the Docker configuration until a
  later timber unit gives them the host's sign-in.
- The answers of `docker-credential-timber` on a host, which wait on the
  same unit.
- `timber check` holding that a repository names its push. It waits on a
  reader of sluice's `[cache]` in the revision that timber is built with.
- `[cache] push` in timber's own `.config/sluice.toml`, which waits on a
  release of timber that carries this change.
- The proof against the cloud's test copy, which ops run by hand with that
  release.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-bindings`: an attached host binds the registry of an account's
  drive and signs in as the host; its push refuses an outside registry; a
  push of a folder reads `SLUICE_REGISTRY`.
- `registry-store`: the hosted registry is signed in to with a host's statement, sent only to a realm at the cloud's origin. <!-- boom: allow registry store -->
- `serving-process`: the process answers a drive's registry and a registry
  statement, in protocol 10.
- `cache-push`: the replay on another host rests on the push that ends the
  run.
- `claude-code-plugin`: the skill names the push that a run ends with.

## Impact

- Code, all in `crates/timber-command/src/`: `bindings/mod.rs`,
  `profiles/drive_store/drive/` (`protocol.rs`, `client.rs`, `live.rs`,
  `open.rs`, `job.rs`, `peer.rs`, `reach.rs`), `commands/serve/` (`mod.rs`, `host.rs`,
  `drive_store.rs`), `profiles/setup/host.rs`, `profiles/store/mod.rs`,
  `profiles/store/registry/` (`mod.rs`, `client.rs`, `hosted.rs`), `lib.rs`.
- Module documentation: `commands/push.rs`, `commands/check.rs` and
  `crates/timber-core/src/push.rs`.
- Docs: `README.md`, the site's `how-it-works`, `self-hosting`, `stores`,
  `builds`, `surfaces` and `roadmap` pages, and the `setting-up-timber`
  skill.
- No dependency moves: the bolt already pins every crate of weir at
  `f107dcc803`, which has the registry and the statement.
- No event, record or table changes. The socket's protocol goes from 9 to
  10.
- Boom: no new claim. One accepted claim says otherwise on one point; see
  design.md, decision 5.
