# Spec Delta

## MODIFIED Requirements

### Requirement: Each kind of claim reads under the type that stays

A claim SHALL read as a provenance under
`https://slsa.dev/provenance/v1`, a rebuild under
`https://slsa.dev/verification_summary/v1`, a test under
`https://in-toto.io/attestation/test-result/v0.1`, a link under
`https://in-toto.io/attestation/link/v0.3`, and every other kind but
acceptance under `https://timber.dev/claim/<kind>/v1`, or `/v2` with its
repository named
(`every-claim-takes-the-catalogued-kind-for-what-it-says`).

#### Scenario: A catalogued kind and one of timber's own

- **WHEN** a statement under `https://slsa.dev/provenance/v1` and one under `https://timber.dev/claim/promotion/v1` are read
- **THEN** the first is a provenance and the second a promotion

#### Scenario: A type that timber never signs

- **WHEN** a statement names `https://timber.dev/claim/provenance/v1` or `https://timber.dev/claim/acceptance/v1`
- **THEN** it reads as no claim of timber's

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
- **THEN** it is a claim of the kind `fetch` about that artifact, of the type `https://timber.dev/claim/fetch/v2`, naming no revision and no build identity, and its body is as made

## ADDED Requirements

### Requirement: The binding answers the repository's address

The binding the core is handed SHALL answer the address of the repository of
its checkout, or that it has none, read once from the landing's remote as
the drive store's repository is. A configuration that can't be read SHALL be
unreadable, and never no address.

#### Scenario: A detached checkout

- **WHEN** a job's checkout is at a commit with no branch, and its one remote is `https://github.com/acme/shop.git`
- **THEN** the binding answers `https://github.com/acme/shop`

#### Scenario: Two remotes

- **WHEN** a checkout has the remotes `origin` and `fork`, and `[landing]` names `fork`
- **THEN** the binding answers the address of `fork`

### Requirement: The drive store answers what it took before the names

The drive store SHALL answer, for a repository, each address that a link or
a move which it holds names, with the root that holds it; for each kind that
it holds, the claims that it took before the first of that kind that names
its repository or says that it has none; and the versions whose publish, or
a move to which, it took so. The order SHALL be the one that it recorded
them in.

#### Scenario: A store with claims of both sorts

- **WHEN** the store took two publishes whose links name no repository, then one that names `https://github.com/acme/shop`, then one that names none
- **THEN** it answers that address and the first two versions, and not the last

#### Scenario: A store with none that names one

- **WHEN** no move that the store holds names a repository
- **THEN** it answers every move that it holds, and no address

#### Scenario: Another repository of the drive

- **WHEN** it is asked for `acme/site`, and the drive holds records of `acme/shop` too
- **THEN** it answers from the records of `acme/site` alone
