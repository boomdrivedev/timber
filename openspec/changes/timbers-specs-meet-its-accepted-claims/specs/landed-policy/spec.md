## ADDED Requirements

### Requirement: The core takes the declarations from the policy seam

The core SHALL take a repository's components, outputs, build tasks,
version rule and projections from the policy seam's declarations at a
landed revision, SHALL ask for them only at a revision the landing seam
has said is landed, and SHALL read no policy file itself
(`the-policy-seam-answers-the-repositorys-declarations`,
`the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy`).

#### Scenario: The policy's answer is the one used

- **WHEN** the history's policy file at a landed revision declares the component `web`, the policy seam answers declarations at that revision with the component `lib` alone, and the core is asked to publish that revision
- **THEN** the version published is of `lib`, and nothing of `web` is derived, claimed or packed

#### Scenario: Declarations not asked before the landing

- **WHEN** the core is asked to publish a revision the branch has not landed
- **THEN** the policy seam's declarations are never asked

#### Scenario: A policy whose declarations cannot be read

- **WHEN** the policy seam answers declarations unreadable with the words `the policy is not well formed`, and the core is asked to publish
- **THEN** the answer is that unreadable answer with those words, and nothing is claimed or packed

#### Scenario: The core names no policy file

- **WHEN** the sources of the core are searched for `.config/timber.toml`
- **THEN** it appears in none of them
