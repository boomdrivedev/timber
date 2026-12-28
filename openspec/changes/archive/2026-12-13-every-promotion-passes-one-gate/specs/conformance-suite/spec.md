## ADDED Requirements

### Requirement: The keeper's group holds each channel's gate

The keeper's group SHALL hold a keeper to recording each channel's
promotion policy, claims and approvers with its policy and answering
them as recorded, and to writing a policy again where only a channel's
gate changed, over the fake keeper and over timber's store for a drive.
Its scenarios SHALL cite 61 and 63, and the one that reads a policy back
60 too.

#### Scenario: A policy's gates recorded and read back

- **WHEN** a policy declaring `beta`, auto and requiring a verdict of `test` from `landing`, and `stable`, manual, bound to `beta`, requiring that verdict and naming the approver `mbr_7Q2`, is recorded, and the policies are asked
- **THEN** one policy is answered, each channel with its promotion policy, its claims in order and its approvers, as given

#### Scenario: A gate changed by a later landing

- **WHEN** a policy whose `stable` is manual with the approver `mbr_7Q2` is recorded, and then the same policy for a later revision with `stable` auto and no approver
- **THEN** the policies answer both, in that order, each with its own gate for `stable`

### Requirement: The publish group holds each channel's gate

The publish group SHALL hold publish, over the fakes and below its
marker, citing 61, 65 and 136, to handing the keeper each channel in
force with its promotion policy, the claims each version requires
followed by its own, and its approvers' member ids, and to answering a
channel's policy that cannot be read as the publish's policy while every
component is published.

#### Scenario: A landing's gates recorded

- **WHEN** a world's acceptance requires a verdict of `test` from `landing`, its `stable` is manual, requires a review from `qa` and names a member as its approver, and the landed revision is published
- **THEN** the fake keeper records the policy before the version's publish, `beta` auto requiring the verdict, and `stable` manual requiring the verdict and then the review, with the approver's member id

#### Scenario: A gate's policy that cannot be read

- **WHEN** the fake policy answers the next policy for an audience it is asked unreadable with the words `bad table`, and the landed revision is published
- **THEN** the version is published, the publish's policy answers unreadable with `bad table`, and the fake keeper holds no policy
