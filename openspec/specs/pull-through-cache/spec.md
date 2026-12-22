# pull-through-cache Specification

## Purpose
Reads a public package through the host's pull-through cache: a pin or
a served miss that names no package of the owner's is read from the
package the registry keeps for it, or fetched once from the upstream the
host binds, checked, kept and claimed beside its digest
(`timber-reads-public-packages-through-a-pull-through-cache`).

## Requirements

### Requirement: The owner's package is read before the pull-through cache

A pin, or a version a served layout lacks, SHALL be read from the
owner's name `artifact/<ecosystem>/<name>@<version>` wherever the
registry holds it, and the pull-through cache SHALL be asked nothing
of it. Only where the registry holds no such name SHALL the pin be read
through the pull-through cache (138, 51).

#### Scenario: An owner's package of a public name

- **WHEN** the registry holds `artifact/npm/left-pad@1.3.0`, the host binds an npm upstream, and a lockfile pinning `left-pad` 1.3.0 is synced
- **THEN** the pin is judged as the owner's package through its index, the upstream name `upstream/npm/left-pad@1.3.0` is not resolved, and the upstream is asked nothing

### Requirement: A kept package is read from its upstream name

A pin the owner's names do not hold SHALL be resolved through its
upstream name, `upstream/<ecosystem>/<name>@<version>`, to the kept
artifact, and the upstream SHALL be asked nothing of it, whether or not
the host binds one for the ecosystem. A name that resolves to anything
but an artifact of that ecosystem, name and version SHALL be unreadable
naming the name and the digest.

#### Scenario: A package kept by an earlier sync

- **WHEN** a checkout whose lockfile pins `left-pad` 1.3.0 is synced twice, on a host that binds an npm upstream
- **THEN** the first sync fetches it from the upstream once, and the second reads it through `upstream/npm/left-pad@1.3.0` and asks the upstream nothing

#### Scenario: A package another host kept

- **WHEN** a host that binds no npm upstream syncs a lockfile pinning `left-pad` 1.3.0, which another host kept in the same registry
- **THEN** the pin is read through its upstream name and judged, and no upstream is asked

#### Scenario: An upstream name at something that is no such artifact

- **WHEN** `upstream/npm/left-pad@1.3.0` resolves to a digest holding an index, or an artifact of another name
- **THEN** the pin is answered unreadable naming the name and the digest, and nothing is fetched or rendered from it

### Requirement: A package the registry lacks is fetched from the host's upstream

A pin neither the owner's names nor the upstream names hold SHALL be
fetched once, through its ecosystem's projection, from the upstream the
host's `[cache.<ecosystem>]` names, by its name and its version alone. A
host that binds no upstream for the ecosystem SHALL fetch nothing, and
the pin SHALL be answered absent as "A pin the store does not name is
absent" says (51).

#### Scenario: A first fetch

- **WHEN** a host whose bindings name `[cache.npm]` with an upstream syncs a lockfile pinning `left-pad` 1.3.0, which the registry holds under neither name
- **THEN** the projection was asked to fetch `left-pad` 1.3.0 from that upstream once, and nothing else of the upstream

#### Scenario: No upstream bound

- **WHEN** a host whose bindings name no `[cache.npm]` syncs the same lockfile
- **THEN** `left-pad` 1.3.0 is answered absent naming its name, no upstream is asked, and the sync answers no refusal

### Requirement: A fetch keeps only bytes that match the upstream's checksum

The bytes a fetch reads SHALL be checked against the checksum the
upstream gives for that version before anything is kept, and bytes of
another checksum SHALL be unreadable naming the upstream, the package,
the checksum given and the one read, with nothing kept or named (2,
4).

#### Scenario: Bytes the upstream's checksum does not match

- **WHEN** an upstream's listing gives one checksum for `left-pad` 1.3.0 and serves bytes of another
- **THEN** the pin is answered unreadable naming the upstream, `left-pad` 1.3.0 and both checksums, and the registry holds no new bytes, artifact or name

### Requirement: A kept package is one artifact of the upstream's bytes

A fetch SHALL keep the version's bytes as the upstream served them, as
one artifact whose metadata names the ecosystem, the name and the
version, and SHALL make its upstream name from nothing at that
artifact's digest. No index SHALL be made for it, since a public package
has no revision and no landing (1, 2, 4).

#### Scenario: What a fetch keeps

- **WHEN** `left-pad` 1.3.0 is fetched from an npm upstream
- **THEN** the registry holds the tarball's bytes under their own digest, one artifact naming `npm`, `left-pad` and `1.3.0` with those bytes as its one layer, and `upstream/npm/left-pad@1.3.0` at that artifact, and no index names it

### Requirement: A fetch claim is attached before the upstream name is made

A fetch SHALL attach a claim of the kind `fetch` about the kept
artifact's digest, signed by the host's own signer, before it makes the
upstream name, so no reader finds a kept package without its claim. A
claim that cannot be signed or attached SHALL leave no name made, and
the pin SHALL be unreadable with the signer's or the registry's words.

