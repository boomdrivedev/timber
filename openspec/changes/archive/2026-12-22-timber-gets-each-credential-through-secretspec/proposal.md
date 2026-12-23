# Proposal

## Why

A target's credential is a file that the host's bindings name under
`[credentials]`, and nothing puts that file on a host. In a CI job, one
GitHub secret holds every value. No report says which credential an
apply used, so a changed one shows nowhere. timber gets each credential
through SecretSpec from the installation's own store instead, for the
one run (`timber-gets-each-credential-through-secretspec@d5d0a6b47446`).

## What Changes

- **BREAKING** A target names each credential by a SecretSpec name,
  letters, digits and underscores, such as `CLOUDFLARE_SITES`.
- An apply reads each credential through SecretSpec's Rust library, by a
  declaration that timber builds from the policy. On a host, SecretSpec's
  own file names the installation's store and weir's store holds its
  token. In a CI job, `SECRETSPEC_PROVIDER` and the store's own variable
  give both.
- An apply reads every credential before the target's tool starts. One
  that cannot be read answers unreadable, naming it and where timber
  looked, and nothing changes.
- Each credential reaches the target's tool for the one run alone, as the
  definition says: in a variable, or as the path of a file in memory.
- Each signed report names a keyed fingerprint of each credential used.
- **BREAKING** timber reads no `[credentials]`. A bindings file that holds
  the table is unreadable, and the flake module has no such option.
- **BREAKING** The workflow that `timber init actions` writes gives the job
  the store's address and token, and a GitHub release's credential from
  the job's own token. It reads no `TIMBER_CREDENTIALS`.
- timber's own policy names `TIMBER_RELEASES` and `CLOUDFLARE_SITES`.

Out of scope:

- Making a vault, its service account, its missing keys, SecretSpec's
  entry on a host and GitHub's settings of an installation. The change
  `timbers-setup-makes-each-installations-github-environment` does it. <!-- boom: allow environment -->
- Refusing a changed credential on an installation that waits on a yes
  (`a-waiting-installation-takes-a-changed-credential-only-on-a-yes`).
  A later change does it, from the fingerprints that this one signs.
- A signed identity in place of a store's token
  (`a-signed-identity-replaces-a-stored-token-where-the-store-trusts-it`),
  which waits on a change of its own.
- A CI job's token for a store other than 1Password. The workflow gives
  `OP_SERVICE_ACCOUNT_TOKEN` alone, as the claim writes it. It waits on
  the first installation whose store is another that takes a token.
- `boomdrivedev/timber-action`, another repository. Its next version
  stops writing `[credentials]`, passes the job's variables to timber and
  installs `op`. This change's jobs wait on it (design.md, Migration
  Plan).

## Capabilities

### New Capabilities

- `installation-credentials`: how an apply gets each credential by its
  SecretSpec name from the installation's store, and its fingerprint.

### Modified Capabilities

- `installation-apply`: every credential is read before the target's tool
  starts.
- `installation-reports`: a report names each credential's fingerprint.
- `seam-contracts`: a target is handed the credentials it answered.
- `adapter-definitions`: a credential by path is a file in memory; a run
  sees no variable named as a credential.
- `host-bindings`, `host-bindings-module`: no `[credentials]`.
- `actions-workflow`, `command-line`: the job's store and what
  `timber init actions` says of it.
- `github-release-target`, `nix-cache-target`, `dash0-target`,
  `alchemy-adapter`, `cloudflare-workers-adapter`: the credential is the
  installation's.
- `policy-file`, `releases`, `site`: the credentials' names.

## Impact

- `crates/timber-seams`, `timber-core`, `timber-fakes` and
  `timber-conformance`: the target seam, the apply and the report.
- `crates/timber`: a new module `credentials`, the bindings, every target
  profile, `main.rs` and `timber init actions`.
- Dependencies: `secretspec` 0.22.0 and `file-lease` 0.2.1, with about 260
  crates behind SecretSpec's stores, five of them named in `deny.toml`.
- `nix/`, `.config/timber.toml`, `.github/workflows/timber.yml`,
  `check-release.sh` and the site's guides.
- No event or schema changes. A report is a signed body inside its event.
