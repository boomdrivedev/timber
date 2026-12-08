## MODIFIED Requirements

### Requirement: A publish offers and does nothing more

A publish SHALL never accept, promote, move a channel or reach a target,
SHALL tell nothing of what it offered, and SHALL move no name in the
store but its version's and its artifacts' names (20, 138, core.10,
I2). A channel that follows each publish moves only at the policy's
move, a step of its own after the publish
(publish-offers-only-what-the-verdicts-name-and-moves-nothing).

#### Scenario: No channel moved

- **WHEN** a version of two artifacts is published with a target and a keeper bound
- **THEN** the fake keeper and the fake target record no call, and the fake store records three names made, the two artifacts' and the version's

#### Scenario: A following channel stays where it was

- **WHEN** a version is published in a repository where `beta` follows each publish
- **THEN** `beta`'s chain holds no new promotion, the store's name `beta` is not moved, and no claim but the publish's own is attached to the index

### Requirement: The index carries the publisher's layout policy

Where the publishing repository's file writes a policy for layouts at
the landed revision, a publish SHALL sign it as a layout-policy claim about
the index, in the identity of the party running the publish and naming
that revision, and attach it to the index after the index is put and
before any artifact's name or the version's name is made (113, 8, 138,
core.8, core.9).

#### Scenario: A publish under a policy for layouts
- **WHEN** a revision whose policy file declares a policy for layouts is published
- **THEN** the index carries one layout-policy claim by the publishing host naming the revision and the claims that policy requires, attached before the first artifact's name was made

#### Scenario: A publish with no layout line
- **WHEN** a revision whose policy file lists a signer that may claim a promotion and no `[layout]` is published
- **THEN** the index carries no layout-policy claim, and the given is left for a consumer to lay beneath itself

#### Scenario: A publish with no policy file
- **WHEN** a revision whose tree holds no policy file is published
- **THEN** the index carries no layout-policy claim, and the given is left for a consumer to lay beneath itself, and the publish answers as before

#### Scenario: A repeat publish
- **WHEN** the same revision is published again and ends at the same index
- **THEN** the index still carries one layout-policy claim

### Requirement: A declared component's version is named with its component

A publish of a declared component SHALL make the version's store name
`<component>:<tag>`, and a publish of a repository that declares none
the bare tag, as it did before; the policy's move, a person's
promotion, the host's record and verify SHALL resolve a version by the
same name (22, 125, C.1, core.4).

#### Scenario: A declared component published and accepted

- **WHEN** the component `lib` with prefix `lib-v` is published at 1.2.0, and the policy's move, `timber follow`, is asked of `lib` 1.2.0
- **THEN** the fake store's name `lib:lib-v1.2.0` resolves to the index, the store holds no name `lib-v1.2.0`, and the policy's move resolves `lib:lib-v1.2.0` to that index

#### Scenario: A version held under its bare tag

- **WHEN** the store holds a declared component's index under the bare tag `lib-v1.2.0`, as a publish before this change left it, and the revision is published again with projections that pack the same
- **THEN** `lib:lib-v1.2.0` is made from nothing at that index after the artifacts' names, no index is put, the bare tag still names the index, and the answer names the same index

### Requirement: A moved repository's first publish carries its history

Where the record's last root is another than the bound one, the publish
SHALL mark the root left with the bound one, then copy into the bound
root every version the record claims, with every claim on its digests,
then make each channel's name there at its chain's head, then record
the bound root, all before any component is built (C.1, 103, 105). No
cache entry SHALL be carried.

#### Scenario: A move carried

- **WHEN** a repository that published `v1.2.0`, whose index carries an acceptance as an older timber attached it, and moved `beta` to it under `acme/app` publishes from a checkout whose remote now names `acme/site`
- **THEN** `acme/app` holds the mark naming `acme/site`, `acme/site` holds `v1.2.0` with every claim on it, the acceptance as it was made and the promotion among them, and `beta` at its index, and the record's last root is `acme/site`, each before the new version is claimed

#### Scenario: A version published before the move promoted after it

- **WHEN** after the carry a person promotes `v1.2.0` to `stable` at `acme/site` with `timber promote`, `stable` being at `v1.1.0` under `acme/app`
- **THEN** the promotion is appended after the head `stable` had under `acme/app`

#### Scenario: Cache entries stay

- **WHEN** a move is carried from a root whose cache repository holds entries
- **THEN** nothing of the cache is read or written

### Requirement: A moved repository's chains are read across its roots

The keeper SHALL read a channel's chain across the roots the record of
claimed versions names, oldest first, each root's promotions in the
order they were appended, and SHALL append under the bound root alone.
A carry SHALL hand the keeper those roots, the bound one last, before
it reads any chain, and SHALL append nothing to the ledger (105, 120,
121).

#### Scenario: A move read across its roots

- **WHEN** a repository that moved `beta` to `v1.2.0` under `acme/app` publishes from a checkout whose remote now names `acme/site`, through a keeper the host's bindings bind for `acme/site` with no roots, and the policy's move then moves `beta` again
- **THEN** the carry appends no promotion, and `beta`'s chain answers the promotion appended under `acme/app` and then the one under `acme/site`, which names it as its predecessor
