# Spec Delta

## MODIFIED Requirements

### Requirement: Every reader gets one answer as of when it read

Status SHALL say when it asked, as a time in UTC, `asked_at` in its JSON,
and every reader of one drive's store
SHALL see one version per channel (36). Where the drive store answers a
chain as last read, status SHALL show that chain, saying when it was
read and carrying the store's own words verbatim, and SHALL never show
it as refused or as empty (36, 60, 61).

#### Scenario: Two machines, one answer

- **WHEN** one checkout promotes and a second checkout of the same repository on the drive, which never published, asks status
- **THEN** both answer the same version and chain for every channel

#### Scenario: The ledger's remote cannot be reached

- **WHEN** the landing answers the branch's head landed, and the drive store answers a chain as last read at a moment with its sync's words
- **THEN** the channel is shown at the version of the chain as last read, with that moment, `read_at` in the JSON, and those words, and nothing is shown refused

#### Scenario: The landing cannot be read

- **WHEN** the landing answers unreadable with its source's words
- **THEN** the channels' part is unreadable carrying those words verbatim, never refused, the record's part answers, and status exits 0

### Requirement: Status says when the landing was fetched

The channels' part of status SHALL say how the landing of the branch's
head was read: from the landing itself, or from the host's copy as last
fetched, with when it was fetched, as a time in UTC, and the remote's words verbatim; the
channels SHALL then be shown as for a landing read from its remote, on
the command line, in its JSON and on the host's page alike (36, 56, 57,
60, 77).

#### Scenario: The landing's remote cannot be reached

- **WHEN** the landing answers the branch's head landed from its copy as last fetched, with a time and the remote's words
- **THEN** status shows every channel the policy declares, says the landing was read as last fetched at that time in UTC with those words verbatim, shows nothing refused, and exits 0

#### Scenario: Cut off from both remotes

- **WHEN** a machine that read the landing from its remote and each chain from the drive's store is cut off from both, and asks status
- **THEN** every channel is shown at the version of its chain as last read, the landing and each chain saying when they were fetched, and the page and `--json` give the same answer as the command line

#### Scenario: The head not landed as last fetched

- **WHEN** the landing answers the branch's head not landed from its copy
- **THEN** the channels' part is refused naming the copy's time and the remote's words, saying to ask again, and the record's part answers
