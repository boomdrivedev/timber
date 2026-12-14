# Proposal

## Why

A build reads public packages beside the owner's own: npm's and
crates.io's. Today a pin the registry does not name is answered absent
(51), so a consumer's client reads each public package from its public
registry, past timber, with no record of where or when it came from.
The person decided on 2026-12-14 that timber reads a public package
through a pull-through cache: it fetches the package from its upstream
once, keeps it in the registry, and writes beside its digest where and
when it came from
(`timber-reads-public-packages-through-a-pull-through-cache@55e675b2b4fc`),
in the registry that is always the owner's
(`the-registry-is-always-the-owners@c2a4a8092b95`). That decision
supersedes the statement's non-goal of caching third-party packages,
and the claim wins.

## What Changes

- The host's bindings file names an upstream for each ecosystem that
  the cache serves, one table `[cache.<ecosystem>]` each, `npm` and
  `cargo`, holding `upstream` alone. A table left out binds no upstream,
  so a host that names none fetches nothing and answers a pin as today.
- A pin, or a version a served layout lacks, that names no package of
  the owner's in the registry is read from the kept public package of
  that ecosystem, name and version; where none is kept and the host
  binds an upstream for the ecosystem, timber fetches it once from that
  upstream, checks its bytes against the upstream's own checksum, and
  keeps it.
- A kept public package is one artifact named
  `upstream/<ecosystem>/<name>@<version>`, a space of the registry of
  its own, apart from the owner's `artifact/` names. Its bytes are the
  upstream's, as served.
- Beside the artifact's digest timber attaches a `fetch` claim, signed
  by the host's signer, naming the upstream, the address the bytes were
  read from, the upstream's checksum and the moment of the fetch. The
  claim is attached before the name is made, so no reader finds a kept
  package without it.
- The repository's policy file says which public packages each layout
  admits under a table of its own, `[upstream]`, with a `require` list
  as `[layout]` has. Where the file writes none, the given requires a
  `fetch` claim by the signers the file lets claim one, else through the
  host's trusted signers, so a host consumes what it fetched itself. A
  signer's `kinds` takes `fetch`.
- The projection seam gains `fetch`: the npm projection reads an npm
  registry's packument and tarball, and the Cargo projection a sparse
  registry's configuration, index line and crate. Each ecosystem's
  protocol stays in its projection, which already serves it.
- A consumer sends every package to the host's serving process: npm by
  `registry=` in its `.npmrc`, Cargo by replacing `crates-io` with the
  served address. The address a client records names the package and
  the served address, never the pull-through cache or its upstream (49).
- **BREAKING** A repository whose remote's owner is `upstream` is
  refused naming the upstream space, as one named `artifact` is.

Out of scope:

- A range of a public package: a first install with no lockfile, or a
  lockfile's update, which needs the upstream's listing of a name's
  versions. A public package is fetched by its exact version alone; a
  later change reads the upstream's listing.
- Images and every ecosystem but npm and Cargo. The pull-through cache serves
  those two; each other waits on a change of its own.
- Keeping and removing kept public packages, as `timber prune` keeps
  cache entries; and copying the upstream space in a carry or an
  export. Each waits on a later change.
- An upstream that asks a credential. The pull-through cache reads
  public upstreams alone; a private upstream waits on a change that binds its credential
  as `[credentials]` does.
- Import of packages from other registries (option 3 of the decision),
  which the decision did not take.

## Capabilities

### New Capabilities

- `pull-through-cache`: reading a public package through the host's
  pull-through cache: when timber fetches, what it checks, what it keeps under which
  name, the `fetch` claim beside it, and the answers of a fetch.

### Modified Capabilities

- `host-bindings`: the `[cache.<ecosystem>]` tables, their form, what
  binds them, and sync and a served miss writing what a fetch keeps.
- `consumer-layouts`: a pin and a served miss read a kept public package
  or fetch one before they answer absent, and a public package is judged
  under the policy for upstream packages.
- `policy-file`: the `[upstream]` table, its given, and `fetch` among a
  signer's kinds.
- `seam-contracts`: the projection's `fetch`, the `fetch` claim kind,
  the upstream package's store name spelled once, and the policy's
  answer for upstream packages.
- `seam-fakes`: the fake projection's `fetch` and the fake policy's
  answer for upstream packages.
- `registry-store`: the upstream space under the root, and an owner named `upstream` refused. <!-- boom: allow registry store -->
- `npm-projection`: fetching from an npm upstream, and a `.npmrc` that
  sends every package to the host's serving process.
- `cargo-projection`: fetching from a sparse upstream, and serving
  crates.io's crates through source replacement.
- `command-line`: sync's answer names each public package fetched or
  read from the pull-through cache.
- `serving-process`: a version a served layout lacks is read or fetched
  through the pull-through cache.
- `conformance-suite`: the projection group holds fetch, the store group
  a name at an artifact, and the layouts' group the pull-through cache
  over the fakes; the npm and Cargo projections run fetch.

## Impact

- `crates/timber-seams`: the projection trait's `fetch`, the `fetch`
  claim kind and its body, the upstream store name's function and its
  inverse, and the policy's upstream answer.
- `crates/timber-core`: sync's and a served miss's resolution, the fetch
  and keep, and the judgment under the upstream policy.
- `crates/timber-fakes` and `crates/timber-conformance`: the fakes and
  the groups they play.
- `crates/timber`: the bindings file's `[cache.<ecosystem>]`, the policy
  file's `[upstream]`, the npm and Cargo projections' `fetch` over HTTP,
  the registry profile's upstream space, and sync's printed answer.
- `site/`: the guides to projections and self-hosting, which no
  requirement of the site spec covers.
- Dependencies: none new; the projections read their upstreams with
  `ureq`, which `crates/timber` reads a registry with already.
