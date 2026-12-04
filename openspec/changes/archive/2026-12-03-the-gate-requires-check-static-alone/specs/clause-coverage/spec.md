## REMOVED Requirements

### Requirement: Coverage is a check of the gate

**Reason**: No test runs in any gate of a boomdrive kit (the user,
2026-12-03), and the coverage check is no format, lint or typecheck, so
no gate runs it.

**Migration**: Run it by hand in the fast layer, `moon run ':#check-fast'`
or `moon run conformance:coverage`; "Coverage is a check of the fast
layer" holds it.

## ADDED Requirements

### Requirement: Coverage is a check of the fast layer

The coverage check SHALL be a check-fast task of the conformance
crate's own moon project, separate from its tests, and SHALL exit
non-zero on any finding (core.25). It is no static check, so no gate
SHALL require it.

#### Scenario: The fast layer runs coverage

- **WHEN** the check-fast tasks run
- **THEN** the conformance project's coverage task runs, and a finding fails the run

## MODIFIED Requirements

### Requirement: A registered clause is reported as pending on every run

The coverage check SHALL print each registered clause as pending, with
its unit and reason, on every run whether it passes or fails, and
SHALL never count a pending clause as covered. Its output SHALL be
shown in the run's log on a pass as on a failure.

#### Scenario: Pending on a pass

- **WHEN** the coverage check passes
- **THEN** its output lists every registered clause as pending with its unit, and the number of clauses cited and pending
