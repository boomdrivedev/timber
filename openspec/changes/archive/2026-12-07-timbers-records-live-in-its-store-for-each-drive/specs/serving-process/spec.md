## MODIFIED Requirements

### Requirement: The process answers the repositories a checkout named

The host SHALL keep one file of the repositories named to its serving
process, at `$XDG_STATE_HOME/timber/repositories`, or
`~/.local/state/timber/repositories` where that variable is unset or
empty, readable with any file reader, one entry per repository naming
its owner and name, the path of the checkout that last named it, and
the drive that checkout's command named (62, 132).

#### Scenario: A repository none named

- **WHEN** `GET /agentplot/timber/status.json` is asked and the file names no `agentplot/timber`
- **THEN** the answer is absent, status 404, naming the repository and saying no checkout on this host has named it

#### Scenario: The last checkout to name it

- **WHEN** two checkouts of one repository name it in turn, the second with `--drive d1`
- **THEN** the file holds one entry for the repository, naming the second checkout and the drive `d1`, and its page reads the store `timber_d1`

### Requirement: Each request computes its answer anew and writes nothing but the host's copy

Each request for a repository's page or JSON SHALL compute the answer
anew from the keeper of the drive its entry names, SHALL record nothing
through the keeper and write nothing but what the drive's store keeps of
its own copy on the host, and SHALL ask the bound store, no signer and
no target anything (60).

#### Scenario: A page asked reaches no signer or target

- **WHEN** a repository's page is asked
- **THEN** the process asks the bound store, no signer and no target anything, and the keeper records no publish, promotion, report or refusal

### Requirement: The process ends when idle and no layout is served

The process SHALL end when nothing has asked it for ten minutes, no
checkout the host's file names holds a rendered layout whose projection
serves it, and no event of a store it leads waits to sync; while one
does, the process SHALL stay, since the ecosystem's client cannot start
it and a short command cannot sync, and SHALL end at its next idle time
once none does (114, 115). A host may run it as a service of its own,
and nothing SHALL tell a person to start one.

#### Scenario: Asked within the idle time

- **WHEN** the process is asked nine minutes after its last request, then nothing asks it for ten minutes, and no named checkout holds a served layout
- **THEN** it answers the request, and exits ten minutes after it

#### Scenario: No process found

- **WHEN** `timber status --page` finds no process answering
- **THEN** it starts one itself, and tells no person to start one

#### Scenario: An event waiting at the idle time

- **WHEN** nothing asks the process for ten minutes, no layout is served, and one event of `timber_d1` waits to sync
- **THEN** the process stays, and ends at its next idle time after the event has gone
