# clause-coverage Specification

## Purpose
Keeps the suite honest about Parts A and B: every clause is cited by a
scenario or named in a register with the unit that will cite it and
why, checked in the gate on every run, with what waits reported in the
open (section 12, core.33, record 0012).

## Requirements

### Requirement: The suite knows the clauses of Parts A and B

The suite SHALL hold the numbers of every clause of Parts A and B, by
section, with the statement's revision they were read at. A clause the
statement adds or removes SHALL change this list in the commit that
adopts it.

#### Scenario: The clauses listed

- **WHEN** the suite's list of clauses is read
- **THEN** it holds every number from 1 to 145 exactly once, each under its section of Part A or Part B as boomdrivedev/blueprints fecf4d9 places it, 141, 142 and 143 after 13 in A.2, 144 after 20 in A.3 and 145 after 54 in A.9, and names that revision as the one it was read at

### Requirement: A clause cited by nothing fails the suite

The coverage check SHALL fail naming every clause of Parts A and B that
no scenario cites and the register does not name.

#### Scenario: A clause neither cited nor registered

- **WHEN** the coverage check runs over scenarios and a register that between them leave clause 7 out
- **THEN** it fails naming clause 7

### Requirement: The register names each clause that waits, with its unit and why

The register SHALL name each clause no scenario cites yet, with the
unit of the plan that will cite it, or the phase of the plan while that
phase has no units carved, and the reason it waits. An entry naming
neither a unit nor a phase, or no reason, SHALL fail the check. The
unit or phase is a note for a reader, not a reference the check
resolves (core.33, section 12).

#### Scenario: An entry without its reason

- **WHEN** the register names a clause with a unit and no reason
- **THEN** the check fails naming the clause and the missing reason

#### Scenario: What the register holds in bolt 1

- **WHEN** the register is read as bolt 1 leaves it
- **THEN** it names 25 to 30, 32, 33, 36 to 39, 41, 42, 44 to 47, 49, 51 to 55, 63, 64, 94 to 101, 103, 104, 106 to 109, 112 to 115, 118, 119 and 125, each with its unit and reason, and no other clause; 42, 44, 45, 119, 55 and 112 name phase 2, whose units are not yet carved

### Requirement: A registered clause is reported as pending on every run

The program `coverage` SHALL print each registered clause as pending,
with its unit and reason, on every run whether it passes or fails, and
SHALL never count a pending clause as covered. The test of the coverage
check SHALL print the same where it fails.

#### Scenario: Pending on a pass

- **WHEN** `cargo run -p timber-conformance --bin coverage` passes
- **THEN** its output lists every registered clause as pending with its unit, and the number of clauses cited and pending

### Requirement: A clause both cited and registered fails the suite

The coverage check SHALL fail naming every clause that a scenario cites
and the register still names, with the scenarios that cite it, so an
entry leaves the register in the commit that first cites its clause.

#### Scenario: A clause cited while still registered

- **WHEN** a scenario citing clause 25 is added and the register still names 25
- **THEN** the check fails naming clause 25 and that scenario

### Requirement: A citation names a clause of Parts A and B

The coverage check SHALL fail naming every scenario that cites a number
that is no clause of Parts A and B, every scenario that cites nothing,
and every register entry naming a number that is no clause.

#### Scenario: A citation of no clause

- **WHEN** a scenario cites clause 126
- **THEN** the check fails naming the scenario and 126

#### Scenario: A scenario that cites nothing

- **WHEN** a scenario carries no clause
- **THEN** the check fails naming the scenario

### Requirement: The register names the part of a cited clause that waits

Beside the clauses no scenario cites, the register SHALL name each part
of a cited clause that a later unit builds: the part in a few words, the
unit or phase that will build it, and why it waits. The program
`coverage` SHALL print each such part as pending on every run. The check
SHALL fail naming a part whose clause no scenario cites, which belongs in
the register whole, and a part with no unit or no reason (core.33,
section 12).

#### Scenario: A part pending on a pass

- **WHEN** the program `coverage` passes with 132 cited and its installations named as a part waiting on the first target
- **THEN** its output lists that part as pending with its unit and reason, and 132 as cited

#### Scenario: A part of a clause nothing cites

- **WHEN** the register names a part of a clause no scenario cites
- **THEN** the check fails naming the clause and saying it waits whole

#### Scenario: The parts this unit leaves

- **WHEN** the register is read as this unit leaves it
- **THEN** it names as parts 132's installations, with the four counts of each repository's row, for the first target, and 132's notes, for the notes unit; 36 leaves the clauses that wait, 98 waits on the first target, and 114 still waits on bolt 5's first served projection, whose served layout will cite it

### Requirement: The clauses the statement added through 143 wait named

Each of 141, 142 and 143 that no scenario cites SHALL be named in the
register in the commit that adopts the statement holding it, with its
unit and its reason: 141 with the unit
`every-claim-takes-the-catalogued-kind-that-carries-it` (rule core.33,
section 12). 142 SHALL be cited from the commit that adds the workflow
identity signer, and 143 by the scenarios of a member's signature.

#### Scenario: The register after the statement is adopted

- **WHEN** the coverage check runs on a tree that adopts boomdrivedev/blueprints 90cf023 and holds the signer group's scenarios of an attestation verified with no service reached and of a domain that the policy does not pin
- **THEN** 141 is pending with its unit, 142 and 143 are cited and are not in the register, and the check passes

### Requirement: The clause the statement added at 144 waits named

While no scenario cites 144, it SHALL be named in the register from
the commit that adopts the statement holding it, with phase 2's link of
a publish and its reason (rule core.33, section 12).

#### Scenario: The register after a8234b3 is adopted

- **WHEN** the coverage check runs after the commit that adopts boomdrivedev/blueprints a8234b3
- **THEN** 144 is pending with phase 2's link of a publish and its reason, 141 to 143 are pending as before, and the check passes

### Requirement: The clause the statement added at 145 is cited

Clause 145 SHALL be cited by the scenarios that adopt it, in the commit
that adopts boomdrivedev/blueprints fecf4d9, and SHALL NOT be named in
the register (rule core.33).

#### Scenario: The coverage after fecf4d9 is adopted

- **WHEN** the coverage check runs after the commit that adopts boomdrivedev/blueprints fecf4d9
- **THEN** 145 is cited by the store group's cache scenarios and by prune's, it is not in the register, and the check passes

### Requirement: Coverage is one of the suite's tests

The coverage check SHALL be a test of the conformance crate's one test
program, which `conformance:test` runs in the unit layer, and SHALL fail
on any finding (core.25). The program `coverage`, run by hand, SHALL
make the same check and exit non-zero on any finding.

#### Scenario: The unit layer runs coverage

- **WHEN** the tasks tagged `check-unit` run
- **THEN** `conformance:test` runs the coverage check, and a finding fails the run

### Requirement: Clause 143 is cited by the member's scenarios

143 SHALL be cited by the signer group's scenario of a domain that the
policy does not pin, which the rig of a person's key plays, and SHALL NOT
be in the register (rule core.33).

#### Scenario: The coverage check after this change

- **WHEN** the coverage check runs
- **THEN** 143 is cited and is not in the register, and the check passes
