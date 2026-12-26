# Spec Delta

## MODIFIED Requirements

### Requirement: Prune binds the landing, the policy and the store's cache alone

The binding for prune SHALL hold the landing and the policy as the file
names them or as given, and the store bound for the build profile's cache
repository and for `cache/runs` as a push's is, a layout opened and never
made. The drive store, the signers, the projections and the targets SHALL
each be absent naming the binding, and no signer reached (145, 135).

#### Scenario: A registry's binding for prune

- **WHEN** a host whose file names a registry is bound for prune
- **THEN** the store lists the cache repository of the bound build profile and `cache/runs`, and asks nothing of the repository's own

#### Scenario: A host with no layout

- **WHEN** a host whose given store is a layout that does not exist is bound for prune
- **THEN** no layout is made, and the store's answers say the layout is not there
