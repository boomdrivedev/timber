# Spec Delta

## ADDED Requirements

### Requirement: What a credential helper printed is in no answer

Where a credential helper fails, the registry store's answer SHALL be
unreadable, naming the registry and the helper, and SHALL hold nothing that
the helper printed, for a read with an end and for every other
(`no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`,
`timber-keeps-no-credential`). A helper that says that it holds no credential
SHALL be taken as having none.

#### Scenario: A helper that prints a secret and fails

- **WHEN** the host's Docker configuration names a helper that prints a secret on its standard output and its standard error and exits 3
- **THEN** the answer is unreadable, names the registry and the helper, and holds the secret nowhere

#### Scenario: A helper with no credential

- **WHEN** the helper exits 1 and prints `credentials not found in native keychain`
- **THEN** the registry is asked with no credential

### Requirement: A read with an end reads the Docker configuration as any other

The registry store SHALL find the same credential in the host's Docker
configuration whether or not the read has an end. A configuration of a wrong
form SHALL be unreadable in both, with no helper run.

#### Scenario: Helpers of a wrong form

- **WHEN** the configuration names `credsStore` as `5`, or a helper that is no text in `credHelpers`, and a read has an end
- **THEN** the answer is unreadable, and the registry is not asked with no credential

#### Scenario: Entries of a wrong form beside a helper

- **WHEN** the configuration names the registry's own helper, and its `auths` is no table
- **THEN** the answer is unreadable, and the helper is not run
