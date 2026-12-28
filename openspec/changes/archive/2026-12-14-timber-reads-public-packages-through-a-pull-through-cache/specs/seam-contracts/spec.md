## MODIFIED Requirements

### Requirement: One interface per seam
Each seam of Part B SHALL be exactly one interface holding that seam's
operations and no other: the store (66 to 72, 138, 145), the build (74,
75, 139), the landing (77, 78), the signer (79, 80,
`a-listed-signer-that-cannot-be-read-is-unreadable`), the policy (82,
131, 136, 145, `the-policy-seam-answers-the-repositorys-declarations`),
a projection (84 to 86, 137, 140), a target (88 to 91) and the drive store
(120, 121). A profile implements one interface and nothing of the core
(core.2).

#### Scenario: Each seam's operations
- **WHEN** a reader lists the operations of each seam's interface
- **THEN** the store has put-bytes, put-artifact, attach, claims-of, name, resolve, read, versions, cache-entries and remove-cache-entry; the build has ensure, report and left; the landing has landed and verdicts-of; the signer has sign, verify and reads; the policy has policy-for, channels, installations, cache-kept and declarations; a projection has pack, render, serve, pinned, requires, satisfying and fetch; a target has desired, current, apply and report; the drive store has append and chain; and no interface has any other

#### Scenario: The seams name no tool
- **WHEN** the seams' code is searched for the names core.1 rules out
- **THEN** none appears, and the code imports nothing of any profile

## ADDED Requirements

### Requirement: A projection fetches one version from an upstream

A projection SHALL answer fetch, given an upstream's address and a pin,
with that one version's bytes as the upstream served them, the address
they were read from, the checksum the upstream gives for them and their
metadata; absent where the upstream holds no such name or version; and
unreadable with the upstream's own words otherwise (84, 58, 59).

#### Scenario: A version fetched

- **WHEN** fetch is given an upstream that serves `left-pad` 1.3.0 and the pin `left-pad` 1.3.0
- **THEN** the answer carries the bytes served, the address read, the upstream's checksum, and metadata naming the ecosystem, `left-pad` and 1.3.0

#### Scenario: A version the upstream does not hold

- **WHEN** fetch is given a pin whose version the upstream's listing does not name
- **THEN** the answer is absent naming the name, the version and the upstream, never refused

#### Scenario: A projection that fetches nothing

- **WHEN** the file, image or moon cache projection is asked to fetch
- **THEN** the answer is absent naming fetching, and nothing is reached

### Requirement: A fetch is a kind of claim

The claim kinds SHALL include `fetch`: a claim about a kept artifact's
digest, naming no revision and no build identity, whose body names the
ecosystem, the name and the version, the upstream as the host binds it,
the address the bytes were read from, the upstream's checksum and the
moment of the fetch. It SHALL take timber's own predicate type, since
the public catalogue carries none for it
(`timber-signs-under-the-public-catalogue-of-claim-kinds`).

#### Scenario: A fetch claim written and read back

- **WHEN** a fetch claim about an artifact, naming `npm`, `left-pad`, 1.3.0, the upstream `https://registry.npmjs.org`, the tarball's address, its integrity and a moment, is signed and read back from its envelope
- **THEN** it is a claim of the kind `fetch` about that artifact, of the type `https://agentplot.github.io/timber/claim/fetch/v1`, naming no revision and no build identity, and its body is as made

### Requirement: A public package's store name is spelled once

The store name of a kept public package SHALL be spelled
`upstream/<ecosystem>/<name>@<version>` by one function of the seams,
and read back into its ecosystem, name and version by its one inverse,
which every writer and reader of the name uses (138). It SHALL never be
the name of an owner's artifact, a version, a channel or a cache entry.

#### Scenario: An upstream name read back

- **WHEN** the store name of ecosystem `npm`, name `@types/node` and version `20.1.0` is spelled and read back
- **THEN** it is `upstream/npm/@types/node@20.1.0`, and reading it back answers that ecosystem, name and version

#### Scenario: A name of another space

- **WHEN** `artifact/npm/left-pad@1.3.0` is read back as an upstream name, and `upstream/npm/left-pad@1.3.0` as an artifact's store name
- **THEN** each answers none

### Requirement: The policy answers the policy for upstream packages

The policy's policy-for SHALL answer, for upstream packages, the claims
a public package requires in order, each asked of its artifact, marked
whether it is the given, and carrying the file's signers with what each
may claim, in the same machine-readable form as a layout's (C.10).

#### Scenario: An upstream policy written and read back

- **WHEN** a policy for upstream packages, marked as given and requiring a fetch by `ci`, is written in its machine-readable form and read back
- **THEN** it is the same policy, still marked as given, requiring that fetch asked of the package's artifact, with the same signers
