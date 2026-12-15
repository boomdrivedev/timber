## MODIFIED Requirements

### Requirement: A promotion names its asker's kind, and the policy's move its cause

A promotion claim's body SHALL name its asker's kind: `ci` for a move
the policy makes, or `person` for a move a person asks for. A `ci` body
SHALL also name its cause: `{ "publish": { "revision", "index" } }`,
`{ "reports": [<digest>…] }`, or `{ "requirements": [<digest>…] }`, the
claims that met its requirements. A body naming no asker's kind SHALL
be read naming none and no cause, and SHALL be no host's move
(a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause).

#### Scenario: The policy's move on a publish read back

- **WHEN** a promotion's body names the asker's kind `ci` and the cause of a publish at a revision and an index, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming `ci`, that revision and that index

#### Scenario: The policy's move on reports read back

- **WHEN** a promotion's body names the asker's kind `ci` and the cause of two reports by their digests, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming `ci` and both digests in the order made

#### Scenario: A person's move read back

- **WHEN** a promotion's body names the asker's kind `person`, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming `person` and no cause

#### Scenario: A body written before

- **WHEN** a promotion's body that names no asker's kind is read
- **THEN** it reads naming no asker's kind and no cause, and written again it gives the same form

#### Scenario: The policy's move on requirements read back

- **WHEN** a promotion's body names the asker's kind `ci` and the cause of requirements, a promotion, a test and a report by their digests, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming `ci` and the three digests in the order made

### Requirement: The refusals a promotion gives

A promotion's refusal SHALL name, as Part A says each names: the first
claim found wanting, by its kind, its check, suite, installation and
soak time where it names them, and the signers that may make it, and
for a soak the time it ran, none where no report started it (57, 58);
the version and index a channel is at, or that it is empty, where a
promotion expected it elsewhere (35); and the channel a bound channel
is bound to, where the version was never a subject of its chain (37).

#### Scenario: Each refusal read back

- **WHEN** each of the three refusals is written in its machine-readable form and read back
- **THEN** it is the same refusal, naming what it names

#### Scenario: A soak's refusal read back

- **WHEN** a refusal wanting a soak of `staging` for `48h` by `deployer`, which ran `20h`, is written in its machine-readable form and read back
- **THEN** it is the same refusal, naming `staging`, `48h`, the seconds of `20h` and `deployer`, and a refusal wanting a review names no suite, soak time or time run

## ADDED Requirements

### Requirement: A required claim carries its suite and its soak time

A required claim SHALL carry, beside its kind, its check, its
installation and its signers, the suite a test is of and the soak time
of a soak, each none where it names none and left out of its
machine-readable form then, so a claim made before reads and writes as
it did. A soak time SHALL be text of a whole number from 1 and `m`, `h`
or `d`, answering its seconds, a day 24 hours, and no other text
SHALL make one.

#### Scenario: A soak read back

- **WHEN** the policy for `stable` requiring a soak of `staging` for `48h` by `deployer` is written in its machine-readable form and read back
- **THEN** it is the same policy, its claim a report of `staging` with the soak time `48h`, which is 172800 seconds

#### Scenario: A claim made before

- **WHEN** a required verdict naming no suite and no soak time is written in its machine-readable form
- **THEN** its form names neither, as it did before

#### Scenario: A soak time outside its form

- **WHEN** a soak time is made of `"1w"`, `"0m"`, `"1.5h"` or `"h"`
- **THEN** none is made, and the answer names the text

### Requirement: A test's body names its suite, its installation and its result

A test claim's body SHALL be one type defined with the claims, read
back the same: `result`, `PASSED`, `WARNED` or `FAILED` in in-toto's
Test Result words, `suite`, the suite's name, and `installation`, the
installation it ran on, the last two none where it names none. A test
SHALL be passed only where its result is `PASSED`, and one whose body
is not of this type SHALL read as no test's
(`timbers-claims-move-to-the-catalogued-kinds`).

#### Scenario: A passed test read back

- **WHEN** a test's body naming `result` `PASSED`, the suite `e2e` and the installation `staging` is written and read back
- **THEN** it is the same body, and the test passed

#### Scenario: A test that warned

- **WHEN** a test's body names `result` `WARNED`
- **THEN** the test did not pass

#### Scenario: A body of another form

- **WHEN** a test claim's body is `{ "says": "ok" }`
- **THEN** it reads as no test's body, and the test did not pass

### Requirement: A channel that waits is answered with its version and its requirement

The policy's move SHALL answer a channel that waits with the version it
judged and the first requirement that version wants, a soak with the
time its installation ran the version or a later one, or none, in its
machine-readable form as in its words, read back the same (57).

#### Scenario: A wait read back

- **WHEN** an answer that `stable` waits naming `1.4.3` and a soak of `staging` for `48h` that ran `20h` is written in its machine-readable form and read back
- **THEN** it is the same answer, naming `stable`, `1.4.3`, `staging`, `48h` and `20h`
