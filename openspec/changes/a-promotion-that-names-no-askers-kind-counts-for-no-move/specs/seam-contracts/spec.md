## MODIFIED Requirements

### Requirement: A promotion names its asker's kind, and the policy's move its cause

A promotion claim's body SHALL name its asker's kind: `ci` for a move
the policy makes, or `person` for a move a person asks for. A `ci` body
SHALL also name its cause: `{ "publish": { "revision", "index" } }`,
the publish it follows, or `{ "reports": [<digest>…] }`, the reports it
moved on by their digests. A body that names no asker's kind SHALL be
read naming none and no cause, and SHALL be no host's move
(a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause).

#### Scenario: The policy's move on a publish read back

- **WHEN** a promotion's body names the asker's kind `ci` and the cause of a publish at a revision and an index, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming `ci`, that revision and that index

#### Scenario: The policy's move on reports read back

- **WHEN** a promotion's body names the asker's kind `ci` and the cause of two reports by their digests, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming `ci` and both digests in the order made

#### Scenario: A person's move read back

- **WHEN** a promotion's body names the asker's kind `person`, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming `person` and no cause

#### Scenario: A body written before

- **WHEN** a promotion's body that names no asker's kind is read
- **THEN** it reads naming no asker's kind and no cause, and written again it gives the same form

## ADDED Requirements

### Requirement: A promotion that names no asker's kind is a refusal of its own

A move's refusal SHALL name, besides those a promotion gives and those
of a move's run, a promotion whose body names no asker's kind: the
channel, the digest of its claim and the signer its envelope names, in
words that say the promotion names no asker's kind and counts for no
move (58, `offering-is-never-trusting`).

#### Scenario: The refusal read back

- **WHEN** the refusal of a promotion of `lib/stable` that names no asker's kind, naming its claim's digest and `gate`, is written in its machine-readable form and read back
- **THEN** it is the same refusal, and its words name `lib/stable`, the claim's digest, `gate` and that it names no asker's kind
