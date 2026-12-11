# Design

## Context

See proposal.md for why. The term `installation@f721298b59c3` replaces
environment and environment kind in timber. Where the statement's
vocabulary (its section 3) and the term disagree, the term wins; the
statement is not amended (`new-design-goes-into-boom-not-blueprints`).

The old word sits in five kinds of place, and each needs its own answer:

| where | written by | kept where | example |
|---|---|---|---|
| the policy file, an adapter's definition | a person | a repository or a host | `[environments.prod]`, `{{environment}}` |
| the store's version 1 events | timber | each host's store and the cloud's copy | `Reported.environment` |
| a report claim's body | timber, signed | the store, beside the index | `{"environment": "srv", ...}` |
| a Dash0 marker's record | timber | the dataset in Dash0 | `"environment": "deneb"` |
| code, specs, words, JSON, documents | timber's authors | this repository | `EnvironmentName`, `timber apply <environment>` |

The word in another sense stays: a process's, a shell's or a run's
environment of variables, NixOS's `environment.*` options and its
`set-environment` file, GitHub's deployment environment, AWS's
credential chain. So does a claim's name: a claim is cited by the name
Boom gives it (`claims-cite-claims-by-name`), and four that timber
cites hold the old word, among them
`an-after-channel-moves-only-to-what-every-environment-last-reported`.

The crates depend in one order: `timber-seams`, then `timber-fakes`,
`timber-core`, `timber-conformance`, and `timber`, which also holds the
generated events of `schema/v1/`.

## Goals / Non-Goals

**Goals:**

- Every word, key, identifier and file name of timber's own that names
  what follows a channel says installation.
- Nothing that was signed changes, and nothing a target holds is lost.
- A repository or a host that still writes the old form is told the new
  form, never answered as though it declared nothing.

**Non-Goals:**

- Reading the store's events of before: version 1 changes in place.
- New versions of the claims whose names or words hold the old word.
- Any change of behavior beyond the name.

## Decisions

### 1. installation, installations, installation kind

`environment` becomes `installation`, `environments` `installations`,
`Environment` `Installation`, an environment kind an installation kind,
in every identifier, comment, word, key and file name of timber's own:
`InstallationName`, `Installation`, `DeclaredInstallation`,
`InstallationReport`, the policy seam's `installations`, the wrong
cases and snapshots named for them, the herdr plugin's documents,
`site/src/diagrams/installations.ts`. Articles hold: an environment, an
installation. A place that holds installations, such as a Switchboard
environment, keeps the old word with `boom: allow environment` on its
line, as the term says.

Path not taken: a word of its own for the installation's channel or its
target. The term names the thing; its parts keep their names.

### 2. A file a person writes is refused in the old form

The policy file's `[installations.<name>]` and
`[installations.<component>.<name>]` replace the old tables, key for
key. A file that still holds the old top-level table is unreadable,
naming the file, the revision, the table as written and the table to
write, as the channels' and the installations' answers and the policy
for any channel, as a channel's table of a form timber no longer reads
is ("The component key of before", policy-file). An adapter's
definition that names the old placeholder is refused as a placeholder
naming nothing: the refusal already names the placeholders it may name,
`{{installation}}` among them, so it needs no line of its own. A host's
bindings file that holds the old table is refused as any table it does
not read; the refusal of a repository's table there names
`[installations]`.

Paths not taken: read both tables, which keeps two spellings of one
thing in every policy and the old word in the code; read the old table
as an unknown one, so a repository that has not moved answers that it
declares no installation, which is wrong, not absent.

The one line that names the old table to refuse it carries
`boom: allow environment`.

### 3. The store's version 1 changes in place

`schema/v1/` names `installation` in `Reported`, `Refused` and each
item of `Declared`'s `installations`; a channel's `after` lists
installations; `shared.schema.json` defines `installation`; each
description and example says installation. weir writes the events
again (`weir schema gen schema --rust
crates/timber/src/profiles/ledger/drive/events`), and the tables
`reports`, `refusals` and `policies` take the columns `installation`
and `installations`. Only beta releases carry version 1, so it changes
in place (`a-released-schema-version-never-changes`), and an event a
store holds under the old key is cleaned up by hand, on each host and in
the cloud's copy.

