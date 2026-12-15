## ADDED Requirements

### Requirement: The seams define a signer of every machine

A signer as a policy names it MAY carry the machines it names: the root
and the pinned domain's digest, and for a listing the core makes of one
machine's key, the machine's name, its id and the key's public half in
OpenSSH's form. Each SHALL be readable by a program and read back as the
same value, and a listing that carries none SHALL write none, keeping
the bytes it had (57,
`a-policy-signer-names-every-machine-of-its-domain-for-reports`).

#### Scenario: A signer of every machine read back

- **WHEN** a policy for a layout carrying a signer of every machine of the root `local`, and a listing of the machine `mac-1`'s key, are written in their machine-readable form and read back
- **THEN** each is the same value, the root, the digest, the machine's name, its id and its key among them

#### Scenario: A key's listing keeps its bytes

- **WHEN** a signer listed by a host key is written in its machine-readable form
- **THEN** it writes no machines, and its bytes are those it had before

### Requirement: The binding holds the host's trust domain's ledger

The core's one binding SHALL hold the host's copy of its trust domain's
ledger, reached through the trust domain ledger's interface alone. The
host SHALL bind the store `ledger_local` of timber's state folder,
opened at its first read and never at the binding, so a command that
reads no machine's key opens no ledger (core.2,
`the-host-binds-its-seams-in-one-file`).

#### Scenario: A binding that opens no ledger

- **WHEN** the host's binding for status is made in a state folder whose `ledger_local` another process holds
- **THEN** the binding is made at once, and `ledger_local` is not opened

#### Scenario: A binding of a state folder with no ledger

- **WHEN** the host's binding for apply is made in a state folder that holds no `stores/ledger_local/`
- **THEN** the binding is made, and the state folder still holds no `stores/ledger_local/`
