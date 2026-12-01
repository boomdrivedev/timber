## RENAMED Requirements

- FROM: `### Requirement: The binary says its version, its revision and its build`
- TO: `### Requirement: The binary names its revision and its build`

## MODIFIED Requirements

### Requirement: Push takes a landed revision

`timber push [revision]` SHALL take the landed revision whose
archives it pushes, by default the local branch's head, `--branch` (by
default `main`) and `--json`, and SHALL ask the build what the working
tree it runs in left; it SHALL be bound by the host's bindings file or
the defaults where it has none, needing no `[signing]` and making no
key, and SHALL answer each build identity as written, held already,
absent, or the refusal or unreadable answer its write gave, exiting 0
when the only build identities not written or held are absent (54, 57,
118, 139).

#### Scenario: A push with one archive missing

- **WHEN** `timber push --json` runs over the fakes for a landed revision whose verdicts pass on two build identities, which the fake build scripts the checkout as having left, one of which has no archive on the host
- **THEN** the printed JSON names one as written with its digest and the other as absent, its JSON is the core's answer value for value, and the exit is 0

#### Scenario: A push in a checkout whose run left nothing

- **WHEN** `timber push --json` runs over the fakes for a landed revision whose verdicts pass on two build identities, in a checkout the fake build scripts as having left nothing
- **THEN** the printed JSON names both as absent naming the checkout, the store was asked to put nothing, and the exit is 0

#### Scenario: A push on an unbound host

- **WHEN** the built binary runs `timber push --json` on a host with no bindings file, in a repository whose branch has not landed its head
- **THEN** it answers refused naming the head as not landed, exits 1, and writes no record, key or bindings file

### Requirement: The binary names its revision and its build

`timber --version` SHALL print one line,
`timber revision <revision>, built by <build>`: the revision it was
built from, and the compiler and target that made it. It SHALL name no
version, on main or at a release's tag
(`timbers-binary-names-its-revision-and-its-build`).

#### Scenario: The built binary names itself

- **WHEN** the built binary runs `timber --version`
- **THEN** it prints `timber revision <the revision it was built from>, built by <compiler> for <target>` on one line, names no version, and exits 0

## ADDED Requirements

### Requirement: Verify names a listing that no bound signer profile reads

`timber verify` SHALL answer unreadable, naming the signer and its
listing, where the policy at the landed revision lists a signer whose
verifier no signer profile the host binds reads, and SHALL exit 3
(58, `a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A signer listed by a key named hello

- **WHEN** the built binary runs `timber verify 0.1.0 --json` on a host binding the host key and the key service, where the policy file at the version's landed revision lists `[signers.x]` with `key = "hello"` among the signers its acceptance requires
- **THEN** it prints an unreadable answer naming `x` and `hello`, and exits 3
