# Design

## Context

See proposal.md for why. What shapes the approach, by name, at this
bolt's head:

- `applying` in `crates/timber-core/src/apply.rs` reads the landed head,
  the installation with its table, the target, the channel's head and its
  move, judges the claims, and then asks the target `desired`, `current`
  and, where the two differ, `apply`. It builds one `Installation` whose
  `settings` are the head's table, and hands it to each question.
- `locate` in the core's `check.rs` checks that the version's revision is
  landed and drops the `Landed` it gets. `Landed::judging()` in
  `timber-verify`'s `landed.rs` answers a `landed::Judging`: the revision
  its landing names, or its own where it names none. `check::Judging` is
  another type, `timber-verify`'s too, of the claims judged, which a
  reader with no repository uses.
- `Policy::installations` reads through `&dyn At` helpers of `landed.rs`.
- An adapter definition types a setting `string`, `boolean` or
  `outputs`. `cloudflare_workers`' `archive` and `nix_cache`'s `list` are
  strings, so nothing in the code tells that they name outputs.
- Dash0 (`dashboards`) and the clan push (`closure`) read their tables in
  code of their own, with no definition.

These claims bind it, at the versions accepted now:
`the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`,
`a-github-release-target-runs-gh-with-a-token-read-at-use@c4eaa2fadd46`,
`the-policy-names-the-artifacts-each-claim-is-asked-of@4376f882d3f7`,
`timber-meets-each-system-through-an-adapter`,
`each-seam-is-reached-through-one-interface`,
`timber-keeps-no-credential`.

## Goals / Non-Goals

**Goals:**

- One reading, in the core, for every target; no adapter's name and no
  setting's key in the core.
- A setting renamed later needs no change to this code.

**Non-Goals:**

- Telling a list that names no declared output when the policy is read.
- Showing, in an apply's normal answer, the revision each setting was
  read at. The absent and the unreadable answers name it.

## Decisions

### 1. A definition types one output's name `output`

`Kind::Output` and `Typed::Output(OutputName)` stand beside `Outputs`,
under the same rule of an output's name. Its default may name
`{{component}}` and `{{installation}}`, as a string's does, and the
filled name is checked where the table is read, since only there is it
known. It fills a placeholder wherever a string setting may, so
`{{archive}}` and `{{list}}` stay as they are in the two definitions.

`Adapter::outputs()`, which finds the file artifact of each output before
a run, covers both kinds. `nix_cache.toml`'s script keeps its own check
of `list`: it costs nothing, and its tests hand it the definition with
`list` typed `string`, so timber's check does not answer first.

*Alternatives:* a mark beside `type = "string"` (`names = "output"`)
gives two ways to say what `outputs` already says by its type. Typing
`archive` as `outputs` with one name makes a list where the runs need one
argument.

### 2. A target says which of its settings name outputs

`Target::outputs(&self, installation: &Installation) ->
SeamResult<Vec<OutputSetting>>`, with

```rust
pub struct OutputSetting {
    pub key: String,
    pub required: bool,
    pub names: Vec<OutputName>,
}
```

It answers every such setting, an empty list too, in order by key, with
the names after defaults. It reads the settings alone, as `credentials`
does, and is unreadable as `desired` is.

| target | what it answers |
|---|---|
| an adapter | each setting of the kind `Output` or `Outputs`; `required` where the definition gives no default |
| Dash0 | `dashboards`, required |
| the clan push | `closure`, required |

The method has no default body, so the compiler finds each implementor,
the tests' own among them.

*Alternatives:* the core reading the adapter's definition itself leaves
out Dash0 and the clan push, and puts a profile's file format in the
core. A list of keys in the core breaks at each rename.

### 3. The core makes the table the target is handed

A new module, `crates/timber-core/src/output_settings.rs`, does this in
`applying` after the claims are judged and before `desired`:

1. Ask `target.outputs` of the head's installation. None: hand the head's
   settings on, and read no other policy.
2. Take `Gathered::judging()`, which answers `Landed::judging()` of the
   version's `Landed`, kept in `Located` by `locate`, so no second landed
   read is made.
3. Where the judging revision is the landed head itself, the head's
   settings are the answer.
4. Read `policy.installations` at the `landed::Judging`. Find the same
   component and name whose table names the same `profile`. The policy
   absent there, no such installation or another profile: the head's
   settings.
5. Otherwise, for each output setting of step 1:

   | in the judged table | required | handed |
   |---|---|---|
   | given | either | the judged value |
   | not given | no | the key left out, so the default holds |
   | not given | yes | the head's value |

