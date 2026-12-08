## ADDED Requirements

### Requirement: Follow takes a version, or none for the reports

`timber follow <version>` SHALL take the version, bare of its
component's prefix, `--component` (needed only where more than one is
declared), `--branch` (by default `main`), `--drive` and `--json`, and
ask the core for the policy's move on that version's publish. With no version
it SHALL ask for the policy's move on the reports, `--component`
narrowing it to one component's channels. It SHALL take no channel, and
compute no channel, signer or version of its own (56, core.31).

#### Scenario: A move on a publish as JSON

- **WHEN** `timber follow 0.2.0 --json` runs over the fakes after 0.2.0 is published, `beta` following each publish and the host's signer among its promoters
- **THEN** the printed JSON is the core's answer value for value, naming `beta` moved to 0.2.0's index and the promotion claim's digest, and the exit is 0

#### Scenario: A move on reports as JSON

- **WHEN** `timber follow --json` runs over the fakes, `second` coming after `first` and `first`'s newest report naming 0.4.0's index
- **THEN** the printed JSON is the core's answer value for value, naming `second` moved to 0.4.0's index, and the exit is 0

#### Scenario: A channel named to follow

- **WHEN** `timber follow 0.2.0 --to beta` is run
- **THEN** it exits 2 naming the argument it cannot read, and the core is not asked

### Requirement: Follow prints one line for each channel

`timber follow` SHALL print one line for each channel the core's answer
names, in its order: moved, naming the version and index it moved from
and to and the promotion claim's digest; there already; held, naming
each environment it comes after and what that one last reported; or
refused, absent or unreadable, naming why with the source's words
verbatim (57, 58). An answer made before any channel SHALL be printed
whole in their place.

#### Scenario: Two channels follow a release

- **WHEN** `timber follow 1.3.0` runs, and `alpha` and `beta` follow each publish of the component
- **THEN** it prints one line for `alpha` and one for `beta`, each naming the version and index it moved from and to and its claim's digest

#### Scenario: A channel whose environments disagree

- **WHEN** `timber follow` runs, and `eu` comes after `us` and `asia`, which last reported 0.4.0 and 0.3.0
- **THEN** `eu`'s line says it is held, naming `us` at 0.4.0 and `asia` at 0.3.0

#### Scenario: A signer that may not move the channel

- **WHEN** `timber follow 0.2.0` runs on a host whose signer is not among `beta`'s promoters
- **THEN** `beta`'s line is refused naming the host's signer and `beta`'s promoters, and nothing is appended

### Requirement: Follow exits 0 where every channel moved, was there or was held

`timber follow` SHALL exit 0 where every channel its answer names moved,
was there already or was held, and otherwise with the worst of the
channels' answers, a refusal 1, unreadable 3 and absent 4, as promote
and apply exit (58). An answer made before any channel, as for a
version whose name resolves to nothing, SHALL exit with its own code.

#### Scenario: Every channel there already

- **WHEN** `timber follow 0.2.0` runs a second time
- **THEN** each channel's line says it is there already, nothing is appended, and the exit is 0

#### Scenario: A channel held

- **WHEN** `timber follow` holds `eu`, whose environments disagree, and answers no other channel
- **THEN** the exit is 0

#### Scenario: One of two channels refused

- **WHEN** two channels follow each publish, and the host's signer is among the promoters of the first alone
- **THEN** the first moves, the second's line is refused, and the exit is 1

#### Scenario: A version never published

- **WHEN** `timber follow 0.9.0` runs, and the version's name resolves to nothing
- **THEN** it exits 4 naming the name, and no channel is answered

#### Scenario: No channel takes the prerelease

- **WHEN** `timber follow 1.3.0-pre.2` runs, and no channel of the component takes prereleases
- **THEN** it answers no channel, and the exit is 0

### Requirement: Publish's answer names no gate

`timber publish` SHALL print each component's answer, and with `--json`
the core's publish answer value for value, with no `gate` member and no
`gate:` line, since a publish tells nothing of what it offered and moves
no channel. Its exit SHALL be the worst of the components' answers (57,
58, `publish-offers-only-what-the-verdicts-name-and-moves-nothing`).

#### Scenario: A publish where beta follows each publish

- **WHEN** `timber publish --json` offers 0.2.0 in a repository where `beta` follows each publish
- **THEN** the component's entry holds the publish's answer and no `gate` member, `beta`'s chain in the drive's store holds no new promotion, and the exit is 0

