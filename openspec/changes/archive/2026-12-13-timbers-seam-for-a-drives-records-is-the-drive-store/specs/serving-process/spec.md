## MODIFIED Requirements

### Requirement: A repository's page shows its channels and its record

A repository's page SHALL show each channel with its component, how it
moves, its version or that it is empty, and its chain with each
promotion's asker and the notes of the version it moved to beneath it;
and the record of what this host published, with each version's notes
beneath it; every refusal and unreadable answer shown with the source's
own words (57, 58, 59, 134).

#### Scenario: An unreadable chain on the page

- **WHEN** a repository's status answers one channel's chain unreadable with the drive store's words, and its page is asked
- **THEN** the page shows that channel unreadable with those words, and every other channel with its version and chain

### Requirement: Each request computes its answer anew and writes nothing but the host's copy

Each request for a repository's page or JSON SHALL compute the answer
anew from the drive store of the drive its entry names, SHALL record nothing
through the drive store and write nothing but what the drive's store keeps of
its own copy on the host, and SHALL ask the bound store, no signer and
no target anything (60).

#### Scenario: A page asked reaches no signer or target

- **WHEN** a repository's page is asked
- **THEN** the process asks the bound store, no signer and no target anything, and the drive store records no publish, promotion, report or refusal
