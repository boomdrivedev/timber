# Spec Delta

## ADDED Requirements

### Requirement: A record's store is opened for its cache entries

A carry SHALL open the store that a record names as a reader opens it,
for the checkout's repository and making nothing, and bound for the
build profile's cache repository, so it reads a cache entry's name there
(52, 135, `a-published-version-stays-where-it-was-published`). It SHALL
write nothing in that store.

#### Scenario: A registry recorded, opened for its cache

- **WHEN** a record names `registry localhost:5000/r1`, the checkout's `origin` is `https://github.com/Acme/Site.git`, and the build profile is `moon`
- **THEN** a cache entry's name is resolved in the repository `r1/acme/site/cache/moon` of `localhost:5000`, and nothing is put there

#### Scenario: A store of no form, opened for its cache

- **WHEN** a record names the store `tape /dev/st0`, and it is opened for its cache entries
- **THEN** the carry is answered unreadable naming `tape /dev/st0`, and no other store is asked
