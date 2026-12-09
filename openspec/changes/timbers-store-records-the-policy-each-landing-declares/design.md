# Design

## Context

See proposal.md for why. The design builds the accepted decision
`timbers-records-are-events-of-its-store-for-each-drive@233a48d14ae4`,
points 6 to 9:

- The publish of each landing on a repository's main records the policy
  that the landed revision declares, only where it differs from the
  repository's newest policy event, and signs it as it signs the publish.
- A policy event holds each environment, the channel it follows and what
  runs its apply, and each channel's `after` and `bound_to`.
- The cloud reads a repository's environments only from its newest
  policy event; an apply still reads the policy from the landed revision
  (`the-policy-is-read-from-a-landed-revision`), so a policy event admits
  no move.

What stands on the branch:

- timber's store for a drive, `timber_<drive>`, made with weir, with
  four events in `schema/v1/` (`Published`, `Promoted`, `Reported`,
  `Refused`), their generated Rust in
  `crates/timber/src/profiles/ledger/drive/events/`, and one table each
  (`crates/timber/src/profiles/ledger/drive/open.rs`). No cloud speaks
  version 1 yet, and no release of timber offers it.
- The keeper, the `Ledger` trait of `timber-seams`, records a publish, a
  report or a refusal (`Record`) and answers them back. Its profile is
  the drive's store: `keeper.rs` runs each operation in the store's
  leader under one lock, through the serving process on `keeper.sock`
  (`protocol.rs`, `client.rs`) or a store a command opened alone
  (`alone.rs`). It holds a publish once by its component and version,
  read under the bound root.
- The `Published` event carries no envelope: the publish's signed link
  to its landing (`every-publish-signs-a-link-to-its-landing`) waits on a
  change of its own.
- The publish (`crates/timber-core/src/publish.rs`) runs landed,
  declared, rooted, then each component; its answer is `Publish {
  rooted, components }`.
- The policy seam answers `channels(revision)`, the channels in force
  each with how it moves (`Moves::Bound { to, after }` for a bound one),
  and `environments(revision)`, each `DeclaredEnvironment` with the
  channel it follows.

What the branch lacks: the policy seam's `AppliedBy` and
`DeclaredEnvironment::applied_by`, what runs an environment's apply as
the policy file writes `runs`. Main holds them since
`each-environments-policy-names-what-runs-its-apply` landed (`04e1a844`,
`timber-reads-an-environments-runs-as-one-of-three-bindings`). This
change's code reads them, so its branch holds main at `04e1a844` or
later before its first task.

## Goals / Non-Goals

**Goals:**

- Each publish of a landing hands the keeper the policy the landed
  revision declares, and the drive's store holds it as one `Declared`
  event where it differs from the repository's newest one.
- The cloud reads every field it starts a job by from the newest
  `Declared` event alone.
- A publish's versions never wait on the policy's record.

**Non-Goals:**

- The cloud's pin, store class and its start of a job.
- A signature over the policy event.
- Recording a policy anywhere but in a publish: `follow`, `apply`,
  `rebuild` and `status` record none.
- Reading the policy event back in timber's own acts: the core reads the
  policy from the landed revision.

## Decisions

### 1. One event, `v1.Declared`, in version 1, under the publish's permission

`schema/v1/Declared.schema.json`, closed, every field required:

| Field | Form |
|---|---|
| `repository` | `shared.schema.json#/$defs/repository` |
| `branch` | string, at least one character: the branch that landed the revision |
| `revision` | `shared.schema.json#/$defs/revision`: the landed revision that declares the policy |
| `environments` | array, in the order the policy answers them, of objects: `component` (`$defs/component`), `environment` (`$defs/environment`), `channel` (`$defs/channel`, the one it follows: the made one where it is manual or names `after`), `applied_by` (object or null) |
| `channels` | array, in the order the policy answers the channels in force, of objects: `component`, `channel`, `bound_to` (`$defs/channel` or null), `after` (array of `$defs/environment`) |
| `at` | string, `date-time` |

`applied_by` is `{ "by": "ci" | "kind" | "schedule", "name": <string,
at least one character> }` or null. weir takes a union only as objects
that each fix one same required property by `const`, so the event names
the binding by `by` and its name by `name`, where the policy seam's
answer writes `{ "ci": "github-actions" }`; the keeper maps one to the
other. `component` is the declared component, or `repository` for a
repository's one undeclared component (`ChannelId::component_name`), as
every event spells it.

