# Spec Delta

## ADDED Requirements

### Requirement: A version that a bump took is read in the store its commit names

timber SHALL read a version that a bump took in the registry and root
that the commit names, for the repository it names, with the credential
the host holds for that registry. It SHALL resolve the version's name
there, take only the digest the commit names, and write nothing.

#### Scenario: Another repository of the same registry

- **WHEN** a commit of `acme/site` took `lint:lint-v0.2.0` of `acme/tools` at digest `D` from `registry.example.com/acme`
- **THEN** `D` is read from the repository `acme/acme/tools/lint` of `registry.example.com`, and nothing is written there

#### Scenario: A name that moved

- **WHEN** the store holds `lint:lint-v0.2.0` at a digest other than `D`
- **THEN** the version is answered unreadable naming both digests

### Requirement: A version's previous index is read where the version was

A store that read an index SHALL read the index it names as the previous
one from the same place, with no name asked for it.

#### Scenario: Walking back through a registry

- **WHEN** `lint:lint-v0.4.0`'s index names the previous index `P`, and `P` is read next
- **THEN** `P` is asked first of the repository that `lint:lint-v0.4.0` was read in
