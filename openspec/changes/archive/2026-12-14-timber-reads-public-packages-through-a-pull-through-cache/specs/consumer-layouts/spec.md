## MODIFIED Requirements

### Requirement: A pin the store does not name is absent
A pin whose name the store holds under neither the owner's name nor
its upstream name, and which the pull-through cache does not fetch, as
where the host binds no upstream for its ecosystem or the upstream holds
none, SHALL be answered absent, naming the name, never refused; every
other pin SHALL be judged and rendered all the same, and an absence SHALL
not count against the sync (51, 58).

#### Scenario: A third-party pin
- **WHEN** a lockfile pins a family version the store names and a package timber never published nor kept, on a host that binds no upstream for its ecosystem
- **THEN** the family version is held, the other pin is answered absent naming its name, and the sync answers no refusal

#### Scenario: A third-party pin through the pull-through cache
- **WHEN** the same lockfile is synced on a host that binds an upstream for its ecosystem, which holds that package's version
- **THEN** the package is fetched, kept and judged under the policy for upstream packages, and is held or refused, never absent

### Requirement: The host keeps what each layout holds
After each render, the host SHALL keep one file per layout under the
checkout's own git directory naming the ecosystem, the place, when it
was rendered, the policies it was rendered under, each version held
with its index's and artifact's digests, or a public package's
artifact's digest and upstream name, and each refused with its claim
found wanting; it SHALL be readable with a file reader and no timber
process, and hold no credential (61, 62, 64, core.20).

#### Scenario: The record read with a file reader
- **WHEN** a layout has been rendered
- **THEN** the checkout's git directory holds one file for it, in a form a program reads, naming every version held and refused and the policy and time of the render

#### Scenario: Two checkouts keep their own
- **WHEN** two worktrees of one repository pin different versions and each is synced
- **THEN** each worktree's record and layout hold its own pins alone

#### Scenario: A public package in the record
- **WHEN** a layout holding one family version and one public package fetched through the pull-through cache has been rendered
- **THEN** the record names the family version with its index's and artifact's digests under the layout's policy, and the public package with its artifact's digest and its upstream name under the policy for upstream packages

### Requirement: Every version is judged before anything is written, and no manifest is read by the core

Every version SHALL be judged before anything is written into a layout
or its record, in a fixed order, so the same store under the same policy
holds the same versions (48); a fetch of the pull-through cache alone
writes before its version is judged, into the registry, since the claim
it keeps is what the judgment reads. The core SHALL never read a
manifest itself (core.1).

#### Scenario: The same store synced twice

- **WHEN** one checkout is synced twice against the same store under the same policy
- **THEN** both syncs hold the same versions, and each judged every version before it wrote anything

#### Scenario: A fetch kept before its judgment

- **WHEN** a pin is fetched through the pull-through cache and its policy then refuses it
- **THEN** the registry keeps the package and its fetch claim, and the layout and its record are as the refusal leaves them, never holding it
