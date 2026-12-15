# Spec Delta

## ADDED Requirements

### Requirement: timber keys passes over each store's head

`timber keys` SHALL list no store's head among the keys and no head as
an entry that counts for nothing, and a head SHALL change no
principal's key events; each head is `timber ledger stores`' to show.

#### Scenario: A ledger of keys and heads

- **WHEN** the ledger holds the owner's key, the machine `deneb`'s key and three heads of `timber_local`, and `timber keys` runs
- **THEN** it lists the owner and `deneb` with their keys as before, and no line names a head
