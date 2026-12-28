# Spec Delta

## ADDED Requirements

### Requirement: Status prints each version of a move on one line

As text, status SHALL print each version that it reads from a move or from an
installation's report as a command prints a name from outside: the version a
channel is at, the versions a promotion moved it to and from, the version an
installation should run or waits for, and the version it runs. The page and
the JSON document SHALL hold each as they write every string.

#### Scenario: A channel at a version that holds a line's end

- **WHEN** the version of a channel's newest move is `1.0.0`, a line's end and then `::error::x`
- **THEN** status prints the channel's line and the promotion's line each as one line, with the line's end as `\n`, and no line begins with `::`

#### Scenario: A move from such a version

- **WHEN** a channel moved from that version to `1.0.1`
- **THEN** the promotion's line names `1.0.1` and then that version on the same line, with the line's end as `\n`

#### Scenario: An installation of such a version

- **WHEN** an installation runs that version by its report, and follows a channel at it
- **THEN** the installation's line is one line that names the version twice, each with the line's end as `\n`

#### Scenario: A version that holds nothing to escape

- **WHEN** the version is `0.61.0-rc.1+build.5`
- **THEN** status prints it character for character
