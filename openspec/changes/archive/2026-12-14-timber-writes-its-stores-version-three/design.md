# Design

## Context

See proposal.md, "Why". On main at `1fe3b667`:

- `schema/v1/` is timber's own copy of its store's schema. Against the
  published version 1 it adds `PolicySigned.schema.json`, the act
  `policy` in `Refused`, and each channel's gate in `Declared`. Versions
  2 (`ApplyStarted`, which the cloud writes) and 3 are not in the tree.
- `drive/mod.rs` lists `SPOKEN = [1]` apart from the generated versions.
- The drive store writes `v1.Declared`, `v1.PolicySigned` and
  `v1.Refused`; the published version 1 refuses the gate, the signed
  policy and the act `policy`.
- A policy file's `approvers` names `[signers]` listings, each a member
  with a passkey, and the gate counts a person's move and a signed change
  of approvers by those listings' keys. The drive store records the
  approvers' member ids.
- `bindings::tests::the_given_layout_and_key_are_under_the_data_directory_or_the_home`
  calls `bind`, whose `DriveStorePlace::of` reads the process's
  `GITHUB_ACTIONS`. On GitHub's runners the binding is a job's, which
  reaches its store before it acts (ci-job-sync), and the scratch
  repository has no remote to name its records by.

## Decisions

### 1. The pin is an input of the shell, as weir's is

`devenv.yaml` names `github:boomdrivedev/schemas/a18422ed4…` with
`flake: false`, `devenv.lock` holds its hash, and `devenv.nix` sets
`TIMBER_PUBLISHED_SCHEMAS` to the input's folder in the Nix store
(`weir-pins-the-published-schemas-as-an-input-of-its-shell`). The
`schema-generated` example's `check::schema()` reads `stores/timber` of
that folder, and panics naming the variable outside the shell. The tasks
that read it name `$TIMBER_PUBLISHED_SCHEMAS` among their inputs, a store
path that changes exactly when the pinned files do.

`a18422ed4` is the head of `main`, where `marks.json` marks timber's
versions 1, 2 and 3 stable; the cloud has made no `stable` branch yet.

- Not taken: a byte copy in timber's tree held to the published one by a
  check over the network. It is a second copy, and it is how version 1
  changed in place.
- Not taken: a git submodule. Each worktree would fetch it, and moon
  hashes no file of it.

### 2. timber speaks each version of the pinned set

`SPOKEN` is `events::VERSIONS`, the versions the generated Rust holds, so
timber keeps no list of its own
(`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`,
`each-tool-offers-only-schema-versions-the-cloud-speaks`). The gate's
`cli:schema-generated` holds the committed Rust to the pinned set, so a
version changes in timber only with a move of the pin.

### 3. A policy, a signed policy and a refusal are written at version 3

weir writes `Event` with `Declared` and `V3Declared`, `Refused` and
`V3Refused`, `PolicySigned` (version 3's, the lowest that holds it) and
`ApplyStarted` (version 2's). The drive store writes every policy as
`v3.Declared`, every signed policy as `v3.PolicySigned` and every refusal
as `v3.Refused`, whatever its act
(`timbers-gate-and-signed-policy-are-version-3-of-its-store`).

- Not taken: a refusal at version 1 where its act is one version 1
  holds. One act's records would be at two versions, and the cloud's
  decision says timber writes the three at version 3.

A `v3.Declared` writes the row of `policies` that a `v1.Declared` writes,
and a `v3.Refused` the row of `refusals`. `policy_of` reads both rows
through version 3's types, since version 3's installations and channels
hold version 1's and each gate beside them. `refusal_of` reads its source
through version 3's, the same shape. `v2.ApplyStarted` has a materializer
that writes nothing, so the store holds a start the cloud writes and
reads no row of it.

### 4. A gate's approvers are teams, and a team counts no member

`Team` is a seam type, `@` and a name with no `@` and no white space,
the form version 3 checks. The policy file reads `approvers` as teams and
refuses a name that is no team, naming the table and the name; the other
refusals of `approvers` stand. `Approvers::Named` holds the teams, and
`Approvers::signers()` answers no member for it.

A person's move of a channel that names teams is refused
`Why::NoTeamMember`, naming the channel and its teams, before the signer
is told: timber reads no team's members, so none of them counts
(`a-gate-counts-an-approval-only-from-its-teams`: "A gate whose teams
hold no member passes nothing, and names the team"). A channel that names
no approvers counts each member `[signers]` lets claim a promotion.

The counted policy compares two answers with `Approvers::same`: the same
teams in any order, or, where neither names any, the same members by id,
listing and root; teams and members are never the same. A waiting
change names each approver it adds, removes or lists otherwise by the
name the policy gives it, `@<name>` or a member's, and the counted
members who may sign it, none where the counted approvers are teams.

The drive store records `PolicyChannel::approvers` as the teams.
`timber policy` shows a channel naming teams as signed for a person by a
member of them, saying timber reads no team's members, so no one counts.

- Not taken: keeping approvers as `[signers]` listings until timber reads
  teams. The accepted claims name teams in every file and every store,
  and version 3 refuses a member id.

### 5. The CI-only test binds through the host's own place

ci-job-sync's "A job's command reaches its store before it acts" holds:
a job's publish of a repository with no remote cannot name its records,
so it is unreadable. The test asks about the data folder alone, so it
binds through `Host::bind_under`, the host's own `DriveStorePlace` with
no job, passing the `XDG_DATA_HOME` under test, as every other test of
the file binds.

- Not taken: a job with no remote handled by the code. A job's store is
  named by its landing's remote, and none means none to reach.

### Claims relied on

`a-released-schema-version-never-changes@8d7857bc2a2e`,
`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@fb8b3b331320`,
`each-tool-offers-only-schema-versions-the-cloud-speaks@b23fcb837246`,
`weir-pins-the-published-schemas-as-an-input-of-its-shell@8c006c5f9bcb`,
`each-stores-events-have-one-schema-and-one-generator`,
`every-gate-names-its-approvers-as-members@807ba36cf18c`,
`a-stores-gate-records-use-the-gates-words@20787b37e249`,
`a-gate-counts-an-approval-only-from-its-teams@57c8d11f9248`,
`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity`, and
`timbers-gate-and-signed-policy-are-version-3-of-its-store@1cf8a5e4dcfd`
(proposed).

## Risks / Trade-offs

- [A person's move of a channel that names a team is refused until timber
  reads teams] → No timber policy file in the family names approvers. The
  queued `a-channels-approvers-name-members` brings the reading.
- [A policy file at an earlier revision that names `[signers]` approvers
  is unreadable] → A counted policy that walks such a revision answers
  unreadable; no repository of the family names approvers.
- [A host's local store holds an event the published version 1 refuses,
  written by 0.18.0 or by main after it] → It is cleaned up by hand, never
  read by a key of its own (drive-store, "Version 1 names what follows a
  channel an installation").
- [The shell fetches the pinned commit from GitHub once on each host] →
  As weir's does; the gate's tasks read only the store path.
