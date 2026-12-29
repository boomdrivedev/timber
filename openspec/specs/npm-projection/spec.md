# npm-projection Specification

## Purpose
The npm profile of the projection seam (B.6, C.11): an npm package packed
with npm's own packager, a lockfile's pins read as npm spells them, a
registry read layout of tarballs and packuments, and npm's registry
protocol served from that layout, so a consumer's `npm install` reads the
family's packages from what timber rendered under the policy, with
every family package they require, and no lockfile written by hand (46,
49, 84 to 87, 99, 114, 115, 137, 140).

## Requirements

### Requirement: An npm output packs with npm's own packager

Given an output, a build identity and a version, the npm projection SHALL
pack the package whose `package.json` is the shallowest the output's
files hold, from a copy of the files the build left under that
directory, with the version set by `npm pkg set version=<version>` and
the tarball made by `npm pack` with no script of the package run (C.11,
15). The build's own files SHALL be left as they were, and the
projection SHALL answer that it cannot promise the same bytes again (87).

#### Scenario: A package packed at a version
- **WHEN** the npm projection packs an output whose files are a package `@family/widget` at the version `1.4.0`
- **THEN** the bytes are the tarball npm made, whose `package/package.json` names `@family/widget` at `1.4.0`, the metadata names `npm`, `@family/widget` and `1.4.0`, and the output's own `package.json` is unchanged

#### Scenario: No script of the package runs
- **WHEN** the package's `package.json` declares `prepack` and `prepare` scripts and is packed
- **THEN** neither script ran, and the tarball holds only files the build left

#### Scenario: An output with no package
- **WHEN** the npm projection packs an output none of whose files is a `package.json`
- **THEN** the pack is refused naming the output and saying it holds no `package.json`, and nothing runs

#### Scenario: npm refuses the version
- **WHEN** npm refuses to set or pack the version given
- **THEN** the pack is refused carrying npm's own words verbatim (59)

#### Scenario: npm refuses and writes nothing on its standard error
- **WHEN** npm exits other than 0 with its standard error blank
- **THEN** the pack is refused carrying what npm wrote on its standard output, and, where that is blank too, the command run and its exit, saying that npm gave no reason

#### Scenario: npm ended by a signal
- **WHEN** a signal ends npm before it exits
- **THEN** the pack is unreadable naming the command run and the signal, and no refusal is told

#### Scenario: npm not on the host
- **WHEN** the npm projection packs where no `npm` can be run
- **THEN** the pack is unreadable naming `npm` with the system's own words

#### Scenario: No cache entries
- **WHEN** the npm projection is asked to pack an output with no version, or to render cache entries
- **THEN** each answer is absent naming cache entries, and nothing runs

### Requirement: npm answers what a lockfile pins and what a manifest asks for

pinned SHALL read the checkout's `npm-shrinkwrap.json` where it holds
one, else its `package-lock.json`, and SHALL answer every package the
lockfile's `packages` pins, by the package's own name and its version as
the lockfile spells them, each once; a linked entry and the root entry
SHALL be passed over (137).

#### Scenario: A lockfile's pins
- **WHEN** a checkout's `package-lock.json` pins `@family/widget` at `1.4.0` twice under two paths, `left-pad` at `1.3.0`, and an alias `w` of `@family/widget` at `1.2.0`
- **THEN** pinned answers `@family/widget` at `1.4.0`, `left-pad` at `1.3.0` and `@family/widget` at `1.2.0`, each once

#### Scenario: A first install's ranges
- **WHEN** a checkout with no lockfile has a `.npmrc` sending `@family` to `http://127.0.0.1:7420/agentplot/consumer/npm/`, and a `package.json` declaring `@family/widget` at `^1.2.0`, `@family/tool` at `latest` in `devDependencies`, `@family/local` at `file:../local` and `react` at `^18.0.0`
- **THEN** pinned answers the ranges `@family/widget` `^1.2.0` and `@family/tool` `*`, and nothing of `@family/local` or `react`

