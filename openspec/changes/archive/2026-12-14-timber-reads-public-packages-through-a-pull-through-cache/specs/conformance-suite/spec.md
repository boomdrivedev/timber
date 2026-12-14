## MODIFIED Requirements

### Requirement: The Cargo projection runs the projection group
The Cargo projection SHALL run the projection group whole: its render,
serve, requires, satisfying, fetch and unreachable scenarios over crates
a test makes, its fetch scenarios over a sparse upstream the rig serves
on the loopback address, and its pack and pinned scenarios with the
cargo the tree pins, in `check-tools` (93, core.33).

#### Scenario: The group over Cargo
- **WHEN** the conformance tests of the Cargo projection run
- **THEN** every scenario of the projection group passes or is not applicable with its reason, and none is left out

### Requirement: The npm projection runs the projection group
The npm projection SHALL run the projection group whole: its render,
serve, pinned, fetch and unreachable scenarios over tarballs a test
makes, its fetch scenarios over an npm upstream the rig serves on the
loopback address, in `check-fast`, with no npm on the host, and its pack
scenarios with the npm the tree pins, in `check-tools` (93, core.33).

#### Scenario: The group over npm
- **WHEN** the conformance tests of the npm projection run in both layers
- **THEN** every scenario of the projection group passes or is not applicable with its reason, and none is left out

## ADDED Requirements

### Requirement: The projection's group holds fetch

The projection's group SHALL hold a projection to fetch, below its
marker, over the rig's own upstream, which the rig serves in its
ecosystem's form: a version the upstream holds is answered with its
bytes, the address read, the upstream's checksum and its metadata; one
it lacks is absent; an upstream that answers an error is unreadable with
its words (84, 58, 59).

#### Scenario: A version the upstream holds

- **WHEN** a projection that fetches is asked to fetch a version the rig's upstream serves
- **THEN** the answer's bytes are the ones served, its checksum the one the upstream gives, and its metadata names the ecosystem, the name and the version

#### Scenario: A version the upstream lacks

- **WHEN** a projection that fetches is asked to fetch a version the rig's upstream does not list
- **THEN** the answer is absent naming the name, the version and the upstream

#### Scenario: An upstream that answers an error

- **WHEN** the rig's upstream answers the listing with a server error carrying the words `upstream down`
- **THEN** the answer is unreadable carrying `upstream down` verbatim

#### Scenario: Every projection runs it

- **WHEN** the projection group runs over the fake projection, the npm and Cargo projections, and the file, image and moon cache profiles
- **THEN** the fetch scenarios pass over the fake, npm and Cargo, and are not applicable to the three profiles, each of which answers absent naming fetching

### Requirement: The store's group holds a name at an artifact

The store's group SHALL hold a store, below its marker, to a name made
from nothing at an artifact's digest, with no index: the name resolves
to the artifact, and a store reading through it answers the artifact,
its bytes and each claim attached to it, byte for byte (3, 8).

#### Scenario: An upstream name at an artifact

- **WHEN** a store puts an artifact's bytes and manifest, attaches a claim to the artifact, and makes `upstream/eco/site@1.0.0` at it from nothing
- **THEN** the name resolves to the artifact, and a read through it answers the artifact, its bytes and the claim as attached

### Requirement: The pull-through cache over the fakes

The layouts' group SHALL hold the core to the pull-through cache over
the fakes, below its marker: the owner's name read first; a pin neither
name holds fetched once from the bound upstream, kept as one artifact,
its fetch claim attached before its upstream name is made, and judged
under the policy for upstream packages; no upstream bound, absent (3,
4, 47, 51).

#### Scenario: A first fetch over the fakes

- **WHEN** a host that binds an upstream for the fake projection's ecosystem syncs a pin the fake store holds under neither name, the fake projection set to serve it there
- **THEN** the projection was asked to fetch it once, the store's record shows the bytes, the artifact and the fetch claim put before the upstream name was made, and the pin is held under the given for upstream packages

#### Scenario: A kept package over the fakes

- **WHEN** the same checkout is synced again
- **THEN** the pin is read through its upstream name, and the projection was asked to fetch nothing

#### Scenario: The owner's name first over the fakes

- **WHEN** the fake store holds the owner's name of a pin and the host binds an upstream
- **THEN** the pin is judged through its index, and neither its upstream name nor the projection's fetch was asked

#### Scenario: No upstream bound over the fakes

- **WHEN** a host that binds no upstream syncs a pin the fake store holds under neither name
- **THEN** the pin is answered absent, the projection was asked to fetch nothing, and the sync answers no refusal

### Requirement: The policy's group holds the policy for upstream packages

The policy's group SHALL hold a policy, below its marker, to the policy
for upstream packages: where the revision's policy writes one, its
claims in order, each asked of the package's artifact, not marked as
given; where it writes none, the given fetch by the signers it lets
claim one, marked as given; each carrying the policy's signers (82,
116, C.10).

#### Scenario: An upstream policy written

- **WHEN** the policy for upstream packages is asked at a revision whose policy requires a fetch by `ci`
- **THEN** it answers that fetch by `ci`, asked of the package's artifact, not marked as given, carrying the policy's signers

#### Scenario: No upstream policy written

- **WHEN** the policy for upstream packages is asked at a revision whose policy lets `box` claim a fetch and writes no policy for upstream packages
- **THEN** it answers a fetch by `box`, marked as given
