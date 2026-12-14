# Proposal

## Why

timber's main changed its store's released version 1 in place twice.
`4c1f9774` (2026-12-11, in v0.18.0) added `PolicySigned` and the act
`policy` to `Refused`. `1fe3b667` (2026-12-14) added each channel's gate,
`policy`, `require` and `approvers`, to `Declared`. Version 1 as
published holds neither, and `Declared`'s channels are closed, so
production refuses each such event at the push. A stable version never
changes (`a-released-schema-version-never-changes@8d7857bc2a2e`).

The cloud defines version 3 of timber's store (boomdrive-cloud
`c85f27519`, #373), which holds `Declared` with each channel's gate,
`PolicySigned` and `Refused`, a gate's approvers written as teams of the
account (`timbers-gate-and-signed-policy-are-version-3-of-its-store`,
proposed). Production runs it, and `boomdrivedev/schemas` marks timber's
versions 1, 2 and 3 stable at `a18422ed4`.

The design's ruling for this fix, under
`a-released-schema-version-never-changes@8d7857bc2a2e` and
`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@fb8b3b331320`:

1. timber writes version 3's `Declared`, `PolicySigned` and `Refused`, and
   no event of version 1 that version 1 as published lacks.
2. timber pins the published schemas: it builds its store's events from
   a schema set of `boomdrivedev/schemas` that it pins, writes only the
   versions that set holds, and keeps no schema or list of its own
   (`each-tool-offers-only-schema-versions-the-cloud-speaks@b23fcb837246`).
   Its `schema/` goes.
3. The test that fails only on GitHub's runners is fixed.
4. A gate's approvers are teams of the account, `@<name>`
   (`every-gate-names-its-approvers-as-members@807ba36cf18c`,
   `a-stores-gate-records-use-the-gates-words@20787b37e249`). timber
   reads no team's members, so a channel that names a team counts no
   member and a person's move of it is refused naming the team
   (`a-gate-counts-an-approval-only-from-its-teams@57c8d11f9248`). A
   channel that names no approvers counts each member that may claim a
   promotion, as before.

timber's CI stays red, and no release goes out, until this lands.

## What Changes

- **BREAKING** `devenv.yaml` pins `boomdrivedev/schemas` at `a18422ed4`
  as an input with `flake: false`, and the shell names its folder in
  `TIMBER_PUBLISHED_SCHEMAS`. weir's generator writes the drive store's
  events from `stores/timber` of it: versions 1 and 2 as published, and
  version 3. `schema/` is removed. `cli:schema-generated` and the crate's
  `test` task take the variable among their inputs.
- timber speaks each version of the pinned set, `events::VERSIONS`, and
  keeps no list of its own.
- The drive store writes a policy as `v3.Declared`, a signed policy as
  `v3.PolicySigned` and every refusal as `v3.Refused`, and reads a
  policy or a refusal of version 1 or 3 into the same row. A
  `v2.ApplyStarted` the cloud writes is held with no row.
- **BREAKING** A policy file's `approvers` names teams, `@<name>`; a name
  that is no team is unreadable. `Approvers::Named` holds teams, which
  count no member: a person's move of such a channel is refused
  `NoTeamMember`, naming the channel and its teams. A counted policy
  compares teams with teams and members with members.
  `timber policy`, `timber status`, the page and the herdr plugin show
  the teams.
- `bindings::tests::the_given_layout_and_key_are_under_the_data_directory_or_the_home`
  binds through the host's own place, so a run where `GITHUB_ACTIONS` is
  `true` binds no job's store.

Out of scope:

- Reading a team's members from the account's ledger, finding each
  member's key there, counting only members who can see the drive, and
  `[signers]` naming only CI jobs and hosts. They are the rest of the
  queued `a-channels-approvers-name-members`, which the planner amends.
- A pin on the `stable` branch of `boomdrivedev/schemas`, which the
  cloud has not made yet; timber pins the commit of `main` at which
  `marks.json` marks each of timber's versions stable.
- The local stores of hosts that ran 0.18.0 or main after it, which may
  hold a `v1.PolicySigned`, a `v1.Refused` of the act `policy` or a
  gated `v1.Declared` that the published version 1 refuses. They are
  cleaned up by hand, as drive-store's requirement for version 1 says.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store`: the store is built from the pinned published set, speaks
  each of its versions, writes a policy, a signed policy and a refusal at
  version 3, records a gate's approvers as teams, and holds a start of an
  apply with no row.
- `policy-file`, `channel-movement`, `promotion`, `move-checks`,
  `seam-contracts`, `counted-policy`, `command-line`,
  `installation-status`, `installation-apply`, `publishing` and
  `conformance-suite`: a gate's approvers are teams, and a channel that
  names one counts no member.

## Impact

- `devenv.yaml`, `devenv.lock`, `devenv.nix`: the pin and its variable.
- `schema/`: removed.
- `crates/timber/src/profiles/drive_store/drive/`: the generated events
  (`v1.rs`, `v2.rs`, `v3.rs`, `mod.rs`), the writer and readers, the
  tables' materializers and their tests.
- `crates/timber/examples/schema-generated*`, `crates/timber/moon.yml`,
  `Cargo.toml` and `treefmt.nix`: the schema's place.
- `crates/timber-seams`, `crates/timber-core`, `crates/timber-conformance`
  and `crates/timber`: `Team`, `Approvers`, `Why::NoTeamMember`, the
  policy file profile, the counted policy and their tests.
- `plugins/herdr`: the status documents and frames.
- `site/`: the pages on approvers and on the store's records.
