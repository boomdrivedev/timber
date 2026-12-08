# Spec Delta

## MODIFIED Requirements

### Requirement: Signers are named with their verifier and their reach

Each `[signers.<name>]` table SHALL name one signer: exactly one key
other than `kinds` and `checks` whose string value is the text the
signer's profile verifies by, `kinds` the claim kinds it may make, and
`checks` the checks it may claim a verdict of, by the landing's names
(82, 116). A signer is bound by no output and no ecosystem.

#### Scenario: A host key listed

- **WHEN** the file holds `[signers.laptop]` with `ssh = "ssh-ed25519 AAAA… host@laptop"` and `kinds = ["provenance"]`
- **THEN** a policy requiring provenance from `laptop` names a signer whose id is `laptop`, verified by `ssh-ed25519 AAAA… host@laptop`, who may claim provenance and no check

#### Scenario: A signer with two verifiers

- **WHEN** a `[signers.<name>]` table holds two keys besides `kinds` and `checks`
- **THEN** the answer is unreadable, naming the file, the revision and the table

#### Scenario: A workflow identity listed

- **WHEN** the file holds `[signers.main]` with `workflow = "https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main"` and `kinds = ["provenance", "promotion"]`
- **THEN** `beta`'s promoters name a signer whose id is `main`, verified by that identity, who may claim provenance and a promotion and no check
