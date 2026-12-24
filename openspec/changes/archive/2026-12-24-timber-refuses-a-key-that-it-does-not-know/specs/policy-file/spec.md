# Spec Delta

## ADDED Requirements

### Requirement: A key that timber does not know makes the policy in force unreadable

Where the file holds a key or a table that timber does not know, every
answer of the policy in force, and of the checkout for timber's workflow,
SHALL be unreadable, naming the file, where it was read, the table and the
key. One answer SHALL name every such key, in the file's tables by name
(`a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused`).

#### Scenario: A misspelled key in a channel

- **WHEN** `[channels.stable]` names `aprovers = ["@release"]`
- **THEN** the policy for `stable` is unreadable, naming `[channels.stable]`, `aprovers` and `approvers`, and so are acceptance, the installations and the declarations

#### Scenario: Two keys in two tables

- **WHEN** `[version]` names `prefx` and `[cache]` names `keep_day`
- **THEN** one answer names both keys, each with its table and its closest key

#### Scenario: A table that is misspelled

- **WHEN** the file holds `[chanels.stable]`
- **THEN** the answer names `[chanels]` and `[channels]` to write in its place

### Requirement: Every table of the file is held to the keys it knows

The profile SHALL hold these tables to the keys that timber reads there:
the top level, each signer's, each root's, `[acceptance]`, `[layout]`,
`[upstream]`, each entry of a `require`, `[cache]`, each channel's, each
installation's with its `runs` and its `agents`, each `[[component]]`, each
projection's, `[version]`, `[build]`, each build output's, each adapter
definition's and `[workflow]`.

#### Scenario: A misspelled key in each table

- **WHEN** each of these tables in turn holds one key that is a known key of it with one letter left out
- **THEN** each answer names that table, that key and the known key

#### Scenario: A signer's verifier misspelled

- **WHEN** `[signers.main]` names `wrokflow` and `kinds`
- **THEN** the answer names `[signers.main]`, `wrokflow` and `workflow`

#### Scenario: A key in an adapter's definition

- **WHEN** `[adapters.fly]` holds `setings`, and no installation names `fly`
- **THEN** the answer names `[adapters.fly]`, `setings` and `settings`

### Requirement: A name that the writer chooses is never an unknown key

A name that the writer chooses SHALL NOT be judged: a channel's, an
installation's, a component's, a signer's, a root's, an output's, an
adapter's, and in an adapter's definition a setting's, a variable's and a
program's. What an installation writes under `target.<adapter>` SHALL be
left to the adapter that reads it.

#### Scenario: A channel of the writer's own

- **WHEN** the file holds `[channels.stabel]` with `policy = "manual"`
- **THEN** the channels answer lists `stabel`, and nothing is refused

#### Scenario: A setting that the adapter refuses

- **WHEN** an installation's `target.nix_cache` holds a setting that the adapter does not read
- **THEN** the policy is answered, and the adapter's reading refuses the setting

### Requirement: The refusal of an unknown key says what to write

The words SHALL name the closest key of the same table where one is close.
Where none is, they SHALL name every key that the table holds. A key that
timber reads only to refuse SHALL never be named as one to write.

#### Scenario: A close key

- **WHEN** `[channels.stable]` names `aprovers`
- **THEN** the words are `[channels.stable] names aprovers, which timber does not know: write approvers in its place`

#### Scenario: No close key

- **WHEN** `[cache]` names `colour`
- **THEN** the words name `[cache]` and `colour`, and say that the table holds `keep_days`

#### Scenario: A key close to one read only to refuse it

- **WHEN** `[channels.stable]` names `heldd`
- **THEN** the words list the channel's keys, and `held` is not among them

### Requirement: A setting that timber does not read yet says so

`[integrations]`, `[secrets]`, and `approvals` in a channel's, an
installation's or an `agents` table SHALL be refused as unknown keys, in
words that say that this timber does not know the setting yet, and to
remove it until the timber that runs reads it. No closest key SHALL be
named for one.

#### Scenario: Integrations

- **WHEN** the file holds `[integrations.linear]`
- **THEN** the answer names `[integrations]` and says that this timber does not know it yet

#### Scenario: A number of approvals

- **WHEN** `[channels.stable]` names `approvals = 2`
- **THEN** the answer names `[channels.stable]` and `approvals`, says that this timber does not know it yet, and does not name `approvers`

### Requirement: A key read only to refuse it keeps its own words

A key or a table that timber reads only to refuse SHALL be refused in the
words of its own requirement, never as an unknown key, at a revision in
force and at an older one alike.

#### Scenario: Acceptance bound to a channel

- **WHEN** `[acceptance]` names `bound_to = "beta"`
- **THEN** the answer says that only a channel is bound to another, and does not say that timber does not know `bound_to`

#### Scenario: A component's table that the file does not declare

- **WHEN** the file declares `web`, and holds `[channels.lib.stable]`
- **THEN** the answer says that the file does not declare the component `lib`

### Requirement: An older revision's policy reads without its unknown keys

Asked for the policy of an older revision, the profile SHALL leave each
unknown key out and answer from the rest of the file, as though the key
were not written. An unknown key that stands where a signer's only verifier
stands SHALL be read as that verifier. The profile SHALL answer, for that
revision, each unknown key, with its table and the closest key where one is
close.

#### Scenario: A misspelled key at an older revision

- **WHEN** the policy of an older revision is asked, whose `[channels.stable]` names `aprovers` and `policy = "manual"`
- **THEN** the policy for `stable` is answered manual, with no approvers named, and the keys left out are `aprovers` of `[channels.stable]`, with `approvers` as the closest

#### Scenario: A misspelled verifier at an older revision

- **WHEN** the policy of an older revision is asked, whose `[signers.main]` names `wrokflow` and `kinds`
- **THEN** its signers list `main`, verified by the text of `wrokflow`, and the keys answered are `wrokflow` of `[signers.main]`, with `workflow` as the closest

#### Scenario: A file that is not well formed

- **WHEN** the policy of an older revision is asked, whose file does not parse
- **THEN** the answer is unreadable in the parser's words

### Requirement: An unknown key does not move the repository's first policy

The profile SHALL read each revision for the repository's first policy as
an older one, so an unknown key in a file SHALL NOT keep that file from
letting a member claim a promotion
(`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`).

#### Scenario: The first policy holds an unknown key

- **WHEN** the first revision that lists a member also holds an unknown key, and a later revision removes that key
- **THEN** the first policy is that first revision

## MODIFIED Requirements

### Requirement: The repository defines the adapters its installations name under `[adapters.<name>]`

The profile SHALL read `[adapters]` as a table of tables, each an
adapter's definition, and SHALL carry with an installation's target the
definition of the adapter it names, as written, where the file writes
one, and none where it does not. Of a definition it SHALL judge the names
of the keys alone (`timber-meets-each-system-through-an-adapter`).

#### Scenario: An installation whose adapter the repository defines

- **WHEN** the file defines `[adapters.fly]` and `[installations.web.production]` names `target.fly = { app = "acme-web" }`
- **THEN** the installations answer `production` of `web` with its target `fly`, its settings, and the definition `[adapters.fly]` as written

#### Scenario: An adapter the repository does not define

- **WHEN** the file defines no `[adapters.alchemy]` and an installation names `target.alchemy`
- **THEN** the installation's target is `alchemy` with no definition carried

#### Scenario: A definition the profile does not judge

- **WHEN** the file defines `[adapters.fly]` holding `apply = "flyctl deploy"`, a known key whose value is not of its form
- **THEN** the installations answer carries that definition as written, and the profile answers no refusal of it
