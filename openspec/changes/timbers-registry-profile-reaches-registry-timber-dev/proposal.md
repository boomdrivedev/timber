# Proposal

## Why

A job's sign-in names its drive's registry, `hosted` among its fields,
and the job binds it (`timber-binds-the-registry-of-the-checkouts-drive@91e962547a77`).
But nothing in timber gives a job a credential that the cloud's own
registry takes. The registry asks for a token from app.timber.dev, and
the job's step logs in with GitHub's token as a password, which that
token service refuses. timber ships `docker-credential-timber`, which
answers with GitHub's identity token in a job
(`docker-credential-timber-signs-in-to-the-clouds-registry@6f2fe340fbd2`,
`a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token@3a96759e4bcd`).
The cloud's Worker also takes a request body of 100 MB at most, and
timber sends each file in one request
(`timber-sends-a-file-over-64-mib-to-a-registry-in-parts@ad3807fcd735`,
`boomdrive-runs-its-own-registry-on-cloudflare@8ee81e6a619f`).

## What Changes

- **`docker-credential-timber`.** A second binary of the `timber`
  crate, in each release archive and in the flake's package. It speaks
  Docker's credential helper protocol. In a GitHub Actions job, `get`
  answers GitHub's identity token for the job, asked with the cloud's
  origin as its audience, as an identity token. Outside a job, and in a
  job that gives no identity token, it answers that it holds no
  credential. It stores, erases and lists nothing.
- **A job signs in to the hosted registry with that answer.** Where a
  job's trade answer marks its registry `hosted`, timber's registry
  profile asks the challenge's realm for each token with the job's
  identity token for the cloud's origin, the helper's answer. It does
  so for that registry's host alone, in the bound store and in each
  store a record names there. It reads no Docker configuration for that
  host, so a password that the job's step wrote for it is never sent. It
  sends the identity token only to a realm at the cloud's origin. Any
  other realm is refused, naming it, and nothing is sent.
- **A file over 64 MiB goes in parts.** The registry profile sends a
  blob of more than 64 MiB by the protocol's chunked upload, in parts of
  64 MiB or less, and a smaller blob in one request, as it does now. This
  holds on every registry, through a declined mount too.
- **A check run by hand on the test copy.** `cli:sign-in-hosted-registry`,
  tagged `check-sign-in-hosted-registry`, pushes a policy and the
  workflow that `timber init actions` writes to a repository registered
  with a staging drive whose account keeps the cloud's own registry. It
  passes only where the push's publish names the store
  `registry <name>/<path>` that the sign-in names, and a version's index.
  It runs in no gate, and refuses to run before anything reaches GitHub,
  naming each setting that is missing.
- The site's stores page names the hosted registry's sign-in in a job,
  `docker-credential-timber`, and the upload in parts.

Out of scope, each waiting on later work:

- A host's sign-in with its own key. The host's registry statement comes
  from weir-attach
  (`a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach@47e68fef4e8d`),
  which signs none yet. That needs a new weir unit.
- A host's binding of an account's drive's registry, so that a host's
  checks push their cache entries to it and the serving process reads
  there. A host learns the registry only at version 6 of the host's calls
  (`a-timber-sync-tokens-answer-names-the-drives-registry@c9a9c123b0c8`).
  That waits on weir's unit `weir-attach-gives-each-tool-its-drives-registry`.
- The person's own signature on their machine. The key it signs with is
  the one timber's key store holds
  (`timbers-key-store-decides-which-key-signs@3c79a1fb881d`). That waits
  on the bolt `timber-keeps-each-accounts-ledger-of-keys`.
- A later timber unit takes these three parts once weir and the key
  store give them. `docker-credential-timber`'s host and person answers
  are written there.
- A pool's run job's push to the hosted registry, which needs a
  credential that writes cache entries alone
  (`a-host-pushes-only-the-cache-entries-of-its-own-tasks@dd81d1eb22aa`).
  That is the unit `timber-push-signs-in-for-cache-entries-alone`.
- timber's action, which writes a Docker configuration for its
  `registry` input. That configuration stays as it is: timber reads none
  for the hosted registry's host.
- The run of the live check. The check runs timber by timber's action at
  a version
  (`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@2b1b322c2671`).
  Ops run it once a version of timber's action carries this change.

## Capabilities

### New Capabilities

- `registry-credential-helper`: `docker-credential-timber`, the helper
  that answers Docker's credential call for the cloud's registry. It
  covers what each verb answers, the answer in a job and outside one,
  and where the binary ships.

### Modified Capabilities

- `registry-store`: a blob over 64 MiB is sent in parts; a registry marked hosted is signed in to with the job's identity token, sent only to a realm at the cloud's origin, with no Docker configuration read for its host. <!-- boom: allow registry store -->
- `host-bindings`: an account's drive in a job whose trade marks its
  registry hosted binds that registry, and each store its records name
  at that host, to the job's sign-in.
- `ci-job-sync`: the hosted registry's sign-in is proven on staging by a
  check run by hand.
- `releases`: each archive holds `timber` and `docker-credential-timber`.

## Impact

- Code:
  - `crates/timber/Cargo.toml`: a second `[[bin]]`,
    `docker-credential-timber`.
  - `crates/timber/src/bin/docker_credential_timber.rs`, new, and the
    helper's logic in a module of the registry profile.
  - `crates/timber/src/profiles/store/registry/`: the hosted sign-in, the
    upload in parts, and the stub registry's `PATCH`.
  - `crates/timber/src/profiles/store/mod.rs`,
    `crates/timber/src/profiles/store/recorded.rs` and
    `crates/timber/src/bindings/mod.rs`: the sign-in handed to each
    registry that a job's binding opens.
  - `crates/timber/dist.sh`: the archive packs both binaries, and checks
    the helper's revision line.
  - `crates/timber/tests/end_to_end/live/`: the check run by hand, its
    module, and the task `sign-in-hosted-registry` in
    `crates/timber/moon.yml`. An end-to-end test sends a file over
    64 MiB to zot and to the reference distribution.
- The flake's `default` package installs `bin/docker-credential-timber`
  beside `bin/timber`. Its build flags already build every binary of
  the crate.
- Site: `site/src/content/docs/guides/integrations/stores.mdx`.
- No schema, event, record or table changes. A record names a hosted
  registry as it names any registry.
- Boom: no new claim. The design serves the four source claims and
  departs from none.
