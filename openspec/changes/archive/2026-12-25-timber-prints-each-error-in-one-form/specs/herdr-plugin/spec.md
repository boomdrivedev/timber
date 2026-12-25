# Spec Delta

## MODIFIED Requirements

### Requirement: The four answers are never confused

The pane SHALL render a value, an absence, a refusal and an unreadable
answer each in its own words, wherever one stands. That includes the
whole document, a row, a channel's head or chain, the installations, and
what was published. Each that is no value SHALL lead with its error's
`kind`, then show its `message`, which carries the source's own words
verbatim (58, 59), a line of the frame for each of its lines.

#### Scenario: One channel's chain refused

- **WHEN** a repository's answer holds `beta` at a version and `stable`'s chain refused with the drive store's words
- **THEN** the pane shows `beta` and its chain, and `stable` as refused with the drive store's words verbatim, and neither as empty or absent

#### Scenario: Nothing published on this host

- **WHEN** what this host published is answered absent
- **THEN** the pane shows it as absent with the process's words, never as an empty list

## ADDED Requirements

### Requirement: The pane shows the commands that help

Beneath an error's message the pane SHALL show each command of its `next`,
one on a line after `next: `, and no such line where `next` is empty. It
SHALL run none of them.

#### Scenario: An error with a command

- **WHEN** a channel's answer is an error whose `next` is `["timber policy"]`
- **THEN** the pane shows its kind and its message, then a line `next: timber policy`

#### Scenario: An error with none

- **WHEN** a channel's answer is an error whose `next` is `[]`
- **THEN** the pane shows its kind and its message, and no line that begins `next:`

### Requirement: The pane says an error of a kind that it does not know

An error whose `kind` is none of the three SHALL be shown by its message, as
an error of no known kind. A document that is neither an answer nor an error
SHALL be shown as it came.

#### Scenario: A kind of a later timber

- **WHEN** a row's answer is an error of the kind `expired` with the message `the token ran out`
- **THEN** the row says that the error is of no known kind and shows `the token ran out`, and every other row is shown as answered

#### Scenario: A document in another form

- **WHEN** the process answers `{"refused":"no"}` at the root
- **THEN** the pane says that this is no answer of timber's, and shows it as it came
