## RENAMED Requirements

- FROM: `### Requirement: The target's table names the cache and the closures, and nothing else`
- TO: `### Requirement: The target's table names the cache, the closures and a build, and nothing else`

## MODIFIED Requirements

### Requirement: The target's table names the cache, the closures and a build, and nothing else

The installation's `nix_cache` table SHALL name its cache once, by
`attic`, the cache as attic's own command names it, `<server>:<cache>`,
or by `cachix` with `credential`; `closures`, one or more output names
whose artifacts name closures; and, where its apply makes the list,
`build`. Any other key, both caches or neither, an empty `closures`, or
an `attic` that is not `<server>:<cache>` SHALL be unreadable naming
the installation and the key, and nothing SHALL be pushed (45, 58, rule
core.21).

#### Scenario: A token in the table

- **WHEN** the installation's `nix_cache` table names `attic`, `closures` and `token`
- **THEN** apply answers unreadable naming the installation and `token`, and attic is not run

#### Scenario: A cache with no server

- **WHEN** the table names `attic = "swancloud"`
- **THEN** apply answers unreadable naming `attic` and saying it is `<server>:<cache>`

#### Scenario: Both caches named

- **WHEN** the table names `attic = "fleet:swancloud"`, `cachix = "boomdrive"`, `credential` and `closures`
- **THEN** apply answers unreadable naming `cachix` and saying the table names one cache, and neither attic nor cachix is run

#### Scenario: No cache named

- **WHEN** the table names `closures` alone
- **THEN** apply answers unreadable naming the installation's `nix_cache` table and saying it names no cache, by `attic` or by `cachix`

#### Scenario: A credential beside attic

- **WHEN** the table names `attic = "fleet:swancloud"`, `credential = "attic-fleet"` and `closures`
- **THEN** apply answers unreadable naming `credential` and saying attic reads its token from its own configuration on the host, and attic is not run

#### Scenario: A build beside attic

- **WHEN** the table names `attic = "fleet:swancloud"`, `closures = ["swancloud-srv"]` and `build = "packages"`
- **THEN** the table is read as the attic cache `fleet:swancloud`, the one closure output and the build `packages`

### Requirement: Apply pushes only from the host that holds the closure

Where the table names no `build`, before anything is pushed, every root
SHALL be checked valid in this host's Nix store; a root it does not hold
SHALL refuse the apply naming the root and the host, and nothing SHALL
be pushed. Such an apply SHALL never build, substitute or copy a root
into this host's store (15, I3).

#### Scenario: A root this host does not hold

- **WHEN** the table names no `build`, and the closure's root is not valid in this host's Nix store
- **THEN** apply is refused naming the root and the host, attic is not run, and nothing is built or fetched

## ADDED Requirements

### Requirement: The table's build is one attribute of the flake

Where the table names `build`, it SHALL be the name of one attribute of
the flake's outputs whose packages are keyed by system, such as
`packages`: one or more letters, digits, `_`, `-` and `'`, beginning
with a letter or `_`. A `build` of another form SHALL be unreadable
naming the installation and `build`, and nothing SHALL be made or
pushed, since the system is the applying machine's own
(`the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`).

#### Scenario: Boomdrive's cache for one system

- **WHEN** the table names `cachix = "boomdrive"`, `credential = "cachix-boomdrive"`, `closures = ["set-aarch64-darwin"]` and `build = "packages"`
- **THEN** the table is read as the Cachix cache `boomdrive`, the credential `cachix-boomdrive`, the one closure output and the build `packages`

#### Scenario: A build naming a system

- **WHEN** the table names `build = "packages.aarch64-darwin"`
- **THEN** apply answers unreadable naming `build` and saying the system is the applying machine's own, and neither nix nor cachix is run

#### Scenario: A build that is no name

- **WHEN** the table names `build = true`
- **THEN** apply answers unreadable naming `build` and saying it is the name of one attribute of the flake, and neither nix nor cachix is run

### Requirement: Apply with a build makes the flake at the version's revision

Where the table names `build`, apply SHALL make the flake from a
detached worktree of the checkout at the revision that the version's
index names, never from the checkout's own files. An index that names
no revision SHALL be refused naming the index and the version, and a
revision the checkout does not hold SHALL be absent naming the revision
and the checkout; in either, nothing SHALL be made or pushed
(`an-artifacts-name-points-at-its-versions-index`).