Path not taken: a version 2 of `Declared`, `Refused` and `Reported`,
read beside version 1. It keeps every event readable as written, as the
`accept` act and `Published`'s optional `link` did, but it leaves the
old word in version 1's files and its generated Rust, where no line can
carry the marker, against the term; and the person ruled that a version
only beta releases carry may change.

The cloud checks each event against its version too, so its copy takes
the renamed version 1 in its own change, landed with the release that
carries this one (proposal, out of scope).

### 4. What timber signed or keeps outside its store is read as made

A report claim's body names `installation` from this change on. A
report signed before names its installation under the old key, and
nothing changes a claim (`a-lapsed-signers-signature-is-made-and-expired`,
`timber-signs-only-what-its-own-party-observed`), so the core reads
either key as the installation (`#[serde(alias = ...)]` on `Reported`'s
`installation`): the report counts as it did, and `verify` lists it as
made. This follows `verify-answers-a-claim-signed-under-timbers-old-type`,
which reads a claim of timber's old type as made.

A Dash0 marker's record names `installation` from this change on. A
marker written before is read with either key, and the next apply
rewrites the whole record, so the marker heals itself with no step by
hand; its form stays `timber/dash0/v1`, since timber alone reads it.
The nix fleet's marker holds no key that names the installation: its
path names the installation's own name, which does not change.

Paths not taken: keep the old key in each new report and marker, which
writes the old word for good; a step by hand in each dataset, which
timber can take itself.

Each line that reads the old key carries `boom: allow environment`.

### 5. The commands and their JSON

`timber apply <installation>`. status prints its part under
`installations`, and says "The policy declares no installation." Every
JSON answer names `installations` and `installation` where it named the
old word, in status, apply, follow, rebuild, verify and the serving
process's pages and JSON. No reader outside this repository reads these
keys: the herdr plugin, which this change moves with them, reads
status; the cloud reads the store; timber-action's change in flight
runs `timber apply` with the installation by position and hands on its
JSON whole, reading only its answer's form.

The serving process's protocol over `keeper.sock` goes to version 4:
its records and asks name the installation under the new keys, which a
serving process of version 3 cannot read, and an asker that speaks
another version asks nothing of it.

### 6. The decision is proposed to Boom

Decisions 2 to 4 are one decision, proposed as
`timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it`:
where timber renames a key, a claim it signed and a marker it keeps at
a target are read as made, a file a person writes is refused naming
the new form, and the store's beta schema changes in place.

### 7. The specs

`environment-apply`, `environment-reports` and `environment-status`
retire (`retire_capabilities: true`) into `installation-apply`,
`installation-reports` and `installation-status`, each with its Purpose
in the new word and every requirement moved whole. OpenSpec keeps a
modified requirement's scenario names, so a requirement whose scenarios
take the new word is removed and added anew; where its own name holds
no old word, it takes a name of its own:

