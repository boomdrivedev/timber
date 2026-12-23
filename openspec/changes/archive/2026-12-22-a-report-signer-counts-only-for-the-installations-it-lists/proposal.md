# Proposal

## Why

A policy lets a signer claim reports by the kind alone, so a signer with
`report` among its `kinds` may report every installation. Boomdrive
Cloud's staging is applied by a GitHub Actions job and its production on
the person's Mac, and today a report of production that the job signs
counts. The accepted decision
`a-report-signer-that-names-installations-counts-only-for-them@896bf84142b5`
lets a report signer name its installations, and this change builds it.

## What Changes

- **The key.** A `[signers.<name>]` table whose `kinds` hold `report`
  can name `installations`, a list of installations that the file
  declares, each written as its own table is: `<name>` where the file
  declares no component, `<component>.<name>` where it declares some. It
  holds for a signer listed by an SSH key, a workflow identity, a KMS
  key or a member's passkey. The key narrows reports alone.
- **No list.** A signer with no list counts for every installation, so
  each policy of today keeps its meaning.
- **What timber refuses.** The policy file is unreadable where the list
  is empty, where its signer may not claim a report, and where an entry
  names no installation that the file declares. Each answer names the
  table, `installations` and the entry at fault. A soak that names a
  signer whose list lacks the soak's installation makes its channel's
  policy unreadable too.
- **Each reader counts for one installation.** Status, apply, a channel
  that an `after` makes, and a soak count a report only through the
  signers that count for its installation. `timber verify` tells a
  report as counted by the same rule.
- **Apply says when its own report does not count.** Where the host's
  signer does not count for the installation applied, the report is
  signed and attached as before
  (`a-report-is-signed-only-by-the-applying-host-beside-its-index@2cc748cace98`),
  and apply's answer names the signer.
- **An export's trusted root reads the key**, through the same reader,
  and narrows no step by it.

Out of scope: the signer that stands for a trust domain's machines. Its
list, its refusals and its count come with the change
`an-installation-with-a-roster-takes-each-members-machine`, which adds
its form to the one reader that this change builds.

Boomdrive Cloud's own policy is out of scope too. It takes the key once
each timber that reads it knows the key.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy-file`: the key `installations` of a signer's table, what it
  narrows, its refusals, and the signers that an `after` channel and a
  soak require a report by.
- `installation-reports`: a report counts only through a signer that
  counts for its installation.
- `installation-status`: what an installation runs is read through the
  signers that count for it.
- `installation-apply`: apply's answer says where its own report does
  not count.
- `seam-contracts`: a signer's listing carries its installations.
- `export-verification`: a trusted root's signer may name installations.
- `conformance-suite`: the policy's group holds a narrowed report
  signer.

## Impact

- Seams: `crates/timber-seams/src/claim.rs` and `arbitrary.rs`.
- The one reader of a signer's table: `crates/timber-verify/src/trust.rs`.
- Policy: `crates/timber/src/profiles/policy/file/`.
- Core: `crates/timber-core/src/verify.rs`, `after.rs` and `apply.rs`.
- Fakes and the suite: `crates/timber-fakes/src/policy.rs`,
  `crates/timber-conformance/src/seams/policy.rs`.
- Commands: `crates/timber/src/commands/apply.rs`.
- Docs: `site/src/content/docs/guides/integrations/signers.mdx`.
- No store, schema, event or dependency changes. An older timber reads
  `installations` as a second verifier, and answers the policy
  unreadable.
