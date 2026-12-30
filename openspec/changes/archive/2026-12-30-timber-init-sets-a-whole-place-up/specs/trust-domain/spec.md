# Spec Delta

## ADDED Requirements

### Requirement: timber init says that an attached host's key is left out

On a host attached to an account, `timber init --key` SHALL say in one line,
in its text and among the `warnings` of its JSON answer, that it registers no
key of this computer's, since the attach froze the computer's own ledger. The
line SHALL change no exit code.

#### Scenario: An attached host's line

- **WHEN** an account's `host.toml` is on the host, and `timber init --key <a>` runs
- **THEN** one line says that this computer's key is left out and that the attach froze the ledger, and the exit is as it would be without the line

#### Scenario: A host with no account

- **WHEN** no account's `host.toml` is on the host, and `timber init --key <a>` registers the computer's key
- **THEN** no such line is said