- `x-permission` is `timber.publish`, the `Published` event's: the
  publish of a landing records both, and nothing else records a policy.
  Many of the family's events share a permission (`sluice.judge`,
  `boomdrive.host.report`).
- It carries no envelope. The decision signs the policy event as the
  publish is signed, and the publish's record carries no envelope until
  its link is signed; the change that signs the link signs both.
- It carries no target's settings: those are the target's alone, and
  the cloud starts a job by what runs the apply, never by a target.
- Its table is `policies`: `seq` (integer, primary key), `repository`,
  `branch`, `revision`, `environments` (json), `channels` (json), `at`,
  one row per event by its sequence, as every table keeps one.

Not taken:

- A claim of a kind of timber's own, signed by the publish's signer. The
  public catalogue carries no kind for it, a kind of timber's own is only
  for what the catalogue carries none of
  (`timber-signs-under-the-public-catalogue-of-claim-kinds`), and the
  event admits no move: a forged one can at most start an apply that
  finds nothing to do, since each apply reads the policy at the landed
  revision and checks the move it runs.
- A permission of its own, `timber.declare`. It would let a host record
  a policy that may not record a publish, and no act of timber does.
- A version 2 of the schema. No cloud speaks version 1 and no timber
  offers it, so the event joins version 1, which the cloud's pin takes
  whole.

Proposed to Boom as
`timbers-policy-event-is-recorded-under-the-publishs-permission-with-no-envelope`.

### 2. The keeper holds a policy once where the newest read from its source declares the same

The seam gains, in `crates/timber-seams/src/ledger.rs`:

```rust
pub struct DeclaredPolicy {
    pub branch: Branch,
    pub revision: Revision,
    pub environments: Vec<PolicyEnvironment>,
    pub channels: Vec<PolicyChannel>,
}
pub struct PolicyEnvironment {
    pub component: ComponentName,
    pub environment: EnvironmentName,
    pub channel: ChannelName,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applied_by: Option<AppliedBy>,
}
pub struct PolicyChannel {
    pub component: ComponentName,
    pub channel: ChannelName,
    pub bound_to: Option<ChannelName>,
    #[serde(default)]
    pub after: Vec<EnvironmentName>,
}
```

`Record::Policy(DeclaredPolicy)`, and `Ledger::policies(&self) ->
SeamResult<Vec<DeclaredPolicy>>`, required of every keeper.
`DeclaredPolicy::of(branch, revision, &PolicyChannels,
&[DeclaredEnvironment])` makes one from the policy seam's answers: each
environment's component by its channel's `component_name()`, each
channel in force with `bound_to` from `DeclaredChannel::bound_to()` and
`after` from `Moves::Bound`, an empty `after` for any other; held givens
are not in force and are left out. Two policies declare the same where
their `environments` and `channels` are equal; the branch and the
revision are not compared.

`record(Record::Policy)`, in the store's leader under its lock: where
`read()` answers `Read::Source`, read the newest row of `policies` for
the bound root (`order by seq desc limit 1`), and answer held, writing
nothing, where it declares the same, or where there is none and the
policy declares no environment and no channel; otherwise commit one
`Declared`. Where the read is not from the source, commit it whatever
the store holds. `policies()` reads `policies` under the bound root in
sequence order, absent where none, unreadable with the sync's words
where the store was never read from its source, as `published()` does.

- The comparison is the keeper's, in one step with its commit, as its
  hold of a publish by component and version is: two commands on a host
  cannot both find a policy new and both write it.
- Only the newest counts: a policy back as it was is written again, so
  the newest is always the landed revision's.
- A copy read as last read may lack a newer policy another host
  recorded; comparing with it could skip the one policy the cloud needs.
  A policy written twice is a row the cloud reads past.
- A repository that declares no environment and no channel records no
  event, so the stores of repositories that deploy nothing hold none.
- The newest is read under the bound root alone, never across the roots
  of a moved repository: the cloud reads a repository by its name, and
  the first publish after a move records its policy under the new one.

Not taken:

- The core reading `policies()` and comparing: a read and a commit made
  in two asks of the serving process are not one step.
- Comparing with every policy the keeper holds: after A, B, A the
  newest would stay B.

