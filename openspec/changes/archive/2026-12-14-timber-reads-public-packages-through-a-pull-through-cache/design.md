# Design

## Context

See proposal.md for why. The code stands so today:

- A pin is resolved by `locate` (`crates/timber-core/src/render.rs`)
  through `artifact_name` (`crates/timber-seams/src/artifact.rs`) to an
  index, and the artifact found in it. A name the registry does not hold
  is the pin's absent answer, which `pin_code`
  (`crates/timber/src/commands/sync.rs`) counts as no failure. `judged`
  reads the claims on the index and on the artifact and `judge`s them
  under `policy_for`: the consumer's line, else the publisher's
  `LayoutPolicy` claim, else the given, a promotion.
- A served layout's miss reaches the core only on a download: npm's
  `tarball()` and Cargo's `download()` call the `Miss` closure, which
  `timber serve` (`crates/timber/src/commands/serve/mod.rs`) binds for
  `For::Sync` and hands to `timber_core::miss`. A packument or an index
  file is answered from the layout alone, 404 where it holds no version.
- Sync writes nothing into the registry, and its store binding is opened
  and never made. Its binding signs only where the file names
  `[signing]`: `Binding.signer` is `None` otherwise, and the given host
  key is bound to sign for publish, follow and apply alone
  (`crates/timber/src/bindings/mod.rs`).
- The registry profile's `name` asks `own()` first, so a store bound for
  no repository writes nothing, artifact names included.
- The bindings file's tables are matched one by one in `read`; any other
  table is unreadable. `ClaimKind` (`crates/timber-seams/src/claim.rs`)
  lists every kind, each of timber's own predicate type, and the policy
  file's `kinds` deserializes into it.
- `crates/timber` reaches HTTP with `ureq` 3, rustls, for the registry
  profile; `crates/timber-seams` has `sha2`.
- npm's `pinned` already answers every package the lockfile pins, public
  ones among them, and Cargo's every registry pin, crates.io's among
  them; `requires` of either answers the family alone.

The statement lists caching third-party packages among its non-goals.
`timber-reads-public-packages-through-a-pull-through-cache`, which the
person accepted on 2026-12-14, decides otherwise, and the claim wins
(`new-design-goes-into-boom-not-blueprints`).

The word "cache" already names the build's cache entries in timber.
Every artifact of this change says "the pull-through cache" in full, so
the two never stand for each other; the bindings table keeps the name
the decision gives it, `[cache.<ecosystem>]`.

## Goals / Non-Goals

**Goals:**

- One resolution of a pin, in the core, for a sync and a served miss
  alike: the owner's name, then the upstream name, then a fetch.
- A kept package that every host sharing the registry reads, fetched
  once, with where and when it came from signed beside its digest.
- A consumer's client that reads every package from the host's serving
  process, and records the same address it records today.

**Non-Goals:**

- Any change to how the owner's own packages are named, judged or
  served.
- A listing of an upstream's versions, and so a range of a public
  package (proposal, out of scope).

## Decisions

### 1. Sync and a served miss fetch, through the core's one resolution

A pin is read in this order: the owner's name
`artifact/<ecosystem>/<name>@<version>`; else the upstream name
`upstream/<ecosystem>/<name>@<version>`; else, where the host binds an
upstream for the ecosystem, a fetch; else absent, as today. The core
does it in one function beside `locate`, which `judged` calls for a sync
and for a miss alike, so both answer one way.

Sync fetches each pin it holds, and a miss fetches the one version
asked. Sync must: Cargo reads each name's index file from the layout,
and an index file is answered from the layout alone, so a crate a sync
did not hold cannot be downloaded. A lockfile's pins are what the build
will ask for, which is the decision's "the first time that a build asks
for it".

- Not taken: a fetch on a miss alone. Cargo's index files and npm's
  packuments would answer 404 for every public name before any download
  fires.
- Not taken: the upstream asked before the owner's name. A public
  package would then shadow an owner's package of the same name.

### 2. A kept package is one artifact, with no index