#### Scenario: A name the lockfile already pins
- **WHEN** a checkout's lockfile pins `@family/widget` at `1.4.0` and its `package.json` declares it at `^1.2.0` and `@family/base` at `^2.0.0`
- **THEN** pinned answers the pin `@family/widget` at `1.4.0` and the range `@family/base` `^2.0.0`, and no range of `@family/widget`

#### Scenario: No family without the `.npmrc` line
- **WHEN** a checkout with no lockfile declares `@family/widget` at `^1.2.0` and its `.npmrc` sends no scope to the host's serving process
- **THEN** pinned is absent naming the lockfile

#### Scenario: No lockfile
- **WHEN** a checkout holds no `npm-shrinkwrap.json`, no `package-lock.json` and no `package.json`
- **THEN** pinned is absent naming the lockfile, never an empty list

#### Scenario: A lockfile npm 6 wrote
- **WHEN** a checkout's `package-lock.json` is of `lockfileVersion` 1
- **THEN** pinned is unreadable naming the file and its lockfile version

### Requirement: npm answers what a held package requires of the family

Given a held version's artifact, requires SHALL read the `package.json`
inside its tarball, read through the projection's store by the digest
the artifact names and checked against it, and SHALL answer each family
package of its `dependencies`, `optionalDependencies` and the
`peerDependencies` npm installs, with its range as written, passing over
a name its `bundleDependencies` lists and a spec that is no range, as
pinned does (140).

#### Scenario: What a held package requires
- **WHEN** requires is asked of `@family/widget` `1.4.0`, whose `package.json` has `dependencies` `@family/base` `^2.1.0` and `left-pad` `^1.3.0`, `peerDependencies` `@family/ui` `^3.0.0`, an optional peer `@family/theme`, and `devDependencies` `@family/test-kit`
- **THEN** it answers `@family/base` `^2.1.0` and `@family/ui` `^3.0.0`, and nothing else

#### Scenario: npm's own range rules
- **WHEN** requires is asked whether `2.3.0`, `3.0.0` and `2.4.0-rc.1` are within `^2.1.0`, and which of `2.10.0` and `2.9.0` is newer
- **THEN** `2.3.0` is within it, `3.0.0` and `2.4.0-rc.1` are not, and `2.10.0` is newer

#### Scenario: A tarball the store does not hold
- **WHEN** requires is asked of an artifact whose tarball the store answers absent
- **THEN** the answer is unreadable naming the artifact

### Requirement: npm renders a registry read layout

Given artifacts, the npm projection SHALL render at the layout's place
each artifact's tarball, read from the store by its digest, and one
packument per package name listing exactly the versions given, each
with the `package.json` its tarball holds, its tarball's path in the
layout, its `integrity` and its `shasum`, and a `latest` tag naming the
highest version given by npm's own version order (85, 23).

#### Scenario: Two versions of one package
- **WHEN** the npm projection renders `@family/widget` at `1.2.0` and `1.4.0`
- **THEN** the layout holds both tarballs with the bytes the store holds, and one packument naming both versions, each with its tarball's integrity, and `latest` naming `1.4.0`

#### Scenario: A version that left
- **WHEN** a layout holding `1.2.0` and `1.4.0` is rendered again given only `1.4.0`
- **THEN** the packument names only `1.4.0`, and the tarball of `1.2.0` is not in the layout

#### Scenario: A refused version is not listed
- **WHEN** a lockfile pins `@family/widget` at `1.2.0` and `1.4.0`, the policy refuses `1.2.0`, and the layout is rendered given `1.4.0` alone
- **THEN** the packument names only `1.4.0`, and a request for the tarball of `1.2.0` is answered `403` naming `1.2.0` and the claim found wanting

#### Scenario: A tarball the store does not hold
- **WHEN** the store answers absent or unreadable for an artifact's bytes
- **THEN** the render answers that, naming the artifact, and the layout is as it was

