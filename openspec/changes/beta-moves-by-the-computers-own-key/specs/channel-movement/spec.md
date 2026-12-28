# Spec Delta

## MODIFIED Requirements

### Requirement: A given channel's promoters sign the policy's moves of it

The policy for a channel the givens hold and the table in force lists SHALL
name as its promoters, who sign the policy's moves of it, the signers
`[signers]` lets claim a promotion, a computer's key among them as a
workflow's identity is (`a-channel-move-is-signed-by-whoever-makes-it`),
whatever a line under the channel names. A policy's move of it signed by any
other signer SHALL be refused naming the promotion and those signers (9, 116).

#### Scenario: Main's CI job moves beta

- **WHEN** the policy file names `main` with kinds `promotion` alone and writes no channel, and `timber follow` signing as `main` runs on a published version
- **THEN** `beta` moves, and its promotion claim is made by `main`, naming `ci` as its asker's kind

#### Scenario: A line naming another signer

- **WHEN** `[signers]` lets `main` alone claim a promotion, `[channels.beta]` requires a verdict signed by `laptop`, and `timber follow` signing as `laptop` runs on a published version
- **THEN** `beta`'s move is refused naming the promotion and `main`, and nothing is appended

#### Scenario: A computer's key moves beta

- **WHEN** the policy file names `studio` by its host key with kinds `provenance` and `promotion` and writes no channel, and `timber follow` signing as `studio` runs on a version that `studio` published
- **THEN** `beta` moves, and its promotion claim is made by `studio`, naming `ci` as its asker's kind
