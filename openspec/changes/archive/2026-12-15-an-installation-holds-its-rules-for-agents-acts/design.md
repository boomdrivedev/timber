# Design

## Context

See proposal.md, Why. The family's design for an agent's act is in Boom:
`how-each-agent-gets-its-access` and
`how-agents-reach-vendors-through-the-gateway`. The parts are these:

```text
drive (phase list)          timber policy (this change)        gateway (boomdrive-cloud)
operation = "act"    ──┐    [installations.cp.production       ┌─ phase reads only   → refused
connection's most  ────┼──▶  .agents]                     ──▶──┼─ auto                → runs
                       │    policy, approvers, access          └─ manual              → paused for a yes
                       └────────────────────────────────────────  (access request, ≤ 1h)
```

The drive keeps what each phase gets, and a connection names the most
it gives any phase (`the-drive-keeps-what-each-phase-gets`,
`vendor-sign-ins-live-in-the-drives-gateway`). Those decide whether an
agent may act at all. Where it may, the installation's rules decide
whether the act goes at once or waits for a person
(`an-agents-act-passes-its-installations-rules`). So a refusal comes from
the phase and the connection, and timber's rules give the other two
answers. This change makes timber read and answer the rules. The
gateway's decision is the cloud's.

Today:

- The policy file profile reads an installation's table into
  `InstallationTable` (`crates/timber/src/profiles/policy/file/mod.rs`),
  and refuses any key but `channel`, `policy`, `after`, `target`,
  `runs`, `address` and `approvers`. The list of these keys is also what
  `tables()` reads to tell an installation's table from a component's.
- `DeclaredInstallation` (`crates/timber-seams/src/policy.rs`) carries
  the channel an installation follows, whether it waits, its approvers,
  its target, what runs its apply and its address.
- The drive store records each landing's policy as one `v3.Declared`
  event, built from the published schema set that the shell pins. The
  repository keeps no schema of its own, version 3 is stable, and its
  installation item is closed. The cloud's bolt
  `the-cloud-defines-timbers-soak-requirements` defines version 4, whose
  installation item holds no rules for agents' acts either.

## Goals / Non-Goals

**Goals:**

- A repository writes each installation's rules for agents' acts in the
  gate's words, beside the installation's promotion words, and timber
  refuses a rule outside its form before anything reads it.
- The policy seam answers the rules in force for every installation,
  written or not, so the record and the gateway read one answer.

**Non-Goals:**

- No apply, publish, check or move reads the rules. An installation's
  promotions are unchanged by them.
- No record in the store, no new schema version, and no change to the
  `Declared` event: see proposal.md, Out of scope.

## Decisions

### 1. The rules are a table `agents` under the installation

```toml
[installations.control-plane.staging]
channel = "beta"

[installations.control-plane.staging.agents]
policy = "auto"

[installations.control-plane.production]
channel   = "stable"
policy    = "manual"
approvers = ["@release"]

[installations.control-plane.production.agents]
policy    = "manual"
approvers = ["@ops"]
access    = "1h"
```

This is the form that `an-agents-act-passes-its-installations-rules`
writes. An installation's table takes the key `agents`, and the rules sit
in it, so an act's `policy` and `approvers` never share a key with a
promotion's. `agents` joins the keys that mark an installation's table in
`tables()`, so a table that holds `agents` is read as an installation's
in either layout. An inline table, `agents = { policy = "auto" }`, is the
same TOML and reads the same.

- Not taken: keys on the installation itself, such as `agents_policy`.
  They put two gates in one table, and a reader cannot tell at a glance
  which `approvers` belongs to which.
- Not taken: one top-level `[agents]` table keyed by installation. It
  splits an installation's rules across two places of the file, and the
  decision puts them beside the promotion rules.

### 2. The rules are `policy`, `approvers` and `access`, and no `require`

`policy` is `auto` or `manual`, the gate's promotion policy
(`every-tools-policy-spells-a-gate-with-require-policy-and-approvers`).
`approvers` and `access` belong to a manual rule alone, as an
installation's `approvers` do: under `auto` no one says yes.

The decision's summary names `require`, `policy` and `approvers`. A
gate's `require` lists the claims that an artifact must carry, and an
agent's act carries no artifact. So this change departs from the
decision's word `require`: the profile refuses `require` in `agents`,
with words that say why, and reads nothing for it. A later decision that
names what an act's required check is can add the key, since no file
that reads today writes it.

- Not taken: read `require` as a channel's `require`. No claim exists
  for an act to carry, and the cloud would read a list that nothing
  could pass.
- Not taken: refuse `require` as any other key. The words would not say
  why the gate's third word is missing.

