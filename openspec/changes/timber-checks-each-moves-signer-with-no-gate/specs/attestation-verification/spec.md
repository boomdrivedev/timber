## ADDED Requirements

### Requirement: An acceptance a store holds is named as made and counts for no check

An acceptance claim attached to the index or to an artifact SHALL be
listed in verify's answer as an acceptance, made by the signer the
policy names that made it, or by no named signer, and counted for no
check, whatever the policy names; it SHALL stay attached and never be
removed (verify-answers-a-claim-signed-under-timbers-old-type, 9).

#### Scenario: An old acceptance by a signer the policy names

- **WHEN** a version's index carries an acceptance claim by `ci`, and the policy asked names `ci` as a signer that may claim provenance and a promotion
- **THEN** the answer lists that acceptance made by `ci` and counted for no check, and claims-of the index still answers it

#### Scenario: An old acceptance by a signer the policy no longer names

- **WHEN** a version's index carries an acceptance claim by `gate`, a signer the policy asked names for nothing
- **THEN** the answer lists that acceptance as made by no named signer, counted for no check, naming the signers checked
