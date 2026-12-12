# Design

## Context

See proposal.md for why. The change rests on two accepted claims:
`every-tools-policy-spells-a-gate-with-require-policy-and-approvers@cbc088199b9d`,
which gives a channel's table `policy`, `auto` or `manual`, beside its
`require` and `approvers`, keeps `bound_to`, and leaves an
installation's `policy` and `approvers` as they are; and
`beta-takes-each-landing-and-stable-waits-where-others-take-it@aafdb71b8de2`,
in which `beta` is auto, a tool's `stable` is auto behind its slower
suite, and a `stable` that others take is manual. Statement C.10 and
clause 131 still say "the three ways a channel moves". This change
departs from those words on the first claim, which already changes
`a-channel-is-its-component-and-its-name@632dc3523d0a`.

How a channel moves is the seam type `Moves` in
`crates/timber-seams/src/policy.rs`: `EachPublish { prereleases }`,
`Promotion`, or `Bound { to, after }`, carried by `DeclaredChannel` in
the channels answer. The policy for a channel, `Required::Channel`,
carries its claims, its `bound_to`, its promoters and its `Approvers`,
`Named` or `NoneNamed` with each member that may claim a promotion.

The policy file profile, `crates/timber/src/profiles/policy/file/mod.rs`,
reads a channel's table as `ChannelTable` (`require`, `bound_to`,
`on_each_publish`, `prereleases`, `approvers`, `held`, `on`).
`moves_of` turns the keys into `Moves`, and `laid` lays the fragment,
`givens.toml`, beneath the repository's table, replacing
`on_each_publish` and `bound_to` together. `resolve` makes a manual
installation's channel and an `after`'s channel as `Moves::Bound`, and
refuses a line under one that changes how it moves. The fragment ships
`beta` with `on_each_publish = true` and `stable` with
`bound_to = "beta"`, and holds no channel off. Several scenarios of the
specs still name held `alpha` and `lts`, which it no longer holds.

The core reads `Moves` in four places. `follow::following` picks the
`EachPublish` channels of the component for `timber follow <version>`.
`check::signers_for` lets a `ci` move fit a publish cause only on an
`EachPublish` channel, and a reports cause only on a channel an `after`
makes, refused `Why::CauseUnfit { channel, cause, moves }` otherwise.
`Judging::built_for` asks no build record of a person's move of a bound
channel. `after.rs` and `status.rs` read a bound channel's `after`.
`check::held_by` refuses `Why::NeverHeld` where a bound channel's chain
never held the index. `DeclaredPolicy::of` in `ledger.rs` records each
channel's `bound_to` and `after` in the store's policy event.

The surfaces word `Moves` in `commands/policy.rs` (`each publish`,
`promotion`, `bound to <to>`), `commands/status.rs` (`, bound to <to>`,
`, prereleases too`) and `commands/serve/page.rs` (a "bound to"
column). The fake policy (`crates/timber-fakes/src/policy.rs`) lists a
channel as `EachPublish` where a test called `follows`, `Bound` where
its `Required` names `bound_to`, and `Promotion` otherwise.

## Goals / Non-Goals

**Goals:**

- A channel's gate is read, carried and shown in the gate's words,
  `require`, `policy`, `approvers`, beside `bound_to` and `prereleases`,
  from the policy file to the seam's JSON and the command's lines.
- Every repository that writes no channel line moves as it does today.
- An auto channel bound to another moves at `timber follow` with no
  person's move.

**Non-Goals:**

- A new store event or field. The declared policy event keeps
  `bound_to` and `after` alone; the proposal's out of scope names when
  it changes.
- A guard against `timber follow` run for an older version, or a second
  run after a person's move or a slower suite's verdict. Both are out of
  scope in the proposal.
- The held givens' scenarios this change does not rewrite. Where it
  rewrites a requirement that names a held `alpha` or `lts`, its
  scenarios say that the fragment holds them; the shipped fragment's own
  requirement says it holds none.

## Decisions

### 1. The seam carries the gate's words on the declared channel

`Moves` goes. `policy.rs` gains `PromotionPolicy { Auto, Manual }`,
serialized `auto` and `manual`, and `DeclaredChannel` names the gate's
words as its fields:

```rust
pub struct DeclaredChannel {
    pub channel: ChannelId,
    pub policy: PromotionPolicy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bound_to: Option<ChannelName>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub after: Vec<InstallationName>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub prereleases: bool,
}
```

