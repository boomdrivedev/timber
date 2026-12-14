## MODIFIED Requirements

### Requirement: A move is told before it is appended

`timber follow` SHALL tell each move it signs, and `timber promote
--signed` the move a member signed that it is given, through the signer
seam, through the list its kind names, with its run where its kind is
`ci`, before the drive store is asked to append it. A move that would not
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
- **THEN** the move is told through `stable`'s approvers before the drive store is asked to append it

### Requirement: Every check refuses a move that names no asker's kind

Each check of a move SHALL refuse a promotion whose body names no
asker's kind, naming the claim, the signer its envelope names and that
it names no kind, before it tells the signature: an apply of a
channel's head, the walk of a chain the drive store lacks by `timber follow`
or `timber promote`, and a layout's admission of a version by a
promotion (`offering-is-never-trusting`,
`a-channel-move-is-signed-by-whoever-makes-it`). No check SHALL read it
as a host's move.

#### Scenario: One refusal for every check

- **WHEN** a promotion of `stable` names no asker's kind, signed by `gate`, which the policy lets claim a promotion, and it is met in turn as the head of the drive store's chain of `stable` that an apply checks, as the claim attached in the store that `timber promote` walks where the drive store holds none of `stable`, and as the one promotion on the index by which a layout admits its version
- **THEN** the apply and the move are each refused naming that claim, `gate` and that it names no asker's kind, the layout refuses the version naming the promotion as the claim found wanting with words naming that claim, and nothing is signed, appended, applied or held

#### Scenario: A kindless move refused before its signature is told

- **WHEN** the head of `stable`'s chain names no asker's kind
- **THEN** an apply of an installation on `stable` is refused naming that it names no asker's kind, and the signer seam was asked to verify nothing of it