#### Scenario: The claim beside the kept package

- **WHEN** a host whose `[signing]` names `box` fetches `left-pad` 1.3.0 from `https://registry.npmjs.org`
- **THEN** the artifact carries a `fetch` claim by `box` naming that upstream, the address the tarball was read from, the upstream's checksum and the moment of the fetch, and the claim was attached before the name was made

#### Scenario: A claim the registry does not take

- **WHEN** the registry answers the attach of a fetch claim unreadable
- **THEN** the pin is answered unreadable with the registry's words, and `upstream/npm/left-pad@1.3.0` is not made

### Requirement: A fetch is signed by the signer `[signing]` names

A fetch SHALL sign its claim with the signer the host's `[signing]`
names, and on a host whose file names no `[signing]` SHALL fetch nothing:
each pin it would fetch SHALL be unreadable naming `[signing]`, saying a
kept package carries the host's claim, and no given host key SHALL be
read or made for it (118, C.8).

#### Scenario: An upstream bound and no signer

- **WHEN** a host whose bindings name `[cache.npm]` and no `[signing]` syncs a lockfile pinning `left-pad` 1.3.0, which the registry does not hold
- **THEN** the pin is answered unreadable naming `[signing]`, the upstream is asked nothing, and no key is made

### Requirement: An upstream that holds no such version answers absent

A fetch whose upstream holds no such name, or no such version of it,
SHALL answer the pin absent, naming the name, the version and the
upstream, and SHALL keep nothing; the absence SHALL not count against
the sync (51, 58).

#### Scenario: A version the upstream never had

- **WHEN** a lockfile pins `left-pad` 9.9.9 and the upstream's listing of `left-pad` names no 9.9.9
- **THEN** the pin is answered absent naming `left-pad`, 9.9.9 and the upstream, nothing is kept, and the sync answers no refusal

### Requirement: An upstream that cannot be read answers unreadable

A fetch whose upstream cannot be reached, answers other than the
ecosystem's protocol gives, or serves what cannot be read SHALL answer
the pin unreadable, carrying the upstream's own words, and SHALL keep
nothing, so the layout holding the pin is left as it was (51, 58, 59).

#### Scenario: An upstream unreachable

- **WHEN** a checkout whose layout holds one version is synced and the npm upstream it must fetch a pin from refuses the connection
- **THEN** the pin is answered unreadable carrying the connection's words, nothing is kept, and the layout's files are unchanged

### Requirement: Two fetches of one package keep one

Where two fetches of one package race, the upstream name SHALL be made
once, from nothing, and the fetch whose make is refused SHALL read the
artifact the name is at and answer it, leaving its own unnamed, so every
reader reads one kept package (109).

#### Scenario: Two hosts fetch at once

- **WHEN** two hosts sharing a registry each fetch `left-pad` 1.3.0, and the second's make of its upstream name is refused naming the first's artifact
- **THEN** both answer the first's artifact, judged with its claims, and the name is at that artifact alone

### Requirement: A served miss reads through the pull-through cache as a pin does

A version a served layout's client asks for that the layout lacks SHALL
be read through the pull-through cache as a pin is, in the checkout that last named
the repository, and the answer SHALL be that one version held, refused,
absent or unreadable, the layout left as it was where it is not held
(115, 50).

#### Scenario: A public tarball missed through the process

- **WHEN** npm asks the host's serving process for the tarball of `left-pad` 1.3.0, which the served layout lacks and the registry holds under neither name, on a host that binds an npm upstream
- **THEN** the package is fetched once, kept and judged, and where its policy admits it the layout holds it and the response is its bytes

### Requirement: A public package is judged under the policy for upstream packages

A version read through the pull-through cache SHALL be judged under the consuming
repository's `[upstream]` line at the landed revision where its file
writes one, else the given for upstream packages, and never under its
`[layout]`, a publisher's or the layout's given. Its claims SHALL be
read from its artifact's digest alone (47, 113, C.10).

#### Scenario: A public package under the given

- **WHEN** a consumer with no `[upstream]`, on a host whose own signer is `box`, syncs a kept package carrying a fetch by `box`
- **THEN** the package is held under the given for upstream packages, and the answer and the record say so

#### Scenario: A public package fetched by a host the consumer does not read

- **WHEN** a consumer whose file names `ci` for fetch syncs a kept package whose one fetch claim is by `laptop`
- **THEN** the package is refused naming the fetch as the claim found wanting, checked against `ci`, and the layout does not hold it

#### Scenario: The owner's layout line does not judge a public package

- **WHEN** a consumer whose `[layout]` requires a promotion by `ci` and whose file writes no `[upstream]` syncs a kept package carrying a fetch by the host's own signer and no promotion
- **THEN** the package is held under the given for upstream packages, and no promotion was asked of it
