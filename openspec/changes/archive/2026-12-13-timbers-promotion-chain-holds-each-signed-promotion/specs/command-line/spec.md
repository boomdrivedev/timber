# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Promote is bound by the host's ledger and signs nothing`
- TO: `### Requirement: Promote is bound by the host's bindings and signs nothing`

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

### Requirement: Status answers each part on its own, and exits 0 whenever it answers

A binding status cannot make SHALL be the channels' answer, in its own
form, and the record's part SHALL still answer. Status SHALL exit 0
whenever it answers, each part carrying its own answer, and exit with
the code of its answer only where it cannot read the repository at all.

#### Scenario: A ledger that cannot be bound

- **WHEN** `timber status --json` runs on a host whose bindings file names a `[ledger]` that cannot be bound, in a repository whose host record holds one entry
- **THEN** the channels' part is that binding's answer, the record's part names the entry, and the exit is 0

### Requirement: Promote is bound by the host's bindings and signs nothing

`timber promote` SHALL be bound by the host's bindings file or the
givens: the landing, the policy, the store opened and never made, the
keeper of the drive's store, and every signer profile verify-only. It
SHALL sign nothing, and SHALL read and make no host key (118,
`only-the-gate-accepts-or-promotes`).

#### Scenario: A promote with a ledger and a signer written

- **WHEN** `timber promote --signed` runs with a move a member signed on a host whose file names a `[signing]` signer
- **THEN** the move is appended to the chain in the drive's store, that signer signs nothing, and the store it is bound to is not made
