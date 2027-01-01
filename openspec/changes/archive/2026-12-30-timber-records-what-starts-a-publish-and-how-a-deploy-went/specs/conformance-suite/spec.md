# Spec Delta

## ADDED Requirements

### Requirement: The drive store's group holds the events of a run

The drive store's group SHALL hold a drive store to recording a start, a begin, an
end, a lapse and an ask and answering them in order for their installation alone,
and to holding a report and its run's end both or neither.

#### Scenario: One run read back

- **WHEN** a start, a begin and a report with its end are recorded for `live`, and a start for `edge`
- **THEN** the events of `live` are the four in that order, and none of `edge`

### Requirement: The apply group holds each run to its start

The apply group SHALL hold an apply, over the fakes, to its begin before each call
of the credentials and the target, to one end on each way out, and to changing
nothing under a start or a begin that does not count
(`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`).

#### Scenario: An apply that can't read its key

- **WHEN** the fake credentials answer unreadable, and the apply runs under a start that counts
- **THEN** the fake drive store holds the start, a begin and an end `unreadable`, and no report

#### Scenario: A start that does not count

- **WHEN** the start named was replaced
- **THEN** no credential is read, the fake target records no call, and no event is written
