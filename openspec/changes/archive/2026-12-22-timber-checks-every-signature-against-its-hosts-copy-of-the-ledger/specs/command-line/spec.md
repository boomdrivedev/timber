# Spec Delta

## ADDED Requirements

### Requirement: Promote records a signed move given as a DSSE envelope

`timber promote --signed <path>` SHALL read the file at `path`, a DSSE
envelope in JSON with one signature, and hand it to the core to record,
taking `--branch`, `--drive` and `--json` beside it and no version,
`--to`, `--back`, `--from` or `--component`. A file that cannot be read
or is no such envelope SHALL be unreadable naming the path, and the core
SHALL not be asked.

#### Scenario: A signed move recorded

- **WHEN** `timber promote --signed yes.json --json` runs over the fakes with a move `chuck` signed
- **THEN** the printed JSON is the core's answer value for value, naming the claim's digest, and the exit is 0

#### Scenario: A signed move and a version together

- **WHEN** `timber promote 0.2.0 --signed yes.json` is run
- **THEN** it exits 2 naming the arguments it cannot take together, and the core is not asked

#### Scenario: A Sigstore bundle

- **WHEN** `timber promote --signed yes.sigstore.json` runs, and the file holds a Sigstore bundle
- **THEN** it exits 3 naming the file, saying a signed move is a DSSE envelope, and the core is not asked

### Requirement: Policy records a signed policy given as a DSSE envelope

`timber policy --signed <path>` SHALL read the file at `path` as
`timber promote --signed` reads one, and hand it to the core to record,
taking `--branch`, `--drive` and `--json` beside it. It SHALL print the
revision, the policy's digest, the person who signed and each channel
that the signed policy counts for.

#### Scenario: A signed policy recorded

- **WHEN** `timber policy --signed yes.json` runs over the fakes with a signed policy that `chuck`, `stable`'s counted approver, signed over the head
- **THEN** it prints the head's revision, the policy's digest, `chuck` and `stable`, and the exit is 0

#### Scenario: A signed policy refused

- **WHEN** `timber policy --signed yes.json` runs with a signed policy that `alice`, who is no counted approver, signed
- **THEN** it exits 1, naming `alice` and, for `stable`, `chuck` as who may sign

#### Scenario: A file that is no envelope

- **WHEN** `timber policy --signed notes.txt` runs, and `notes.txt` holds no DSSE envelope
- **THEN** it exits 3 naming `notes.txt` with the parser's words, and the core is not asked

### Requirement: A signed file is DSSE's JSON as the cloud's page writes it

The file SHALL hold `payloadType`, `payload` in standard base64, and
`signatures` with one entry, whose `sig` is the standard base64 of the
`SSHSIG` blob and whose `keyid`, where it names one, is the key's
fingerprint. timber SHALL take the key from the signature, and SHALL
refuse a `keyid` that names another.

#### Scenario: The page's committed vector

- **WHEN** the envelope of the cloud's committed vector is read
- **THEN** its payload, its one signature and its key's fingerprint are the vector's

#### Scenario: Two signatures

- **WHEN** the file's `signatures` holds two entries
- **THEN** it is unreadable naming the path, saying a person's act holds one signature

#### Scenario: A key id of another key

- **WHEN** the file's `keyid` is not the fingerprint of the key that its signature carries
- **THEN** it is unreadable naming the path and both fingerprints

### Requirement: The asks give the bytes to sign

The JSON of `timber promote`'s ask, and of each change that waits in
`timber policy`, SHALL carry beside the statement the bytes that a person
signs, in base64: the DSSE encoding of the statement's payload type and
the statement.

#### Scenario: Signed at the machine

- **WHEN** the bytes of an ask's JSON are decoded into a file, `ssh-keygen -Y sign -n timber-claim` signs it with a security key that the ledger holds for `chuck`, and the envelope of the statement and that signature is given to `timber promote --signed`
- **THEN** the move is recorded as `chuck`'s

### Requirement: A command says how a person's act stands

`timber promote --signed`, `timber promote`, `timber policy --signed` and
`timber apply` SHALL say, for the person's act they answer, whether it
counts for good, with the ledger's entry, or waits for its store's head.
A move recorded that waits SHALL exit 0. An apply of a move that waits
SHALL exit as a refusal.

#### Scenario: A move that waits

- **WHEN** `timber promote --signed yes.json` records `chuck`'s move of `stable` to `0.2.0`, and no head that holds it is in the ledger
- **THEN** it prints that the move is recorded and waits for its store's head before `stable` moves, and the exit is 0

#### Scenario: An apply of it

- **WHEN** `timber apply prod` runs, `prod` following `stable`, before that head is in the ledger
- **THEN** it prints that the move waits for its store's head, and exits as a refusal

## REMOVED Requirements

### Requirement: Promote records a signed move given as a Sigstore bundle

**Reason**: No signature of a person's act is a Sigstore bundle.
**Migration**: "Promote records a signed move given as a DSSE envelope".

### Requirement: Policy records a signed policy given as a Sigstore bundle

**Reason**: No signature of a person's act is a Sigstore bundle.
**Migration**: "Policy records a signed policy given as a DSSE envelope".
