# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: `[signing]` names a host key or a key service's key`
- TO: `### Requirement: `[signing]` names a host key, a key service's key or a workflow identity`

- FROM: `### Requirement: Status binds both signer profiles verify-only`
- TO: `### Requirement: Status binds every signer profile verify-only`

## MODIFIED Requirements

### Requirement: `[signing]` names a host key, a key service's key or a workflow identity

`[signing]` SHALL name either the host's signer and the path of its key
file, in sluice's `[signing]` shape (C.8); or a key in a key service by
its key ARN alone, `kms = "<key ARN>"`, whose ARN is the signer's name
(C.7); or the host's signer and `workflow = "github-actions"`, a GitHub
Actions job's workflow identity, signing as that signer with the job's
ID token (C.9).

#### Scenario: A host key's signing table

- **WHEN** the file's `[signing]` names the signer `laptop` and a key path beginning `~/`
- **THEN** publish signs as `laptop` with the key at that path under the home directory

#### Scenario: A CI job's signing table

- **WHEN** the file's `[signing]` names the signer `main` and `workflow = "github-actions"`
- **THEN** publish signs as `main` through the workflow identity profile, and the file names no key and no credential

### Requirement: Status binds every signer profile verify-only

For status, every signer profile SHALL be bound verify-only, the key
service profile bound to reach no service, whatever `[signing]` names,
since status reaches no signer (60). The workflow identity profile
reaches no service to verify.

#### Scenario: A host key host asking status

- **WHEN** a host whose `[signing]` names a host key is bound for status
- **THEN** every signer profile is bound verify-only, and the binding names no signer

#### Scenario: A CI job asking status

- **WHEN** a host whose `[signing]` names a workflow identity is bound for status
- **THEN** every signer profile is bound verify-only, the binding names no signer, and no ID token is asked for

### Requirement: Every host binds every signer profile for verify

The binding SHALL bind every signer profile on every host: the one
`[signing]` names first, signing as its signer, and the others
verify-only, so a claim made by any kind of signer is told on any host
whatever it signs with (80, 92). A host whose file names no `[signing]`
SHALL bind the given host key first, signing as the host's name, for
publish, promote and follow, and every profile verify-only for every
other command.

#### Scenario: A host key host

- **WHEN** a host whose `[signing]` names a host key is bound for verify
- **THEN** the signers bound are the host key, signing as its signer, then the key service signer and the workflow identity signer, each verify-only

#### Scenario: A key service host

- **WHEN** a host whose `[signing]` names a KMS key ARN is bound for publish
- **THEN** the binding's signer is that ARN, and the signers bound are the key service signer bound to that key, then the host key and the workflow identity signer, each verify-only

#### Scenario: A CI job's host

- **WHEN** a host whose `[signing]` names the signer `main` and a workflow identity is bound for follow
- **THEN** the binding's signer is `main`, and the signers bound are the workflow identity signer, signing as `main`, then the host key and the key service signer, each verify-only

#### Scenario: A host that names no signer, publishing

- **WHEN** a host whose file names no `[signing]` is bound for publish
- **THEN** the binding's signer is the host's name, and the signers bound are the given host key, signing as it, then the key service signer and the workflow identity signer, each verify-only, and no key is read or made in binding them

#### Scenario: A host that names no signer, following

- **WHEN** a host whose file names no `[signing]` is bound for follow
- **THEN** the binding's signer is the host's name, and the signers bound are the given host key, signing as it, then the key service signer and the workflow identity signer, each verify-only

#### Scenario: A host that signs nothing

- **WHEN** a host whose file names no `[signing]` is bound for verify
- **THEN** every signer profile is bound verify-only, and nothing is read, made or reached in binding them

#### Scenario: A key service host asking status

- **WHEN** a host whose `[signing]` names a KMS key ARN is bound for status
- **THEN** every signer profile is bound verify-only, the key service profile reaching no service, and the binding names no signer

## ADDED Requirements

### Requirement: A `[signing]` table that names a workflow outside its form is unreadable

A `[signing]` table SHALL be unreadable, naming the file and the table
or its key, and nothing SHALL be read or written, where it names
`workflow` with any value but `github-actions`, `workflow` with no
`signer`, or `workflow` beside `key` or `kms` (58, 59, core.19).