A fetch keeps the upstream's bytes under their own digest and one
artifact, `Manifest::Artifact` with the ecosystem, name and version as
its metadata and the bytes as its one layer, and the upstream name
points at that artifact. A pin read through an upstream name is located
as an artifact alone: the name's digest must hold `Manifest::Artifact`
whose metadata is the pin's, else the pin is unreadable naming the name
and the digest. Its claims are read from the artifact's digest alone.

- Not taken: an index of no revision around it, which `IndexMeta` would
  allow. It would reuse `locate` whole, but a public package would carry
  a component no repository declares, and read as a version of one.

### 3. The upstream space and its name

The name is `upstream/<ecosystem>/<name>@<version>`, spelled by one
function beside `artifact_name`, `upstream_name`, and read back by
`Name::as_upstream`; `Name::as_version` and `Name::as_artifact` answer
none for it. The registry profile holds it as the tag `<version>` of
`<root>/upstream/<ecosystem>/<name>`, escaped as `place()` escapes an
artifact's name, and mounts the artifact, its config and layer blobs and
its claims there before the tag is put. An owner written `upstream` is
refused as `artifact` is. The layout on disk holds the name as it holds
every name.

- Not taken: `public/`. The upstream a host binds may be a mirror the
  owner runs; what the space holds is what came from an upstream.
- Not taken: the upstream's host in the name. A client's recorded
  address names no upstream (49), and a package is fetched once whatever
  upstream the host that asks next binds; the claim says which one.

### 4. The `fetch` claim

`ClaimKind::Fetch`, `fetch`, of timber's own predicate type
`https://agentplot.github.io/timber/claim/fetch/v1`. Its subject is the
kept artifact's digest; it names no revision and no build identity. Its
body:

```json
{
  "ecosystem": "npm",
  "name": "left-pad",
  "version": "1.3.0",
  "upstream": "https://registry.npmjs.org",
  "address": "https://registry.npmjs.org/left-pad/-/left-pad-1.3.0.tgz",
  "checksum": { "sha512": "<hex>" },
  "fetched_at": 1765700000
}
```

`fetched_at` is the asker's clock, in seconds since the Unix epoch, as
`RenderAsk::when` is, since the core reads no clock.

- Not taken: SLSA's Provenance with a build type of a fetch. Nothing was
  built, and a provenance counts toward a layout's build record and an
  acceptance; a fetch must count for neither
  (`timber-signs-under-the-public-catalogue-of-claim-kinds`: a type of
  timber's own for a claim the catalogue carries none of).

### 5. The order of a fetch's writes, and a race

put-bytes, put-artifact, sign the claim with the host's signer, attach
it to the artifact, then make the upstream name from nothing at the
artifact. The name is last, so every reader that resolves it finds the
claim. A make refused because the name is already at another digest is
a race another fetch won: the core resolves the name again and reads
that artifact as a kept package, leaving its own unnamed.

### 6. The checksum, checked by the core

`fetch` answers the bytes and a `Checksum` the seams define, `Sha256`
or `Sha512` with its value in hex; the core checks the bytes against it
with `sha2` before it writes anything. npm's projection gives the sha512
of `dist.integrity`, taken from its base64, and Cargo's the `cksum` of
the index line. A version npm lists with no sha512 integrity is
unreadable: only packages of before 2017 lack one, and a sha1 alone is
no check worth keeping.

- Not taken: the projection checks. One check in the core, proved over
  the fakes, holds for every ecosystem.

### 7. `fetch` is an operation of the projection seam

`Projection::fetch(&self, upstream: &Upstream, pin: &Pinned) ->
SeamResult<Fetched>`, `Upstream` the ecosystem's address as the host
binds it, `Fetched` the bytes, the address read, the checksum and the
metadata. npm and Cargo read their upstreams with `ureq`; the file,
image and moon cache projections answer `no_fetching`, absent naming
fetching, as `no_serving` is. The core passes the projection the
upstream it is handed and nothing else.

- npm: `GET <upstream>/<name>`, a scoped name's `/` escaped `%2f`; the
  packument's `versions.<version>.dist.tarball` and `.integrity`; then
  `GET` the tarball's address.
- Cargo: `GET <upstream>config.json` for `dl`; `GET` the name's index
  file at Cargo's sparse path (`1/<n>`, `2/<n>`, `3/<c>/<n>`,
  `<ab>/<cd>/<n>`, lowercased); the line whose `vers` is the version,
  for its `cksum`; then `GET` the address `dl` makes, its `{crate}`,
  `{version}`, `{prefix}`, `{lowerprefix}` and `{sha256-checksum}`
  markers replaced, or `/{crate}/{version}/download` appended where it
  holds none.
