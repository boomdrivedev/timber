## MODIFIED Requirements

### Requirement: The settings are the host's bindings file under its own names

`services.timber.settings` SHALL render the text of the host's bindings
file, each key named as the file names it. The module SHALL declare
every table and key timber's reader takes, `store`, `landing`,
`signing`, `gate`, `trust.<signer>` and `credentials.<name>`, each with
its TOML type and no default, and no `ledger` (92, 118, C.1, C.2, C.5 to
C.8, C.16; records 0013, 0033, 0035).

#### Scenario: A laptop's file

- **WHEN** the module is enabled with `store.layout =
  "~/.local/share/timber/layout"`, `landing.branch = { }`, `signing`
  with `signer = "host-a"` and `key = "~/.config/timber/signing"`,
  `gate.publish = { }` and `trust.host-b.ssh` a public key's line
- **THEN** the file is byte for byte `nix/tests/files/laptop.toml`, its
  tables `[gate.publish]`, `[landing.branch]`, `[signing]`, `[store]`
  and `[trust.host-b]` in that order ("A laptop's file" in
  `nix/tests/file.nix`)

#### Scenario: A fleet's file

- **WHEN** the module is enabled with `store.registry =
  "registry.example.com/timber"`, `landing.sluice.remote = "origin"`,
  `signing.kms` a key's ARN and `gate.job = "the release job a push to
  main wakes"`
- **THEN** the file is byte for byte `nix/tests/files/fleet.toml` ("A
  fleet's file" in `nix/tests/file.nix`)

#### Scenario: A host's credentials

- **WHEN** the module is enabled with `credentials.dash0 =
  "/run/secrets/dash0-token"` and `credentials.npm =
  "/run/secrets/npm-token"`, and nothing else set
- **THEN** the file is byte for byte `nix/tests/files/credentials.toml`,
  its `[credentials]` holding `dash0` and then `npm`, each its path ("A
  host's credentials" in `nix/tests/file.nix`)

#### Scenario: A ledger set

- **WHEN** the module is enabled with `settings.ledger.git_ref.remote = "origin"`
- **THEN** evaluating the file fails, naming `services.timber.settings.ledger`