#### Scenario: An index naming no revision

- **WHEN** the table names `build = "packages"`, and the version's index names no revision
- **THEN** apply is refused naming the index and the version, and neither nix nor cachix is run

#### Scenario: A revision the checkout does not hold

- **WHEN** the table names `build = "packages"`, and the checkout holds no commit of the index's revision
- **THEN** apply answers absent naming the revision and the checkout, and neither nix nor cachix is run

#### Scenario: The checkout at another commit

- **WHEN** the table names `build = "packages"`, and the checkout's own head is another commit than the index's revision
- **THEN** nix is given the flake of a detached worktree of the index's revision under the checkout's common git directory, and never the checkout's own folder

### Requirement: Apply with a build makes every package of the attribute for the machine's system

Once the table, the credential's path and every closure are read, apply
SHALL read the system of the applying machine's Nix, and make with Nix,
in one run, every package of `<build>.<system>`, with the flake's own
`nixConfig` accepted and the revision's lock file as it is, so a path
the cache holds is fetched and not built. An attribute with no package
for the system SHALL be refused naming it, and Nix's words on a failure
SHALL be the answer, unreadable, verbatim (59).

#### Scenario: Every package made for the machine's system

- **WHEN** the table names `build = "packages"`, the machine's Nix answers the system `aarch64-darwin`, and the revision's flake gives `flume` and `launcher` under `packages.aarch64-darwin`
- **THEN** nix build is run once, with `nix-command` and `flakes` enabled, `--no-link`, `--print-out-paths`, `--accept-flake-config`, `--no-update-lock-file`, and the worktree's flake at `packages.aarch64-darwin` for `flume` and for `launcher`

#### Scenario: No package for the machine's system

- **WHEN** the table names `build = "packages"`, and the revision's flake gives `packages.aarch64-darwin` with no package in it
- **THEN** apply is refused naming `packages.aarch64-darwin` and the revision, nix build is not run, and cachix is not run

#### Scenario: Nix fails to make a package

- **WHEN** nix build fails with the words `error: builder for '/nix/store/…-launcher.drv' failed with exit code 1`
- **THEN** apply answers unreadable carrying those words verbatim, and cachix is not run

### Requirement: Apply with a build pushes only the version's list, made

The paths Nix made SHALL be the roots of every closure the table names,
as sets; otherwise apply SHALL be refused naming the first path that
differs, a root not made before a path the list does not name, and
nothing SHALL be pushed nor the Cachix token read. Where they are the
same, apply SHALL push the roots as a table with no `build` does, with
no check of the host's store before
(`each-file-is-built-once-and-taken-everywhere-by-its-digest`).

#### Scenario: The made paths are the list

- **WHEN** the table names `cachix = "boomdrive"` and `build = "packages"`, and Nix made the two roots the version's list names
- **THEN** the token is read after the make, cachix is run once with `push`, `boomdrive` and both roots, nix-store is not run, and apply answers converged

#### Scenario: A root the flake did not make

- **WHEN** the version's list names a root that Nix did not make
- **THEN** apply is refused naming that root, the revision and the system, and saying the list names it and Nix did not make it; cachix is not run, and the token's file is not read

#### Scenario: A path made that the list does not name

- **WHEN** Nix made every root of the version's list, and one path more
- **THEN** apply is refused naming that path, and saying Nix made it and the list does not name it; cachix is not run

### Requirement: The list's paths are made at the revision and realised from the cache alone

A tools-layer test SHALL commit, in a scratch repository, a flake with
no input whose `packages` for the host's system give a root that refers
to a leaf; publish a version of that revision whose closure output names
the root; apply it through the profile with `build = "packages"` to an
attic server started for the test; then a fresh Nix store, trusting
only the cache's key, SHALL realise the root and its leaf from that
cache alone (C.12).

#### Scenario: Made and realised from the cache alone

- **WHEN** the version is applied with `build = "packages"` to the cache installation
- **THEN** a fresh Nix store with the cache as its only source realises the root, and holds the leaf it refers to
