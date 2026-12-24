# Spec Delta

## ADDED Requirements

### Requirement: Another builder's provenance makes no artifact rendered

A provenance in SLSA's layout whose build type is not timber's for notes
SHALL leave its artifact judged as built, whether or not it names an
invocation's id (29).

#### Scenario: A provenance with no invocation's id

- **WHEN** an artifact's only counted provenance names the build type `https://example.com/build/v1` and no invocation's id, and a verdict of `test` is asked of built artifacts
- **THEN** the move is refused naming the artifact and the required verdict

#### Scenario: A member added by the other builder

- **WHEN** that provenance also holds a member `output` or `notes` at its top
- **THEN** the move is refused naming the artifact and the required verdict

## MODIFIED Requirements

### Requirement: An artifact's making is told by its publisher's provenance

A check SHALL judge an artifact as rendered when provenance attached to
it, naming the version's revision, counts through a signer the claims
each version requires name for a provenance (core.7), and each that so
counts is of timber's build type for notes or, in the form of before,
names no build identity (13, 134). Every other artifact SHALL be judged
as built. A check SHALL tell each artifact's making once, before any
claim is counted, from the claims attached and the policy alone (29).

#### Scenario: The notes judged as rendered

- **WHEN** a version's notes carry `host`'s provenance naming no build, and the claims each version requires are provenance from `host`
- **THEN** the notes are judged against the claims asked of every artifact alone

#### Scenario: The notes in SLSA's layout

- **WHEN** a version's notes carry `host`'s provenance of the build type `https://timber.dev/build/notes/v1`
- **THEN** they are judged as rendered, as in the form of before

#### Scenario: A build-less provenance from a signer the policy does not name

- **WHEN** the only provenance an artifact carries that names no build was made by a signer the claims each version requires name for no provenance
- **THEN** the artifact is judged as built, and the move is refused naming the artifact and the first required claim it lacks

#### Scenario: An output's provenance names its build

- **WHEN** an output's artifact carries `host`'s provenance naming its build identity
- **THEN** it is judged as built, and a verdict asked of built artifacts is asked of it

#### Scenario: A policy that asks no provenance

- **WHEN** the claims each version requires are only a verdict of `test`, and the version's notes carry no verdict
- **THEN** the notes are judged as built, and the move is refused naming the notes and the required verdict

### Requirement: An independent rebuild is counted, never made

A required rebuild claim SHALL count only where its maker is a signer
other than the one whose provenance the artifact carries and the claim
says the digests matched, in either form; no check SHALL make a rebuild
(30).

#### Scenario: A rebuild by the offering host

- **WHEN** the policy requires a rebuild, and the only rebuild claim on an artifact was made by the signer that made its provenance
- **THEN** it does not count, and the move is refused naming the required rebuild

#### Scenario: A rebuild that did not match

- **WHEN** a second signer's rebuild claim on an artifact says the digests did not match
- **THEN** it does not count, and the move is refused naming the required rebuild