6. Where a value was taken, ask `target.outputs` of the table so made.
   The head's table read well in step 1, so an unreadable answer here is
   of a judged value, and the core adds the judging revision to its words.

It answers the `Installation` for every later question, and for each
output setting its names and the revision it was read at.

"The same target" is the same adapter's name. The definition is the
head's, since it is no setting that names an output.

The last row keeps an apply working across a rename of a required key:
the judged table names the old key, which the head's target does not
read. The files are then the head's, and decision 4 still stops one the
version lacks.

A policy at the judging revision that cannot be read stops the apply.
Reading the head in its place would hand the target other files than the
accepted rule names, with no word of it.

*Alternatives:* handing the target both tables makes each target merge
them. Taking the judged table whole would take its credential and its
address from an old revision, which the accepted rule forbids.

### 4. The core answers absent before the target is asked to apply

Where `current` is not `desired`, and before the drive store is let go,
the core looks up each named output's file in the version's index. The
first that is not there makes the answer absent:

```text
the store (registry registry.example.com/acme) holds no output docs.tar.gz in version 1.2.0 of site, which the installation docs names in archive at 7b0e3d9
```

Absent is recorded nowhere, as every other absent answer of an apply is.
An installation that runs the version already answers so without the
lookup: nothing is about to be applied, and today's answer stands.

`IndexMeta::file_of(&OutputName) -> Option<&Artifact>` and the name of the
file ecosystem, `FILE`, go to `timber-seams`, beside `NOTES`, since the
core cannot use a profile's module. `file_artifact.rs` uses them.

Each target keeps its own lookup: the conformance suite and a test hand a
target a version with no core before it.

*Alternative:* the targets answering absent themselves leaves each to
name a revision it does not know.

### 5. The fakes and the conformance groups

`FakeTarget::names_outputs(key, required)` says which settings name
outputs; the fake then reads the handed settings, so a test sees the
merged table by what the fake answers and records. A test that sets none
sees no other policy read, so the tests that stand keep passing. The
calls that tests compare whole gain `TargetOp::Outputs`; the helper that
lists them drops it, as `origin/main`'s drops `TargetOp::Credentials`.

`TargetRig` gains `output_settings()`, an installation and the settings
its target answers for it. The fake policy's `declares_at` and the fake
landing's `land_judged` already script a policy at a judging revision.

## The head this is built on

The bolt at `823c1cbcc`, which holds `origin/main` at `b037dae9b`:

- **`apply.rs` reads the whole policy first.** `reading.rs` runs before
  the claims are judged, and asks each target `credentials` with the
  head's settings. Decision 3 stays after the claims are judged, and does
  not go into that reading.
- **Credentials are read between `desired` and `current`** and handed to
  `current`, `apply` and `report` as `&Given`. Step 6's table goes to
  each of them, and `outputs` takes no `Given`. The credentials come of
  the merged table, which holds the head's names of them.
- **`timber check` reads each installation's settings** through
  `credentials`, so it refuses a badly formed output name of the type
  `output` with no second check.
- **`cloudflare_workers.toml` has a `read`** beside its runs. Only
  `archive`'s type changes.
- **The lookup of an output's file stood in the binary alone**, in
  `file_artifact.rs`, and `FILE` with it. `timber-seams` holds both now,
  as decision 4 says.
- **Specs.** Each MODIFIED requirement holds the text of its spec at this
  head but for this change's own lines.

Two changes that touch the same reading are not in this head:

- `timber-refuses-a-key-that-it-does-not-know` gives the policy seam an
  `older()` reading and an answer's `unknown_keys`. Neither is here, so
  the read at the judging revision is a plain `policy.installations`.
  Whichever of the two lands second makes that read take `older()` where
  the judging revision is not the head. No key is added to
  `.config/timber.toml` here: `output` is a type in an adapter's
  definition.
- `timbers-checks-read-acceptance-at-the-judging-revision` needs the
  version's `Landed` out of `locate` too, and uses `Located`'s field.

## Risks / Trade-offs

- [A second policy read per apply] → only where a target names outputs
  and the judging revision is not the head; it is a local git read.
- [An old judging revision whose policy file today's timber cannot read
  stops an apply] → the answer names the revision, and a new landing's
  version is judged under a later one.
- [A person changes a list and expects the next apply to follow] → the
  guide says that the change holds from the next landing's version on.
- [A repository's own adapter types an output's name as `string`] → it is
  read at the head, as now, until its definition says `output`. The guide
  says so.
- [`list` and `archive` refuse names they took before] → no output can
  have such a name, so no version ever held a file for one.
