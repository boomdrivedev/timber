# Spec Delta

## MODIFIED Requirements

### Requirement: A name from outside is printed on one line

A command SHALL print each name that it reads from a ref, a tag or a record,
such as a record's path, a check or a build, with each control character
escaped, a line's end among them, with no `##`, and with no `::` at its
beginning, so no part of a name begins a line or is a command of a CI job. So
SHALL each line that names a record that could not be read be printed, the
parser's words among it. A document that `--json` prints SHALL hold each name
as JSON writes it.

#### Scenario: A record's path that holds a line's end

- **WHEN** a file that is no record is at a path that holds a line's end and then `::warning::`
- **THEN** the command names it on one line, with the line's end as `\n`, and no line that it prints begins with `::`

#### Scenario: A name that begins as a command

- **WHEN** a build whose name is `::warning::c`, or that name after spaces, begins a line of an answer
- **THEN** the line's first `::` is printed with its second character escaped, and the rest of the name as it is

## ADDED Requirements

### Requirement: An address in a reason is printed as it is

A command SHALL print each part of a name or a reason that ends no line,
moves no terminal and is no command of a CI job unchanged. A `::` within the
text, as an IPv6 address holds it, SHALL be printed as it is, since a CI job
reads one only at the beginning of a line.

#### Scenario: A reason that names an IPv6 address

- **WHEN** a store at `https://[::1]:5000/v2/` cannot be read, and the reason names that address
- **THEN** the command prints `https://[::1]:5000/v2/` in the reason, character for character
