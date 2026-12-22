# Spec Delta

## MODIFIED Requirements

### Requirement: A move is told before it is appended

`timber follow` SHALL tell each move it signs, and `timber promote
--signed` the move a member signed that it is given, through the signer
seam, through the list its kind names, with its run where its kind is
`ci`, before the keeper is asked to append it. A move that would not
count SHALL be refused as a check of it at an apply would be, and
nothing SHALL be appended, attached or moved for it (35, core.6).

#### Scenario: A host that signs as a name it does not hold

- **WHEN** the host's `[signing]` names the signer `main` with a host key, the policy lists `main` by main's workflow, and `timber follow 0.2.0` runs for a version whose build record counts
- **THEN** `beta`'s move is signed, then refused naming `main` and `beta`'s promoters, nothing is appended or attached, and `beta`'s name does not move

#### Scenario: main's workflow runs the policy's move on another branch

- **WHEN** `timber follow` runs in a run of `ci.yml` on `dev`, and the policy lists `main` by `ci.yml@refs/heads/main`
- **THEN** each channel's move is refused once signed, naming the signer and that no listed promoter made it, and nothing is appended

#### Scenario: A member's move recorded

- **WHEN** `timber promote --signed` is given a move of `stable` that `chuck`, `stable`'s approver and a member, signed
- **THEN** the move is told through `stable`'s approvers before the keeper is asked to append it
