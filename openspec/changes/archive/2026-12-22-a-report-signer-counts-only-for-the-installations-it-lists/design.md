# Design

## Context

See proposal.md for why. The design builds points 1, 2, 3, 5 and 6 of
`a-report-signer-that-names-installations-counts-only-for-them@896bf84142b5`,
and rests on `a-claim-counts-only-through-a-signer-the-policy-names` and
`a-report-is-signed-only-by-the-applying-host-beside-its-index@2cc748cace98`.

What stands at `1b17818bd`:

- `timber_verify::trust::signer` reads a `[signers.<name>]` table for the
  policy file and for an export's trusted root. Every key besides `kinds`
  and `checks` is a verifier, and a table has exactly one.
- `AtRevision::new` of the policy file's profile reads every signer once,
  for every operation. The declared installations are known only in
  `resolve`, which the channels, the installations and a channel's policy
  run.
- `tell_run` in `crates/timber-core/src/verify.rs` decides whether a
  claim counts, from the maker's kinds and checks. Verify, `newest_of`, a
  soak and each check of a move tell through it.
- `reporters` in `crates/timber-core/src/after.rs` lists the signers whose
  kinds hold `report`. Apply, status and `timber follow` hand the one list
  to `newest_of` for every installation.
- `channel_policy` puts that list in each report or soak an `after`
  channel requires.
- A report's body names its installation and its component, which is
  `repository` (`REPOSITORY_COMPONENT`) where the file declares none. No
  declared component may take that name.

## Goals / Non-Goals

**Goals:**

- One reader of the key, and one predicate of what a signer's list
  counts, which every reader of a report asks.
- A policy with no list is answered, written and recorded byte for byte
  as before.

**Non-Goals:**

- A change to who signs a report, or to where it is attached.
- A change to how a channel's `require` treats a signer that may not
  claim the kind required.

## Decisions

### 1. The listing carries the entries as written

`NamedSigner` gains one field, skipped in JSON where none:

```rust
/// The installations its reports count for, each as the policy writes
/// it, `<name>` or `<component>.<name>`; none, every installation.
#[serde(default, skip_serializing_if = "Option::is_none")]
pub installations: Option<Vec<String>>,
```

and one method, the only place that compares an entry:

```rust
/// Whether the policy lets it claim a report of `installation` of
/// `component`.
pub fn may_report(&self, component: &ComponentName, installation: &InstallationName) -> bool
```

It is true where `kinds` hold `report` and either no list is named or an
entry is `<component>.<name>`, or is `<name>` and the component is
`REPOSITORY_COMPONENT`.

- Not taken: an entry parsed into a component and a name. The shared
  reader does not know whether the file declares components, so it cannot
  tell which part a dot separates.
- Not taken: an empty list for every installation. A trusted root may
  hold an empty list, and it would then read as its opposite.

### 2. One reader of the key

`trust::signer` sets `installations` aside with `kinds` and `checks` when
it looks for the verifier, and reads it as a list of text. A value of
another form is unreadable naming the table and `installations`, for both
files. It judges nothing else, since a trusted root declares no
installation. The words that say a table names no verifier, or two, name
the three keys of reach.

### 3. The policy file refuses a list out of form, in every operation

`AtRevision::new` checks each signer that has a list, after it reads the
signers, so every operation of the policy refuses the file alike. In this
order, each unreadable naming `[signers.<name>] installations`:

1. `kinds` lack `report`: the words say the list narrows reports alone.
2. The list is empty: the words say to name an installation, or to leave
   the key out for every installation.
3. An entry is no installation the file declares: the words name the
   entry and the form an entry takes in this file.

The declared installations are the names that `tables` finds under
`[installations]`, by the same function and keys as `resolve`, so the two
read one form. The keys become a constant that both use. Where the file
holds the table of before, or its installations' tables break their form,
the answer is that table's words. The tables are read here only where a
signer has a list, so a file with none answers as before.

- Not taken: the check in `resolve`. The policy for acceptance and for a
  layout never resolves the channels, and would answer from a list that
  the channels refuse.

### 4. A channel's policy names only the signers that count

`channel_policy` takes the channel's component. For a report or a soak
that an `after` requires, it lists the signers where `may_report` holds
for that installation, and none where none does, as today where no signer
may claim a report.

For a soak written in a `require`, `claims_of` answers unreadable where a
named signer has a list and that list lacks the soak's installation. The
words name the channel's table, the signer and the installation. The
person wrote both names, so timber never drops one silently.

### 5. The core asks one predicate, in two places

- `tell_run` counts a report only where its maker's `may_report` holds for
  the installation and component of the report's body. A report whose body
  is no report's counts through no signer with a list. This narrows
  verify, a soak and each check of a move, whatever list they hand it.
- `newest_of` first keeps the reporters that count for the installation of
  the `Reports` it is handed, and tells the reports through those alone.
  So a signer listed for another installation is never asked, and a key
  that this host cannot read for production leaves staging's status
  readable. Status, apply and `timber follow` hand it the list that they
  hand it now.

Where no reporter is left, `newest_of` answers absent as now. Its words
say that the policy lets no signer claim a report, where none may, and
that it lets no signer claim a report of that installation otherwise.

- Not taken: the filter alone. Verify and a check of a move do not pass
  through `newest_of`.
- Not taken: the predicate in `tell_run` alone. A report would be told
  through signers that cannot count, and one of them unread would make the
  answer unreadable.

### 6. Apply says where its own report does not count

`Applied` gains `uncounted: Option<SeamResult<SignerId>>`, skipped in
JSON where none. It is set only where this apply signed a report. It holds
the host's signer where no reporter of that id counts for the
installation, and the policy's own answer where the reporters cannot be
read. The report is signed, recorded and attached before it is asked, and
the exit does not change. The text prints it beneath the report:

```console
  report: sha256:5b0c…
    not counted: the policy lets host claim no report of production of control-plane
```

It covers a signer whose `kinds` lack `report` too: the report counts for
nothing in either case. A second apply signs again, as the rule on an
installation already running the head has it.

- Not taken: the report left unsigned. The host that applied is the one
  party that observed it, and a later policy may count it.
- Not taken: an exit of its own. The installation converged.

### 7. The fakes and the suite

The fake policy narrows the signers of each report an `after` requires by
`may_report`, as the file's profile does. The policy's group gains one
scenario, over a rig's `soaking`, whose reporters may carry a list. The
file's rig writes the list in each signer's table.

### 8. No claim is proposed

The accepted decision holds every rule that guides other work. The choices
above are how this change builds it.

## Risks / Trade-offs

- [A policy takes the key before every timber that reads it knows it.] →
  An older timber answers unreadable and applies nothing. The guide says
  to move each host and job first.
- [A new field breaks each literal of `NamedSigner`, in about sixty
  files.] → The compiler names each; the first task adds
  `installations: None` to them all, in one commit.
- [Where names hold dots, `a.b` with `c` and `a` with `b.c` are written
  alike.] → An entry would then count for both. No name in use holds a
  dot, and timber writes such an installation's own table in the same
  ambiguous form in its answers.
- [An apply by a host that may not report prints a new line.] → The line
  is true today and unsaid. The exit and the rest of the answer stay.

## Migration Plan

Nothing is migrated. A rollback reads a policy with no list as before, and
a policy with one as unreadable, so a repository removes its lists before
it rolls timber back.