#### Scenario: Another CI's workflow

- **WHEN** the file's `[signing]` names the signer `main` and `workflow = "gitlab"`
- **THEN** publish answers unreadable naming the file and `[signing] workflow`, saying it reads `github-actions` alone

#### Scenario: A workflow beside a key

- **WHEN** the file's `[signing]` names the signer `main`, `workflow = "github-actions"` and a key path
- **THEN** publish answers unreadable naming the file and `[signing]`, saying a workflow identity signs with no key

### Requirement: `[sigstore]` names the Sigstore instance

The file SHALL name the Sigstore instance the workflow identity profile
signs through and verifies under, where it is not Sigstore's
public-good instance, as `[sigstore]` with `root`, the path of the
instance's trusted root, and `signing`, the path of its signing
configuration, each in Sigstore's own JSON form. With no `[sigstore]`,
the binding SHALL take the public-good instance as the pinned Sigstore
crates carry it (118, 142, C.9).

#### Scenario: The given instance

- **WHEN** the file names no `[sigstore]`
- **THEN** the workflow identity profile is bound to Sigstore's public-good trusted root and signing configuration, and no file is read for them

#### Scenario: Another instance

- **WHEN** the file's `[sigstore]` names a `root` and a `signing` path beginning `~/`
- **THEN** the workflow identity profile verifies under that root and signs through the authority and the log that signing configuration names

### Requirement: A `[sigstore]` table that cannot be read is unreadable

A `[sigstore]` table naming one of `root` and `signing` without the
other, a key besides them, a value that is not a path, absolute or
beginning `~/`, or a file that cannot be read or does not parse as its
form, SHALL be unreadable naming the file and the key, or the named
file with the parser's or the operating system's words, and nothing
SHALL be read or written (58, 59, core.19).

#### Scenario: A root with no signing configuration

- **WHEN** the file's `[sigstore]` names `root` alone
- **THEN** publish and verify answer unreadable naming the file and `[sigstore]`, saying the table names both

#### Scenario: A root that is no trusted root

- **WHEN** `[sigstore] root` names a file that does not parse as a trusted root
- **THEN** verify answers unreadable naming that file with the parser's words, and nothing is read from the store

### Requirement: The workflow identity signs what a CI job's commands sign

Where `[signing]` names a workflow identity, publish SHALL sign each
claim, follow each move and apply each report as its signer through the
workflow identity profile, with the job's ID token at each signature
(`timber-runs-in-a-ci-job-by-its-own-action`,
`a-channel-move-is-signed-by-whoever-makes-it`).

#### Scenario: Main's CI job publishes and follows

- **WHEN** a host whose `[signing]` names `main` and a workflow identity runs `timber publish` and then `timber follow` of the version in a stand-in job
- **THEN** each provenance and `beta`'s promotion carry a certificate for the job's identity and the log's entry, and an apply of an environment on `beta` counts the move

### Requirement: promote binds no workflow identity

Where `[signing]` names a workflow identity, `timber promote` SHALL
answer refused naming `[signing]`, saying a person's move is never
signed by a CI job's identity, before anything is read, signed or
appended (`a-channels-line-narrows-who-asks-and-never-widens-who-signs`).

#### Scenario: A CI job asked for a person's move

- **WHEN** a host whose `[signing]` names `main` and a workflow identity runs `timber promote 0.2.0 --to stable`
- **THEN** the answer is refused naming `[signing]`, no ID token is asked for, and nothing is read, signed or appended

### Requirement: A host signing as a workflow identity trusts it only through `[trust]`

A host whose `[signing]` names a workflow identity SHALL trust no signer
of its own for reading, since its identity is learned only at a
signature; `[trust.<signer>]` SHALL name a workflow identity, as the
policy file lists one, where the host reads its claims (118, C.10).

#### Scenario: A CI job's sync

- **WHEN** the file's `[signing]` names `main` and a workflow identity, and `[trust.main]` names `workflow` with main's workflow identity
- **THEN** a sync's binding trusts `main`, verified by that identity, and no ID token is asked for
