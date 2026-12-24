## ADDED Requirements

### Requirement: A `[credentials]` table is unreadable

A file that holds `[credentials]` SHALL make every command bound by the
file unreadable, naming the file and `[credentials]` and saying that
each credential comes through SecretSpec from the installation's own
store, and SHALL bind nothing (rule core.53). No name or value of the
table SHALL be in its words, and no file it names SHALL be opened
(`timber-keeps-no-credential@9f1fbdd83602`).

#### Scenario: A file of before

- **WHEN** the file names `[credentials] dash0-dashboards = "~/.local/share/secrets/dash0-dashboards"`
- **THEN** every command bound by the file answers unreadable naming the file, `[credentials]` and SecretSpec, and nothing is read or written

#### Scenario: A credential's text in the table

- **WHEN** the file names `[credentials] dash0 = "auth_abc"`
- **THEN** the answer's words hold no `auth_abc`

## REMOVED Requirements

### Requirement: The file names the credentials a target's tool reads

**Reason**: timber gets each credential through SecretSpec from the installation's own store (`timber-gets-each-credential-through-secretspec`).

**Migration**: Remove `[credentials]`, and keep each credential in the installation's store under its SecretSpec name (`installation-credentials`).

### Requirement: A broken credentials table binds nothing

**Reason**: timber gets each credential through SecretSpec from the installation's own store (`timber-gets-each-credential-through-secretspec`).

**Migration**: Remove `[credentials]`, and keep each credential in the installation's store under its SecretSpec name (`installation-credentials`).

### Requirement: The binding hands the targets the host's credentials

**Reason**: timber gets each credential through SecretSpec from the installation's own store (`timber-gets-each-credential-through-secretspec`).

**Migration**: Remove `[credentials]`, and keep each credential in the installation's store under its SecretSpec name (`installation-credentials`).
