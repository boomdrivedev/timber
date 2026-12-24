# Design

## Context

See proposal.md for why. What follows was read at `002f79285`, this
branch with main at `b037dae9b`. "To check again" at the end lists what a builder reads anew.

The policy file has one parser, `Parsed` in
`crates/timber-verify/src/policy/mod.rs`. It parses the text into `File`,
and serde passes over what `File` does not name. The binary's `PolicyFile`,
in `crates/timber/src/profiles/policy/file/mod.rs`, hands it the text of a
revision or of a checkout, and the check of a followed channel hands it the
text that a signed policy record names. Table by table:

| table | an unknown key today |
|---|---|
| the top level (`File`) | passed over |
| `[acceptance]`, `[layout]` (`AudienceTable`) | passed over |
| `[channels.x]` (`ChannelTable`) | passed over |
| `[[component]]`, `[version]`, `[build]`, `[build.outputs.x]`, a projection's table (`declarations.rs`) | passed over |
| `[signers.x]` (`timber-verify`'s `trust.rs`, `signer`) | a misspelled verifier is taken as the verifier; beside a right one, refused as a second verifier |
| `[adapters.x]` (`adapter/definition.rs`) | refused only where an installation names the adapter |
| `[installations.x]`, its `runs` and `agents`, `[roots.x]`, `[cache]`, `[workflow]`, `[upstream]`, an entry of a `require` | refused, with no closest key |

`[integrations]` and `[secrets]` are accepted forms
(`a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys@9fecc35b2274`,
`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`). No code
of timber reads either today, so both pass in silence. The same holds of
`approvals`
(`a-manual-gate-asks-for-a-number-of-approvals-one-unless-set@d5d2946e9ff6`).

### Which reads are of which revision

| read | revision | read as |
|---|---|---|
| a promotion, the policy's move, `after`, an apply, `timber status` and `timber policy` (`promotion.rs`, `follow.rs`, `after.rs`, `apply.rs`, `status.rs`, `in_force.rs`), the check of a move (`check.rs` and `landed.rs` of `timber-verify`), the component in `verify.rs` | the branch's head | in force |
| the check of a followed channel's moves (`followed/policy.rs` of `timber-verify`) | the one of the publisher's newest policy record | in force |
| the workflow's policy and `timber check` | the working tree | in force |
| a publish (`publish.rs`), the history that it carries (`carry.rs`), a rebuild (`record.rs`), a prune (`prune.rs`), a sync and its layouts (`render.rs`) | the one asked | in force where it is the head, older otherwise |
| a version's policy in `verify.rs`, after its tag is found | the version's own | older |
| a version's notes (`noted` in `notes.rs`, for the changelog of a status and for a rebuild) | the version's own | older |
| the counted policy (`counted.rs`): the first policy, the approvers at an earlier revision, what a signed policy is over | an earlier one | older |

`declared.rs` reads for whichever of these calls it.

A read at a judging revision below the head takes `older()`: the policy
there was in force when the version was judged, and what it says still
counts. The checks and the apply that read acceptance and output settings
at a judging revision find that operation on the seam.

## Goals / Non-Goals

**Goals:**

- One list of keys for each table, and one place that judges them.
- A read that forgets to say "older" is refused, never lenient.
- An older revision that reads today reads the same afterwards.

**Non-Goals:**

- A judgement of values. Each table's reader keeps its own.
- A general reader of settings files shared with other tools.

## Decisions

### 1. One walk over the parsed file

A new module, `crates/timber-verify/src/policy/keys.rs`, holds the
known keys of each table and one function that walks the parsed
`toml::Table`. It returns the unknown keys and the table without them. It
stands beside the parser, since `timber` depends on `timber-verify`, and so
a followed channel's check judges a file as its publisher does.
`CHANNEL_KEYS` and `INSTALLATION_KEYS` move there. So do the lists of an
adapter's definition, which `definition.rs` takes from there: the
definition's keys, those of `read` and `asking`, and a setting's `type` and
`default`.

The refusals that the walk replaces go: `InstallationTable.other`, both
`deny_unknown_fields`, and the unknown-key branches for `[cache]`,
`[workflow]`, `[roots.x]`, `runs` and `agents`. `definition.rs` keeps its
own, since it also reads definitions that are not in the policy, and the
givens' fragment keeps its own words for its `[cache]`.

- Not taken: `deny_unknown_fields` on each struct. It names one key at a
  time and no closest one, it cannot leave a key out for an older revision,
  and serde does not take it beside `flatten`.

### 2. What the walk leaves alone

- The names that the writer chooses, and `target` whole.
- A key read only to refuse it: the table that `[installations]` replaced;
  `on_each_publish`, `held`, `on`, and `branches` off a pattern; `bound_to`
  in `[acceptance]` and `[layout]`; `require` in `agents`. Each is on its
  table's list, marked as never offered. `[upstream] bound_to` has no words of its own today, so
  it is an unknown key.
- A table under `[channels]` or `[installations]` that `tables` refuses in
  its own words, such as one of a component that the file does not declare
  or one that names its `component` by a key. The walk judges a table as a
  channel's or an installation's exactly where `tables` reads it as one.
- A value of the wrong form, which its reader refuses.

`[signers.x]` knows `kinds`, `checks`, `installations` and the verifiers
`ssh`, `workflow`, `passkey` and `kms`. The walk judges them for the policy
alone. In an older revision, an unknown key that stands where a signer's
only verifier stands is named, and its text is still read as the
verifier's, as it was when that policy was in force. Without it the signer
could not be read, nor the file, and a later revision would become the
first policy. `timber_verify::trust::signer` stays as it is, since it also reads
the trusted root of an export.

### 3. The closest key

The closest is the known key of the same table with the fewest edits, by
`strsim::osa_distance`, where the edits are at most a third of the unknown
key's length, and at least one is allowed. Of two as close, the first in
the table's list. `strsim` 0.11.1 is in the lockfile through clap, and
builds for WebAssembly.

The words, for a channel:

```text
[channels.stable] names aprovers, which timber does not know: write approvers in its place
[cache] names colour, which timber does not know: [cache] holds keep_days
the file names [chanels], which timber does not know: write [channels] in its place
[integrations] is a setting that this timber does not know yet: remove it until the timber that runs reads it
```

A table inside an array is named by the way to it, `[acceptance] require`
or `[[component]] web`, and every other table by its header, such as
`[installations.live.runs]`. An installation's list keeps today's sentence that a target's own settings
sit in the target's table.

The "not yet" list holds `[integrations]`, `[secrets]` and `approvals`.
`approvals` is there because the closest key would be `approvers`, which is
wrong advice. The change that builds one moves it to its table's list.

### 4. In force refuses, older leaves out

`Parsed` parses the text to a `toml::Table`, walks it, and then:

- **in force**: any unknown key makes the whole file unreadable, with every
  key in one answer, a line each. The whole file, and not one part, because
  a misspelled table belongs to no part.
- **older**: `File` is read from the text as today, for the parser's words
  and the signers' order. Each table that it holds raw is then the walked
  one, without the unknown keys.
- **`timber check`** (`read_in`): the parts are judged as an older
  revision's are, and the keys are answered as a list of their own,
  `PolicyFile::unknown_in`, which is there also where the rest of the file
  cannot be read, so one refusal hides no other.

### 5. The seam says "older"

The `Policy` trait gains two operations:

- `older()`: the same policy, whose answers of a revision leave out unknown
  keys. It is a `Box<dyn Policy + '_>`, so each core function that takes
  `&dyn Policy` takes it as it is.
- `unknown_keys(revision)`: a list of `UnknownKey { revision, table, key,
  instead }`.

Neither has a default body, so each implementor says what it does. The
plain answers stay strict: a caller that forgets `older()` is refused, and
a person sees it.

- Not taken: the profile asks git whether the revision is the head. The
  trait is asked of a revision and knows no branch.
- Not taken: lenient answers, with a check at each read in force. A
  forgotten check would let `aprovers` through again.

### 6. Which one a caller takes

One function in the core's `declared.rs` gives the policy for a `Landed`
that a command was asked for: the plain one where `history.head(branch)` is that revision
or cannot be read, `older()` otherwise. A publish, a rebuild, a prune, a
sync and the render of a served layout's miss use it, once each, and hand
the result down; `prune`, `sync_checkout` and `miss` gain the `History`
for it. The reads in the table above that are always older call
`older()` themselves. `first_counted` in the profile reads each revision as
older inside.

A counted policy read strictly would do harm: an unknown key in the first
policy would make a later revision the first, and so change who may sign.

### 7. The answers

`unknown_keys` is one list on each answer: `Publish`, `Rebuilt`, `Pruned`,
`CheckoutSynced`, `Verified`, `Overview`, which is the whole of a status,
and `Counted`. A move's and an
apply's answer carries the list wherever it carries `waits`, from the same
`Counted`. `PolicyHeld`, the answer of `timber policy --signed`, carries the
keys of the revision that the signed policy is over, and those of the
counted policy whose approvers its signer is counted among, for each channel
that it moves. The policy's move, for `timber follow` and the follow of a
publish, carries the keys of the counted policy that it works out where the
drive store holds none of the channel's chain and the chain attached in the
store holds a person's move. Serde leaves it out where it is empty, so no answer of a clean
policy changes. The text has a line for each key:

```text
left out of the policy at 3f2a91c0: [channels.stable] aprovers, which timber does not know (approvers is the closest)
```

`Counted` names the keys of the one revision that counts, not of each that
the search passed. The event of a declared policy in the drive's store
keeps its form.

An answer that the server gives in a package manager's own form names no
key: a served layout's miss renders the layout under the policy that
`AskedPolicy` gives, and the package manager's form has no place for the
keys. A person reads them in timber's own answers.

### 8. No new claim

The accepted rule holds all that guides other work. The lists, the
distance and the seam's two operations are this change's own.

## Who writes and reads the form

The form gains no key. The settings files are written by hand, one in each
repository, and timber is the one program that judges them. timber runs in
a job through `boomdrivedev/timber-action`, whose `action/release.json`
names the timber that it installs, `v0.24.6` when read. Tests and release
scripts in several repositories read single keys of their own file. They
refuse nothing, so none changes. The action hands timber's JSON on, and a
field that it does not know changes nothing for it.

The files at each `origin/main` were read on 2026-12-23 with a script that
approximates the walk. It covered neither `runs` nor `[adapters]`, so it
is a forecast and not the proof. Task 5.1 is the proof.

- 15 of the 16 hold no unknown key.
- One is refused, and today's timber refuses it already: `.config/timber.toml`
  of `madswan-dev/dashboards`, line 32, holds the table that
  `[installations]` replaced. Line 32 becomes
  `[installations.dashboards.deneb]`. Lines 33 and 34 stay.
- The open branches of those repositories, as far as this computer holds
  them, have none either.

The order, so that nothing stops:

1. This change lands, and timber is released. No job runs it yet.
2. The built timber checks each file (task 5.1), and each file that it
   refuses is mended in its own repository.
3. `action/release.json` names the new release. From then on, jobs refuse.

No record, event or stored file changes its form, so no cloud and no
computer has to move first. Going back is naming the earlier release.

## Risks / Trade-offs

- [A landed file with an unknown key stops publishes, moves and applies of
  that repository] → That is the accepted rule. `timber check` in a
  repository's gate finds the key before the landing, and the words say
  what to write.
- [A new key is read but not put on its list] → The first test that writes
  the key is refused, since tests read through the same walk.
- [An older policy with `aprovers` counts with no approvers named] → It
  counted so before. The answer now names it.
- [The host's copy of the branch is behind, and an old head is taken as in
  force] → The read is refused, which is the safe side.
- [Another open change adds a key to the policy, such as those for the
  checks that a channel requires] → Whichever lands second puts its keys on
  the lists of `keys.rs`, or takes them there in its merge.

## To check again before building

- The line that a table is on in "Context", above all whether
  `[integrations]`, `[secrets]` or `approvals` is read by then. One that is
  read leaves the "not yet" list and this change's spec.
- The keys of `ChannelTable`, `InstallationTable`, `RawComponent`,
  `RawRule`, `Entry` and `definition.rs`'s lists: `keys.rs` takes them as
  they are then.
- The verifier key of each signer profile that a policy may name.
- Each call of the policy seam in `crates/timber-core/src`, against the
  table of reads: `grep -rnE "policy_for\(|\.channels\(|\.installations\(|cache_kept\(|declarations\(|signed_over\(|first_counted\(|policy_at\(|channels_at\(|declared\("`.
- The implementors of `Policy`: `Parsed` and the profile, the fake,
  `Watched` in the conformance crate, `OneUnreadable` in the core's tests,
  `Judged` in the parser's and `TimbersOwn` in the profile's.
- The release that `action/release.json` names, and line 32 of the file to
  mend.