#### Scenario: One of two components refused

- **WHEN** `timber publish` offers `lib` and answers `web` refused
- **THEN** `lib`'s lines and `web`'s refusal are printed with no `gate:` line, and the exit code is that of a refusal

### Requirement: Apply's answer carries the report and moves no channel

`timber apply`'s answer SHALL carry, beside what the core's apply
answers, the report claim's digest or the answer given in its place, in
the core's one form in the JSON answer (57). It SHALL carry no `after`
member and no `after:` line: apply moves no channel and tells nothing
after its report, and a channel an `after` makes moves only at
`timber follow`
(`an-after-channel-moves-only-to-what-every-environment-last-reported`).

#### Scenario: srv applied with a channel after it

- **WHEN** `timber apply srv --json` converges `srv`, and one channel comes after `srv`
- **THEN** the JSON names the report claim's digest and holds no `after` member, that channel's chain holds no new promotion, and the exit is 0

#### Scenario: The text of an apply

- **WHEN** `timber apply srv` converges `srv`
- **THEN** it prints the report claim's digest, and no `after:` line

## MODIFIED Requirements

### Requirement: A host with no bindings file is bound to the defaults

A host with no bindings file SHALL be bound as 118 binds it, to the
given store, landing and its remote, and signer, and the keeper of the
drive's store (host-bindings), for `publish`, `verify`, `sync`, `push`,
`rebuild`, `promote`, `follow` and `status` alike. Where the file is
there, each command SHALL be bound to the seams it names and the given
ones for the tables it leaves out, and render a broken file's
unreadable answer in its own form, as text or with `--json` (58, 59).

#### Scenario: Publish with nothing bound

- **WHEN** the built binary runs `timber publish HEAD` in a repository on a host with no bindings file, whose branch has not landed `HEAD`
- **THEN** it exits 1 refusing `HEAD` as not landed, no tag, layout, key or bindings file is written, and the drive's store holds the refusal

#### Scenario: Verify with nothing written

- **WHEN** the built binary runs `timber verify 0.1.0 --json` on a host with no bindings file and no given layout yet
- **THEN** it exits 3 unreadable naming the given layout's path, and no directory is made

#### Scenario: Several remotes and no origin

- **WHEN** the built binary runs `timber publish HEAD` on a host with no bindings file, in a checkout whose remotes are `github` and `gitlab`
- **THEN** it exits 3 naming both remotes and `[landing]` in the bindings file, and nothing is written

#### Scenario: A broken file as JSON

- **WHEN** the built binary runs `timber verify 0.1.0 --json` on a host whose bindings file is not well formed
- **THEN** it prints one JSON document saying unreadable, naming the file and carrying the parser's words, and exits 3

#### Scenario: Status with no file

- **WHEN** the built binary runs `timber status --json` on a host with no bindings file, in a repository whose drive's store holds one publish and one promotion of it
- **THEN** it prints that publish and the promoted channel, and exits 0

### Requirement: Policy shows the policy in force

`timber policy` SHALL take `--branch` (by default `main`) and
`--json`, and SHALL print, at the branch's landed head, the policy for
acceptance, the claims each version requires, and the policy for a
layout, and every channel the channels answer lists, the givens beside
the repository's own, each with its component, how it moves, whether a
following channel takes prereleases, the claims its policy requires,
its promoters and who may sign a person's move of it (C.10, 131, 82).

#### Scenario: The givens beside a line

- **WHEN** `timber policy --json` runs in a repository whose landed head holds a policy file with `[acceptance]` and `[channels.stable]` requiring a rebuild
- **THEN** the printed JSON is the core's answer value for value, listing `beta` moving on each publish with releases alone and `stable` bound to `beta` requiring the rebuild, and the exit is 0

#### Scenario: The givens held off, beneath the table

- **WHEN** `timber policy` runs at a head whose file writes no channel and declares no component
- **THEN** beneath `beta` and `stable` it shows `alpha`, each publish with prereleases too, switched on by `[channels.alpha]`, and `lts`, bound to `stable`, switched on by `[channels.lts]`, and with `--json` the same channels answer, held givens and all, value for value with the core's

#### Scenario: A given switched on leaves the held part

- **WHEN** `timber policy` runs at a head whose file holds `[channels.alpha]`
- **THEN** `alpha` is shown among the channels in force and not beneath them, and `lts` alone is shown held off

