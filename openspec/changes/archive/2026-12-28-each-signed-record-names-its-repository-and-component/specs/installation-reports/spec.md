# Spec Delta

## ADDED Requirements

### Requirement: A report is signed only with a time of convergence

A report's `converged_at` SHALL be the moment the target gave, in UTC.
Where the target's text is no RFC 3339 time, no report SHALL be signed,
and the report's answer SHALL be unreadable, naming the installation,
the text and an example of the form to write.

#### Scenario: A target's time in another zone

- **WHEN** a target says that it converged at `2026-11-06T20:04:11+02:00`
- **THEN** the report's `converged_at` is `2026-11-06T18:04:11Z`

#### Scenario: A target's text that is no time

- **WHEN** a target says that `web.staging` converged at `yesterday`
- **THEN** no report is signed, and the answer names `web.staging`, `yesterday` and `2026-11-06T18:04:11Z` as an example
