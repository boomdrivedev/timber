## ADDED Requirements

### Requirement: The fake build restores what a test scripts

The fake build SHALL answer restore of an output at a revision, given a
build identity, with that build identity, a pass and the files the test
scripted the output as leaving at the revision, and absent naming the
output where the test scripted none; it SHALL record each asking with
the revision, the output, its task and the build identity, and build
nothing.

#### Scenario: An output scripted

- **WHEN** a test scripts `site` as leaving `dist/site` at a revision, and the core asks the fake build to restore `site` there with the build identity `b7e1`
- **THEN** the answer is `b7e1`, a pass and `dist/site`, and the fake's record holds one restore naming the revision, `site`, its task and `b7e1`

#### Scenario: An output not scripted

- **WHEN** the core asks the fake build to restore an output no test scripted at the revision
- **THEN** the answer is absent naming the output
