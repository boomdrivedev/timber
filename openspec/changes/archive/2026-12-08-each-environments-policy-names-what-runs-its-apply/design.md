## Context

See proposal.md for why. The decision
`an-apply-runs-wherever-the-operator-binds-it` (items 2 to 9) gives the
three forms of `runs` and what each starts; the narrative
`how-timber-applies-an-environment` gives the examples, and
`the-core-starts-nothing-after-an-offer-or-a-landing` keeps the core
from starting any of them.

What is built that this change stands on:

- The policy file profile reads an environment's table in
  `crates/timber/src/profiles/policy/file/mod.rs`, step 4 of its read:
  `EnvironmentTable` holds `channel`, `policy`, `after`, `target` and
  `approvers`, with every other key in `other`, refused naming the
  table and the key. `target_of` reads `target` as a table of one key
  whose value is a table, and refuses it in `TARGET_FORM`'s words.
- `profiles/policy/file/wrong/` holds one policy file for each kind of
  refusal, read by `each_wrong_policy_file_answers_as_its_snapshot`,
  each answer an insta snapshot
  (`wrong-input-is-one-table-of-cases-for-each-input`).
- `DeclaredEnvironment` in `crates/timber-seams/src/policy.rs` is the
  policy seam's answer for one environment: its name, the channel it
  follows, whether it waits, its approvers and its `TargetTable`. Its
  JSON is the machine-readable form, and
  `an_environment_reads_back_with_its_targets_settings_or_none` holds
  it.
- The core's status (`crates/timber-core/src/status.rs`) makes one
  `EnvironmentStatus` from each `DeclaredEnvironment`. Its `runs` field
  is what the environment runs, read from its newest counted report.
  `crates/timber/src/commands/status.rs` prints each environment on a
  line of parts joined after its state, and `--json` writes the core's
  answer.
- The policy's seam group in `crates/timber-conformance/src/seams/policy.rs`
  declares environments through `Declares`, run over the fake policy
  (`the_fake_policy_keeps_the_policys_contract`) and over the policy
  file in the binary tier (`policy_file::the_policy_group_over_the_policy_file`,
  whose rig writes the file in `environments_file`).
- The apply group in `crates/timber-conformance/src/core/apply.rs`
  applies `cache` over the fakes; later scenarios go below its marker
  line.
- flume reads a kind's name as `review`, `review@2`, `acme/review` or
  `acme/review@2`, in its kinds profile's reader, and its core carries
  the name as given (flume's `KindNamed`).

## Goals / Non-Goals

**Goals:**

- One reader of `runs`, the policy file profile's, whose answer every
  other reader takes.
- A `runs` that would name a workflow, a token or a host cannot be
  written.
- Apply, the policy's moves and the report stay as they are for every
  binding.

**Non-Goals:**

- Anything that starts an apply: the cloud's compare, its dispatch and
  its offer, and the job that timber's setup writes (proposal, out of
  scope).
- Checking that the CI job exists, that a host can take the kind, or
  that the scheduler runs.

## Decisions

### D1. `runs` is a table of one key whose value is a name

```toml
[environments.control-plane.production]
channel = "stable"
runs = { ci = "github-actions" }    # or { kind = "timber/apply" } or { schedule = "dagu" }
```

`runs` takes the decision's form as written: a table of exactly one
key, `ci`, `kind` or `schedule`, whose value is a non-empty string. The
reader checks, in order: `runs` is a table; each key is one of the
three, an unknown key refused naming `runs.<key>`; there is exactly one,
none refused naming `runs` and two or more naming each `runs.<key>`; its
value is a string, else refused naming `runs.<key>`; the string is not
empty; and a `ci` names `github-actions` (D2). Every refusal says
`RUNS_FORM`: a binding is `runs` with one of `ci`, `kind` or
`schedule`, whose value is a name, and names no workflow, token or host.
The refusal makes the channels and the environments unreadable, as a
broken `target` does, since one table in force answers both.

A closed set of keys is how "names no workflow, token or host" holds:
there is no key to write one under. The path not taken is a table that
admits more keys, such as `workflow` beside `ci`, which the decision
rules out (item 3), and which would put a CI's own file into the policy.

### D2. `ci` names `github-actions` alone

