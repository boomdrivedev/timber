# Spec Delta

## ADDED Requirements

### Requirement: No answer repeats a registry's credential

No answer of the registry store SHALL repeat what a credential helper printed
or a credential that the host's Docker configuration holds, for a read with an
end and for every other: a helper that failed SHALL be named with how it ended
alone (`no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`,
`timber-keeps-no-credential`).

#### Scenario: A helper that prints a secret and fails

- **WHEN** the host's Docker configuration names a helper that prints a secret on its standard output and its standard error and exits 1
- **THEN** the answer is unreadable, names the registry and the helper, and holds the secret nowhere

#### Scenario: A helper with no credential

- **WHEN** the helper exits 1 and prints `credentials not found in native keychain`
- **THEN** the registry is asked with no credential

#### Scenario: A registry that repeats the credential

- **WHEN** the registry, or the realm of its token, refuses a request in words that hold the credential it was sent
- **THEN** the answer holds the registry's words with the credential taken out

#### Scenario: A registry that repeats the credential in JSON's escapes

- **WHEN** the password is `p<q-secret`, and the registry refuses a request with `denied for p\u003cq-secret` in its JSON
- **THEN** the answer holds the registry's words with the credential taken out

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

#### Scenario: A member given twice

- **WHEN** the registry's entry in `auths` gives `auth` twice, or `auths` gives the registry twice and one of the two is of a wrong form
- **THEN** the answer is unreadable, whether or not the read has an end

#### Scenario: An empty DOCKER_CONFIG

- **WHEN** `DOCKER_CONFIG` is set and empty
- **THEN** the credential is that of `.docker/config.json` under `HOME`, whether or not the read has an end
