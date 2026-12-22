# Spec Delta

## MODIFIED Requirements

### Requirement: The credential is the host's, reached at use

The registry profile SHALL reach a registry's credential at the moment
of use through the host's Docker configuration and the credential helper
it names, but for the registry that a job's sign-in marks hosted, whose
credential is the job's own (see "A job signs in to the hosted registry
with its identity token"). It SHALL keep no credential, write none into
any file, and name none in the bindings file (64, core.21).

#### Scenario: A registry behind a credential helper

- **WHEN** the host's Docker configuration names a credential helper for the registry and an artifact is put
- **THEN** the store asks the helper for the credential when the registry asks for one, and no file timber writes holds it

#### Scenario: No credential for a registry that asks for one

- **WHEN** the registry answers that a credential is required and the host has none for it
- **THEN** the operation is refused carrying the registry's words, and names the registry

## ADDED Requirements

### Requirement: A blob over 64 MiB is sent in parts

put-bytes SHALL send a blob of more than 64 MiB by the protocol's
chunked upload: after the upload is opened, a `PATCH` of each part of
64 MiB or less in order, each to the location the registry answered
last and naming its byte range, then a `PUT` of that location naming the
digest with no body. A blob of 64 MiB or less SHALL go in one `PUT`, as
before (`timber-sends-a-file-over-64-mib-to-a-registry-in-parts`).

#### Scenario: One byte over

- **WHEN** a blob of 64 MiB and one byte is put to a registry that holds no blob of its digest
- **THEN** the store sends a `PATCH` of the first 64 MiB, naming the range `0-67108863`, a `PATCH` of the last byte to the location the first answered, naming `67108864-67108864`, and a `PUT` of the second's location naming the digest with an empty body

#### Scenario: Exactly 64 MiB

- **WHEN** a blob of exactly 64 MiB is put
- **THEN** the store sends it in one `PUT` naming its digest, and sends no `PATCH`

#### Scenario: A mount declined for a large blob

- **WHEN** a registry declines the mount of a blob of 100 MiB and answers an upload's location
- **THEN** the blob's bytes are read from the repository it was mounted from and sent in two parts through that upload

### Requirement: A part the registry refuses ends the upload

put-bytes SHALL answer a part's `PATCH` that the registry does not take:
unreadable in the registry's words for a 5xx, refused in the registry's
words for any other status but 202, and unreadable, naming the missing
location, for a 202 with no `Location`. Each answer names the upload. In
each case put-bytes SHALL send no further part and no closing `PUT`. A
part is never sent again.

#### Scenario: A part refused

- **WHEN** the registry answers the first part of a 100 MiB blob with 416
- **THEN** put-bytes is refused carrying the registry's words, and no second part and no `PUT` is sent

### Requirement: Parts pass against real registries

A blob of 64 MiB and one byte SHALL be put in parts and read back whole,
its digest checked, against zot and against the reference distribution
in the tools layer, run by hand.

#### Scenario: zot and the reference distribution

- **WHEN** the tools layer puts a blob of 64 MiB and one byte to a zot and to a reference distribution, each started for the test
- **THEN** each answers the blob's digest, and a read answers the same bytes

### Requirement: A job signs in to the hosted registry with its identity token

For the host of the registry that a job's sign-in marks hosted, the
registry profile SHALL answer each `Bearer` challenge by posting
`grant_type=refresh_token` to its realm, with the job's identity token
for the cloud's origin, asked at that moment, as the refresh token. It
SHALL read no Docker configuration for that host. Every other host's
credential stays the host's Docker configuration's
(`docker-credential-timber-signs-in-to-the-clouds-registry`).

#### Scenario: A hosted registry with a password beside it

- **WHEN** a job's store is bound to `registry.timber.dev/acme/shop`, marked hosted with the cloud `https://app.timber.dev`, its Docker configuration holds a username and a password for `registry.timber.dev`, and the registry answers a manifest put with a challenge whose realm is `https://app.timber.dev/registry/token`
- **THEN** the store posts `grant_type=refresh_token` with the job's identity token for the audience `https://app.timber.dev` to that realm, asks for `repository:acme/shop/acme/site:pull,push`, sends the put once more with the token answered, and sends no password

#### Scenario: Another registry in the same job

- **WHEN** the same job reads a store at `ghcr.io/acme-inc/shop`, which its sign-in does not mark hosted
- **THEN** the store reaches the credential for `ghcr.io` through the Docker configuration, as before, and asks no identity token

### Requirement: The job's identity token goes only to the cloud's realm

Where a challenge from the hosted registry's host names a realm whose
origin is not the cloud's origin, the registry profile SHALL refuse the
request, naming the realm and the cloud's origin, and SHALL ask no
identity token and send nothing to the realm.

#### Scenario: A realm elsewhere

- **WHEN** the hosted registry `registry.timber.dev` answers a read with a challenge whose realm is `https://tokens.example/token`, and the cloud is `https://app.timber.dev`
- **THEN** the read is refused naming `https://tokens.example/token` and `https://app.timber.dev`, no identity token is asked, and nothing reaches `tokens.example`
