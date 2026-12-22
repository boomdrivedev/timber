# Spec Delta

## ADDED Requirements

### Requirement: `[secrets]` names where a repository's keys are and what opens them

The profile SHALL answer `[secrets]` at the revision asked: `store`, an
address `<scheme>://<rest>` that SecretSpec reads and writes, as written,
and `sign_in`, the names that SecretSpec gives to what opens it, in their
order. It SHALL answer none where the file holds no `[secrets]`, and SHALL
know no scheme and no name of a provider's
(`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`).

#### Scenario: A store and its sign-in

- **WHEN** the file holds `[secrets]` with `store = "onepassword+token://acme-{installation}"` and `sign_in = ["service_account_token"]`
- **THEN** the profile answers that address, `{installation}` in it, and the one name `service_account_token`

#### Scenario: A provider with a session of its own

- **WHEN** the file holds `store = "awssm://eu-west-1"` and `sign_in = []`
- **THEN** the profile answers that address and no name

#### Scenario: No table

- **WHEN** the file holds no `[secrets]`
- **THEN** the profile answers none

### Requirement: A `[secrets]` outside its form is unreadable

A `[secrets]` SHALL hold `store` and `sign_in` and no other key. A `store`
that is no `<scheme>://<rest>`, or holds a `{` or `}` outside
`{installation}`, SHALL be unreadable, as SHALL a name in `sign_in` that is
not ASCII letters, digits and `_` beginning with a letter, or that another
equals ignoring case. The answer SHALL name the file, the revision,
`[secrets]` and the key.

#### Scenario: A key besides the two

- **WHEN** the file's `[secrets]` holds `store`, `sign_in` and `token`
- **THEN** the answer is unreadable naming `[secrets]` and `token`

#### Scenario: No sign_in

- **WHEN** the file's `[secrets]` holds `store` alone
- **THEN** the answer is unreadable naming `sign_in`, and says that a provider with a session of its own takes `sign_in = []`

#### Scenario: Another word in braces

- **WHEN** `store` is `"vault://kv/{component}"`
- **THEN** the answer is unreadable naming `store` and `{installation}`

#### Scenario: Two names that differ by case

- **WHEN** `sign_in` is `["token", "TOKEN"]`
- **THEN** the answer is unreadable naming `sign_in`, since one secret would hold both

### Requirement: A store that holds a password is unreadable, and is not repeated

A `store` whose address holds a password, as `<user>:<password>@` before
its host does, SHALL be unreadable naming the file and `store`, with no
part of the address in the answer (`no-credential-in-the-repository`,
`no-tool-repeats-a-secret-or-a-private-name`).

#### Scenario: A password in the address

- **WHEN** `store` is `"vault://ci:s3cret@vault.acme.dev/kv"`
- **THEN** the answer is unreadable naming `store`, says that an address holds no password, and does not hold `s3cret`

#### Scenario: An account in the address

- **WHEN** `store` is `"onepassword://work@Production"`
- **THEN** the profile answers it as written

### Requirement: An installation's place is the store filled with its joined name

The address of an installation's place SHALL be `store` with each
`{installation}` replaced by the installation's joined name,
`<component>-<installation>`, whose component is `repository` where the
repository declares none. Where `store` holds no `{installation}`, every
installation's place SHALL be the one address.

#### Scenario: A place of its own

- **WHEN** `store` is `"onepassword+token://acme-{installation}"`, and `site` declares `production`
- **THEN** the address of its place is `onepassword+token://acme-site-production`

#### Scenario: No component declared

- **WHEN** the repository declares no component, and its installation is `live`
- **THEN** the address of its place is `onepassword+token://acme-repository-live`

#### Scenario: One place for all

- **WHEN** `store` is `"awssm://eu-west-1"`
- **THEN** every installation's place is `awssm://eu-west-1`