Proposed to Boom as
`timbers-keeper-holds-a-policy-once-where-its-newest-read-from-its-source-declares-the-same`.

### 3. The publish records the policy after the root, before any component

`publishing` in `publish.rs` becomes: landed, declared, rooted, then the
policy, then the components. The policy step asks the policy seam for
`channels` and `environments` at the landed revision, makes
`DeclaredPolicy::of(ask.branch, landed revision, …)` and records it
through the keeper. It runs whether the ask names one component, every
touched one, or none was touched, and starts nothing
(`the-core-starts-nothing-after-an-offer-or-a-landing`).

`Publish` gains `policy: SeamResult<DeclaredPolicy>`: the policy as
handed to the keeper where the keeper held it, or the policy seam's or
the keeper's answer otherwise. A policy that cannot be read or held
stops no component, and no refusal is recorded for it: the policy seam
and the keeper answer unreadable or absent, and an answer absent or
unreadable records none (`absent-refused-and-unreadable-are-three-answers`).
A revision not landed, or a publish under a root left, is refused whole
before the policy step, and records no policy.

Not taken:

- Recording it after the components: a slow or failing build would keep
  the cloud from a landing's environments, and a landing that touched no
  component still declares its policy.
- Refusing the publish whole where the policy cannot be read: a publish
  needs no environment. The answer and the exit say it.
- Recording it in `timber follow`: follow is a move, and the decision
  names the publish.

Proposed to Boom as
`a-publish-records-its-landings-policy-after-its-root-and-before-its-components`.

### 4. The answer, the text and the exit

`Publish`'s JSON gains `policy`, in `answer_json`'s form. The text
prints, after the root's line and before the components, one line:
`policy at <revision>: <n> environments, <m> channels`, or `policy:`
and the not-answer beneath it as a component's is printed. The exit is
the worst of the components' answers and the policy's
(`render::worst`).

### 5. The serving process's protocol, version 2

`protocol.rs` gains `Ask::Policies`, answered by `Keeper::policies`, and
`Ask::Record` takes `Record::Policy` as it takes the others. `PROTOCOL`
becomes 2: an asker of version 2 that meets a serving process of version
1 answers unreadable naming what it said, where a version-1 process
would fail to read the new record mid-ask. `Client` and `Alone`
implement `policies` as they implement `published`.

### 6. The fakes and the suite

The fake keeper keeps `policies: Vec<DeclaredPolicy>` with the
contract's rule: while reachable, a policy is held once where the last
one kept declares the same, or where none is kept and it declares
nothing; once unreachable, it keeps it whatever it holds. `Recording`
gains `Policy`, `LedgerOp` gains `Policies`, and
`policies_recorded()` answers what it holds.

The keeper's group gains the scenarios of the conformance-suite delta,
each citing 61 and 63, the read-back ones 60 too; "a policy recorded as
last read" is among the group's scenarios of a keeper that cannot be
reached. The publish group gains its policy scenarios below its marker,
each citing 57, 58, 61, 65, 135 and 136.

Existing tests that assert the keeper's calls during a publish take the
policy's record: the publish's keeper calls are now the policy's record
and then the publish's.

## Risks / Trade-offs

- [The branch lacks `AppliedBy`] → The branch takes main at `04e1a844`
  or later before the first task; the tasks name the seam's type as main
  holds it.
- [Two hosts publish two landings of one repository at once, each copy
  behind the other] → Each writes its policy; the newer landing's may
  not be the cloud's newest until the next landing's publish. Main's CI
  job publishes the landings of one repository in order, and an apply
  still reads the landed revision's policy.
- [A policy past weir's size cap] → weir refuses the commit; the publish
  answers the policy unreadable with weir's words, and its versions are
  published.
- [A serving process of protocol 1 runs on the host] → Each command
  answers unreadable naming what it said, until the process is started
  again.
- [A drive's store made before the change] → Its state must take the
  `policies` table at its next opening; a unit test opens a store
  written under the four-table schema with the new one, and holds its
  events and a policy recorded after.
- [A store lost] → The next publish of a landing records the policy
  again, since the store holds none.

## Migration Plan

1. Land the change; the binary's version stays `0.0.0` on main.
2. On each host, stop the serving process once, so the next asker
   starts one of protocol 2.
3. Rollback: none is planned. The previous binary knows no `Declared`
   event, and no release offers either binary.
