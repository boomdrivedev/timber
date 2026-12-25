# Spec Delta

## ADDED Requirements

### Requirement: sluice's landing asks by sluice check

The sluice landing SHALL ask for checks by one run, in the repository, of
`sluice check` with the revision's whole commit, `--check` for each check,
`--branch` and `--json`, and SHALL never give `--wait`. A revision that the
repository does not hold SHALL be absent, with no run.

#### Scenario: Two checks

- **WHEN** `shop:load-test` and `shop:accessibility` are asked for at `4f1c9ae` of `main`
- **THEN** sluice runs once, as `sluice check <the whole commit> --check shop:load-test --check shop:accessibility --branch main --json`

#### Scenario: A revision not held

- **WHEN** a check is asked for at a revision that the repository does not hold
- **THEN** it is absent naming the revision, and sluice is not run

### Requirement: sluice's answer is read by its document

The sluice landing SHALL read each check's `state` and `why` from the
document that sluice printed, and SHALL pass over a key it does not know.
A document of another revision, one that lacks a check asked for, and a
state it does not know SHALL each be unreadable, naming it (58).

#### Scenario: Each state

- **WHEN** sluice prints its document for a check that passed, failed, runs or waits
- **THEN** the landing answers that state, with sluice's `why` for the one that failed and the one that waits

#### Scenario: A state added later

- **WHEN** a check's `state` is `paused`
- **THEN** the ask is unreadable naming the check and `paused`

#### Scenario: Another revision

- **WHEN** the document names another commit than the one asked
- **THEN** the ask is unreadable naming both

### Requirement: sluice's refusal is told from its failure

Where sluice exits 2 with an error document of the kind `refused`, the ask
SHALL be refused with that document's message. Any other exit but 0, and a
sluice that cannot be started, SHALL be unreadable with its words, a
sluice too old to have `sluice check` among them (58, 59).

#### Scenario: A name that no task has

- **WHEN** sluice exits 2 printing an error document of the kind `refused`, its message `no task of 4f1c9ae has shop:scan`
- **THEN** the ask is refused naming `shop:scan`, with that message

#### Scenario: An older sluice

- **WHEN** sluice exits 2 printing no document, and `error: unrecognized subcommand 'check'` on its standard error
- **THEN** the ask is unreadable with those words, and not refused

#### Scenario: No sluice

- **WHEN** no `sluice` is on `PATH`
- **THEN** the ask is unreadable naming `sluice`

### Requirement: sluice with no remote is asked for no check

With no remote bound, sluice signs no result, so none could count. The
sluice landing SHALL then refuse an ask, saying that it signs no result,
and SHALL not run sluice.

#### Scenario: No remote bound

- **WHEN** the landing is bound to sluice with no remote, and `shop:accessibility` is asked for
- **THEN** it is refused naming `shop:accessibility`, and sluice is not run