The method that answers the bound channel's identity, today
`DeclaredChannel::bound_to()`, is renamed `bound_channel()`, since the
field takes the name. Two methods name what the core asks:
`moves_on_publish()`, an auto channel that comes after no installation,
and `moves_on_reports()`, one an `after` makes. `HeldChannel` keeps
flattening the declared channel. The profile answers only the shapes the
file allows: `prereleases` on an auto channel bound to none, and
`after` on an auto channel bound to another. The seams' generators in
`arbitrary.rs` make only those shapes.

`Required::Channel` keeps its fields. The channels answer says how a
channel moves and the policy for a channel says what it requires and
who signs, as today, so the two answers never hold one fact twice.

The core's `ChannelInForce`, which `timber policy` prints, flattens the
declared channel beside the policy for that channel. Its field for the
policy for the channel is `required`, named for the seam's `Required`,
so `policy` in its JSON is the gate's word alone and no key is written
twice. `ChannelStatus` and `HeldChannel` flatten the declared channel
beside no `policy` and keep their keys.

`Why::CauseUnfit` carries `policy` and `after` in place of `moves`. Its
words name a manual channel as one that moves only by a person's move,
an auto channel that comes after no installation as one that moves on a
publish, and a channel an `after` makes by the installations it comes
after.

Not taken:

- An enum of `Auto` and `Manual` variants holding the binding. Its JSON
  would spell the gate in words of its own, where the family gives each
  part of a gate one word in every key, event and surface
  (`names-use-the-domains-terms`,
  `a-stores-gate-records-use-the-gates-words`).
- `policy` on `Required::Channel` too. The core would read one fact from
  two answers, and a fake could make them disagree.
- The declared channel nested under a key of its own in
  `ChannelInForce`. A channel in force would then read apart from the
  same channel in `timber status` and from a held given, which flatten
  it.

### 2. `policy` is `auto` where the table in force writes none

A channel's table reads `policy` as an installation's is read: `auto`
where it is not written. The fragment writes it for both givens:
`beta` `auto`, and `stable` `manual` with `bound_to = "beta"`, so a
repository that writes no line moves as it does today. Any other word
is unreadable naming the table and the word.

Not taken:

- `manual` where none is written, which would keep "a promotion alone"
  for a table that writes neither key of before. An installation and a
  channel would then read one unwritten key two ways, and the gate would
  read apart across the file.
- `policy` required on every hand-declared channel. A line under a
  given takes the fragment's, so the key would be required on some
  tables and not on others.

No repository of the family writes a channel table today, so no
channel's move changes by the default.

### 3. `on_each_publish` is refused, naming `policy`

`on_each_publish` in a repository's table is unreadable, naming the
table and the key, and saying that `policy` takes its place, `auto` or
`manual`, as a file that a person writes in the form of before is
refused
(`timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it`).
It stays in `CHANNEL_KEYS` to be refused and leaves `GIVEN_KEYS`, so a
fragment that names it is unreadable naming the givens. `policy` joins
both lists. No claim or event timber signed or keeps names the key, so
nothing is read as made.

### 4. `approvers` is read on a manual channel alone

`approvers` under an auto channel is unreadable naming the table and
the key, saying that only a manual channel waits for an approval, as on
an installation whose policy is `auto`. The policy for an auto channel
answers `Approvers::NoneNamed` with each member that may claim a
promotion, so a person's move of it is still signed by a member.

A person's move of an auto channel stays. It is how a wrong move of
`beta` is undone (34), and the accepted claims give no other way back.
Not taken: refusing a person's move of an auto channel, which leaves
`beta` with no way back, or reading `approvers` on an auto channel as
who may move it back, which gives the word a second meaning
(`approver`: one who may approve a manual promotion).

### 5. `prereleases` is read on an auto channel bound to none

`prereleases` in the table in force of a manual channel, or of one bound
to another, is unreadable naming the table and the key. An auto channel
bound to another takes what its bound channel held, prerelease or not.
In `laid`, each key the repository writes replaces the fragment's alone.
The fragment's `prereleases` is left out where the repository's `policy`
is `manual` or it writes `bound_to`, unless it writes its own, so a line
that binds a given that takes prereleases still reads.

No key unbinds `stable` from `beta`, which `on_each_publish = true`
did. An auto `stable` bound to `beta` moves in
the same `timber follow` that moves `beta`, after it, so the two differ
only where `beta`'s own line refuses a version.

