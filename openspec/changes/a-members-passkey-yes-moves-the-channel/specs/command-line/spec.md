# Spec Delta

## ADDED Requirements

### Requirement: Promote's ask exits 0 and moves nothing

`timber promote` asked for a version or back SHALL exit 0 where it
answers the move to sign, and SHALL print in text the channel, the
versions and indexes it moves to and from, its predecessor and the
policy's revision, and in JSON the core's answer, the statement to sign
among it, value for value (57).

#### Scenario: An ask in text

- **WHEN** `timber promote 0.2.0 --to stable` runs over the fakes for a version every claim counts for, while `stable` is at 0.1.0
- **THEN** it prints `stable`, 0.2.0 and 0.1.0 with their indexes, the head's digest as the predecessor and the policy's revision, the exit is 0, and the chain holds nothing new

### Requirement: Promote records a signed move given as a Sigstore bundle

`timber promote --signed <path>` SHALL read the file at `path`, a
Sigstore bundle holding the member's signed move as a DSSE envelope,
and hand it to the core to record, taking `--branch`, `--drive` and
`--json` beside it and no version, `--to`, `--back`, `--from` or
`--component`. A file that cannot be read or is no such bundle SHALL
be unreadable naming the path, and the core SHALL not be asked.

#### Scenario: A signed move recorded

- **WHEN** `timber promote --signed yes.sigstore.json --json` runs over the fakes with a move `chuck` signed
- **THEN** the printed JSON is the core's answer value for value, naming the claim's digest, and the exit is 0

#### Scenario: A signed move and a version together

- **WHEN** `timber promote 0.2.0 --signed yes.sigstore.json` is run
- **THEN** it exits 2 naming the arguments it cannot take together, and the core is not asked

#### Scenario: A file that is no bundle

- **WHEN** `timber promote --signed notes.txt` runs, and `notes.txt` holds no Sigstore bundle
- **THEN** it exits 3 naming `notes.txt` with the parser's words, and the core is not asked

### Requirement: Policy shows each approver as a member under its root

`timber policy` SHALL show each member who may sign a person's move of a
channel with its member id and the root it is listed under, and with
`--json` each approver with its root's name (143).

#### Scenario: A member shown under its root

- **WHEN** `timber policy` runs at a head whose file lists `chuck` as `passkey = "mbr_7Q2@acme"` and names `approvers = ["chuck"]` under `[channels.stable]`
- **THEN** it shows `stable` signed for a person by `chuck`, the member `mbr_7Q2` under `acme`, and with `--json` the approver `chuck` names the root `acme`

## RENAMED Requirements

- FROM: `### Requirement: Promote is bound by the host's signing and ledger, or the givens`
- TO: `### Requirement: Promote is bound by the host's ledger and signs nothing`

## MODIFIED Requirements

### Requirement: Promote takes a version and a channel

`timber promote <version> --to <channel>` SHALL take the version,
bare of its component's prefix, the channel, `--from <version>` where
the asker expects the channel at a version, `--component` (needed only
where more than one is declared), `--branch` (by default `main`),
`--drive` and `--json`, and ask the move; `timber promote --back --to
<channel>` SHALL take no version and ask the move to the version the
channel's head moved from.

#### Scenario: A promotion as JSON

- **WHEN** `timber promote 0.2.0 --to stable --json` runs over the fakes for a version every claim counts for
- **THEN** the printed JSON is the core's answer value for value, holding the statement's payload type and payload, the exit is 0, and the chain holds nothing new

#### Scenario: A stale start

- **WHEN** `timber promote 0.3.0 --to stable --from 0.1.0` runs while `stable` is at 0.2.0
- **THEN** it exits 1 naming 0.2.0 as where `stable` is

#### Scenario: A version and --back together

- **WHEN** `timber promote 0.2.0 --back --to stable` is run
- **THEN** it exits 2 naming the arguments it cannot take together, and the core is not asked

#### Scenario: A promote with no ledger or signing written

- **WHEN** `timber promote --signed` runs with a move a member signed on a host whose file names no `[signing]` and no `[landing]`, in a checkout whose one remote is `origin`
- **THEN** the move is appended to the chain in `timber_local`, no host key is read or made, and nothing is pushed to `origin`

### Requirement: Promote is bound by the host's ledger and signs nothing

`timber promote` SHALL be bound by the host's bindings file or the
givens: the landing, the policy, the store opened and never made, the
keeper of the drive's store, and every signer profile verify-only. It
SHALL sign nothing, and SHALL read and make no host key (118,
`only-the-gate-accepts-or-promotes`).

#### Scenario: A promote with a ledger and a signer written

- **WHEN** `timber promote --signed` runs with a move a member signed on a host whose file names a `[signing]` signer
- **THEN** the move is appended to the chain in the drive's store, that signer signs nothing, and the store it is bound to is not made

### Requirement: Promote prints the move

`timber promote --signed` SHALL print the channel, the version and
index moved to and from, the promotion claim's digest and its
predecessor's, the member who signed it, and how the store followed,
with the store's own answer beside where it was not written (33, 57).

#### Scenario: A move the store did not follow

- **WHEN** `timber promote --signed` records a move of `stable` from 0.1.0 to 0.2.0 over the fakes, and the store's attach is unreadable
- **THEN** it prints `stable`, 0.2.0 and 0.1.0 with their indexes, the claim's digest and its predecessor's, the member, and the store's unreadable answer beside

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

#### Scenario: No given held off

- **WHEN** `timber policy` runs at a head whose file writes no channel and declares no component
- **THEN** it shows `beta` and `stable` and nothing held off, since the shipped givens hold no channel off, and with `--json` the same channels answer, value for value with the core's

#### Scenario: The givens held off, beneath the table

- **WHEN** the policy's channels answer holds two givens held off, `canary`, which would move on each publish with prereleases and which `[channels.canary]` switches on, and `extended`, which would be bound to `stable` and which `[channels.extended]` switches on
- **THEN** beneath the channels in force it shows `canary`, each publish with prereleases too, switched on by `[channels.canary]`, and `extended`, bound to `stable`, switched on by `[channels.extended]`, and with `--json` the same channels answer, held givens and all, value for value with the core's

#### Scenario: A given switched on leaves the held part

- **WHEN** the policy's channels answer lists `canary` among the channels in force and holds `extended` alone off
- **THEN** `canary` is shown among the channels in force and not beneath them, and `extended` alone is shown held off

#### Scenario: alpha and its approvers shown

- **WHEN** `timber policy` runs at a head whose file holds `[channels.alpha]` following each publish with `prereleases = true`, and `[channels.stable]` naming `approvers = ["chuck"]`, a member listed as `mbr_7Q2@acme`
- **THEN** it shows `alpha` moving on each publish with prereleases, and `stable` with `chuck`, the member `mbr_7Q2` under `acme`, as who may ask

#### Scenario: A channel that names no approvers shown

- **WHEN** `timber policy` runs at a head whose file lets `main` and `desk` claim a promotion and names no `approvers`
- **THEN** it shows `beta` and `stable` each promoted by `main` and `desk`, and signed for a person by any member that may claim a promotion, and names no gate

#### Scenario: No layout policy

- **WHEN** `timber policy` runs at a head whose file holds no `[layout]`
- **THEN** the layout is shown absent naming the audience, the channels are shown, and the exit is 0

#### Scenario: A head not landed

- **WHEN** the landing answers that the branch has not landed its head
- **THEN** it exits 1 naming the branch and the revision, and the policy is not asked
