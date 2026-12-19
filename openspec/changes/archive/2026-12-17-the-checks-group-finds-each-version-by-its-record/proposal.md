# Proposal

## Why

`timber-publishes-where-sign-in-names-and-records-the-registry` made each
check find a version by its record before it reads anything of it
(`move-checks`, `version-stores`). The checks' group of the conformance
suite was not run again, and two of its scenarios still describe the
check before records:

- `Judged by the claims, the landing and the policy alone` says no seam
  but the landing, the policy, the store and the signer is asked. The
  check now asks the drive store for the version's record.
- `Each artifact by its making` hides the notes' claims in the bound
  store. The check now reads the claims in the store that the record
  names, so the hidden claims were still read.

The verify group's S5 asserted that verify resolves the version's name
first. With a record, verify reads the index that the record names and
resolves no name (`move-checks`). S5's spec says nothing of the resolve,
so only its test changes.

Clause 29 holds: the record says where the version is, and the check
asks nothing else whether to accept it.

Sources: `a-published-version-stays-where-it-was-published`,
`every-act-resolves-a-name-to-a-digest-first`.

## What Changes

- **Judged by the claims, the landing and the policy alone.** The fake
  drive store is asked for the version's record alone.
- **Each artifact by its making.** The second check reads a store that
  the version's record names, which answers no claim of the notes'
  provenance.
- **The tests.** `crates/timber-conformance/src/core/check.rs` and
  `crates/timber-conformance/src/core/verify.rs` assert the record-first
  reading.

## Capabilities

### Modified Capabilities

- `conformance-suite`: the checks' group asks the drive store for the
  version's record, and hides a claim in the store that the record
  names.

## Out of scope

- Any change to what the check judges or to clause 29.
