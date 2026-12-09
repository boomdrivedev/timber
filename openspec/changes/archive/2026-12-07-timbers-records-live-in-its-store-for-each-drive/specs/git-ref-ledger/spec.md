## REMOVED Requirements

### Requirement: One ref per channel, one claim per commit
**Reason**: No git ref holds a chain (timbers-records-are-events-of-its-store-for-each-drive).
**Migration**: The gate brings each channel's chain into the drive's store from the promotion claims attached beside its indexes, before its first append to the channel (promotion); `refs/timber/ledger/` is read by no command.

### Requirement: Append is a push that fast-forwards
**Reason**: No git ref holds a chain.
**Migration**: The keeper appends a `Promoted` event in one commit of the store's leader (drive-store).

### Requirement: A remote that no longer extends what was read is a fork
**Reason**: No git ref holds a chain.
**Migration**: See seam-contracts, A chain with a fork is refused.

### Requirement: A remote that does not answer is read as last fetched
**Reason**: No git ref holds a chain.
**Migration**: See drive-store, A read says whether it was read from the source.

### Requirement: A push the remote refuses is refused naming the remote's head
**Reason**: No git ref holds a chain.
**Migration**: See seam-contracts, The keeper's contract: a stale predecessor is refused naming the head.

### Requirement: An empty channel is read as last fetched as any other chain
**Reason**: No git ref holds a chain.
**Migration**: See seam-contracts, The keeper's contract: an empty chain read as last read.
