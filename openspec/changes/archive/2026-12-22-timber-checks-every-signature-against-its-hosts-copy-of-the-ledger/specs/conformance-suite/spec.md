# Spec Delta

## ADDED Requirements

### Requirement: The signer group tells a person's signature under a pinned domain

The signer group SHALL hold a scenario of a person's signature told under
the domain that the policy pins and refused under any other, whatever
another system's ledger says of the key, and one of a key revoked after
it signed (143, 9). A rig whose profile verifies under no domain SHALL
report each not applicable, with its reason.

#### Scenario: A domain the policy does not pin

- **WHEN** the rig of a person's key signs a claim with a key that only a domain the listing does not pin holds
- **THEN** verify is refused naming the signers checked

#### Scenario: A key revoked since it signed

- **WHEN** the rig signs a claim as a member, the key is then revoked, and the claim is verified
- **THEN** verify names the member's signer, not expired

#### Scenario: A host key's rig in a domain's scenarios

- **WHEN** the host key's rig runs the signer group
- **THEN** both scenarios are reported not applicable, saying a host key verifies under no domain

### Requirement: The keys' seam has its own group

The suite SHALL hold a group for the keys' seam, run over the fake, the
host's own ledger and the copy of an account's ledger, covering a key
held, revoked and never held; an act for good, waiting, revoked and never
held; an act with no place; and a domain that the host holds no ledger of.

#### Scenario: One group over three rigs

- **WHEN** the group runs over the fake, `ledger_local`'s profile and the account's copy over weir's fake cloud
- **THEN** every scenario passes over each

### Requirement: The core group plays a person's move that waits

The core's group SHALL hold, over the fakes, a person's move recorded that
waits, then counts for good and moves the channel's name; one whose key
was revoked first, signed again by another member; and a signed policy
passed over for its key's revocation.

#### Scenario: A move from waiting to for good

- **WHEN** the fake keys answer a recorded move waiting and then for good, and the move is asked again
- **THEN** the fake store's name moves at the second, and not at the first

## MODIFIED Requirements

### Requirement: The register after the workflow identity

142 SHALL be cited by the signer's group and SHALL leave the register in
the commit that adds its scenario. 143 SHALL be cited by the signer
group's scenario of a domain that the policy does not pin, which the rig
of a person's key plays, and SHALL be in no register (rule core.33).

#### Scenario: The coverage check after this change

- **WHEN** `moon run conformance:coverage` runs
- **THEN** 142 and 143 are cited by the signer's group and neither is in the register, and the check passes

## REMOVED Requirements

### Requirement: The signer group tells a signature under a root as it stood

**Reason**: No profile tells a person's signature by a certificate under a root's authority.
**Migration**: "The signer group tells a person's signature under a pinned domain" holds the two scenarios that take its place.
