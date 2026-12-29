# Spec Delta

## ADDED Requirements

### Requirement: Each address that a claim gives leads to what it means

The site SHALL say, on one page, what each claim that timber signs holds,
member by member, with an example of each, and that timber claims no SLSA
level. Each address at `https://timber.dev/` that a signed claim gives, its
type, its build type, its builder and a rebuild's policy, SHALL lead to its
place on that page.

#### Scenario: A move's type opened

- **WHEN** a reader of a move opens `https://timber.dev/claim/promotion/v2`
- **THEN** the site leads to what a promotion's claim holds

#### Scenario: A build type opened

- **WHEN** a reader of a build record opens `https://timber.dev/build/output/v1`
- **THEN** the site leads to what an output's build record holds