### Requirement: npm's registry protocol served from the layout

The npm projection SHALL answer npm's own requests of a served layout: a
package's packument, asked by its name, scoped names escaped as npm
escapes them, with every tarball's address made absolute under the base
it is served at; and a tarball, by the path its packument names, with
its bytes (86, 46). A packument SHALL be answered from the layout alone.
A tarball of a version the layout lacks SHALL be asked of the core once,
and answered from the layout after (115, 50).

#### Scenario: A scoped packument
- **WHEN** npm asks a served layout holding `@family/widget` at `1.4.0` for `@family%2fwidget`, served at `http://127.0.0.1:7420/agentplot/consumer/npm`
- **THEN** the answer is `200` with the packument, whose `1.4.0` tarball is `http://127.0.0.1:7420/agentplot/consumer/npm/@family/widget/-/widget-1.4.0.tgz`

#### Scenario: A tarball held
- **WHEN** npm asks for the tarball of a version the layout holds
- **THEN** the answer is `200` with the tarball's bytes, and the core was asked for nothing

#### Scenario: A tarball the layout lacks and the policy admits
- **WHEN** npm asks for the tarball of `1.3.0`, which the layout lacks, and the core renders it into the layout
- **THEN** the core was asked once for `@family/widget` at `1.3.0`, and the answer is `200` with its bytes

#### Scenario: A tarball the policy refuses
- **WHEN** npm asks for the tarball of a version the layout lacks and the core answers it refused, acceptance wanting
- **THEN** the answer is `403` with an `error` naming the version and acceptance as the claim found wanting, and npm's install fails printing those words

#### Scenario: A package no layout holds
- **WHEN** npm asks for the packument of a name the layout holds no version of
- **THEN** the answer is `404` with an `error` naming the package, saying the layout holds no version of it and that `timber sync` holds a name `package.json` declares, and the core was asked for nothing

### Requirement: A lockfile npm writes names no host
A family package installed from a served layout SHALL be recorded in the
consumer's `package-lock.json` at the core's one name and port with the
consuming repository's owner and name in the path, the same on every
host and in every checkout of the repository (49, 114, core.18).

#### Scenario: npm install on two hosts
- **WHEN** one consuming repository's checkouts on two hosts, at different paths under different homes, each sync and run `npm install` for `@family/widget` at `1.4.0`
- **THEN** both lockfiles record `resolved` as `http://127.0.0.1:7420/<owner>/<name>/npm/@family/widget/-/widget-1.4.0.tgz` with the same integrity, and neither names a home, a checkout or a store

#### Scenario: A first install with no lockfile
- **WHEN** a consumer with no lockfile, whose `package.json` declares `@family/widget` at `^1.2.0` and whose `.npmrc` names the served address for `@family`, runs `timber sync` and `npm install`, the store holding `@family/widget` `1.2.0`, `1.3.0` and `1.5.0`, of which the policy refuses `1.5.0`, and `1.3.0` requiring `@family/base` at `^2.0.0`
- **THEN** the install succeeds, the lockfile npm writes pins `@family/widget` at `1.3.0` and `@family/base` at the newest admitted `2.x` at the served address, `timber sync` printed `1.5.0` refused naming the claim found wanting, and no other registry was asked for any `@family` package

#### Scenario: Installed only from the layout
- **WHEN** a consumer whose `.npmrc` names the served address for the `@family` scope runs `npm install` with a version the store does not name in its lockfile
- **THEN** the install fails naming that version as absent, and no other registry was asked for any `@family` package

### Requirement: An npm artifact is the tarball npm wrote

The artifact's bytes SHALL be the tarball as `npm pack` wrote it, and
its metadata SHALL name the ecosystem `npm`, the package's `name` as its
`package.json` gives it, and the version (4, 84).

#### Scenario: A package named otherwise than its directory

