# Design

## Context

See proposal.md, Why. The checks' and the verify groups failed on the
bolt `timber-publishes-to-the-registry-sign-in-names` before main was
taken into it, since the gate runs no test.

## Decisions

### 1. The drive store is asked for the record alone

The scenario counts every drive store call after the publish. Each one
must be `Published`, the read of the component's records. A count of
zero is not asked, since a check of a version with no record asks the
drive store too, and finds none.

### 2. The claim is hidden where the record says

The second check of `Each artifact by its making` replaces both the
bound store and the opener with one `Hiding` store, through
`timber_fakes::OneStore`. The check reads the version wherever its
record names, and finds no claim of the notes' provenance there.

### 3. S5 reads the index by digest first

The verify group's S5 asserts that verify's first store call reads the
index that the record names, and that no store call resolves a name.
