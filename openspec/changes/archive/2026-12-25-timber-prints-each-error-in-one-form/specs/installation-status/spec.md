# Spec Delta

## MODIFIED Requirements

### Requirement: Where each version runs on the command line

`timber status` SHALL print, beneath each published version's line and
above its notes, one line for each installation that runs it, as
`runs on` then the installation's name, then `since` and the time its
target says it converged, and nothing for a version that runs nowhere or
whose list is not answered; `--json` SHALL carry each version's `runs`
in the one answer form, a list of `installation`, `converged_at` and
`reported_at`, the moment of the apply that reported it (57).

#### Scenario: A version on two installations, as text and JSON

- **WHEN** `timber status` is asked as text and with `--json` while `production` and `staging` run `0.4.0`, converged at `2026-12-05T14:02:11Z` and `2026-12-04T09:00:00Z`
- **THEN** the text prints `runs on production since 2026-12-05T14:02:11Z` and `runs on staging since 2026-12-04T09:00:00Z` beneath `0.4.0`'s line, and the JSON carries `0.4.0`'s `runs` as `ok` with both, value for value
