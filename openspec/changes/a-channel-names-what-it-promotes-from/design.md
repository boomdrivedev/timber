# Design

## Context

See proposal.md for why. What follows was read on 2026-12-24 at timber's
`origin/main`, `b037dae9b`, and at `342ab6d4e` of
`change/timber-refuses-a-key-that-it-does-not-know`, called "the unknown-key
change" below. This branch was cut at `5ed68543a`, before both, and holds
the reader at an older path. "To check again" at the end lists what a
builder reads anew.

The policy file has one parser, `Parsed` in
`crates/timber-verify/src/policy/mod.rs`. The unknown-key change gives it a
walk over the parsed table, in `policy/keys.rs`. Asked in force
(`Parsed::new`) it refuses each key found, all in one answer. Asked as of an
older revision (`Parsed::older`) it leaves each out and names it. This
change needs that walk and both ways of asking.

Claims that this design relies on:

- `every-tools-policy-spells-a-gate-with-require-policy-and-approvers@e471d67704b1`:
  the name `promotes_from`, the refusal of `bound_to`, and events that keep
  `bound_to` until their next version.
- `a-length-of-time-is-a-whole-number-and-one-unit@90e119624628`: the form,
  limits that a refusal names, one reader in weir, and numbers in JSON.
- `a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused@9a5dab7e209a`:
  the refusal of a renamed key names the new one, and a file at an older
  revision still reads.
- `timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it@fa16ad0b5081`:
  what is made is read as made, and a file that a person writes is refused.
- `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`.
  Decision 3 says why older revisions are read all the same.
- `prune-removes-each-cache-entry-once-its-keeping-time-has-passed@2ed70f865fa7`
  and the narrative
  `how-a-publish-always-finds-the-archives-its-checks-built@a194d88d9db2`:
  the key `[cache] expire_after`, thirty days unless the policy says
  otherwise. The person accepted the name on 2026-12-24.
- `a-soak-names-an-installation-and-a-duration-in-timber-and-weir@1af1db95bce2`
  and `a-tiers-soak-time-is-the-least-that-a-repositorys-soak-waits@96eeedaad988`:
  a soak's `soak_time`, a length of time in the one form.

### Each length of time in the file

| key | read today at | today | least | greatest |
|---|---|---|---|---|
| `soak_time`, in an entry of a channel's or an installation's `require` | `policy/mod.rs:2758` | `m h d`, from 1 | `1s` | none |
| `soak_time`, in `[installations.x]` with `after` | `policy/mod.rs:1775` | the same | `1s` | none |
| `access`, in `[installations.x.agents]` | `policy/mod.rs:2500` | `m h`, 1 minute to 1 hour | `1m` | `1h`, whole minutes |
| `keep_days`, in `[cache]` | `policy/mod.rs:1379` | a number of days, from 0 | `0s`, as `expire_after` | none |

`none` means that the key sets no limit. The reader holds at most
`i64::MAX` seconds. An adapter's own settings under `target.<adapter>` are
not judged here, and none of timber's adapters has a length of time.

## Goals / Non-Goals

**Goals:**

- One place that knows a renamed key, for the refusal, for `timber check`
  and for an older revision alike.
- No reader of a length of time in timber.
- A key by the name it had reads, at an older revision and in a followed
  publisher's policy, as the timber that landed it read it.
- `timber check` passes no file that the policy in force would refuse.

**Non-Goals:**

- The word "bound" in timber's specs, its text and its Rust names. A channel
  is still bound to the one that it promotes from. `DeclaredChannel.bound_to`
  is the JSON that a page and a plugin read, and changes with the events.
- One answer for every wrong length of time in a file. `timber check`
  answers one for each part, as it does for other wrong values.

## Decisions

### 1. A renamed key is a fourth kind of key in the walk

`Keys` gains `renamed: &[Renamed]`, each the name it had, the new name, and
how a value is written anew. `CHANNEL` holds `bound_to`, and `CACHE` holds
`keep_days`. The new name joins `read`, and the old one leaves it.

