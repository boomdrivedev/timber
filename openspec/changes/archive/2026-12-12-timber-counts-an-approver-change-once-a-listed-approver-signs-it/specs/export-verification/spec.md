## ADDED Requirements

### Requirement: A signed policy's step holds the digests it names

For each `v1.PolicySigned` event of timber's store, `verify` SHALL check
that the digest the event names is its envelope's digest. It SHALL check
that the envelope holds a claim of timber's form of the kind
`policy_change`, and that the claim's subject is the policy digest the
event names. A step where any of these differs SHALL fail, naming its
event. Its signature SHALL be told as each step's is.

#### Scenario: A signed policy as signed

- **WHEN** a `v1.PolicySigned` event holds an envelope, its digest, and the policy digest that its claim is about
- **THEN** the step's digests hold, and its signature is told by the signers that the trusted root gives

#### Scenario: A signed policy over another policy

- **WHEN** a `v1.PolicySigned` event names a policy digest that is not its claim's subject
- **THEN** the step fails, naming its event and both digests

#### Scenario: A move held as a signed policy

- **WHEN** a `v1.PolicySigned` event holds the envelope of a promotion, under that envelope's digest
- **THEN** the step fails, naming the claim's kind and its event's
