# Spec Delta

## MODIFIED Requirements

### Requirement: Each channel shows the chain that put it there

Beside a channel's version, status SHALL show every promotion of its
chain, newest first, each with the version and index it moved to and
from (none for the first), its claim's digest and its predecessor's,
who asked, or for a person's move that names no one the fingerprint of
the key that its signature carries, the policy revision it was judged
under with the claims that satisfied it, and when (33, 105). Status
SHALL reach no signer and no ledger to show it.

#### Scenario: A move and a move back

- **WHEN** `stable` was promoted to 0.1.0, then 0.2.0, then back to 0.1.0
- **THEN** status shows `stable` at 0.1.0 with three promotions, newest first, the last moving from 0.2.0, each naming its claim and predecessor

#### Scenario: A member's move

- **WHEN** the head of `stable`'s chain is a person's move whose body names no one who asked, and whose signature carries the key `SHA256:q1Zr…`
- **THEN** status shows that promotion signed with `SHA256:q1Zr…`, and neither a signer profile nor the keys' seam is asked anything