| capability | name of before | name |
|---|---|---|
| alchemy-adapter | timber ships the alchemy adapter | timber ships the alchemy adapter that an installation names |
| clan-push-target | The clan push profile is a target profile of its own | The clan push profile is a target profile an installation names by `clan` |
| command-line | Follow prints one line for each channel | Follow prints one line for each channel its answer names |
| conformance-suite | A target's contract | The target's group holds a target to its contract for an installation |
| conformance-suite | Apply over the fakes whatever runs it | Apply over the fakes whatever runs an installation's apply |
| dash0-target | The Dash0 target is a target profile of its own | The Dash0 target is a target profile an installation names by `dash0` |
| drive-store | Each policy a landing declares is a Declared event | Each policy a landing declares is a Declared event of its installations and channels |
| github-release-target | The GitHub release target is a target profile of its own | The GitHub release target is a target profile an installation names by `github_release` |
| herdr-plugin | Opening a row shows that repository whole | Opening a row shows that repository's whole answer |
| host-bindings | Apply binds the host's signer to sign its report | Apply binds the host's signer to sign an installation's report |
| host-bindings | Every target profile is bound by its name | Every target profile is bound by the name an installation picks it by |
| host-bindings | A store status cannot open answers unreadable | A store status cannot open answers unreadable, and each installation from the copy |
| host-record | A rebuild records the reports the store holds and appends no promotion | A rebuild records each installation's reports the store holds and appends no promotion |
| policy-file | An approver that may not claim a promotion is unreadable | An approver of a channel or a manual installation that may not claim a promotion is unreadable |
| policy-file | The repository defines adapters under `[adapters.<name>]` | The repository defines the adapters its installations name under `[adapters.<name>]` |
| publishing | A policy that cannot be read or held stops no component | A policy whose channels or installations cannot be read or held stops no component |
| seam-contracts | A target's contract | A target's contract for an installation |
| seam-contracts | The core is handed one binding | The core is handed one binding, and finds each installation's target in it |
| serving-process | A repository's page and its JSON are its status answer | A repository's page and its JSON are its whole status answer |

Every other requirement that names the old word is modified, and
renamed where its name holds it. "Apply over the fakes", which the new
word takes past 500 characters, says "one scenario per requirement" in
place of "a scenario for each requirement".

The Purposes of `adapter-definitions`, `alchemy-adapter`,
`channel-movement`, `dash0-target`, `nix-cache-target` and
`policy-moves` name the old word, and no delta carries a Purpose.
OpenSpec's one way to change one is to edit it in
`openspec/specs/<capability>/spec.md`, so a task of this change makes
that edit, in this change's branch, and the archive reconciles the
rest.

### 8. The order of the work

Each crate is renamed in its dependency order, so each task's crate
builds against the ones before it: the seams, the fakes, the core, the
conformance suite, then the binary. The binary is one compile unit, so
its rename is one task, which leaves the generated events and the
keeper's reads of their fields to the store's task after it; the
behaviors of decisions 2 and 4 come after, each with its test. The
herdr plugin's documents are written again from the binary's answers
once it speaks the new word.

A task's word check is `git grep -n -i environment -- <paths>`, which
lists no line but one that names a claim as Boom names it, carries
`boom: allow environment`, or names another sense of the word
(Context).

## Risks / Trade-offs

- [A repository's policy declares under the old table when it takes the
  release] → its next publish answers its channels unreadable, naming
  `[installations]`, and moves nothing. The commit that renames the
  table is a breaking one whose subject names the step, so the release's
  notes name it as a step taken by hand
  (`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).
- [A store holds events of before] → the store's events no longer check
  against version 1 until they are cleaned up by hand. The store's
  breaking commit names the step; `Promoted` and `Published` hold no
  such key, so a channel's chain is untouched.
- [The cloud and a host on either side of the rename] → each refuses
  the other's renamed events until both have taken it; the cloud's
  change lands with the release that carries this one.
- [A claim cited in code or specs holds the old word in its name] → it
  stays as Boom names it until the design gives it a new version; the
  word check lets that line through by name.
- [The session's term hook refuses a written line that holds the old
  word] → a line that must keep it (a claim's name, another sense, a
  read of the old key) is written through a shell command, or carries
  the marker where decisions 1, 2 or 4 say so.
- [A requirement's new name breaks a citation] → the tests and comments
  that cite a requirement by a name of the table above take the new
  name in the binary's and the core's tasks.

## Migration Plan

1. Land this change; the release that carries it names, in its breaking
   notes, the policy's table, the adapters' placeholder and the store's
   clean-up.
2. boomdrive-cloud takes version 1 again from `schema/v1/` and lands
   with that release.
3. Each repository that declares installations writes
   `[installations]` in its `.config/timber.toml` as it takes the
   release, and `{{installation}}` in each definition of its own.
4. The person cleans each store's `Declared`, `Reported` and `Refused`
   events of before, on each host and in the cloud's copy.

Rollback: a host goes back to the release before, whose version 1 reads
the events of before; events written under the new key are cleaned up
by hand in turn.
