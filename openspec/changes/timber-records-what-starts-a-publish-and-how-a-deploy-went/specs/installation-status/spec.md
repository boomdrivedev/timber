# Spec Delta

## ADDED Requirements

### Requirement: The status shows each installation's newest start

`timber status` SHALL give, beneath each installation that has one, its newest start
that counts: its version, its try, and that it waits for a run, runs since a moment,
lapsed, or ended, with the answer and the source's words
(`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`). `--json`
SHALL carry the same as the installation's `start`. A start that converged on the
version that runs SHALL give no line.

#### Scenario: A deploy that runs

- **WHEN** a run of `live`'s start of `0.4.0` began at 14:00 and has no end
- **THEN** the line beneath `live` gives `0.4.0`, the try and that it runs since 14:00, and the JSON's `start` holds the same

#### Scenario: An installation with no start

- **WHEN** no start of `live` is held
- **THEN** its lines are as without this requirement, and the JSON's `start` is null

### Requirement: The status says what a stopped deploy waits for

For a newest start that lapsed or ended other than converged, `timber status` SHALL
give when the rule of when tries again, or, where only a new fact starts it, name
`timber apply <installation> --again`.

#### Scenario: A deploy that could not read its key

- **WHEN** the newest start of `live` ended `unreadable` at 14:02 with the words of its keys' store, and its wait ends at 14:15
- **THEN** the line gives `unreadable`, 14:02, those words and the next try at 14:15

#### Scenario: A deploy that was refused

- **WHEN** the newest start of `live` ended `refused`
- **THEN** the line gives the refusal's words and `timber apply live --again`, and no next try
