# Spec Delta

## MODIFIED Requirements

### Requirement: A repeat publish signs no second link

A publish of a version whose index carries a link by the publish's
signer that counts for the repository and the component, made for the same
revision and naming the same verdicts, SHALL sign none, and SHALL answer and record that link; where the index
carries none of its signer with that body, it SHALL sign one and attach
it (10, 144).

#### Scenario: The same revision again

- **WHEN** a revision is published twice by the same host
- **THEN** the index carries one link, and both answers name it by the same envelope digest

#### Scenario: Another host's repeat

- **WHEN** a revision published by the host `laptop` is published again by the host `main`
- **THEN** the index carries a link by `laptop` and a link by `main`, and the second answer names `main`'s

### Requirement: A repeat publish takes a claim of either form as made

A repeat publish of a version whose index carries this signer's link, in
either form, naming the same revision and the same verdicts, SHALL sign no
second link and SHALL answer that one. A layout policy in either form that
requires the same claims SHALL be signed no second time (10, 113). Each
SHALL be one that counts for the repository and the component.

#### Scenario: A version published by a newer timber

- **WHEN** a version whose link and layout policy are in the form that stays is published again at the same revision
- **THEN** its index carries one link and one layout policy, and the answer names that link

#### Scenario: A layout policy with a member added later

- **WHEN** an index carries two layout policies that require the same claims, one of them with a member that timber does not know
- **THEN** a consumer's layout reads them as one policy

#### Scenario: A version published before the names

- **WHEN** the store took a version's publish before the first that names its repository, and the version is published again at the same revision
- **THEN** no second link and no second layout policy is signed

#### Scenario: A version published with no address

- **WHEN** a version's link says that its repository has no address, and it is published again with a remote
- **THEN** a second link names the address, and the answer names that link

