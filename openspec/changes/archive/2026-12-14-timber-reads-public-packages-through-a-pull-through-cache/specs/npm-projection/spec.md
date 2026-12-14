## MODIFIED Requirements

### Requirement: A family package is one the `.npmrc` sends to the host's serving process

A family package SHALL be one whose scope the `.npmrc` beside the
checkout's `package.json` sends to the host's serving process by that
scope's own line (137). A `registry=` line sending every other package
there, for the pull-through cache, SHALL make no package family.

#### Scenario: A scope sent elsewhere

- **WHEN** a checkout with no lockfile declares `@family/widget` at `^1.2.0` and `@other/tool` at `^1.0.0`, and its `.npmrc` sends `@family` alone to the host's serving process
- **THEN** pinned answers the range of `@family/widget`, and nothing of `@other/tool`

#### Scenario: Every package sent to the host's serving process

- **WHEN** a checkout with no lockfile declares `@family/widget` at `^1.2.0` and `react` at `^18.0.0`, and its `.npmrc` sends `@family` to the host's serving process and, by `registry=`, every other package there too
- **THEN** pinned answers the range of `@family/widget`, and nothing of `react`

## ADDED Requirements

### Requirement: npm fetches a version from an npm upstream

fetch SHALL read the upstream's packument of the name, a scoped name
escaped as npm escapes it, take the version's `dist.tarball` and the
sha512 of its `dist.integrity`, and read the tarball at that address;
and SHALL answer its bytes, that address and that checksum, with
metadata naming `npm`, the name and the version. A version whose
integrity holds no sha512 SHALL be unreadable naming it (84, 4).

#### Scenario: A scoped package fetched

- **WHEN** fetch is asked for `@types/node` 20.1.0 of an upstream whose packument at `@types%2fnode` lists 20.1.0 with a tarball address and an integrity
- **THEN** the answer is the tarball's bytes as served, that address, that integrity, and metadata naming `npm`, `@types/node` and 20.1.0

#### Scenario: A packument the upstream does not hold

- **WHEN** the upstream answers the packument of a name with `404`
- **THEN** fetch is absent naming the name, the version and the upstream

#### Scenario: A tarball the upstream does not serve

- **WHEN** the packument lists the version and its tarball's address answers `500` with the words `upstream down`
- **THEN** fetch is unreadable naming the address, the status and `upstream down` verbatim

#### Scenario: A version with no sha512 integrity

- **WHEN** the packument lists the version with a `dist.shasum` and no `dist.integrity`
- **THEN** fetch is unreadable naming the name, the version and the upstream, saying it gives no sha512 integrity, and no tarball is read

### Requirement: npm installs a public package through the host's serving process

A consumer whose `.npmrc` sends every package to the served address by
`registry=`, and whose lockfile pins a public package npm's public
registry resolved, SHALL install it with `npm ci` from the host's
serving process once `timber sync` has fetched and held it, the tarball
read with the integrity the lockfile names, and no other registry asked
(49, 114, 115).

#### Scenario: A public package installed through the pull-through cache

- **WHEN** a consumer whose lockfile pins `left-pad` 1.3.0 at `https://registry.npmjs.org/left-pad/-/left-pad-1.3.0.tgz`, and whose `.npmrc` names the served address by `registry=`, syncs on a host whose `[cache.npm]` names an upstream the test serves, and runs `npm ci` with npm's public registry at an address nothing answers at
- **THEN** sync answers `left-pad` 1.3.0 fetched and held, the install succeeds reading the tarball from the host's serving process, and the lockfile is unchanged
