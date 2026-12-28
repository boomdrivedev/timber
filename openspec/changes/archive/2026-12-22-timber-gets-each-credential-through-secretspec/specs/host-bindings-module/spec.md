## ADDED Requirements

### Requirement: A signing key is named by its path, outside the store

`services.timber.settings.signing.key` SHALL be a path that begins with
`/` or `~/`, outside the Nix store directory. A value otherwise, or a
Nix path value, SHALL fail evaluation, naming the option, and the
failure SHALL say that the store is read by every user. The module SHALL
read and copy no key (45, 64, 118; record 0033; rules core.21, core.76).

#### Scenario: A signing key in the store

- **WHEN** the module is enabled with `settings.signing.key` a path
  under the store directory
- **THEN** evaluation fails, naming
  `services.timber.settings.signing.key` and the store ("A signing key
  in the store" in `nix/tests/file.nix`)

#### Scenario: A signing key's text

- **WHEN** the module is enabled with `settings.signing.key` set to
  `-----BEGIN OPENSSH PRIVATE KEY-----`
- **THEN** evaluation fails, naming
  `services.timber.settings.signing.key` ("A signing key's text" in
  `nix/tests/file.nix`)

#### Scenario: A key given as a Nix path

- **WHEN** the module is enabled with `settings.signing.key` a Nix path
  value
- **THEN** evaluation fails, naming
  `services.timber.settings.signing.key` and the store ("A key given as
  a Nix path" in `nix/tests/file.nix`)

## MODIFIED Requirements

### Requirement: The settings are the host's bindings file under its own names

`services.timber.settings` SHALL render the text of the host's bindings
file, each key named as the file names it. The module SHALL declare
every table and key timber's reader takes, `store`, `landing`,
`signing`, `sigstore`, `trust.<signer>` and `adapters.<name>`, each with
its TOML type and no default, and no `ledger`, `gate` or `credentials`:
one of them set SHALL fail evaluation naming its option (92, 118, C.1, C.2, C.5 to C.9; records 0013, 0033, 0035).

#### Scenario: A laptop's file

- **WHEN** the module is enabled with `store.layout =
  "~/.local/share/timber/layout"`, `landing.branch = { }`, `signing`
  with `signer = "host-a"` and `key = "~/.config/timber/signing"`, and
  `trust.host-b.ssh` a public key's line
- **THEN** the file is byte for byte `nix/tests/files/laptop.toml`, its
  tables `[landing.branch]`, `[signing]`, `[store]` and
  `[trust.host-b]` in that order ("A laptop's file" in
  `nix/tests/file.nix`)

#### Scenario: A fleet's file

- **WHEN** the module is enabled with `store.registry =
  "registry.example.com/timber"`, `landing.sluice.remote = "origin"` and
  `signing.kms` a key's ARN
- **THEN** the file is byte for byte `nix/tests/files/fleet.toml` ("A
  fleet's file" in `nix/tests/file.nix`)

#### Scenario: A host's credentials

- **WHEN** the module is enabled with `settings.credentials.dash0 =
  "/run/secrets/dash0-token"`
- **THEN** evaluating the file fails, naming
  `services.timber.settings.credentials` and saying that each credential
  comes through SecretSpec from its installation's own store

#### Scenario: A ledger set

- **WHEN** the module is enabled with `settings.ledger.git_ref.remote = "origin"`
- **THEN** evaluating the file fails, naming `services.timber.settings.ledger`

#### Scenario: A gate set

- **WHEN** the module is enabled with `settings.gate.publish = { }`
- **THEN** evaluating the file fails, naming
  `services.timber.settings.gate` and saying that main's CI job runs
  `timber follow`

#### Scenario: A workflow identity and another instance

- **WHEN** the module is enabled with `signing` with `signer = "main"`
  and `workflow = "github-actions"`, and `sigstore` with `root =
  "~/.config/timber/sigstore/trusted_root.json"` and `signing =
  "~/.config/timber/sigstore/signing_config.json"`
- **THEN** the file is byte for byte `nix/tests/files/workflow.toml`,
  its tables `[signing]` and `[sigstore]` in that order ("A workflow
  identity's file" in `nix/tests/file.nix`), and timber's reader binds
  it

#### Scenario: A host's adapter

- **WHEN** the module is enabled with `adapters.fly` holding
  `settings.app = { }`, `credentials = "value"` and `apply` a list of one
  run, and nothing else set
- **THEN** the file is byte for byte `nix/tests/files/adapters.toml`, its
  `[adapters.fly]` holding that definition ("A host's adapter" in
  `nix/tests/file.nix`)

## REMOVED Requirements

### Requirement: A credential and a key are named by their paths, outside the store

**Reason**: The file names no credential; the rule for the signing key stands alone.

**Migration**: "A signing key is named by its path, outside the store".
