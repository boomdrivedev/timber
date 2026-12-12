## MODIFIED Requirements

### Requirement: Policy is bound as status is, writes nothing, and exits 0 when it answers

`timber policy` SHALL be bound as status is, asking the landing, the
policy and the keeper's signed policies. It SHALL also bind each signer
profile to verify alone, which opens no connection for a member's
listing. Without `--signed` it SHALL write nothing (60, core.32). It SHALL
exit 0 whenever an answer is made, and with the answer's own code where
the branch's head cannot be resolved or has not landed.

#### Scenario: Policy asks nothing else

- **WHEN** `timber policy` runs on a host whose bindings file names a store and a signer
- **THEN** it asks the store nothing, signs nothing, writes nothing, and exits 0

#### Scenario: A store that cannot be reached

- **WHEN** `timber policy` runs while the keeper answers the signed policies as last read
- **THEN** it shows each channel's counted approvers as read, saying when the signed policies were last read, and exits 0

## ADDED Requirements

### Requirement: Policy shows the counted approvers and each change that waits

`timber policy` SHALL show who may sign a person's move of each channel
as that channel's counted approvers. Beneath the table it SHALL show each
change that waits: the head's revision and the policy's digest, and for
each channel what the change adds, removes or changes and who may sign it.
With `--json`, it SHALL print the core's answer, the statement to sign
among it.

#### Scenario: A change that waits shown

- **WHEN** `timber policy` runs at a head that adds `alice` to `stable`'s approvers, whose counted approver is `chuck`, with no signed policy over it
- **THEN** it shows `stable` signed for a person by `chuck`, and beneath the table the head's revision and the policy's digest, `alice` added to `stable` and `chuck` as who may sign it

#### Scenario: The statement in JSON

- **WHEN** `timber policy --json` runs at the same head
- **THEN** the printed JSON is the core's answer value for value, holding the statement of the kind `policy_change` over the head's policy file, and the exit is 0

#### Scenario: Nothing waits

- **WHEN** `timber policy` runs at a head whose approvers of each channel are its counted approvers
- **THEN** it shows no change that waits

### Requirement: Policy records a signed policy given as a Sigstore bundle

`timber policy --signed <path>` SHALL read the file at `path`, a Sigstore
bundle that holds a member's signed policy as a DSSE envelope, and SHALL
hand it to the core to record. It SHALL take `--branch`, `--drive` and
`--json` beside it. A file that cannot be read, or is no such bundle,
SHALL be unreadable naming the path, and the core SHALL not be asked. It
SHALL print the revision, the policy's digest, the member and each channel
that the signed policy counts for.

#### Scenario: A signed policy recorded

- **WHEN** `timber policy --signed yes.sigstore.json` runs over the fakes with a signed policy that `chuck`, `stable`'s counted approver, signed over the head
- **THEN** it prints the head's revision, the policy's digest, `chuck` and `stable`, and the exit is 0

#### Scenario: A signed policy refused

- **WHEN** `timber policy --signed yes.sigstore.json` runs with a signed policy that `alice`, who is no counted approver, signed
- **THEN** it exits 1, naming `alice` and, for `stable`, `chuck` as who may sign

#### Scenario: A file that is no bundle

- **WHEN** `timber policy --signed notes.txt` runs, and `notes.txt` holds no Sigstore bundle
- **THEN** it exits 3 naming `notes.txt` with the parser's words, and the core is not asked
