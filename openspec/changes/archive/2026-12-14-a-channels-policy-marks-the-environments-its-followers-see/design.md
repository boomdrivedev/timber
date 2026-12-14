# Design

## Context

See proposal.md, Why. What stands today:

- The policy file profile reads a channel's table as `ChannelTable` in
  `crates/timber/src/profiles/policy/file/mod.rs`. `CHANNEL_KEYS` lists
  the keys that mark a table as a channel's own, so `tables` tells
  `[channels.<name>]` from `[channels.<component>.<name>]`; the givens'
  fragment's tables may name only `GIVEN_KEYS`, and any other key makes
  the fragment unreadable naming it. `resolve` works in steps: the
  channels' tables (2), how each moves (3), the installations and the
  channels their words make (4), the lines under made channels (5), and
  every binding and every installation's channel within its component
  (6). `Movement::of` makes each `DeclaredChannel`.
- `DeclaredChannel` (`crates/timber-seams/src/policy.rs`) carries the
  channel, its policy, `bound_to`, `after` and `prereleases`, `after`
  written only where it lists any. `DeclaredPolicy::of`
  (`crates/timber-seams/src/ledger.rs`) copies each channel's component,
  binding and `after` into a `PolicyChannel`, which the drive store
  records in `Declared`.
- Status (`crates/timber-core/src/status.rs`) makes the channels part
  and the installations part from one read of the landed head and the
  policy, and the published part, `status()`, from the drive store's
  publishes alone. `ChannelStatus` flattens its `DeclaredChannel` into
  the JSON. Each `InstallationStatus` carries `runs`, its newest counted
  report: version, index, `converged_at` (the target's words), `at` (the
  apply's moment, which orders the reports, rule core.50), claim, signer
  and how it was read. `timber status` prints `runs <version> (<index>)
  since <converged_at>` on the installation's line.
- timber's store schema is the cloud's to define
  (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`).
  Its version 1 is stable and never changes
  (`a-released-schema-version-never-changes`), and production refuses
  the events timber's main changed in place. boomdrive-cloud defines
  version 3, beta, with each channel's gate in `v3.Declared`
  (`timbers-gate-and-signed-policy-are-version-3-of-its-store`,
  proposed), and timber writes version 3 in a change of its own.
- The person, of settings: "show=true isn't the best config/key name",
  and of made-up keys, "i just roll my eyes at what i see now because
  it's made up" (2026-12-09, in the provenance of
  `a-follow-carries-where-the-publisher-runs-each-version`); and of a
  flag, "putting a check at a certain sluice gate is what makes it heavy,
  not saying heavy = true" (2026-12-13, in the provenance of
  `a-policy-names-its-format-and-every-released-format-stays-readable`).

## Goals / Non-Goals

**Goals:**

- One reading of what a channel's followers see, by the policy file
  profile alone
  (`the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy`),
  carried through the policy seam as written and acting on nothing.
- Status says, of each version, where it runs and since when, from the
  same counted reports the installations part reads, so the two never
  disagree.

**Non-Goals:**

- A follower's view in timber: timber keeps no follow, and its status is
  the publisher's, showing every installation.
- Hiding anything from a reader of timber's store or its claims: a
  report stays attached beside its index, and `timber verify` lists it.
- Recording `followers_see` in the drive's store (decision 4).

## Decisions

### 1. A channel names what its followers see, as a list

A channel's table takes `followers_see`, a list of installations of the
channel's component:

```toml
[channels.stable]
followers_see = ["production"]
```

A follow names a repository and one channel of it
(`a-drive-reads-another-drives-publishes-through-headwater`), so what a
follower sees is the followed channel's to say. The list names the
installations, which is what the setting does, as `after` names the
installations a channel moves after; no flag stands for it. An
installation listed may follow any channel of the component: a follower
of `stable` may see `staging`, which follows `beta`, run a version
before `stable` takes it.

- Not taken: `seen_by_followers = true` on each installation. It is a
  flag of the kind the person turned down (`show = true`,
  `heavy = true`), and it cannot say that `stable`'s followers see an
  installation that `beta`'s do not.
- Not taken: a repository table, `[followers] installations = [...]`.
  It shows each channel's followers the same installations, though each
  follow names its own channel.
- Not taken: `public = true` on an installation. It reads as an
  installation that answers the public, which is `address`'s subject,
  and a private repository's followers see every installation whatever
  it says.

The words are proposed to Boom (decision 9), and the person accepts or
renames them there before a release carries them.

### 2. Its form and where it is checked

`ChannelTable` takes `followers_see: Option<toml::Value>`, and
`CHANNEL_KEYS` takes `followers_see`, so a table that names it alone is
a channel's. `GIVEN_KEYS` does not take it: a fragment knows no
repository's installations, and a fragment's table naming it is
unreadable naming the fragment, as any key a given's table does not hold
is.

`followers_of`, beside `address_of`, reads the value in step 3: a list
whose every item is text, else unreadable naming the table and
`followers_see`, saying it is a list of installations of the channel's
component. The names are kept in the order written, each once. Step 6,
where every installation is known, checks each name against the
installations the file declares of the channel's component, in the
words `after` uses: `<table> names <name> in followers_see, which
[installations] does not declare`, or `which is no installation of
<component>`.

- Why `toml::Value` and not `Vec<InstallationName>`: the parser's own
  words for a wrong type name no table, and the refusal names the table
  and the key, as `address`'s does.
- Why a repeat is taken once and not refused: it says nothing more, and
  `after` takes its names as written too.
- A line under a made channel may name it: step 5 carries it with the
  line's `require`, since it changes nothing of how the channel moves.

### 3. The seam carries the list

`DeclaredChannel` takes `followers_see: Vec<InstallationName>`,
`#[serde(default, skip_serializing_if = "Vec::is_empty")]`, as `after`
is, so an answer written before reads with none and one with none
writes no key. `Resolved` carries it beside its `moves`, and the
channels answer sets it on the `DeclaredChannel` that `Movement::of`
makes. `arbitrary.rs` draws it, so the seam's round trips hold it.
Every other maker of `DeclaredChannel` passes an empty list.

Nothing reads it: a move's check, apply, the policy's move, publish and
the counted policy never look at it, so a promotion under a channel that
names it is byte for byte the one under a channel that names none.

### 4. The store records it once timber writes version 3

`DeclaredPolicy::of` does not copy `followers_see`, and `PolicyChannel`
does not take it. timber's `Declared` is the cloud's event, version 1 is
stable, and production already refuses `Declared` events that carry
words version 1 lacks. The list reaches the store when boomdrive-cloud
takes `followers_see` into `v3.Declared`'s channels, while version 3 is
beta, and timber's change that writes version 3 copies it into
`PolicyChannel`, where a moved list is a policy of its own.

- Not taken: `followers_see` added to `schema/v1/Declared.schema.json`
  in place. It changes a stable version, and production refuses each
  event that carries it.
- Not taken: `PolicyChannel` carrying it now. The drive store would hold
  a policy that moves only `followers_see` as another policy and write a
  `Declared` event that says nothing new.

### 5. Status shows each channel's list

`ChannelStatus` flattens its `DeclaredChannel`, so the JSON carries
`followers_see` with no change to the part. `timber status`'s channel
line takes `, followers see <names joined by and>` after its policy,
binding and prereleases. The installations part shows every
installation, listed or not.

### 6. Each version names where it runs, from the installations part

`Shown` takes `runs: Option<SeamResult<Vec<RunsOn>>>`, where `RunsOn`
holds the installation, `converged_at` and `at`, copied from that
installation's `runs` answer. `status()`, which reads the drive store
alone, leaves it `None`. `overview` and `overview_kept` set it once
both parts are made, by one function: where the
installations part answers, each version's list is the installations of
its component whose `runs` answers an index equal to the version's, in
the installations part's order; where it does not, each version carries
its answer. Serialized, `runs` is in the one answer form, and left out
where `None`.

The core reads every report once, for the installations part, and the
version's list is made from that answer, so status never says that an
installation runs one version on its line and another beside the
version.

- Not taken: a new event, recorded by each apply, of where a version
  started. It is a second record of what the counted reports say, and
  it would disagree with them once the policy counts another signer
  (`a-claim-counts-only-through-a-signer-the-policy-names`).
- Not taken: the list in the channels' changelog. It shows only the
  versions a chain moved to, and a version runs where it was applied
  whatever channel holds it now.

### 7. Since when is the time the target says it converged

Each `RunsOn` carries `converged_at`, the time the target says it
converged, as the newest counted report names it, and `at`, the moment
of the apply that reported it. The text prints `since <converged_at>`,
as the installation's line already does, so one status says one "since".
`at` is carried for a reader that needs a moment it can compare: it is
timber's own, in seconds, and it orders the reports.

- Not taken: `since` as the earliest counted report of the newest run of
  reports on the index. It tells reports past the first that counts,
  which status never does, and an older report that only a key service
  could tell would make it unreadable. A report is signed only where an
  apply converged the installation onto an index, or the newest report
  names another, so the newest counted report is the last time an apply
  put the version there.
- Not taken: `at` alone as "since". The installation's line says
  `since <converged_at>`, and two "since" in one answer would disagree.

### 8. The text beneath each version

`published` in `crates/timber/src/commands/status.rs` prints, after the
version's line and before its notes, one line for each installation in
an answered list, `    runs on <installation> since <converged_at>`,
and nothing where the list is empty or not answered: the installations
part prints its own reason once.

### 9. The site and Boom

`site/src/content/docs/guides/self-hosting.mdx`, under "The channels",
takes `followers_see`: an example; that each follow names a channel,
whose followers see only the installations it lists, a public
repository's followers seeing no other and a private repository's named
drives seeing every installation; its form and refusals; that it moves
nothing; and that the drive's store records it once timber writes
version 3. `guides/integrations/surfaces.mdx`, under "What status
shows", says that each channel's line names what its followers see and
each version names where it runs and since when.

Boom takes two decisions, each with the paths not taken above:
`a-channels-table-names-the-installations-its-followers-see`, from
decisions 1 to 4, and
`status-names-where-each-version-runs-from-the-newest-counted-reports`,
from decisions 6 and 7. Each cites
`a-follow-carries-where-the-publisher-runs-each-version`; the second
also cites `a-claim-counts-only-through-a-signer-the-policy-names`.

## Risks / Trade-offs

- [The person may rename `followers_see` or move it] → The words are a
  proposed claim, and a rename before a release changes one key, its
  refusals' words and the site.
- [A follower sees nothing of the list until the store records it] →
  The proposal names the cloud's change and timber's change to version 3
  as what it waits on; the site says so.
- [main renamed the ledger seam to the drive store after this branch was
  cut (`1fe3b667`)] → This change touches `policy.rs`, the policy file
  profile and the policy's conformance group, which main left as they
  were, and status's files, where main changed words; the bolt's take of
  main merges them, and no task edits the drive store's own files.
- [Status's JSON grows for every surface] → The served page's
  `/status.json` and the herdr pane carry the JSON as given; a reader
  that does not know `runs` or `followers_see` passes over them.
- [Snapshots of other refusals change] → A refusal that lists a
  channel's words does not change, since none lists them; the wrong
  cases added are each new snapshots, read before they are kept.

## Migration Plan

No file changes: a channel's table with no `followers_see` reads as
before. No store changes. No status reader breaks: each field is added.