- A 404 or 410 of the packument or index file, or a listing without the
  version, is absent naming the name, the version and the upstream;
  every other status, a body that does not parse, and a connection that
  fails are unreadable with the status and the body's or the error's
  words.

- Not taken: a ninth seam for upstreams. Each ecosystem's protocol lives
  in its projection, which serves that protocol already; a seam of its
  own would split one ecosystem across two profiles.

### 8. The policy for upstream packages

The policy file's `[upstream]` holds `require` as `[layout]` does. With
no `[upstream]`, the given is one fetch by every signer `[signers]` lets
claim one, and by no signer where none may, so it is read through the
host's trusted signers, the host's own among them: a host consumes what
it fetched itself, as it consumes what it published (118). The policy
seam's `policy_for` answers the audience `Audience::Upstream` in the
form it answers a layout's, marked given or written, carrying the
file's signers. A `require` of kind `fetch` anywhere but `[upstream]`
makes the file unreadable naming its table.

A public package is judged under it alone, never `[layout]`, the
publisher's or the layout's given: `judge` is run with the upstream
policy's claims, the artifact's claims for both its index's and its
artifact's, and the located artifact as the one artifact; a promotion's
build record is never asked, since the upstream policy names no
promotion unless the file writes one.

- Not taken: a public package judged under `[layout]`. The given there
  requires a promotion, which no public package carries, so every one
  would be refused.
- Not taken: names admitted by a list, `admit = [...]`. The decision says
  the policy says which public packages a layout admits as it says it
  for every package, by the claims it requires.

### 9. The bindings

`Bindings` gains `upstreams: Vec<(Ecosystem, Upstream)>`, read by a
`cache` arm of `read` as `adapters` is read, a table of tables. npm's
upstream begins `https://` or `http://`; Cargo's begins `sparse+https://`
or `sparse+http://` and ends `/`. `Binding` carries them to `For::Sync`
alone, the serving process's miss among them; `CheckoutAsk`, `RenderAsk`
and `MissAsk` carry the upstreams and the signer that signs a fetch,
`Binding.signer`. The words of the refusal of an unknown table name
`[cache.<ecosystem>]` among the tables the file binds.

No table binds no upstream. A host with no `[signing]` and an upstream
bound fetches nothing: the pin is unreadable naming `[signing]`.

- Not taken: npm's public registry and crates.io as given upstreams. A
  host would reach the internet with nothing written, the test hosts
  among them.
- Not taken: the given host key signing a fetch. Sync would make a key,
  and a host with no `[signing]` trusts no signer for sync, so it would
  refuse what it had just fetched.

### 10. What sync writes

Only a fetch writes, through the store binding sync already holds,
which stays opened and never made: a layout that is not there answers
the fetch unreadable naming it. "Only publish makes the layout" and the
consumer-layouts requirement on what is judged before anything is
written say so in this change's deltas. A registry bound for no
repository answers the fetch's writes as it answers every write, and
the pin is that answer.

### 11. The record and the answers

`HeldPin`, `HeldEntry` and `RefusedEntry` gain `upstream:
Option<Name>`, the upstream name a public package was read through, and
their `index` becomes optional, none for a public package, each
`#[serde(default, skip_serializing_if = "Option::is_none")]`, so a
record written before reads as today. `PinAnswer` gains `fetched:
Option<Upstream>`, the upstream a pin was fetched from on this answer,
so sync's text and JSON say "fetched from <upstream>" or "read from the
pull-through cache" beside a held public package. `PolicyOf` gains
`UpstreamOwn { revision }` and `UpstreamGiven { revision:
Option<Revision> }`, the policy for upstream packages as the file writes
it or as given. `Audience` gains `Upstream`.

