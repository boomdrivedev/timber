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

### Requirement: Each artifact carries one provenance claim in the host's identity

Each output's artifact SHALL be attached one provenance claim, signed in
the identity of the party running the publish, naming the artifact's
digest, the revision, the output and the output's build identity (11,
13, 79, core.8, core.9). The version's notes carry a provenance claim of
their own, naming no build (134). Where no identity is at hand, the
publish SHALL stop before the index and answer absent naming the signer
(17).

#### Scenario: A provenance claim attached

- **WHEN** a version is published
- **THEN** claims-of each output's artifact digest answers one provenance claim signed by the host's signer, naming the revision and the output's build identity

#### Scenario: No identity at hand

- **WHEN** the fake signer has no identity at hand
- **THEN** the publish answers absent naming the signer, and no index is put and no version's name moved

## ADDED Requirements

### Requirement: An output's provenance follows SLSA's layout

An output's provenance SHALL name the build type
`https://timber.dev/build/output/v1` and the builder
`https://timber.dev/publish/v1`; the output and the component as external parameters; its ecosystem, name
and version, and what made its file, as internal parameters; the
repository's address and the revision as the `uri` and the `gitCommit` of
the dependency `source`; and the build identity as the invocation's id
(13).

#### Scenario: The parts of a provenance

- **WHEN** the output `web:package` is published from `4f2a9c1` as npm's `@acme/web` 1.4.0
- **THEN** its provenance holds each of those facts at its place in SLSA's layout, and nothing else but the policy it names, its executor and the verdicts it carries

### Requirement: Each provenance names the policy that judged the version

Each provenance of a version SHALL name, as the `sha256` of the
dependency `policy`, the policy file that the publish read its
declarations from: the judging revision's, or the version's own
revision's where the landing names none. Every provenance of one version
SHALL name one digest (`each-check-of-a-move-works-out-the-acceptance`).

#### Scenario: A landing that names its judging revision

- **WHEN** a version whose landing names the judging revision `4f2a9c1` is published, and its own revision holds another policy file
- **THEN** each of its provenances, the notes' among them, names the digest of the file at `4f2a9c1`, and a check of its move counts it

#### Scenario: A landing that names none

- **WHEN** a version whose landing names no judging revision is published
- **THEN** each of its provenances names the digest of the policy file at the version's own revision

### Requirement: A carried verdict is a byproduct of the provenance

Each verdict that a provenance carries SHALL be one of its byproducts,
named by its check: its envelope's canonical JSON as the content, that
envelope's digest, and as annotations the build identity, `PASSED` or
`FAILED`, the signer, the revision it was asked for and where the
landing found it (12).

#### Scenario: A failing verdict carried

- **WHEN** a provenance carries a failing `lint` verdict by `landing`
- **THEN** a byproduct `lint` says `FAILED` and `landing`, and its content decodes to the envelope byte for byte, under the digest it names