- `Keys::knows` answers true for a renamed key, since it also tells a
  channel's own table from a component's. Without that, `[channels.stable]`
  with `bound_to` alone would read as a component's table.
- The old name is never offered as the closest key and never listed among
  the keys that a table holds.
- In an older revision, the walk writes the value under the new name and
  finds nothing. So the givens are laid beneath one spelling, and everything
  after the walk knows the new name alone.

- Not taken: a serde alias. It takes both spellings in force and names
  neither.
- Not taken: `refused`, the unknown-key change's list of keys with words of
  their own. Those keys are refused at an older revision too.

### 2. The words

```text
[channels.stable] names bound_to, which is promotes_from now: write promotes_from = "beta" in its place
[cache] names keep_days, which is expire_after now: write expire_after = "14d" in its place
[channels.stable] names bound_to, which is promotes_from now: remove it, since the table names promotes_from too
```

Where the old value has no meaning, such as `keep_days = -1`, the words end
`write expire_after in its place, a whole number and one unit such as "30d"`.
A `bound_to` that is no text ends `write promotes_from in its place, the name
of a channel`. The walk leaves these words in the place of such a value, and
the table's reader refuses it by them, so `timber check` tells it once and an
older revision is unreadable by the same words.

The walk's findings are one list, so a file's renamed and unknown keys are
in one answer in force, and one refusal each in `timber check`
(`Parsed::unknown_in`). `timber check` judges the rest as an older
revision's, so it reads the renamed keys and hides no other refusal.
`Parsed.unknown`, from which `unknown_keys` answers, never holds a renamed
key: none was left out.

In force `[acceptance]` and `[layout]` refuse both names, each by the key
written: `[acceptance] names promotes_from, and only a channel promotes from
another`. The words for `bound_to` stay, since telling a person to write
`promotes_from` there would be refused next. The walk finds both
(`channels_alone` of `Keys`), so one answer, and one run of `timber check`,
names both, whatever else of the table does not read. At an older revision
`promotes_from` there is a key that its timber did not know, left out and
named, and `bound_to` is refused, as its timber refused it. In `[upstream]`
both are unknown keys.

`timber check` reads each part that the policy in force would refuse, and not
only what an apply reads: `InCheckout.beside` holds what is refused of the
layout, the upstream packages, each channel and the keeping time. One test
runs the check over every file of `policy/wrong` and holds it to the words of
the policy in force.

### 3. An older revision reads both names

A file at an older revision cannot be mended: it is landed, and a member's
signature is over its bytes. The person's move of a channel counts through
the first policy that lists a member (`first_counted`). If a file with
`bound_to` did not read, a later revision would become the first, and that
would change who may sign. If the key were left out, `stable` would read as
bound to no channel, and take a version that `beta` never held. So the walk
reads it as written. The newest-format rule has this exception for what is
signed.

Where a table names both, the old name counts, since the timber of that
revision read it and passed over the other, and the new name is answered as
left out. No file with both is ever in force under this change.

A table of an older revision that names `promotes_from` or `expire_after`
alone is read by it, though a timber before this change left the key out: a
revision that lands under this timber is an older one tomorrow, and the
reader cannot tell the two apart. None of the 802 landed policies of our
repositories, counted on 2026-12-25, holds either key.

**A followed publisher's policy** is a third way of asking,
`Parsed::followed`. The file is the publisher's, so no follower can mend it,
and it is in force there under the publisher's timber. A renamed key is read
as made, so the channel binds as the publisher's timber binds it. A key that
timber does not know refuses the policy, as in force. A new name beside the
old one is such a key: a timber of before does not know it, and this one
refuses the pair, so no publisher whose timber judges keys has such a file in
force.

`bound_to` in `[acceptance]` or `[layout]`, which only a channel's table
names, is refused where its own table is read. So in `[acceptance]` it makes
the acceptance unreadable, and no move counts. In `[layout]` it changes
nothing, since the check of a followed channel does not read the layout.
`promotes_from` in either is a key that timber does not know there, and
refuses the policy.