### 12. The consumer's configuration

npm: `.npmrc` beside `package.json` holds the family's scope line and a
`registry=` line, both at the served address:

```ini
@family:registry=http://127.0.0.1:7420/agentplot/consumer/npm/
registry=http://127.0.0.1:7420/agentplot/consumer/npm/
```

The family stays the scopes sent by their own line (`family::scopes`).
npm, from 9 on, replaces `registry.npmjs.org` in a lockfile's `resolved`
with the configured registry, so `npm ci` reads a public tarball from
the served layout with the lockfile as written.

Cargo: `.cargo/config.toml` names the family's registry and replaces
crates.io with a source at the same address:

```toml
[registries.timber]
index = "sparse+http://127.0.0.1:7420/agentplot/consumer/cargo/"

[source.crates-io]
replace-with = "timber-public"

[source.timber-public]
registry = "sparse+http://127.0.0.1:7420/agentplot/consumer/cargo/"
```

A replaced source keeps crates.io's identity in `Cargo.lock`, so the
lockfile names crates.io and the checksum the crate always had. The
rendered index writes a public crate's dependencies of crates.io by
crates.io's index address, as `index::line` writes every one today,
which the replacement sends to the layout.

- Not taken: a `registry=` line making every package family. `requires`
  would answer a public package's dependencies as family ranges, and
  sync would list versions of public names in the registry, which keeps
  no listing of them.

### 13. Claims this change proposes

Each through the proposing-claims skill, with this design as its
provenance:

- `a-public-package-is-kept-under-its-upstream-name` (decision): one
  artifact of the upstream's bytes, no index, named
  `upstream/<ecosystem>/<name>@<version>`, read after the owner's name
  and before a fetch; decisions 1, 2 and 3 and their paths not taken.
- `a-fetch-claim-is-signed-before-a-kept-package-is-named` (decision):
  the `fetch` kind, its body, timber's own type, the order of writes and
  the host's `[signing]` alone; decisions 4, 5 and 9's signer.
- `the-policy-for-upstream-packages-is-its-own-line` (decision):
  `[upstream]`, its given, and no public package judged under
  `[layout]`; decision 8.
- `a-host-binds-no-upstream-until-its-file-names-one` (decision): no
  given upstream; decision 9.
- `a-projection-fetches-from-its-ecosystems-upstream` (decision): fetch
  as the projection's operation, the checksum the core checks;
  decisions 6 and 7.

## Risks / Trade-offs

- [Cargo refuses one address as both the registry `timber` and the
  replacement of crates.io] → The tools-layer test of decision 12 is
  written in its own task before the site's pages; where Cargo refuses,
  the apply stops short, naming Cargo's words, to the design.
- [A host the consumer does not name for `fetch` kept the package
  first] → Its claim counts for nothing, and the package is refused
  naming the fetch, checked against the consumer's signers, as any
  package is; the owner names each host whose fetch counts in
  `[signers]`.
- [A large lockfile's first sync fetches every public package, one by
  one] → Each is fetched once for every host sharing the registry; the
  sync after reads them all from it.
- [A served miss fetches inside a client's request, which the client may
  time out] → Sync fetches every pin ahead of the build; a miss fetches
  only what sync did not.
- [The registry keeps public packages' bytes, which no prune removes] →
  Keeping and removing them waits on a later change (proposal).
- [An upstream that rewrites a version's bytes] → The first fetch is
  kept; a later host reads that one and its claim, never the new bytes.

## Migration Plan

Nothing moves. A host whose file names no `[cache.<ecosystem>]` syncs
and serves as before. A record of a layout written before reads with no
upstream name. A repository whose remote's owner is `upstream` is
refused naming the upstream space, as one named `artifact` is.
