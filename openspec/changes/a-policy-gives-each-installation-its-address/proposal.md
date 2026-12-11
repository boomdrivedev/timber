# Proposal

## Why

Operation draws each repository's channels from timber's store, and a
channel's drawer names each installation that runs a version without
being able to link to it: nothing in timber's store holds where an
installation answers. The accepted decision
`an-installations-address-is-declared-in-its-policy` settles where that
comes from: the repository's policy may give each installation one https
address, and timber's `Declared` event records it with the installation.
timber reads the policy file and writes `Declared`, so this half is
timber's.

Source: `an-installations-address-is-declared-in-its-policy@4b99c06f0cbd`,
on the term `installation@f721298b59c3`.

## What Changes

- **An installation may name its address.** The policy file profile reads
  `address` on an installation's table: one https URL where the
  installation answers, such as
  `address = "https://staging.acme.example"`. The profile carries it as
  written.
- **An address outside its form is unreadable.** An `address` that is no
  text, that does not start `https://`, that holds a space, that names no
  host, that holds a user or a password, or that does not parse as a URL
  makes the channels and the installations unreadable, naming the
  installation's table and `address`. A user or a password in an address
  would be a credential in the repository (`no-credential-in-the-repository`).
- **An installation that writes no `address` has none.** A file written
  before `address` stays readable, and its installations answer with no
  address.
- **The policy seam carries the address.** The installations answer
  carries each installation's address, or none, in its machine-readable
  form as `address`. The policy carries it and acts on none of it: no
  apply, publish or check reads it.
- **`Declared` records each installation's address.** Version 1's
  `Declared` event takes an optional `address` on each installation, text
  that starts `https://`, left out where the policy gives none, so an
  event written before reads as written. The keeper records it with the
  policy and reads it back, and a policy that differs from the
  repository's newest only in an installation's address is a policy of
  its own, recorded again.
- **The site** says what `address` names, its form, and that `Declared`
  carries it.
- **Boom** takes a decision for how timber reads an address.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy-file`: an installation's words take `address`, read as one
  https URL and carried as written; an `address` outside its form is
  unreadable; an installation that writes none has none.
- `seam-contracts`: the policy's installations carry each one's address,
  written and read back as `address`; the keeper records each
  installation's address with the policy, and a moved address is a
  policy of its own.
- `drive-store`: the `Declared` event holds each installation's address,
  left out where it has none, an address there being text that starts
  `https://`.
- `conformance-suite`: the policy's group declares an installation with
  an address and one without; the keeper's group records a policy with an
  address and holds a moved address as a policy of its own.

## Impact

- `crates/timber-seams/src/policy.rs`: the address's type, and
  `DeclaredInstallation` carries it; `crates/timber-seams/src/ledger.rs`:
  `PolicyInstallation` carries it, and `DeclaredPolicy::of` copies it.
- `crates/timber/src/profiles/policy/file/`: `address` read, and refused
  outside its form, with cases in `wrong/`; the crate takes `url`, which
  its graph already locks at 2.5.8.
- `schema/v1/Declared.schema.json` and the generated Rust under
  `crates/timber/src/profiles/ledger/drive/events/`; the keeper's write
  and read of `Declared` in `crates/timber/src/profiles/ledger/drive/keeper.rs`.
- Every maker of `DeclaredInstallation` and `PolicyInstallation` in
  `timber`, `timber-core`'s tests, `timber-fakes` and
  `timber-conformance`.
- `crates/timber-conformance/`: the policy's group and the keeper's
  group; `crates/timber/tests/end_to_end/policy_file.rs` writes the
  address for the policy file's rig.
- `site/src/content/docs/guides/integrations/targets.mdx` and
  `ledgers.mdx`.
- boomdrive-cloud: its pin of timber's version 1 takes the new
  `Declared.schema.json` before its store's check takes an event that
  carries an address.

## Out of scope

- The channel's drawer that links each installation that runs a version
  to its address, and the cloud's pin of timber's version 1 with
  `address`: boomdrive-cloud's change for
  `operation-draws-each-repositorys-channels-from-timbers-store`, which
  reads the address from the repository's newest `Declared` event.
- An address that a target's roster answers for an installation it
  holds: no target of timber answers a roster yet, and clause 126 waits
  in the suite's register for the pull profile's roster in phase 2.
- timber's own surfaces, `timber status`, the served page and the herdr
  plugin, show no address: each reads the policy from the landed
  revision, and a change of its own adds the address to what they draw.
- A check that two installations name two addresses: two installations
  may answer at one address, and the profile compares none.
