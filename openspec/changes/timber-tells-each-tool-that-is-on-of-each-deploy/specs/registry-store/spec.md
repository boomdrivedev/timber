# Spec Delta

## ADDED Requirements

### Requirement: No answer repeats a registry's credential

No answer of the registry store SHALL repeat what a credential helper printed
or a credential that the host's Docker configuration holds, whether or not the
read has an end. A helper that failed SHALL be named with how it ended alone,
and an answer that repeats the credential SHALL be told by its status alone.
An unknown media type from a `Content-Type` that holds it SHALL be told as not
shown (`no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`,
`timber-keeps-no-credential`).

#### Scenario: A helper that prints a secret and fails

- **WHEN** the host's Docker configuration names a helper that prints a secret on its standard output and its standard error and exits 1
- **THEN** the answer is unreadable, names the registry and the helper, and holds the secret nowhere

#### Scenario: A helper with no credential

- **WHEN** the helper exits 1 and prints `credentials not found in native keychain`
- **THEN** the registry is asked with no credential

#### Scenario: A registry that repeats the credential

- **WHEN** the registry, or the realm of its token, refuses a request in words that hold the credential it was sent
- **THEN** the answer gives the status, says that the credential is repeated, and holds none of the registry's text

#### Scenario: A registry that repeats the credential in JSON's escapes

- **WHEN** the password is `p<q-secret`, and the registry refuses a request with `denied for p\u003cq-secret` in its JSON
- **THEN** the answer gives the status, says that the credential is repeated, and holds none of the registry's text

#### Scenario: A 200 that cannot be read and repeats the credential

- **WHEN** the registry or GitHub's API answers a read with 200 and a body of another form that holds the credential
- **THEN** the answer is told as a refusal that repeats it is

### Requirement: A realm with no usable token is told in one way

A realm that answers 200 with no token that timber can use SHALL be told by
its status and that the answer holds no token, whatever its body is
(`no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`).

#### Scenario: A realm that answers no token

- **WHEN** the realm answers 200 with a bare text, a number under `token`, a list, a body cut short, an empty body, or neither `token` nor `access_token`
- **THEN** the answer gives the status, says that the answer holds no token, and gives no value of the body and no word of its parser

### Requirement: An address is named by its scheme, host, port and path

The registry store SHALL name each address in an answer, its own or one that a
header gave, by its scheme, host, port and path, and by no path where that
holds the credential that was sent
(`no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`).

#### Scenario: An address with a query

- **WHEN** a page's `Link`, the `Location` of an upload or of a declined mount, or a realm gives an address whose query holds the password, or a key of a signed address, and the address cannot be read
- **THEN** the address is asked as it was given, and the answer names it with no query

#### Scenario: An address whose path holds the credential

- **WHEN** the path of such an address holds the password, as it is or percent-encoded
- **THEN** the answer names its scheme, host and port alone

#### Scenario: An address with a user

- **WHEN** such an address gives a user and a password before its host
- **THEN** the answer names neither

### Requirement: A listing that was read is never refused for what it holds

The registry store SHALL answer a listing that it read, whatever its page
holds of the registry's credential
(`absent-refused-and-unreadable-are-three-answers`).

#### Scenario: A page of cache entries that holds the password by chance

- **WHEN** the password is `site`, and the page of tags of the cache of `acme/site` lists an entry, a tag that the store could not have written, and a tag whose manifest is gone
- **THEN** the listing is read, and each of the three is answered as it is for a password that the page does not hold

#### Scenario: A cache entry whose tag holds the credential

- **WHEN** a page of tags lists a tag that holds the credential, and the tag's manifest is gone or is no cache manifest
- **THEN** the listing is read, the entry is absent or unreadable as for any other tag, and its words name no tag and say that the credential is repeated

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