### 3. Rules left unwritten wait as `manual`, on the installation's approvers

An installation that writes no `agents`, or whose `agents` writes no
`policy`, answers `manual`, as the decision says. This differs from an
installation's own `policy`, which is `auto` where unwritten: an act in a
vendor that no rule lets through waits for a person.

Where `agents` names no `approvers`, the rules answer the installation's
own `approvers`, the teams that say yes to its promotions, or none
named where it names none. So `production` above, with no `agents`
table, would wait on `@release` for its acts too: one set of approvers
for each installation, as the decision's consequences say, unless the
repository names another.

- Not taken: none named where `agents` names none. A manual installation
  with no `agents` table would then wait on no one that timber names,
  though its file names who says yes to it.
- Not taken: `auto` where unwritten, as an installation's `policy` is.
  The decision says an installation that gives no rules waits.

### 4. Approvers are teams

The decision's example writes `approvers = ["chuck"]`. Every gate names
its approvers as teams of the account, `@<name>`, and no file names a
person (`every-gate-names-its-approvers-as-members`). So `agents`'
`approvers` is read by the one function that reads a channel's and an
installation's, `approvers_of`, with its refusals: a name that is no
team, and an empty list.

### 5. `access` takes a soak's form, at most one hour, carried as written

`access` names the longest temporary access that an approver's yes may
grant for the installation. A yes grants at most one hour
(`a-yes-grants-temporary-access-for-one-task`). timber already has one
form for a time in its file, a soak's `soak_time`: a whole number from 1
and `m`, `h` or `d`
(`a-soak-names-an-installation-and-a-duration-in-timber-and-weir`). So
`access` takes that form, `^[1-9][0-9]*[mh]$`, with no `d`, since a day
is past the hour, and names one hour or less: `"60m"` and `"1h"` are
the most. The profile carries the text as written, so the record and
the cloud read the same text that a person wrote, as a soak's
`soak_time` is carried. An unwritten `access` answers none, which reads
as one hour, the most a yes grants.

The seam's type, `AccessTime`, reads the form and gives its minutes, so
a soak's reading and a store's reader can share the one form.

- Not taken: a number of seconds or minutes. The file and the record
  would name one time in two ways.
- Not taken: ISO 8601, `PT1H`. No other time in timber's file is
  written so.
- Not taken: `access` past one hour, cut to one hour. A file that says
  two hours and grants one says something false.

### 6. The seam carries the rules as `agents`

`DeclaredInstallation` takes `agents: AgentRules`, with `policy`, a
`PromotionPolicy`; `approvers`, a `Vec<Team>`, empty where none is
named; and `access`, an `Option<AccessTime>`. Its machine-readable form
writes `agents` always, and `access` only where there is one. An answer
written before the rules, with no `agents` key, reads as `manual`, no
approver and no access, by `#[serde(default)]` and `AgentRules`'
`Default`: an answer from before never reads as letting an act through.

The profile resolves the rules in force, decision 3 included, so every
reader of the seam reads one answer and none repeats the default.

### 7. The record waits on the cloud's schema

The drive store's `DeclaredPolicy::of` copies no rules, and
`PolicyInstallation` takes no field. So a landing that changes only an
installation's rules is answered held and records no new policy, as
before this change. The cloud defines each version of timber's store,
and timber writes only what a pinned stable set holds
(`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`,
`each-tool-offers-only-schema-versions-the-cloud-speaks`). The rules
reach the cloud once its `Declared` holds an installation's `agents`, in
the seam's shape of decision 6, and timber's change that pins that set
writes them. Version 4 is still the cloud's beta and may take `agents`
before it is marked stable; otherwise a later version does.

- Not taken: write the rules into a field the store's version holds for
  something else, or into the channel a manual installation makes. The
  cloud would read an act's gate as a promotion's.

## Risks / Trade-offs

- [A repository writes rules that no gateway reads yet] → The site's
  section says the gateway reads them from timber's store, once the
  store records them, and until then treats every act as waiting
  (proposal.md, Out of scope).
- [Every maker of `DeclaredInstallation` changes] → Tasks 1.1 and the
  compiler's errors find each maker; tests that do not read the rules
  pass `AgentRules::default()`.
- [A change to only an installation's rules records nothing] → Decision
  7; the change that writes the rules to the store makes them part of
  what a policy declares, as the address change did for `address`.
- [`require` refused where a later decision wants it] → Adding a key
  breaks no file that reads today.

## Migration Plan

None. A file written before `agents` reads as before, and each of its
installations answers its agents' acts `manual`, on its own approvers.
No event, schema or stored answer changes.