`keep_days` is read as that many days. It takes a whole number from 0 to
`u32::MAX`, as today, and any other value stays unreadable, naming
`keep_days`.

### 4. An older `soak_time` or `access` needs no code

Each value that timber read before is right in the new form with the same
meaning: a whole number with no needless zero, and `m`, `h` or `d`; for
`access`, `m` or `h` within the hour. So the one reader serves both ways of
asking. The one difference is a soak time past `i64::MAX` seconds, about 292
billion years, which today's reader takes and this one refuses.

A value that was refused before and is right now, such as `"1w"`, also reads
at an older revision. Such a revision had no policy that anyone could move a
channel under. None of our files holds one.

### 5. weir's reader, taken alone

`weir-duration` takes no dependency and builds for WebAssembly, which
`timber-verify` needs. `timber-seams` takes it for `SoakTime` and
`AccessTime`, and `timber-verify` for `expire_after`.

It is pinned at the revision of weir's `main` that holds it, with an entry in
`nix/git-crates.nix`. timber's other weir crates stay at their revision: the
crate shares no type with them, and moving them brings changes that are not
this one's. If they stand at a revision that holds `weir-duration` by then,
it takes that one.

- `SoakTime::parse` calls it with `min(1s)`, and `AccessTime::parse` with
  `min(1m).max(1h)`. Each keeps the text as written.
- A time from `1m` to `1h` that is not whole minutes is refused by timber:
  `90s is not in whole minutes: write 1m or 2m`. So is each text whose one
  form weir's reader gives in such seconds, as `1m30s` and `090s` in the same
  words, and `90` in `has no unit, and an access is in whole minutes: write
  1m or 2m`. One property writes what each refusal of an access and of a soak
  time says, and reads it again. `AccessTime::minutes`
  answers whole minutes, and a yes must never grant more or less than was
  written.
- `BadSoakTime` and `AccessRefusal` carry weir's words. The table and the
  key go before them: `[channels.stable] soak_time: <words>`. Past the hour,
  the words for `access` also say that a yes grants temporary access for at
  most one hour, however long the time written is.
- A value that is a TOML number hands over its digits and ends `, in quotes`.
  `soak_time` is read as text by serde today, so its two fields take a
  `toml::Value`.

### 6. A keeping time in seconds

`Keeping.days: u32` becomes `seconds: u64`, since `36h` is no number of days.
Its JSON is `{ "seconds": 2592000, "given": true }`, by the rule's form for
JSON. No program of ours outside timber's tests reads `days`. The text of
`timber policy` and `timber prune` shows the largest of `d`, `h`, `m` and `s`
that holds the time whole, so `30d` is not shown as weeks. `prune.rs` adds
the seconds and drops its own count of a day.

### 7. The specs of the unknown-key change

Two scenarios that it adds to `policy-file` name `keep_days` as the key that
`[cache]` holds: "Two keys in two tables", of "A key that timber does not know
makes the policy in force unreadable", and "No close key", of "The refusal of
an unknown key says what to write". They are not in this branch's specs, so this delta cannot modify them yet.
Task 4.1 adds them to the delta once they are here. Nothing else in that
change's specs disagrees with this one.

## Who writes and who reads the form

Read at each repository's `origin/main` on 2026-12-24, as this computer
holds it.

