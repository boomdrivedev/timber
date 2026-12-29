# Spec Delta

## ADDED Requirements

### Requirement: The local ledger's heads of a store are read

timber SHALL read each entry of `ledger_local` that holds a store's head:
the store, its drive, the size and the entry's number. Such an entry SHALL
count as no key event and change no key. The head of `ledger_local` that
holds an act SHALL be the first of the act's store and drive that counts
(`store-heads`), whose size is at least the act's number, and which is of
the store's own tree (`act-standing`).

#### Scenario: A head beside key events

- **WHEN** `ledger_local` holds the owner's key at entry 1, a machine's at entry 2, a head of `timber` in `local` at size 5 that the machine's key signed at entry 3, and the revocation of that key at entry 4
- **THEN** an act numbered 5 that the key signed counts for good at entry 3, and one numbered 6 counts for nothing, naming entry 4

#### Scenario: Only a counted head

- **WHEN** `ledger_local` holds a head of `timber` in `local` at size 5 whose checkpoint no machine's standing key signed, and no other head
- **THEN** an act numbered 5 waits, and counts for nothing once its key is revoked

#### Scenario: Keys unchanged

- **WHEN** `timber keys` lists a ledger that holds a store's head between two key events
- **THEN** it lists the keys that it lists without the head

## MODIFIED Requirements

### Requirement: The ledger takes only events of its pinned schema

timber SHALL open `ledger_local` with the events of the pinned set and
the generated check, so an event that fails its check is refused whole
on the host before the store takes it
(`each-tool-offers-only-schema-versions-the-cloud-speaks`,
`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`).

#### Scenario: An event its check refuses

- **WHEN** an entry whose key is not of a key's form in the schema is committed to `ledger_local`
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events
