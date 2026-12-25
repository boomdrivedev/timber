# Spec Delta

## ADDED Requirements

### Requirement: The refusal of one joined name is held word for word

A test SHALL hold the whole sentence that refuses two installations of one
joined name, as the command line prints it. `timber init`, `timber init
actions` and `timber check` SHALL each say it alike, and `timber init` SHALL
say it whatever runs the two.

#### Scenario: Two that a job runs

- **WHEN** `a` declares `b-c` and `a-b` declares `c`, each run by `ci = "github-actions"`, and each of the three commands runs
- **THEN** each says "the installation b-c of a and installation c of a-b join into one name, a-b-c, whatever its case, and would share one place for their keys and one on GitHub: name them apart"

#### Scenario: Two that a host applies

- **WHEN** the same two are each run by a kind, and `timber init` runs
- **THEN** it says the same sentence
