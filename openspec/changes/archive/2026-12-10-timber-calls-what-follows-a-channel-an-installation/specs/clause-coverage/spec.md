## MODIFIED Requirements

### Requirement: The register names the part of a cited clause that waits

Beside the clauses no scenario cites, the register SHALL name each part
of a clause a scenario cites whose behaviour a later unit builds, with
the part in a few words, the unit of the plan or the phase that will
build it, and why it waits. The coverage check SHALL print each such
part as pending on every run, SHALL fail naming a part whose clause no
scenario cites, which belongs in the register whole, and SHALL fail
naming a part with no unit or no reason (core.33, section 12).

#### Scenario: A part pending on a pass

- **WHEN** the coverage check passes with 132 cited and its installations named as a part waiting on the first target
- **THEN** its output lists that part as pending with its unit and reason, and 132 as cited

#### Scenario: A part of a clause nothing cites

- **WHEN** the register names a part of a clause no scenario cites
- **THEN** the check fails naming the clause and saying it waits whole

#### Scenario: The parts this unit leaves

- **WHEN** the register is read as this unit leaves it
- **THEN** it names as parts 132's installations, with the four counts of each repository's row, for the first target, and 132's notes, for the notes unit; 36 leaves the clauses that wait, 98 waits on the first target, and 114 still waits on bolt 5's first served projection, whose served layout will cite it
