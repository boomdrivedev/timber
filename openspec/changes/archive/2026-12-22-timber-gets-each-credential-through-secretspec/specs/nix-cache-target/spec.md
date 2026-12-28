## ADDED Requirements

### Requirement: The Cachix token is the installation's, handed by value

The token SHALL be handed by value, as an adapter hands a credential,
from the installation's store (`installation-credentials`). A token that
cannot be read SHALL be unreadable naming the credential, with no
program run. current and report SHALL hand it to no program, since the
definition reads nothing of what runs (45, 64).

#### Scenario: The store lacks the Cachix token

- **WHEN** the table names `credentials = { CACHIX_AUTH_TOKEN = "CACHIX_BOOMDRIVE" }`, and the installation's store holds none
- **THEN** apply answers unreadable naming `CACHIX_BOOMDRIVE` and the store, and no program is run

#### Scenario: current runs nothing

- **WHEN** current is asked of the installation
- **THEN** it answers unreadable saying the `nix_cache` adapter reads nothing of what runs, and no program is run

## MODIFIED Requirements

### Requirement: The Nix cache target is a definition timber ships

The Nix cache target SHALL be timber's own definition `nix_cache`, a
file of TOML embedded in timber, read by the one reader of definitions
and bound on every host by that name; a host's or a repository's
`[adapters.nix_cache]` SHALL stand over it. timber SHALL hold no code of
the Nix cache target's own: the target reads nothing that one run does
not say (C.12, `timber-meets-each-system-through-an-adapter`).

#### Scenario: Bound by its profile name

- **WHEN** a repository's installation names `target.nix_cache = { attic = "fleet:swancloud", build = "packages", list = "swancloud-srv" }`, and neither the host nor the repository defines `nix_cache`
- **THEN** apply of that installation runs timber's own `nix_cache` definition, handed the installation with those settings

#### Scenario: A Cachix cache bound by the same profile

- **WHEN** a repository's installation names `target.nix_cache = { cachix = "boomdrive", build = "packages", list = "set-aarch64-darwin", credentials = { CACHIX_AUTH_TOKEN = "CACHIX_BOOMDRIVE" } }`
- **THEN** apply of that installation runs the same definition, handed the installation with those settings

#### Scenario: The shipped definition reads

- **WHEN** timber's own `nix_cache` definition is read
- **THEN** it reads with no refusal, its settings `attic`, `build`, `cachix` and `list`, its credentials handed by value, at the version's revision, with no read

#### Scenario: The host's definition stands over it

- **WHEN** the host's bindings file defines `[adapters.nix_cache]`
- **THEN** an apply of an installation naming `nix_cache` runs the host's definition alone

### Requirement: The target's table names the cache, the build and the list, and nothing else

The installation's `nix_cache` table SHALL name one cache, by `attic`,
`<server>:<cache>`, or by `cachix`; `build`; `list`; and, with `cachix`
alone, `credentials`. Each setting SHALL be a string. Another key, or a
setting that is no string, SHALL answer apply unreadable naming the
installation and the key, with no program run. Both caches, neither, or
a cache of another form SHALL be refused by the script's words before
Nix runs (45, 58, rule core.21).

#### Scenario: A token in the table

- **WHEN** the installation's `nix_cache` table names `attic`, `build`, `list` and `token`
- **THEN** apply answers unreadable naming the installation and `token`, and no program is run

#### Scenario: A cache with no server

- **WHEN** the table names `attic = "swancloud"`
- **THEN** apply answers unreadable carrying words that name `attic` and say it is `<server>:<cache>`, and neither nix nor attic is run

#### Scenario: Both caches named

- **WHEN** the table names `attic = "fleet:swancloud"`, `cachix = "boomdrive"`, `build`, `list` and `credentials`
- **THEN** apply answers unreadable carrying words that name `cachix` and say the table names one cache, and neither nix, attic nor cachix is run

#### Scenario: No cache named

- **WHEN** the table names `build` and `list` alone
- **THEN** apply answers unreadable carrying words that name the installation and say it names no cache, by `attic` or by `cachix`, and nix is not run

#### Scenario: A credential beside attic

- **WHEN** the table names `attic = "fleet:swancloud"`, `build`, `list` and `credentials = { CACHIX_AUTH_TOKEN = "ATTIC_FLEET" }`
- **THEN** apply answers unreadable carrying words that say attic reads its token from its own configuration on the host, and neither nix nor attic is run

#### Scenario: A build beside attic

- **WHEN** the table names `attic = "fleet:swancloud"`, `build = "packages"` and `list = "swancloud-srv"`
- **THEN** the table is read as the attic cache `fleet:swancloud`, the build `packages` and the list `swancloud-srv`

#### Scenario: Closures in place of a list

- **WHEN** the table names `closures = ["swancloud-srv"]` beside `attic` and `build`
- **THEN** apply answers unreadable naming the installation and `closures`, and no program is run

### Requirement: A Cachix cache is named by its name, with the installation's credential

