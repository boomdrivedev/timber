## REMOVED Requirements

### Requirement: The chain is walked from the channel's name
**Reason**: No store attachment holds a chain: each chain is the order of its `Promoted` events in timber's store for the drive (timbers-records-are-events-of-its-store-for-each-drive).
**Migration**: The gate walks a channel's name back through the claims attached to each index, as this walk did, and appends the `Promoted` events the drive's store lacks before its first append to the channel (promotion, The gate brings a chain the store lacks before its first append).

### Requirement: Two claims naming one predecessor are a fork
**Reason**: The keeper refuses a fork in the drive's store, as the seam's contract says.
**Migration**: See seam-contracts, A chain with a fork is refused; the gate refuses a fork it walks (promotion).

### Requirement: Append attaches the claim and moves the name
**Reason**: The keeper appends a `Promoted` event; the core attaches the claim and moves the channel's name after it, as the promotion spec says.
**Migration**: See promotion, The ledger holds the move before the store.

### Requirement: A store that does not answer is read as last read
**Reason**: The drive's store is the host's copy; a synced store cut off answers as last read (drive-store).
**Migration**: See drive-store, A read says whether it was read from the source.

### Requirement: Each claim is walked back to the first
**Reason**: No store attachment holds a chain.
**Migration**: The gate walks each claim back by the index it moved from, as this walk did, before its first append to the channel (promotion).

### Requirement: Each chain read is kept beside the record
**Reason**: No chain is kept under the repository's common git directory; the drive's store is the host's copy.
**Migration**: Nothing to move: a host's `timber/ledger/` is read by no command, and may be deleted.
