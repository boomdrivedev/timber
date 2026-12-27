## ADDED Requirements

### Requirement: A host signs in to the hosted registry with its statement

For the registry that an attached host's sign-in marks hosted, the registry
profile SHALL answer each `Bearer` challenge as a job's, with the host's
registry statement as the refresh token
(`a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token`).
It SHALL ask the serving process for a new statement at each challenge, and
SHALL write it nowhere.

#### Scenario: A host's cache entry

- **WHEN** a host's push puts an entry into `registry.timber.dev/acme/shop`, marked hosted with the cloud `https://app.timber.dev`, and the registry answers with a challenge whose realm is `https://app.timber.dev/registry/token`
- **THEN** the store posts `grant_type=refresh_token` with the host's statement for `https://app.timber.dev` to that realm, asks for `repository:acme/shop/acme/site/cache/moon:pull,push`, and sends the request once more with the token answered

#### Scenario: A token that ends during a push

- **WHEN** the registry takes the first entry of a push and answers the second with 401, since the token's 5 minutes are over
- **THEN** the store asks for a second statement, and the entry is written with the new token

#### Scenario: A host with no key

- **WHEN** the serving process answers that the host's key cannot be read
- **THEN** the push answers unreadable with those words, nothing is sent to the realm, and no Docker configuration is read

### Requirement: The host's statement goes only to the cloud's realm

Where a challenge from an attached host's hosted registry names a realm
whose origin is not the cloud's, the registry profile SHALL refuse the
request, naming the realm and the cloud's origin. It SHALL ask no statement
and send nothing to the realm. No answer and no error SHALL hold a
statement's text.

#### Scenario: A realm elsewhere on a host

- **WHEN** the hosted registry answers a host's push with a challenge whose realm is `https://tokens.example/token`, and the cloud is `https://app.timber.dev`
- **THEN** the push is refused naming both, the serving process is asked no statement, and nothing reaches `tokens.example`

#### Scenario: Another port or scheme

- **WHEN** the cloud is `https://app.timber.dev`, and the realm is `https://app.timber.dev:8443/registry/token` or `http://app.timber.dev/registry/token`
- **THEN** the push is refused, and no statement is asked

#### Scenario: A realm that repeats the statement

- **WHEN** the cloud's realm answers 401 with a body that holds the statement it was sent
- **THEN** the push's answer names the realm and its status, and holds no text of the statement

### Requirement: A record's store keeps its sign-in and its end together

A store opened from a version's record with both a sign-in and an end SHALL
sign in to the hosted registry as that sign-in says, and SHALL ask for its
credential within the end. Once the end is over, it SHALL ask no identity
token and no statement, and SHALL send nothing. This SHALL hold for the
binding's own store as for a registry that the record names.

#### Scenario: A read within its end

- **WHEN** a store is opened with a job's sign-in and an end 60 seconds away, once as the binding's own and once from a record that names `registry registry.timber.dev/acme/shop`, and a name is read in each
- **THEN** each read signs in with the job's identity token, and no Docker configuration is read

#### Scenario: A read past its end

- **WHEN** the same two stores are opened with an end that is over, and a name is read in each
- **THEN** each read is unreadable, saying that its time was over, no identity token is asked, and nothing reaches the registry or the realm

### Requirement: One login of a registry's host serves each repository of a push

The registry profile SHALL look up a login in the Docker configuration by
the registry's host alone, and SHALL trade the login's `identitytoken` at
the challenge's realm for each repository that it writes.

#### Scenario: A run's own login

- **WHEN** `DOCKER_CONFIG` names a folder whose `config.json` holds one `identitytoken` under the registry's host, and a folder with an archive and `signed-result.json` is pushed to that host's `acme/shop`
- **THEN** the realm is asked with that token for `acme/shop/acme/site/cache/moon` and for `acme/shop/acme/site/cache/runs`, and both are written

### Requirement: A token is asked for the one repository of its request

The registry profile SHALL form the scope of each token from the
repository of the request and its method, and never from the challenge. It
SHALL refuse a repository's name that is no path of letters, digits, `.`,
`_` and `-`, naming it, before a credential is read or a realm is asked.

#### Scenario: A challenge for another repository

- **WHEN** a registry answers a tag read in `acme/shop` with a `Bearer` challenge whose scope names `pull,push` on `acme/other`
- **THEN** the store asks the realm for `repository:acme/shop:pull` alone

#### Scenario: A name that holds a second scope

- **WHEN** a request is made for a repository named `one:pull,push repository:another`, and the registry answers with a `Bearer` challenge
- **THEN** the request is refused naming that text, and the realm is not asked

## MODIFIED Requirements

### Requirement: A write asks to pull and push its repository

Where a registry answers a write, a put, an upload or a mount, with a
`Bearer` challenge, the registry profile SHALL ask the challenge's realm
for a token scoped to pull and push the repository the write is for,
whatever the challenge names. A read SHALL ask to pull the repository it
is for, whatever the challenge names (64, C.1).

#### Scenario: A write challenged for pull alone

- **WHEN** a registry answers a manifest put with a `Bearer` challenge whose scope names only `pull` on the repository
- **THEN** the store asks the realm for `repository:<repository>:pull,push`, and sends the put once more with the token answered

#### Scenario: A read challenged for pull

- **WHEN** a registry answers a tag read with a `Bearer` challenge whose scope names `pull` on the repository
- **THEN** the store asks the realm for `repository:<repository>:pull`

### Requirement: The credential is the host's, reached at use

The registry profile SHALL reach a registry's credential at the moment of
use through the Docker configuration and the credential helper it names,
but for the registry that a sign-in marks hosted, whose credential is the
job's identity token or the host's statement, and for a run's push, whose
credential is the run's own login. It SHALL keep no credential,
write none into any file, and name none in the bindings file (64, core.21).

#### Scenario: A registry behind a credential helper

- **WHEN** the host's Docker configuration names a credential helper for the registry and an artifact is put
- **THEN** the store asks the helper for the credential when the registry asks for one, and no file timber writes holds it

#### Scenario: No credential for a registry that asks for one

- **WHEN** the registry answers that a credential is required and the host has none for it
- **THEN** the operation is refused carrying the registry's words, and names the registry
