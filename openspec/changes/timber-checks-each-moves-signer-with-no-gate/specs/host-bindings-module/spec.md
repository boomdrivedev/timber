## MODIFIED Requirements

### Requirement: The settings are the host's bindings file under its own names

`services.timber.settings` SHALL render the text of the host's bindings
file, each key named as the file names it. The module SHALL declare
every table and key timber's reader takes, `store`, `landing`,
`signing`, `trust.<signer>` and `credentials.<name>`, each with its TOML
type and no default, and no `ledger` and no `gate`: either one set SHALL
fail evaluation naming its option (92, 118, C.1, C.2, C.5 to C.8;
records 0013, 0033, 0035).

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

- **WHEN** the module is enabled with `credentials.dash0 =
  "/run/secrets/dash0-token"` and `credentials.npm =
  "/run/secrets/npm-token"`, and nothing else set
- **THEN** the file is byte for byte `nix/tests/files/credentials.toml`,
  its `[credentials]` holding `dash0` and then `npm`, each its path ("A
  host's credentials" in `nix/tests/file.nix`)

#### Scenario: A ledger set

- **WHEN** the module is enabled with `settings.ledger.git_ref.remote = "origin"`
- **THEN** evaluating the file fails, naming `services.timber.settings.ledger`

#### Scenario: A gate set

- **WHEN** the module is enabled with `settings.gate.publish = { }`
- **THEN** evaluating the file fails, naming
  `services.timber.settings.gate` and saying that main's CI job runs
  `timber follow`

### Requirement: timber reads the module's files as written

The files the module renders for a laptop and for a fleet SHALL be read
by timber's own reader of the bindings file, which refuses a table it
does not bind, as the settings name each table (118; records 0013,
0035).

#### Scenario: Reading the module's files

- **WHEN** timber's reader reads `nix/tests/files/laptop.toml` and then
  `nix/tests/files/fleet.toml` as a host's bindings file, with a home of
  the test's own
- **THEN** it gives, as written (`the_modules_files_are_read_as_written`
  in `crates/timber/src/bindings/tests.rs`):
  - for the laptop, `[store] layout` at the home's
    `.local/share/timber/layout`, `[landing] branch` with no remote, the
    host key signer `host-a` with its key at the home's
    `.config/timber/signing`, and the one trusted signer `host-b`
    verified by its line;
  - for the fleet, `[store] registry` naming
    `registry.example.com/timber`, `[landing] sluice` with the remote
    `origin`, the key service signer of the ARN, and no trusted signer.
