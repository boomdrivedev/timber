# Spec Delta

## MODIFIED Requirements

### Requirement: An index names its mark, the version before it and its causes

A new version's index SHALL name, in annotations under `dev.timber.`: its
component's mark as `mark`; the digest of the index of the component's
last version, where there is one, as `previous`; and its causes as
`causes`, a JSON list of objects, each with `version` and `path`, the path
a list of marks. An index with none of these SHALL carry none of the
annotations. The names of before SHALL read as made.

#### Scenario: The annotations read back

- **WHEN** an index naming a mark, a previous index and two causes is put in a layout and in a registry, and read from each
- **THEN** both hold it at one digest, and each read answers the same mark, previous index and causes

#### Scenario: An index put before this

- **WHEN** an index with none of the four annotations is read and put as a copy
- **THEN** its digest is the one it had

#### Scenario: A mark or a list that is not one

- **WHEN** an index's `causes` is no JSON list of that form, or a mark in it is not 32 lowercase hexadecimal digits
- **THEN** the index is unreadable naming the annotation

#### Scenario: Causes under the names of before

- **WHEN** an index that a published timber put names its mark, its previous index and its causes under `io.github.agentplot.timber.`
- **THEN** read answers each, and a later version's index names that index as its `dev.timber.previous`

### Requirement: A private repository's version says which marks are private

The index of a private repository's version SHALL name, as
`dev.timber.private`, each mark in its paths that is a private
repository's, its component's own among them. The index of a public
repository's version SHALL hold no such annotation.

#### Scenario: A private version of a public cause

- **WHEN** a private repository's `app` takes a public `tool`'s version
- **THEN** `app`'s index names `app`'s mark as private and not `tool`'s
