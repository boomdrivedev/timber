# Spec Delta

## MODIFIED Requirements

### Requirement: A root left is bound with the host's store and drive store

Asked for a root the repository left, a binding to a registry SHALL
bind a registry store for it under the same registry and root, reading
past a mark naming the repository that it was left for, and the drive
store of the drive's store for the root left's repository, whose chains
are its own apart from the bound root's (61, 62). That store SHALL read
the root's cache entries and signed results too.

#### Scenario: A root left with the store ledger

- **WHEN** a host binds the root left `acme/app` while bound to `acme/site`
- **THEN** its store reads `<root>/acme/app`, and its drive store reads the chains of `acme/app` in the drive's store, leaving `acme/site`'s as they were

#### Scenario: A root left with the git ref ledger

- **WHEN** a host whose file names no `[ledger]` binds the root left `acme/app`
- **THEN** its drive store reads the chains of `acme/app` in the drive's store, and no ref under `refs/timber/ledger/` of the repository is read

#### Scenario: The signed results of a root left

- **WHEN** a repository was `acme/old`, then `acme/app`, and is `acme/site`, and a host binds each root left for the one after it
- **THEN** each store reads the files and the signed results that a push wrote under its root, past the mark there
