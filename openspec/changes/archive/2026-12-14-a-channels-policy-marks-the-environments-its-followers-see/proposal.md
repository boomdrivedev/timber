# Proposal

## Why

A follow carries each version of the channel it follows, and the
accepted decision `a-follow-carries-where-the-publisher-runs-each-version`
says that each version names where the publisher runs it and since when,
and that a public repository shows its followers only the installations
that its policy marks for them. timber's policy file has no word that
marks an installation for a channel's followers, and timber's status
reads what each installation runs but never says, of a version, where it
runs. Both halves are timber's: the policy file is timber's to read, and
the reports that say what runs where are timber's records.

Source: `a-follow-carries-where-the-publisher-runs-each-version@ebf2411b90c9`,
on `who-may-follow-a-repository-is-set-by-its-visibility@c8d896b5c389`
and `a-drive-reads-another-drives-publishes-through-headwater@f56f509ef6b9`.

## What Changes

- **A channel names the installations its followers see.** A channel's
  table in force may name `followers_see`, a list of installations of
  the channel's component, such as
  `[channels.stable] followers_see = ["production"]`. A follow names one
  channel, so what its followers see is that channel's to say. A table
  that names none shows its followers no installation.
- **A `followers_see` outside its form is unreadable.** A value that is
  no list of text, or a name that is no installation of the channel's
  component that the file declares, makes the channels unreadable,
  naming the table, `followers_see` and the name. The givens' fragment
  names none: it knows no repository's installations.
- **The policy seam carries it.** Each channel of the channels answer
  carries the installations its followers see, in the order written,
  each once, as `followers_see`, left out where it names none. The
  policy carries it and acts on none of it: no move, apply, check or
  publish reads it.
- **Status shows it.** Each channel's line names the installations its
  followers see, and the JSON carries `followers_see` with the channel.
  The publisher's own status shows every installation, marked or not.
- **Each version names where it runs, and since when.** Each version of
  status's published part names each installation whose newest counted
  report names its index, with the time the target says it converged
  and the moment of the apply that reported it, as the installations
  part reads them; the text prints it beneath the version's line.
- **The site** says what `followers_see` names and does, and that status
  names where each version runs.
- **Boom** takes two decisions: how a channel names the installations
  its followers see, and how status reads where each version runs.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy-file`: a channel's table takes `followers_see`, read as a list
  of installations of its component; one outside its form is
  unreadable; the channels answer carries it.
- `seam-contracts`: each channel the policy answers carries the
  installations its followers see, written and read back as
  `followers_see`, and nothing acts on it.
- `conformance-suite`: the policy's group declares a channel whose
  followers see two installations, and a channel that names none.
- `channel-status`: each channel shows the installations its followers
  see, on its line and in the JSON.
- `installation-status`: each version that status shows names each
  installation that runs it, with its converged time and its apply's
  moment, on the command line and in the JSON.

## Impact

- `crates/timber-seams/src/policy.rs`: `DeclaredChannel` takes
  `followers_see`; `arbitrary.rs` draws it.
- `crates/timber/src/profiles/policy/file/`: `followers_see` read,
  checked and refused outside its form, with cases in `wrong/`.
- `crates/timber-core/src/status.rs`: each version shown takes where it
  runs; `crates/timber/src/commands/status.rs` prints it and the
  channel's `followers_see`.
- Every maker of `DeclaredChannel` in `timber-seams`, `timber-core`,
  `timber-fakes`, `timber-conformance` and `timber`.
- `crates/timber-conformance/src/seams/policy.rs`, the fake policy's rig
  and `crates/timber/tests/end_to_end/policy_file.rs`'s rig.
- `site/src/content/docs/guides/self-hosting.mdx` and
  `site/src/content/docs/guides/integrations/surfaces.mdx`.

## Out of scope

- The record of `followers_see` in timber's store. The cloud defines
  each event of timber's store, version 1 is stable and never changes,
  and version 3 is the one beta version
  (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`,
  `a-released-schema-version-never-changes`). It waits on
  boomdrive-cloud's change for
  `timbers-gate-and-signed-policy-are-version-3-of-its-store`, or a
  change after it, to take `followers_see` in `v3.Declared`'s channels,
  and then on timber's change that writes version 3, which records it
  with each channel of a landing's policy.
- The follow itself: the cloud's answer to a following drive, which
  shows a public repository's followers only the installations the
  followed channel names and a private repository's named drives every
  installation, and reads where each version runs from timber's store.
  It waits on boomdrive-cloud's change for
  `a-follow-carries-where-the-publisher-runs-each-version`, after the
  store records `followers_see`.
- headwater's and weir's reading of where a followed version runs: the
  bolt `a-rule-tests-where-a-followed-release-runs`.
- timber's served page and herdr pane drawing `followers_see` and where
  each version runs: each carries status's JSON as given, and a change of
  its own adds them to what it draws.
