## ADDED Requirements

### Requirement: A publish hands the keeper each channel's gate

A publish SHALL read, at the landed revision, the policy for acceptance
and for each channel in force, and hand the keeper each channel with its
promotion policy, the claims each version requires followed by the
channel's own, and the member id of each approver it names
(`a-stores-gate-records-use-the-gates-words`, 65, 136). An absent
acceptance SHALL require no claim, as a check of a move reads it.

#### Scenario: A manual stable recorded with its gate

- **WHEN** a revision whose acceptance requires a verdict of `test` from `landing`, and whose `stable` is manual, requires a review from `qa` and names the approver `chuck`, listed as `mbr_7Q2@acme`, is published as `0.2.0` of `lib`
- **THEN** the fake keeper records the policy before the publish of `0.2.0`, naming `stable` manual, requiring the verdict and then the review, with the approver `mbr_7Q2`

#### Scenario: No acceptance declared

- **WHEN** a revision whose file holds no `[acceptance]`, and whose `beta` writes no line, is published
- **THEN** the fake keeper records the policy naming `beta` auto, requiring no claim and naming no approver

### Requirement: A channel's policy that cannot be read stops no component

Where the policy for acceptance or for a channel in force answers
unreadable, or a channel's is absent, the publish's policy SHALL be that
answer, the keeper SHALL record no policy, and each component SHALL be
published as if the policy were read
(`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: A gate's policy unreadable

- **WHEN** the fake policy answers the next policy for an audience it is asked unreadable with the words `bad table`, and the landed revision is published
- **THEN** the version is published, the publish's policy answers unreadable with `bad table`, and the fake keeper holds no policy
