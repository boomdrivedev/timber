# registry-credential-helper Specification

## Purpose
`docker-credential-timber`, the credential helper that timber ships for
the cloud's registry: what each verb of Docker's credential helper
protocol answers, in a GitHub Actions job and outside one, and where the
binary ships
(`docker-credential-timber-signs-in-to-the-clouds-registry`).

## Requirements

### Requirement: In a job, the helper answers the job's identity token

In a GitHub Actions job, `docker-credential-timber get` SHALL read a
server's address on its standard input and, where that is the host of the
cloud's own registry, answer, on its standard output, the address as `ServerURL`, `<token>` as `Username`, and as
`Secret` the job's identity token, asked at that moment with the cloud's
origin as its audience: `TIMBER_CLOUD`'s, else `https://app.timber.dev`.
It SHALL write the token nowhere else (`timber-keeps-no-credential`).

#### Scenario: A job's get

- **WHEN** `docker-credential-timber get` runs in a job that sets `GITHUB_ACTIONS` to `true`, gives its token URL and bearer, and sets no `TIMBER_CLOUD`, with `registry.timber.dev` on its standard input
- **THEN** it asks the token URL once with the audience `https://app.timber.dev`, prints `{"ServerURL":"registry.timber.dev","Username":"<token>","Secret":"<the token>"}`, exits 0, and writes no file

#### Scenario: A job of the test copy

- **WHEN** the same job sets `TIMBER_CLOUD` to `https://timber.codecorral.dev` and asks for `registry.codecorral.dev`
- **THEN** the token URL is asked with the audience `https://timber.codecorral.dev`

### Requirement: The helper answers for the cloud's own registry alone

`docker-credential-timber get` SHALL answer the job's identity token for the
host of the own registry of the job's cloud alone: `registry.timber.dev` for
`https://app.timber.dev`, and `registry.codecorral.dev` for
`https://timber.codecorral.dev`. For any other address, and in a job of any
other cloud, it SHALL print `credentials not found in native keychain`, exit 1
and ask no token, naming on its standard error the address, and the registry
it answers for where the cloud has one.

#### Scenario: Another server

- **WHEN** `docker-credential-timber get` runs in a job that gives its token URL and bearer, with `ghcr.io` on its standard input
- **THEN** it prints `credentials not found in native keychain`, exits 1, names `ghcr.io` and `registry.timber.dev` on its standard error, and asks no token

#### Scenario: Another cloud's registry

- **WHEN** the same job sets `TIMBER_CLOUD` to `https://timber.codecorral.dev` and asks for `registry.timber.dev`
- **THEN** it answers no credential, names `registry.codecorral.dev` as the registry it answers for, and asks no token

### Requirement: The helper reads a server's address as timber's client does

The helper SHALL hold an address to the cloud's registry by the function by
which timber's own client does: the whole address is the registry's host,
whatever its letters' case.

#### Scenario: An address that only holds the host

- **WHEN** `docker-credential-timber get` runs in a job of `https://app.timber.dev` with `registry.timber.dev.example`, `registry.timber.dev:8443` or `http://registry.timber.dev` on its standard input
- **THEN** it answers no credential and asks no token

#### Scenario: The host in other letters

- **WHEN** the same job asks for `Registry.Timber.dev`
- **THEN** it answers the job's identity token

### Requirement: The helper answers no credential where a job gives none

Outside a GitHub Actions job, and in a job that gives no token URL or
bearer, `docker-credential-timber get` SHALL print
`credentials not found in native keychain`, as Docker's helpers name no
credential, and exit 1. Its standard error SHALL name why: no job, or
the setting the job does not give. It SHALL reach nothing.

#### Scenario: A host's get

- **WHEN** `docker-credential-timber get` runs where `GITHUB_ACTIONS` is not set
- **THEN** it prints `credentials not found in native keychain`, exits 1, names that it answers only in a GitHub Actions job on its standard error, and asks no token

#### Scenario: A job with no id-token permission

- **WHEN** it runs in a job that sets `GITHUB_ACTIONS` to `true` and gives no `ACTIONS_ID_TOKEN_REQUEST_URL`
- **THEN** it prints `credentials not found in native keychain`, exits 1, and names `ACTIONS_ID_TOKEN_REQUEST_URL` on its standard error

### Requirement: A job's token that cannot be had fails the helper

In a job, where the cloud's address is no origin that timber takes, or
the token URL cannot be reached or answers no token, `docker-credential-timber get`
SHALL exit 1 with words that name `TIMBER_CLOUD` or the token URL's
answer, and SHALL print no credential.

#### Scenario: A token URL that answers 500

- **WHEN** `docker-credential-timber get` runs in a job whose token URL answers 500
- **THEN** it exits 1, its words name the 500 and the answer's body, and it prints no `Secret`

#### Scenario: A cloud's address of no origin

- **WHEN** it runs in a job whose `TIMBER_CLOUD` is `ftp://timber.example`
- **THEN** it exits 1 naming `TIMBER_CLOUD` and the address, and asks no token

### Requirement: The helper stores, erases and lists nothing

`docker-credential-timber store` and `erase` SHALL read their input,
write nothing and exit 1, saying that the helper keeps no credential.
`list` SHALL print `{}` and exit 0. `version` and `--version` SHALL
print `docker-credential-timber` and the version, tree and build that
`timber --version` prints. Any other verb SHALL exit 1 naming the verbs
it takes.

#### Scenario: A login that would store

- **WHEN** `docker-credential-timber store` runs with a username and secret on its standard input
- **THEN** it exits 1 saying it keeps no credential, and no file is written

#### Scenario: The helper's version

- **WHEN** `docker-credential-timber version` runs
- **THEN** it prints `docker-credential-timber ` and the words that follow `timber ` in `timber --version`, the tree id and the build among them, and exits 0

### Requirement: The helper ships beside timber

Each release archive and the flake's `default` package SHALL hold
`docker-credential-timber` beside `timber`, built from the same
files, so that a Docker configuration whose `credHelpers` names
`timber` for a registry's host finds it on the path that holds
`timber`.

#### Scenario: The flake's package

- **WHEN** the flake's `default` package is built
- **THEN** its `bin/` holds `timber` and `docker-credential-timber`, and each names the same tree