`github-actions` is the one CI service whose job the cloud starts
(`the-cloud-reaches-github-through-the-one-boomdrive-app-in-every-stage`,
`timber-runs-in-a-ci-job-by-its-own-action`). Any other is refused,
saying a CI service the cloud does not start is bound as a `schedule`
(the decision's item 6). The reader holds the list as one constant,
`CI_SERVICES`, so a service the cloud comes to start is one entry.

Not taken: carrying any word as written. A `ci = "gitlab"` would read,
the cloud would start nothing for it, and the environment would never
converge with nothing saying why.

### D3. A kind's name and a scheduler's name are carried as written

flume owns a kind's name: its kinds profile's reader parses it, and
flume refuses a launch of a kind it cannot read. timber carries the
`kind` value as written, refusing only an empty one, so the two tools
keep one reader of a kind's name (the family's rule of one owner). A
`schedule` value names the operator's scheduler for a person to read:
nothing starts it and nothing reads it, so any non-empty name is
carried.

Not taken: timber parsing a kind's name as flume does, a second reader
that would drift from flume's; and a closed list of schedulers, which
would refuse a scheduler for no reason that any tool has.

### D4. An environment that writes no `runs` stays readable

An environment with no `runs` is answered with none. Nothing starts its
apply; it converges when someone runs `timber apply`. Every policy file
written before this change, and every environment applied only by
hand, stays readable.

Not taken: requiring `runs` on every environment. A missing `runs`
would make the whole policy unreadable, the channels with it, so every
repository with an environment would stop publishing until it wrote one.
Requiring it later is one refusal in the reader, once the cloud starts
applies and every repository names its binding.

### D5. The seam's type is `AppliedBy`, written as the file writes it

In `crates/timber-seams/src/policy.rs`:

```rust
/// What runs an environment's apply, as the policy writes `runs`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppliedBy {
    Ci(String),
    Kind(String),
    Schedule(String),
}
```

`DeclaredEnvironment` gains
`#[serde(default, skip_serializing_if = "Option::is_none")] pub applied_by: Option<AppliedBy>`.
serde writes each variant as one key, `{"ci": "github-actions"}`, the
file's own form, and an answer written before reads as none (57).

The name is `applied_by`, not `runs` and not `binding`. Status's
`EnvironmentStatus` already has `runs`, what the environment runs, and
"binding" is already the host's binding of the seams and a channel's
`bound_to`. One name serves the seam's answer and status's.

### D6. Status carries `applied_by` and prints it as a part of the line

`EnvironmentStatus` gains `applied_by: Option<AppliedBy>`, copied from
the `DeclaredEnvironment`, skipped in JSON where none. The text adds a
part, `applied by ci github-actions`, `applied by kind timber/apply` or
`applied by schedule dagu`, after what its channel moves on, and none
for an environment that names none, so every line printed before is
printed the same.

Not taken: `applied by hand` for an environment that names none. It
would change every status line printed today, and says nothing that the
absence does not.

### D7. Apply and publish read nothing of it

The core's apply finds the environment, its target and its channel as
before, and never reads `applied_by`. No command starts what it names
(`the-core-starts-nothing-after-an-offer-or-a-landing`). The apply
group's scenario and a core publish test hold this.

### D8. The claim proposed

The reader's choices, D1 to D4, are timber's reading of the decision,
and a later reader would not find them obvious. One claim records them,
proposed to Boom as a decision citing
`an-apply-runs-wherever-the-operator-binds-it`, with this change as its
provenance: a binding of one key, `ci` naming `github-actions` alone, a
kind's and a scheduler's names carried as written, and an environment
with no `runs` readable, each with the path not taken.

## Risks / Trade-offs

- [The adapter change, `timber-meets-a-system-through-an-adapter-definition`,
  adds a field to `TargetTable` while this one adds one to
  `DeclaredEnvironment`, and both touch the same makers] → each field
  has a serde default, so neither breaks the other's JSON; whichever
  lands second adds the other's field to the makers it writes, a
  conflict of lines and no conflict of design.
- [The cloud reads `applied_by` from an answer timber writes] → the
  form is the file's own and is held by the seam's round-trip test; a
  new form adds a variant and changes no existing one.
- [An environment bound to `ci` is also applied by hand on a laptop] →
  every binding is level-triggered: the cloud's next compare finds the
  environment at its channel's head and starts nothing.

## Migration Plan

Nothing to migrate: a file with no `runs` reads as before, and an
answer written before reads as naming none. A repository adds `runs` to
an environment when the cloud or its scheduler is to apply it.
