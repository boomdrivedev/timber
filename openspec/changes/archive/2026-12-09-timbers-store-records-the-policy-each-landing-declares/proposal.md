# Proposal

## Why

The cloud starts a repository's timber job while an environment that its
CI deploys does not report the version its channel names, and offers a
launch for one bound to a kind
(`an-apply-runs-wherever-the-operator-binds-it`). To do so it must know
each environment before its first report: the channel it follows, what
runs its apply, and each channel's `after` and `bound_to`. The policy
file declares them, and no cloud code reads a repository's content. The
decision `timbers-records-are-events-of-its-store-for-each-drive`
(points 6 to 9) makes the policy each landing declares an event of
timber's store, which the cloud reads; timber's store holds no such
event yet.

Source: `timbers-records-are-events-of-its-store-for-each-drive@233a48d14ae4`.

## What Changes

- **A policy event.** `schema/v1/` gains `Declared`: the repository, the
  branch and the landed revision, each environment with its component,
  the channel it follows and what runs its apply (`applied_by`, as the
  policy seam answers it), each channel in force with its component, its
  `bound_to` and its `after`, and the moment. It names the publish's own
  permission, `timber.publish`, and carries no envelope, as the
  `Published` event carries none. Its table is `policies`.
- **Each publish records the policy its landing declares.** Once the
  landing is checked and the root read, and before any component is
  published, the publish reads the channels and the environments at the
  landed revision and hands them to the keeper. A policy that cannot be
  read, or that the keeper cannot hold, stops no component: the publish
  answers it apart, and its exit is the worst of every part.
- **Held once where it is the newest.** The keeper holds a policy once
  where the repository's newest policy event, read from the store's
  source, declares the same environments and channels, none counting as
  a policy that declares neither. Where it does not read its store from
  the source, it records the policy whatever it holds, so the cloud
  never misses a policy for a copy behind it.
- **The keeper answers the policies it holds,** in the order recorded,
  and the fake keeper keeps them. The keeper's group holds both, over
  the fake and over timber's store for a drive.
- **The publish's answer names the policy.** `timber publish` prints the
  policy it handed the keeper, and `--json` carries it as `policy`.
- The serving process's protocol takes the record of a policy and the
  ask `policies`, as its version 2.

Out of scope, each waiting on a later change:

- The cloud's side: the pin of timber's schema with `Declared`, the
  store class and its `policies` table, and reading a repository's
  newest policy event to start a job or offer a launch, boomdrive-cloud's
  units `the-cloud-keeps-each-drives-timber-store` and
  `the-cloud-starts-a-deploy-through-the-repositorys-binding`.
- The signature: the decision signs the policy event as the publish is
  signed. The publish's record carries no envelope until the change that
  signs its link to its landing
  (`every-publish-signs-a-link-to-its-landing`), which signs both.
- `timber rebuild` records no policy event: the next publish of a
  landing records the policy where the drive's store lacks it.
- Status and the page show no policy event: the core reads the policy
  from the landed revision (`the-policy-is-read-from-a-landed-revision`).
- Reading `runs`: the policy file profile reads it, and the policy
  seam answers it as `applied_by`, since main's
  `each-environments-policy-names-what-runs-its-apply` (main at
  `04e1a844`). This change's code needs that on its branch.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store`: the schema's `Declared` event and its table, and each
  policy a landing declares recorded as one.
- `seam-contracts`: the keeper records a policy, held once where it is
  the newest, and answers the policies it holds.
- `seam-fakes`: the fake keeper keeps the policies it is given.
- `conformance-suite`: the keeper's group holds the policies; the
  publish group holds the policy a landing declares.
- `publishing`: a publish records the policy its landing declares, and
  its answer names it.
- `command-line`: publish prints the policy, and its exit is the worst
  of every part.

## Impact

- Code: `timber-seams` (the policy record and `Ledger::policies`),
  `timber-fakes` (the fake keeper's policies), `timber-core` (the
  publish records the policy, and its answer carries it),
  `timber-conformance` (the keeper's and the publish's groups), and
  `timber` (the generated `v1::Declared`, the `policies` table, the
  keeper's record and read, the protocol's version 2, and publish's
  text).
- Files: `schema/v1/Declared.schema.json`, the generated Rust under
  `crates/timber/src/profiles/ledger/drive/events/`, and the site's
  `guides/integrations/ledgers.mdx` and `how-it-works.mdx`.
- Hosts: a serving process of protocol version 1 answers no command of
  this change until it is started again; a drive's store takes the new
  table at its next opening.
- boomdrive-cloud: pins `v1.Declared` with the rest of timber's
  version 1, which no cloud speaks yet.
