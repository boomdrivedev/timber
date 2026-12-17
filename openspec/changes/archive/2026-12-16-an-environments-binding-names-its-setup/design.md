# Design

## Context

An installation's table holds `channel`, `policy`, `after`, `target`,
`runs`, `address`, `agents` and `approvers`, and the policy file profile
refuses any other key (`crates/timber/src/profiles/policy/file/mod.rs`,
step 4 of the read). `runs` is one key, `ci`, `kind` or `schedule`, read
by `applied_by_of` into `AppliedBy`, which the seam's
`DeclaredInstallation` carries as `applied_by` and which status copies
onto each `InstallationStatus` and prints as `applied by ci
github-actions`.

timber-action reads, from `timber status --json`, the one installation
that the dispatch names, and from it the version that it should run and
its `setup`: a string as one name, an array of strings as names in
their install order, and a `setup` left out, `null` or `[]` as none
(`timbers-action-installs-the-installations-setup-from-its-own-pins`,
proposed; timber-action's `readInstallation` in `action/src/timber.ts`).
It knows `proto` alone, and refuses any other name before verify and
before any download, naming the setups that it knows.

sluice reads the same word for a pool: `[pools.<name>] setup`, one name
or a list of names in the order of their install, each once, `[]` as
none, and refused on a CodeBuild pool
(`a-pool-names-the-setup-of-its-machines`, sluice's change
`sluice-runs-in-a-workflow-by-its-own-action`).

## Goals / Non-Goals

**Goals:**

- A repository names an installation's setup beside its `ci` binding,
  in the form a sluice pool names its own.
- `timber status --json` hands the setup to timber's action in the list
  form that the action reads.

**Non-Goals:**

- Knowing which setups exist, installing one, or entering one: the
  action's.
- Recording the setup in timber's store.

## Decisions

### 1. `setup` beside `runs`, on the installation's table

```toml
[installations.control-plane.staging]
channel = "beta"
runs = { ci = "github-actions" }
setup = "proto"
```

`setup` is a key of the installation's own table, beside `runs`, as the
accepted decision writes it
(`an-installation-applied-in-ci-names-its-setup`, its example). It joins
the keys that step 4 hands to `tables()` after `runs`, and the words of
the refusal of any other key.

- Not taken: `runs = { ci = "github-actions", setup = "proto" }`. A
  binding is one key and names no workflow, token or host
  (`an-apply-runs-wherever-the-operator-binds-it`), and `applied_by`'s
  form, `{ "ci": "github-actions" }`, is what status's JSON, the action
  and version 3's `Declared` installation carry; a second key in it
  changes all three.
- Not taken: a table `[installations.<name>.setup]`. A setup has nothing
  to write but its names; its release and digest are the action's pins.

### 2. One name or a list, each once, in sluice's form

`setup` reads as sluice's pool reads it: a string is one name; an array
of strings is names in the order of their install; `[]` names none, as
a `setup` left out does. A string of no characters, an array holding
anything but strings, an array naming one setup twice, and any other
value (a number, a boolean, a table, a date) are unreadable, naming the
installation's table and `setup`, and saying that a setup is one name or
a list of names in the order of their install, each named once. One
named twice names the name too.

The form is one design with one owner: `a-pool-names-the-setup-of-its-machines`
(point 1) gives it, and `an-installation-applied-in-ci-names-its-setup`
(point 1) reads an installation's `setup` "as a sluice pool names its
own". timber's reader cites it and keeps its words.

- Not taken: a name twice read once, as the action reads it. sluice
  refuses it, and a policy that names a setup twice holds a slip that
  its writer should see at landing, not in a job.

### 3. Names carried as written; the action knows the setups

The profile judges a setup's form and none of its names, as it carries a
kind's name and a scheduler's (`A kind's and a scheduler's names are
carried as written`). The action that installs a setup holds its
release and digest, in timber-action's `action/setups.json`, and so is
the one owner of which setups exist for an apply; it refuses a name that
it does not know, naming the setups it knows. A tool's action may
refuse a setup that the tool names
(`a-tools-action-reads-the-policy-from-the-tool`, proposed, "does not
break it").

sluice knows its setups by name because sluice enters them itself, a
`devenv` setup by `devenv print-dev-env`. timber installs and enters no
setup, so it keeps no list.

- Not taken: timber knows `proto` alone. A second list beside the
  action's; each new setup would need a release of both, and a timber
  older than its action would refuse a setup the action installs.
- Not taken: timber knows sluice's `proto`, `nix` and `devenv`. timber's
  action refuses `nix` and `devenv`, since an apply builds no Nix package
  (`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`),
  so the list would admit names that no apply installs.

### 4. Only an installation applied in CI names a setup

`setup_of(table, &inst.setup, &applied_by)` runs after `applied_by_of`.
It reads the form first (decision 2). Where the names are not empty and
`applied_by` is not `AppliedBy::Ci`, it refuses, naming the
installation's table and `setup`, and saying that only an installation
whose `runs` names `ci` names a setup: a kind's host and a scheduler's
machine keep their own tools. `setup = []` names none and is never
refused. sluice refuses a setup on a CodeBuild pool in the same way.

- Not taken: carry a setup on any installation. A kind's apply runs on a
  host of the drive and a scheduler's on the operator's machine, and
  nothing installs a setup there; a name that nothing reads would say
  otherwise.

### 5. The seam: `setup: Vec<SetupName>` on `DeclaredInstallation`

`crates/timber-seams/src/policy.rs` adds `text! { SetupName }`, the name
of a setup as the policy writes it, and gives `DeclaredInstallation` the
field `setup: Vec<SetupName>` under `#[serde(default, skip_serializing_if
= "Vec::is_empty")]`: the machine-readable form writes `setup` as a list
of names and no `setup` for none, and an answer written before reads as
none. The policy carries the setup and acts on none of it.

- Not taken: `Option<Vec<SetupName>>`. Two ways to say none, `None` and
  `Some(vec![])`, where the file has one meaning for both.
- Not taken: the setup inside `AppliedBy::Ci`. See decision 1.

### 6. Status hands the setup on the line and in the JSON

`InstallationStatus` gains `setup: Vec<SetupName>`, copied from the
declared installation beside `applied_by`, under
`#[serde(skip_serializing_if = "Vec::is_empty")]`. Status reads it from
the policy alone and reaches nothing that it names. The text adds the
part `setup` then the names joined by `, ` after the `applied by` part,
and nothing where there are none:

```text
  srv  behind on control-plane/beta: runs 0.2.0 (sha256:…) since 2026-11-05T09:00:00Z; should run 0.4.0 (sha256:…); applied by ci github-actions; setup proto
```

```json
{ "installation": "srv", "applied_by": { "ci": "github-actions" }, "setup": ["proto"] }
```

timber always hands the list form, never the string, so the action reads
one form from timber, though it reads a string too.

- Not taken: `"setup": []` for none, as `sluice job setup --json` prints
  it. Status writes no `applied_by` for an installation that names none,
  and the action reads a `setup` left out as none.

### 7. No record in timber's store

`DeclaredPolicy::of` copies no setup, and `PolicyInstallation` is
unchanged: version 3's `Declared` installation holds no setup and never
changes (`a-released-schema-version-never-changes`). The cloud starts
the job by workflow dispatch without the setup, and the action reads it
from status in the job. No drive store code changes.

### 8. The site

`targets.mdx`'s "What runs an installation's apply" gains a paragraph
and example for `setup` under the `ci` binding: its form, `[]` as none,
that only a `ci` binding takes it, that timber's action installs it from
its own pinned release and refuses a name it does not know, and that
`timber apply` reads nothing of it. `surfaces.mdx` says the line ends
with `setup` and its names after what runs its apply.

## Risks / Trade-offs

- [A setup's name is checked only when the job runs] → The action
  refuses an unknown name before verify and before any download, naming
  the setups it knows, and `timber status` prints each installation's
  setup, so a person sees it before a dispatch.
- [A landing that changes only a setup records no new policy] → The
  cloud reads no setup; status reads the setup from the policy at the
  landed head, never from the store.
- [An older timber refuses a policy that names `setup`] → As it refuses
  any key it does not know. A repository names `setup` once its pinned
  timber reads it, and timber-action reads none from a timber that hands
  none.

## Migration Plan

None. A policy that names no `setup` reads as before, and status's JSON
adds a key only for an installation that names one.
