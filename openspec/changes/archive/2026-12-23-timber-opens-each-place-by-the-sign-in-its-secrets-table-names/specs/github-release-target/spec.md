# Spec Delta

## MODIFIED Requirements

### Requirement: The credential is the installation's, handed by value

The table's `credential` SHALL name the job's own token where
`github-actions` runs the installation, and elsewhere a key of the
installation's place (`installation-credentials`). current, apply and
report SHALL be handed the token, SHALL hold it for that operation alone,
and SHALL write it nowhere and put it in no answer's words (64, rule
core.21). desired SHALL be handed none.

#### Scenario: The store lacks the token

- **WHEN** the table names `credential = "FLUME_RELEASES"`, a kind runs the installation, and its place holds no `FLUME_RELEASES`
- **THEN** apply is unreadable naming `FLUME_RELEASES` and the place, and `gh` is not run

#### Scenario: The job's own token

- **WHEN** `github-actions` runs the installation, and the job sets `FLUME_RELEASES` to its own token
- **THEN** each run of `gh` has that token in `GH_TOKEN`, and no `FLUME_RELEASES`
