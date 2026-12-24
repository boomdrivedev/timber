# Spec Delta

## ADDED Requirements

### Requirement: A claim counts alike in either form

verify, each check of a move, each apply and the check of an export
SHALL count a claim under the type that stays and one under timber's type
of before alike, where the kind, the signer and the facts are the same,
and a policy SHALL name neither form
(`verify-answers-a-claim-signed-under-timbers-old-type`).

#### Scenario: One version, verified in each form

- **WHEN** two versions carry the same claims by the same required signers, one version's in the form of before and the other's in the form that stays
- **THEN** verify counts each claim of both

#### Scenario: A channel moved back

- **WHEN** a channel whose newest promotion is in the form that stays is moved back to a version whose every claim was signed before
- **THEN** the move is counted, and an apply of that version is counted

#### Scenario: An export of both forms

- **WHEN** an export holds promotions, reports and links of both forms
- **THEN** each is checked under its own signature, and the answer names the kind of each