#### Scenario: alpha and its approvers shown

- **WHEN** `timber policy` runs at a head whose file holds `[channels.alpha]` and `[channels.stable]` naming `approvers = ["ci"]`
- **THEN** it shows `alpha` moving on each publish with prereleases, and `stable` with `ci` as who may ask

#### Scenario: A channel that names no approvers shown

- **WHEN** `timber policy` runs at a head whose file lets `main` and `desk` claim a promotion and names no `approvers`
- **THEN** it shows `beta` and `stable` each promoted by `main` and `desk`, and signed for a person by any signer that may claim a promotion, and names no gate

#### Scenario: No layout policy

- **WHEN** `timber policy` runs at a head whose file holds no `[layout]`
- **THEN** the layout is shown absent naming the audience, the channels are shown, and the exit is 0

#### Scenario: A head not landed

- **WHEN** the landing answers that the branch has not landed its head
- **THEN** it exits 1 naming the branch and the revision, and the policy is not asked

### Requirement: Each command that records or reads takes its drive

`publish`, `promote`, `follow`, `apply`, `rebuild` and `status` SHALL
each take their drive from `--drive`, else `TIMBER_DRIVE`, else `local`,
and each other command that the keeper binds SHALL take its drive from
`TIMBER_DRIVE`, else `local`. Each of the six SHALL answer which drive
it read or recorded in where its binding was made: last in its text, and
with `--json` as a member `drive` of its document.

#### Scenario: A drive from the environment

- **WHEN** `TIMBER_DRIVE=d1 timber status --json` runs
- **THEN** its answer's `drive` is `d1`, read from the store `timber_d1`

#### Scenario: A drive named on the command line

- **WHEN** `timber status --drive d1 --json` runs with `TIMBER_DRIVE` naming another drive
- **THEN** its answer's `drive` is `d1`, and its member `store` is `timber_d1`

#### Scenario: Follow records in the drive it names

- **WHEN** `timber follow 0.2.0 --drive d1 --json` runs with `TIMBER_DRIVE` naming another drive, and moves `beta`
- **THEN** `beta`'s promotion is appended to the chain in the store `timber_d1`, and its answer's `drive` is `d1`

### Requirement: Apply's exit is the worst of its parts

The exit code SHALL be the worst of the apply's answer and the
report's (58).

#### Scenario: A report the target answers unread

- **WHEN** the update converges but the target's report is unread
- **THEN** the answer carries the unread report in place of the claim, no channel is moved, and the exit is the unreadable exit

## REMOVED Requirements

### Requirement: Publish tells the host's gate where the host binds it to

**Reason**: A publish tells no gate and moves no channel; the move the
policy makes is a step of main's CI job of its own
(`publish-offers-only-what-the-verdicts-name-and-moves-nothing`,
`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: Run `timber follow <version>` after `timber publish`
(command-line, "Follow takes a version, or none for the reports";
policy-moves, "The policy's move on a publish moves each channel that
follows each publish").

### Requirement: Publish says when a job tells the gate

**Reason**: No gate is told, by the host or by a job, and a `[gate]`
table is unreadable.

**Migration**: host-bindings, "A file that writes `[gate]` is
unreadable"; main's CI job runs `timber follow` (policy-moves).

### Requirement: Apply's answer carries the report and the moves after it

**Reason**: Apply moves no channel and tells nothing after its report
(`an-after-channel-moves-only-to-what-every-environment-last-reported`).

**Migration**: command-line, "Apply's answer carries the report and
moves no channel"; a channel an `after` makes moves at `timber follow`
with no version (policy-moves, "The policy's move on reports moves each
channel an after makes").

### Requirement: The core's publish reaches nothing of the gate

**Reason**: No gate is told, so the command calls nothing after the
publish's answer.

**Migration**: publishing, "A publish offers and does nothing more";
command-line, "Publish's answer names no gate".

### Requirement: The gate's answer is printed beside the publish's, and counts in the exit

**Reason**: A publish has no gate's answer to print or count.

**Migration**: command-line, "Publish's answer names no gate", whose
exit is the worst of the components' answers.

### Requirement: A component the publish did not offer tells the gate nothing

**Reason**: No component's publish tells a gate, offered or not.

**Migration**: command-line, "Publish's answer names no gate".
