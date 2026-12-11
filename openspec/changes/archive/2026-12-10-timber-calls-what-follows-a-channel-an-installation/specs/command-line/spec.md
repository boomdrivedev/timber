## MODIFIED Requirements

### Requirement: Status needs no seam

`timber status` SHALL answer in any checkout of a repository, bound to
the landing, the policy and the keeper alone, by the host's bindings
file or, where the host has none, as 118 binds a host with no file, and
SHALL ask no store, signer or target (60). It SHALL take `--branch` (by
default `main`) for the channels, `--component` to narrow both parts,
`--revision` to narrow the record's part, `--drive`, and `--json`.

#### Scenario: Status from the installed binary

- **WHEN** the built binary runs `timber status --json` in a repository whose drive's store holds one publish of it, and whose head its landing has not landed
- **THEN** it prints that publish's component, version, revision and index's digest in the record's part, the landing's refusal of the head in the channels' part and the installations' part alike, and exits 0

#### Scenario: A broken bindings file

- **WHEN** the built binary runs `timber status --json` on a host whose bindings file is not well formed
- **THEN** the channels' part is unreadable naming the file with the parser's words, the record's part answers, and the exit is 0

#### Scenario: Status in no repository

- **WHEN** the built binary runs `timber status` in a directory that is no git repository
- **THEN** it exits 3 naming the directory

### Requirement: Apply binds the repository's targets

`timber apply` SHALL be bound with the store opened and never made and
every target profile built, the repository's installations picking among
them (92), and SHALL keep no credential (rule core.21).

#### Scenario: The cache target bound

- **WHEN** `timber apply` runs in a repository whose installation names `target.nix_cache`
- **THEN** the Nix cache target is reached, with no credential read or written by timber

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

- **WHEN** `timber follow` holds `eu`, whose installations disagree, and answers no other channel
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
no channel. Its exit SHALL be the worst of the components' answers and
the policy's answer (57, 58,
`publish-offers-only-what-the-verdicts-name-and-moves-nothing`).

#### Scenario: A publish where beta follows each publish

- **WHEN** `timber publish --json` offers 0.2.0 in a repository where `beta` follows each publish
- **THEN** the component's entry holds the publish's answer and no `gate` member, `beta`'s chain in the drive's store holds no new promotion, and the exit is 0

#### Scenario: One of two components refused

- **WHEN** `timber publish` offers `lib` and answers `web` refused
- **THEN** `lib`'s lines and `web`'s refusal are printed with no `gate:` line, and the exit code is that of a refusal

#### Scenario: A policy that cannot be read

- **WHEN** `timber publish` offers `lib` while the policy's installations are unreadable
- **THEN** `lib`'s lines are printed with the policy's unreadable answer, and the exit code is that of an unreadable answer

### Requirement: Publish prints the policy it handed the keeper

`timber publish` SHALL print, after the root's line and before the
components, one line naming the landed revision and how many
installations and channels its policy declares, or the policy's answer
where it handed the keeper none; and with `--json`, the core's answer as
its member `policy` (57).

#### Scenario: The policy's line

- **WHEN** `timber publish` offers `0.2.0` of a revision whose policy declares two installations and three channels
- **THEN** a line before `0.2.0`'s names the revision, two installations and three channels, and `--json` holds the policy as `policy`, value for value

## REMOVED Requirements

### Requirement: Apply converges one environment

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "Apply converges one installation".

### Requirement: Follow prints one line for each channel

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "Follow prints one line for each channel its answer names".

## ADDED Requirements

### Requirement: Apply converges one installation

`timber apply <installation>` SHALL ask the core's apply for that
installation at the governed branch's landed head, taking `--branch` as
promote does and `--component <name>` where the repository declares
components, and SHALL render the core's answer and nothing of its own,
with `--json` printing it in its machine-readable form (56, 57, rule
core.31). Absent, refused and unreadable SHALL be three exits (58).

#### Scenario: An installation applied

- **WHEN** `timber apply cache --component swancloud-srv` runs, and the cache installation's channel has its head at `0.4.0` with every claim its policy requires
- **THEN** it prints `cache` of `swancloud-srv`, its channel, `0.4.0` and its index, the target's report and the report claim's digest, and exits 0

#### Scenario: A claim found wanting

- **WHEN** `timber apply prod` runs and the head of the channel `prod` follows lacks a claim its policy requires
- **THEN** it prints the refusal naming that claim, exits as a refusal, and no target was asked to apply

#### Scenario: Apply makes no store

- **WHEN** `timber apply` runs on a host with no bindings file and no given layout
- **THEN** the given layout is not made

### Requirement: Follow prints one line for each channel its answer names

`timber follow` SHALL print one line for each channel the core's answer
names, in its order: moved, naming the version and index it moved from
and to and the promotion claim's digest; there already; held, naming
each installation it comes after and what that one last reported; or
refused, absent or unreadable, naming why with the source's words
verbatim (57, 58). An answer made before any channel SHALL be printed
whole in their place.

#### Scenario: Two channels follow a release

- **WHEN** `timber follow 1.3.0` runs, and `alpha` and `beta` follow each publish of the component
- **THEN** it prints one line for `alpha` and one for `beta`, each naming the version and index it moved from and to and its claim's digest

#### Scenario: A channel whose installations disagree

- **WHEN** `timber follow` runs, and `eu` comes after `us` and `asia`, which last reported 0.4.0 and 0.3.0
- **THEN** `eu`'s line says it is held, naming `us` at 0.4.0 and `asia` at 0.3.0

#### Scenario: A signer that may not move the channel

- **WHEN** `timber follow 0.2.0` runs on a host whose signer is not among `beta`'s promoters
- **THEN** `beta`'s line is refused naming the host's signer and `beta`'s promoters, and nothing is appended