### 6. A made channel takes its installation's policy

A manual installation's channel is `manual` and bound to the channel it
names, with its installation's approvers. An `after` installation's
channel is `auto`, bound, and comes after its installations. A line
under a made channel may restate its `policy` and its binding and add
claims. A `policy` other than its installation's, another binding, or
`prereleases` is unreadable naming the table, as a line that changed how
it moves is today.

### 7. `timber follow <version>` moves auto channels in the order of their bindings

`follow::following` picks each channel of the component for which
`moves_on_publish()` holds: one bound to none where the version is a
release or the channel takes prereleases, and one bound to another
whatever the version. It orders them so that each comes after the
channel it is bound to where that channel is among them, and keeps the
channels answer's order otherwise. The profile refuses a cycle; a fake
that scripts one is taken in the answer's order.

`publish_followed` moves them one at a time, as today. Before it moves a
channel bound to another, it asks `check::held_by` of the bound
channel's chain, so a move of that channel earlier in the same run
counts. Where the chain never held the index, `Why::NeverHeld`, the
channel is left out of the answer, with nothing recorded, as a channel
that takes no prerelease is left out of a prerelease's answer. Any
other answer of `held_by`, a chain that cannot be read, is that
channel's answer. `moved` checks the bound chain again, as each check
does.

Not taken: answering such a channel refused. Each publish whose
version an auto channel's bound channel has not taken would record a
refusal, as every publish would for an auto `lts` bound to a manual
`stable`.

`check::signers_for` lets a `ci` move with a publish cause fit a channel
for which `moves_on_publish()` holds, bound or not, and one with a
reports cause fit one for which `moves_on_reports()` holds. A manual
channel takes no `ci` move. `Judging::built_for` reads
`bound_to.is_some()` for a bound channel. `after.rs`, `status.rs`,
`landed.rs` and `DeclaredPolicy::of` read the fields as they read
`Moves::Bound` today.

### 8. The fake policy is scripted with a channel's policy

`FakePolicy::follows` and `follows_at` are renamed `auto` and
`auto_at`: they mark a channel `auto`, with its `prereleases`. The fake
lists a channel `auto` where a test so marks it or scripts its `after`,
and `manual` otherwise; bound where its scripted `Required` names
`bound_to`. `holds` takes the held channel as a `DeclaredChannel`. It
answers as scripted and checks no shape.

### 9. The surfaces show the policy first

`timber policy` words each channel as its policy, then `bound to
<channel>` where it is bound, then `prereleases too` where it takes them:
`beta, auto`, `stable, manual, bound to beta`, and a held
`canary, auto, prereleases too, switch on with [channels.canary]`.
`timber status` adds the policy to each channel's line in the same
order: `, manual, bound to beta`. The serving page keeps its "bound to"
column. The JSON of each is the core's answer value for value, now in
the gate's words.

### 10. Boom takes a new version of the channel's claim

`a-channel-is-its-component-and-its-name` says a channel "moves in one
of three ways". A new version of it says that a channel passes a gate,
`require`, `policy` and `approvers`, with its binding, and carries
decisions 2 to 7 with the paths not taken. It is proposed through the
proposing-claims skill, with this design as its provenance, and stays
proposed until the person accepts it.

## Risks / Trade-offs

- [A hand-declared channel that writes no key of how it moves becomes
  auto and moves at each `timber follow`] → No repository of the family
  writes a channel table; the self-hosting guide says the default and
  shows `policy = "manual"`.
- [An auto channel bound to another does not move where its bound
  channel takes the version after the run] → Out of scope in the
  proposal; the channel is left unanswered and a later run moves it.
- [A wrong `prereleases` or `approvers` that read before is now
  unreadable] → Each refusal names the table and the key, and says the
  form to write.
- [Tests that build `Moves` across five crates change at once] →
  Task 1.1 maps each value as it reads today, so the first commit
  changes no behaviour and every later task changes one part.

## Migration Plan

- A file that writes `on_each_publish = true` writes `policy = "auto"`.
  One that writes `on_each_publish = false`, or neither key on a channel
  that should wait for a person, writes `policy = "manual"`.
- `approvers` under an auto channel moves to a manual channel or goes.
- A `stable` that should follow `beta` on its own writes
  `policy = "auto"` and the `require` of its slower suite.
- Rollback is the revert of the change; nothing in a store or a claim
  changes.