| where | what | changes |
|---|---|---|
| timber: `crates/timber-verify/src/policy/givens.toml:25`, `:31` | writes both keys | here |
| timber: `.config/timber.toml` | writes neither key and no length of time | nothing |
| timber: the page, the skill and the test repositories named in tasks.md | write or show the keys | here |
| `boomdrivedev/staging-lib`, `.config/timber.toml:21`, a test drive's publisher | `bound_to = "beta"` | the line becomes `promotes_from = "beta"` |
| the 14 other repositories with a `.config/timber.toml` (boom, boomdrive-cloud, boomdrive, crew, flume, headwater, millpond, plugin-openspec, rollway, sluice-action, sluice, timber-action, weir, `madswan-dev/dashboards`) | none writes `bound_to`, `soak_time`, `access` or `[cache]` | nothing |
| `boomdrivedev/timber-action`, `action/release.json` | names the timber that a job runs, `v0.24.6` | its `timber` and `assets`, once the release is out |
| boomdrive-cloud, `workers/control-plane/stores/timber/schema/v1`, `v3`, `v4`, `v5` | `bound_to` in `Declared`; the patterns of `soak_time` (`v4/shared.schema.json:40`, `v5`) and `access` | nothing; a released version never changes |
| boomdrive-cloud, `packages/store-tables/src/timber.ts`, `workers/control-plane/src/planning/timber.ts:141`, `packages/ui` | read `bound_to` of an event | nothing until the next version |
| timber: `plugins/herdr/lib/words.jq:130`, `:231` | reads `bound_to` of `timber status --json` | nothing |
| timber: a Nix module, and `timber init` | write neither key | nothing |

No other action, module for Nix, page or plugin reads or writes either key.
`boomdrivedev/blueprints` shows `bound_to` in dated research pages, which
stay as they were written.

**staging-lib needs one landing of its own.** Its job runs the timber that
the action names. Today's timber passes over `promotes_from` in silence,
which would leave its `stable` bound to no channel. This one refuses
`bound_to`. So the line and the timber that its job runs change together.
The planner places that landing.

## The order

1. weir's `main` holds `weir-duration`. Nothing that runs changes.
2. The unknown-key change is on timber's `main` with the policy reader that
   `b037dae9b` brought, and this change's bolt takes `main`. The build starts
   here.
3. This change lands, and timber is released. No job runs it yet.
4. staging-lib's line changes with the timber that its job runs, and
   `action/release.json` names the release. A `timber check` of the release
   over each repository's file comes first.

No event changes its form, so no cloud and no computer moves first.

**What a recorded soak waits for.** timber writes version 3 of `Declared`,
which holds no soak time and no access (`live.rs`, `claim_written`). In JSON a
length of time is a number whose field names its unit. So the next event that
holds a soak writes `soak_time_seconds`, a number, in a new version that the
cloud speaks in production first. Versions 4 and 5 stay as they are, and this
change builds nothing of it. An access has the same patterned text there, so
the change that records it settles it the same way.

To go back, a job names the earlier release, and staging-lib's line goes back
with it.

## Risks / Trade-offs

- [A repository that this computer does not hold names `bound_to`] → Its
  next publish is refused with the line to write, and `timber check` finds it
  before the landing.
- [An older timber reads a file with `promotes_from`] → One that holds the
  unknown-key change refuses it. One before that passes over it, which is why
  the order's step 4 is one landing.
- [A script reads `days` of the JSON] → None of ours was found.

## To check again before building

- That the bolt holds `crates/timber-verify/src/policy/keys.rs`, with `Keys`,
  `walk`, `Parsed::new`, `Parsed::older`, `Parsed::unknown_in` and
  `UnknownKeys`, and that `File::walked` still takes each raw table from the
  walked file. If it does not, stop short, naming it.
- That weir's `main` holds `weir-duration` with `parse_duration`,
  `DurationOptions::{new, min, max}` and `DurationError::suggestion`, and its
  words, which the snapshots here hold.
- The lines of "Each length of time in the file", and whether any new key of
  the file holds one.
- Every place that writes the old keys in a policy's text, in Rust strings
  too: `git grep -nE 'bound_to ?= ?|keep_days' -- crates plugins site .config`,
  and `key("bound_to")` in `crates/timber-command/tests/end_to_end/policy_file.rs`.
- Whether timber still writes version 3 of `Declared`. If it writes one that
  holds a soak time as text, a new unit reaches a pattern that refuses it:
  stop short, naming it.
- That `staging-lib`'s `.config/timber.toml:21` is still the one line, by the
  table above.
