## ADDED Requirements

### Requirement: A Declared channel names its gate

Each channel of a `Declared` event SHALL name its gate in the gate's
words beside `bound_to` and `after`: `policy`, `auto` or `manual`;
`require`, each claim a move into it requires, the claims each version
requires first, each with its `kind`, its `check` or `installation`
where it names one, and its `signers` by the policy's names; and
`approvers`, the member id of each approver it names
(`a-stores-gate-records-use-the-gates-words`).

#### Scenario: A manual stable and an auto beta

- **WHEN** a policy whose acceptance requires a verdict of `set:boot` from `sluice`, whose `stable` is manual, bound to `beta`, requires a review from `qa` and names the approver `chuck`, listed as `mbr_7Q2@acme`, and whose `beta` writes no line, is recorded
- **THEN** its `Declared` event names `beta` with `policy` `"auto"`, `require` the verdict of `set:boot` by `sluice` and no `approvers`, and `stable` with `policy` `"manual"`, `require` that verdict and then the review by `qa`, and `approvers` `["mbr_7Q2"]`

#### Scenario: A manual channel that names no approver

- **WHEN** a policy whose `stable` is manual and names no approvers is recorded
- **THEN** its `Declared` event names `stable` with `policy` `"manual"` and no `approvers`, which reads as none named

#### Scenario: The channel a manual installation makes

- **WHEN** a policy whose installation `prod` follows `stable`, manual, with the approver `chuck`, listed as `mbr_7Q2@acme`, is recorded
- **THEN** its `Declared` event names `prod` following the channel `prod`, and the channel `prod`, bound to `stable`, with `policy` `"manual"` and `approvers` `["mbr_7Q2"]`

#### Scenario: A channel an after makes

- **WHEN** a policy whose `eu` comes after `us`, and whose signer `deployer` may claim a report, is recorded
- **THEN** its `Declared` event names `eu` with `policy` `"auto"`, and in `require` a report of `us` by `deployer`

#### Scenario: The policies table keeps each channel's gate

- **WHEN** a policy declaring `beta` auto and `stable` manual with the approver `mbr_7Q2` is recorded in `timber_local`
- **THEN** the row of `policies` holds the channels as the event holds them, each with its `policy`, its `require` and its `approvers`

### Requirement: A Declared channel's gate may be left out

Version 1 SHALL take `policy`, `require` and `approvers` in place, none
of them required, so an event written before them reads as written,
each of its channels naming no promotion policy, no claim and no
approver (`a-released-schema-version-never-changes`).

#### Scenario: An event written before the gate's words

- **WHEN** a store holds a `Declared` event whose channels name no `policy`, `require` or `approvers`, as one written before this change, and the policies are asked
- **THEN** the event passes its check, and the keeper answers each of its channels with no promotion policy, no claim and no approver

### Requirement: A Declared channel's gate holds to limits both ends check

A `Declared` channel's `policy` SHALL be `auto` or `manual`, each
`kind` in its `require` the name of one of timber's claim kinds, and
each check, installation, signer and member id text of one character
or more, limits that both ends check
(`a-stores-schema-gives-only-limits-both-ends-check`).

#### Scenario: A promotion policy there is not

- **WHEN** a `Declared` event whose channel names `policy` `"sometimes"` is checked against version 1
- **THEN** version 1 refuses it naming the event, and timber's event for version 1 has no word for it to write

#### Scenario: A claim kind there is not

- **WHEN** a `Declared` event whose channel's `require` names the kind `"vibe"` is checked against version 1
- **THEN** version 1 refuses it naming the event, and timber's event for version 1 has no word for it to write

#### Scenario: Every claim kind written and read back

- **WHEN** a policy whose channel requires one claim of each of timber's claim kinds is recorded, and the policies are asked
- **THEN** the event passes its check, and the keeper answers each claim with its kind as given

#### Scenario: An approver of no characters

- **WHEN** a `Declared` event whose channel names `approvers` `[""]` is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events