Where the table names `cachix`, it SHALL be the cache's name on Cachix,
one or more lowercase letters, digits and `-`, beginning with no `-`,
and `credentials` SHALL map `CACHIX_AUTH_TOKEN` to the
installation's credential, a token that may push to that cache. Either otherwise
SHALL be refused by the script's words naming the key, before Nix runs,
and nothing SHALL be pushed.

#### Scenario: Boomdrive's cache

- **WHEN** the table names `cachix = "boomdrive"`, `build = "packages"`, `list = "set-x86_64-linux"` and `credentials = { CACHIX_AUTH_TOKEN = "CACHIX_BOOMDRIVE" }`
- **THEN** the table is read as the Cachix cache `boomdrive`, the credential `CACHIX_BOOMDRIVE`, the build `packages` and the list `set-x86_64-linux`

#### Scenario: A cache's address in place of its name

- **WHEN** the table names `cachix = "https://boomdrive.cachix.org"`
- **THEN** apply answers unreadable carrying words that name `cachix` and say it is the cache's name on Cachix, and neither nix nor cachix is run

#### Scenario: Cachix with no credential

- **WHEN** the table names `cachix = "boomdrive"`, `build` and `list`, and no `credentials`
- **THEN** apply answers unreadable carrying words that name `CACHIX_AUTH_TOKEN` and say Cachix needs the installation's credential, and neither nix nor cachix is run

### Requirement: The token reaches cachix alone

The run SHALL see none of the host's `CACHIX_*` variables, and
`CACHIX_AUTH_TOKEN` set to the token. The script SHALL unset it before
any run of Nix and hand it to cachix's run alone, in no argument and no
answer. cachix's `--config` SHALL name a file absent from the
operation's own folder, made empty and removed after, so no token,
signing key or configuration of the host's is read (rule core.21).

#### Scenario: The host's own cachix settings

- **WHEN** timber runs with `CACHIX_AUTH_TOKEN` and `CACHIX_SIGNING_KEY` of the host's set, and apply pushes to `boomdrive`
- **THEN** cachix sees `CACHIX_AUTH_TOKEN` set to the installation's credential and no `CACHIX_SIGNING_KEY`, no run of nix sees `CACHIX_AUTH_TOKEN`, cachix's `--config` names a file that does not exist in the operation's folder, and no argument holds the token

#### Scenario: The folder is removed

- **WHEN** apply pushes to `boomdrive`, and cachix succeeds or fails
- **THEN** the folder its `--config` named no longer exists once apply answers

### Requirement: A closure is pushed to Cachix and realised from it alone, by hand

A test behind the `tools` feature, run by hand under `check-cachix`,
SHALL apply through timber's own definition a flake's revision whose
package is a root new to a throwaway public cache the operator names in
`TIMBER_TOOLS_CACHIX`, its token read from a file the operator names;
then a fresh Nix store, trusting only the cache's key, SHALL realise the
root and its leaf from that cache alone. It SHALL refuse to run without
the setting, naming it (C.12; rule core.38).

#### Scenario: Realised from Cachix alone

- **WHEN** the version is applied to the Cachix installation with `build = "packages"`, the checkout at its revision, with wrong `CACHIX_AUTH_TOKEN` and `CACHIX_SIGNING_KEY` values in the test's own process
- **THEN** a fresh Nix store with the cache as its only source realises the root, and holds the leaf it refers to

#### Scenario: No cache named

- **WHEN** `moon run cli:cachix` runs with `TIMBER_TOOLS_CACHIX` unset
- **THEN** it fails naming `TIMBER_TOOLS_CACHIX`, and nothing is built or pushed

### Requirement: The table's build is one attribute of the flake

`build` SHALL be the name of one attribute of the flake's outputs whose
packages are keyed by system, such as `packages`: one or more letters,
digits, `_`, `-` and `'`, beginning with a letter or `_`. A `build` of
another form SHALL be refused by the script's words naming `build`
before Nix runs, since the system is the applying machine's own
(`the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`).

#### Scenario: Boomdrive's cache for one system

- **WHEN** the table names `cachix = "boomdrive"`, `credentials = { CACHIX_AUTH_TOKEN = "CACHIX_BOOMDRIVE" }`, `list = "set-aarch64-darwin"` and `build = "packages"`
- **THEN** the table is read as the Cachix cache `boomdrive`, the credential `CACHIX_BOOMDRIVE`, the list `set-aarch64-darwin` and the build `packages`

#### Scenario: A build naming a system

- **WHEN** the table names `build = "packages.aarch64-darwin"`
- **THEN** apply answers unreadable carrying words that name `build` and say the system is the applying machine's own, and neither nix nor cachix is run

#### Scenario: A build that is no name

- **WHEN** the table names `build = "1packages"`
- **THEN** apply answers unreadable carrying words that name `build` and say it is the name of one attribute of the flake, and neither nix nor cachix is run

## REMOVED Requirements

### Requirement: The Cachix token is the host's, read at the moment of use

**Reason**: The token comes from the installation's store, not a file the host names.

**Migration**: "The Cachix token is the installation's, handed by value".

## RENAMED Requirements

- FROM: `### Requirement: A Cachix cache is named by its name, with the host's credential`
- TO: `### Requirement: A Cachix cache is named by its name, with the installation's credential`