- **WHEN** the npm projection packs an output whose `package.json`, under the directory `widget/`, names `@family/widget-core`, at the version `2.0.0`
- **THEN** the bytes are the tarball `npm pack` wrote, and the metadata names `npm`, `@family/widget-core` and `2.0.0`

### Requirement: npm answers the ranges of family packages no lockfile pins

Beside the lockfile's pins, for each family package the checkout's root
`package.json` or a workspace's declares in `dependencies`,
`devDependencies`, `optionalDependencies` or the `peerDependencies` npm
installs, and the lockfile pins at no version, pinned SHALL answer the
name and its range as the manifest spells it, an alias by its target's
name and range, and `latest` as `*`; a path, git, URL or other tag spec
SHALL be passed over (137).

#### Scenario: A dev dependency, an alias and latest

- **WHEN** a checkout with no lockfile, whose `.npmrc` sends `@family` to the host's serving process, declares `@family/widget` at `^1.2.0` in `devDependencies`, `w` as `npm:@family/base@^2.0.0`, and `@family/tool` at `latest`
- **THEN** pinned answers `@family/widget` `^1.2.0`, `@family/base` `^2.0.0` and `@family/tool` `*`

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

### Requirement: A checkout npm's pinned cannot read

A checkout holding no lockfile and no family range SHALL be absent
naming the lockfile; a lockfile of version 1, or a lockfile or manifest
that does not parse, SHALL be unreadable naming the file and what could
not be read (137, 58).

#### Scenario: A manifest that does not parse

- **WHEN** a checkout with no lockfile holds a `package.json` that is not JSON
- **THEN** pinned is unreadable naming `package.json` and what could not be read

### Requirement: npm's own rules answer a range and an order

The npm projection SHALL answer a version within a range, and the newer
of two versions, by npm's own rules, a prerelease within a range only
where npm takes it there (23).

#### Scenario: A prerelease npm takes within a range

- **WHEN** the projection is asked whether `2.4.0-rc.2` is within `^2.4.0-rc.1`
- **THEN** it is within it, as npm takes it

### Requirement: A tarball requires cannot read

A tarball the store does not hold, or one with no `package.json`, SHALL
make requires unreadable naming the artifact (58).

#### Scenario: A tarball with no package.json

- **WHEN** requires is asked of an artifact whose tarball holds no `package.json`
- **THEN** the answer is unreadable naming the artifact

### Requirement: A version not given leaves the layout, and its refusal reaches npm at the tarball

A version not given SHALL not be in the layout after the render (47), so
a version the policy refused is never listed in a packument, whose
listing carries no words for it; its refusal SHALL reach npm in the
response to the tarball's request (99).

#### Scenario: A version between two left out

- **WHEN** a layout holding `1.2.0`, `1.3.0` and `1.4.0` is rendered again given `1.2.0` and `1.4.0`
- **THEN** no packument names `1.3.0`, and its tarball is not in the layout

### Requirement: Every answer that is not the bytes is an error npm prints

Every answer to npm's own requests of a served layout that is not the
bytes asked for SHALL be a JSON object whose `error` names what was not answered, so npm
prints it: `404` for an absent package or version, `403` for a refused
version, naming the version and the claim found wanting, and `502` for
an unreadable one, carrying the source's own words verbatim (99, 58,
59).

#### Scenario: A tarball the store cannot read

- **WHEN** npm asks for the tarball of a version the layout lacks, and the core answers it unreadable with the store's words `connection refused`
- **THEN** the answer is `502` with an `error` carrying `connection refused` verbatim

### Requirement: An npm layout is the same for the same artifacts, and names no host

Rendering the same artifacts again SHALL give the same layout, which
SHALL name no host, no store and no place on disk (49).

#### Scenario: One render at two places

- **WHEN** the npm projection renders the same two versions of `@family/widget` at two places
- **THEN** both layouts hold the same files with the same bytes, and no file names a host, a store or either place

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
