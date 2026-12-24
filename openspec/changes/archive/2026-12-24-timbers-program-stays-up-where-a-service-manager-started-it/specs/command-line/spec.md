# Spec Delta

## MODIFIED Requirements

### Requirement: Serve is a command

`timber serve` SHALL take no argument that moves its address. It SHALL
take `--managed`, which says that the host's service manager started it,
and SHALL run as the host's serving process until it ends as
`serving-process` says, exiting 0 where the host's process already holds
the lock, and 3 naming the address and the system's words where the port
cannot be bound (114).

#### Scenario: An argument that would move it

- **WHEN** `timber serve --port 8080` is run
- **THEN** it exits 2 naming the argument it cannot read, and binds nothing

#### Scenario: The flag's help

- **WHEN** `timber serve --help` is run
- **THEN** it says that `--managed` is for a service manager that starts timber again each time it ends, and names no service manager and no other product
