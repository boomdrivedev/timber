# Spec Delta

## MODIFIED Requirements

### Requirement: The first asker that finds none starts it, and one lock keeps it one

`timber status --page` SHALL name the checkout's repository in the
host's file, find the serving process at the core's address by its
`/serving.json`, start `timber serve` detached from its terminal and
from the checkout where none answers, wait for it to answer, and print
the address of the repository's own page; a port that answers as
something else SHALL be unreadable naming the address (114). One lock
SHALL keep the process one, as "One lock keeps the host's process one"
says.

#### Scenario: Two askers on one host

- **WHEN** two askers find no process at once and each starts one
- **THEN** one process holds the lock and answers, the other exits saying the first answers, and both askers print the same address answered by one process id

#### Scenario: A second serve

- **WHEN** `timber serve` runs while another holds the lock
- **THEN** it exits 0 naming the address the first answers at, and binds nothing

#### Scenario: Idle

- **WHEN** no service manager started the process, nothing asks it for the idle time and no checkout the host's file names holds a served layout
- **THEN** it exits and lets the lock go, and the next asker starts one again

#### Scenario: Idle while a layout is served

- **WHEN** nothing asks the process for the idle time, and the checkout the host's file names for `agentplot/consumer` holds a rendered npm layout
- **THEN** the process still answers, and a request for that layout after the idle time is answered by the same process id

#### Scenario: The served layout removed

- **WHEN** a process that no service manager started stays for a served layout and that layout's directory is then removed, or the checkout holding it is
- **THEN** the process exits at its next idle time and lets the lock go

#### Scenario: A layout of a projection that serves none

- **WHEN** no service manager started the process, nothing asks it for the idle time and the only rendered layouts of named checkouts are of projections that serve none
- **THEN** it exits as when no layout is held

#### Scenario: Something else on the port

- **WHEN** the port answers `GET /serving.json` with something other than timber's document
- **THEN** `timber status --page` is unreadable naming the address, and starts nothing

### Requirement: One lock keeps the host's process one

The process SHALL hold the host's one lock, `timber/serve.lock` beside
the file of repositories, for as long as it runs. A `timber serve` that
finds the lock held SHALL exit 0 saying the host's process answers at
the address; one started with `--managed` SHALL first ask for the lock
for 30 seconds. No asker SHALL start a second (114, as sluice 129).

#### Scenario: The lock held while the process runs

- **WHEN** the host's serving process answers
- **THEN** it holds `timber/serve.lock` beside the file of repositories, and lets it go only as it exits

#### Scenario: The lock let go while a service manager's process asks for it

- **WHEN** a process that `timber serve --managed` may not have end holds the lock, and it ends within 30 seconds of that start
- **THEN** the second takes the lock and answers, and no third was started

#### Scenario: The lock held past the wait

- **WHEN** a process started with `--managed` holds the lock for longer than 30 seconds after a second `timber serve --managed` runs
- **THEN** the second exits 0 naming the address that the first answers at, and binds nothing

### Requirement: The process ends when idle and no layout is served

A process that no service manager started SHALL end when nothing has
asked it for ten minutes, no checkout the host's file names holds a
rendered layout whose projection serves it, and no event of a store it
leads waits to sync; while one does, it SHALL stay, since the
ecosystem's client cannot start it and a short command cannot sync, and
SHALL end at its next idle time once none does (114, 115). Nothing SHALL
tell a person to start one.

#### Scenario: Asked within the idle time

- **WHEN** a process that no service manager started is asked nine minutes after its last request, then nothing asks it for ten minutes, and no named checkout holds a served layout
- **THEN** it answers the request, and exits ten minutes after it

#### Scenario: No process found

- **WHEN** `timber status --page` finds no process answering
- **THEN** it starts one itself, and tells no person to start one

#### Scenario: An event waiting at the idle time

- **WHEN** nothing asks a process that no service manager started for ten minutes, no layout is served, and one event of `timber_d1` waits to sync
- **THEN** the process stays, and ends at its next idle time after the event has gone

## ADDED Requirements

### Requirement: Only an ask of a store or a request starts the idle time again

A connection on `drive-store.sock`, its `hello` and an ask to take over
SHALL NOT start the process's idle time again. An ask of a store SHALL,
as it begins and as it is answered, and a request at the address SHALL.
The process SHALL NOT end for being idle while an ask or a request is in
progress.

#### Scenario: A service manager's start that is refused again and again

- **WHEN** `timber serve --managed` of 0.50.0 runs every 30 seconds beside a process of 0.51.0 that a command started, and nothing else asks that process for ten minutes
- **THEN** the process of 0.51.0 ends idle

### Requirement: A service manager's process takes the place of a command's

`timber serve --managed` that finds the lock held SHALL ask the process
that holds it, one time, to end, where no service manager started that
process and it is not newer. Where another process then holds the lock,
it SHALL ask that one too, within its 30 seconds. Once it holds the lock
it SHALL serve, and SHALL lead at once each store in which a process
that it had end had an event that waits to sync
(`the-service-manager-starts-each-resident`).

#### Scenario: A command's process that serves a layout

- **WHEN** a process of 0.51.0 that a command started serves a layout, and `timber serve --managed` of 0.51.0 runs
- **THEN** within seconds the first ends, and the second holds the lock and answers a request for that layout

#### Scenario: A command starts one in the gap

- **WHEN** a process started with `--managed` has ended, a command that never spoke to it records a publish for a synced drive and so starts a process, and the service manager then starts its next one
- **THEN** the service manager's process holds the lock, and reads the publish

#### Scenario: A new holder

- **WHEN** the process that it asked ends, and another that a command started takes the lock first
- **THEN** it asks that one once too, and then holds the lock

#### Scenario: An event that waits

- **WHEN** the process that it has end holds an event of `timber_d1` that waits to sync
- **THEN** it leads `timber_d1` with no command asking for `d1`, and sends the event

### Requirement: A service manager's start leaves some processes alone

`timber serve --managed` SHALL ask nothing of a process that a service
manager started or that is newer, and a build with no version SHALL ask
nothing of any. The process SHALL refuse such an ask where a service
manager started it, where the asker is older or has no version, and
where the asker is not newer and says of itself no `--managed`.

#### Scenario: A newer process that a command started

- **WHEN** a process of 0.51.0 that a command started holds the lock past the wait, and `timber serve --managed` of 0.50.0 runs
- **THEN** the second exits 0 naming the address, and the first was asked nothing and runs on

#### Scenario: A process that a service manager started

- **WHEN** a process started with `--managed` is asked to end by a `timber serve --managed` of the same version
- **THEN** it refuses, and runs on

#### Scenario: A command of the same version

- **WHEN** a command of 0.51.0 asks a process of 0.51.0 to end, and says of itself no `--managed`
- **THEN** the process refuses, whoever started it, and runs on

#### Scenario: An older protocol

- **WHEN** a process of protocol 8 holds the lock, and `timber serve --managed` runs
- **THEN** it does not connect to that process, and exits 0 at its limit saying that an older timber runs and how it ends

### Requirement: A process that a service manager started stays up

`timber serve --managed` SHALL be the process that the host's service
manager starts and starts again each time it ends. It SHALL NOT end for
being idle (`the-service-manager-starts-each-resident`). In all else it
SHALL serve as a process started without the flag does.

#### Scenario: Idle under a service manager

- **WHEN** nothing asks a process started with `--managed` for the idle time, no layout is served and no event waits to sync
- **THEN** it still answers, by the same process id

#### Scenario: Idle without the flag

- **WHEN** nothing asks a process started without `--managed` for the idle time, no layout is served and no event waits to sync
- **THEN** it ends

### Requirement: The process's hello gives its version and who keeps it

The first line of the process on `drive-store.sock` SHALL name timber,
the number of the socket's protocol, 9 or later, the version of timber
that runs, empty where its installer wrote none, and whether a service
manager started it. The form of these four, of the ask to take over and
of the line that says that the process ends SHALL stay in each later
protocol, so a timber of any later protocol reads them.

#### Scenario: A service manager's process

- **WHEN** a client connects to a process of 0.51.0 started with `--managed`
- **THEN** the first line names `timber`, protocol 9, `0.51.0`, and that a service manager started it

#### Scenario: A build with no version

- **WHEN** a client connects to a process whose binary has no `timber.version` beside it, started without `--managed`
- **THEN** the first line names protocol 9 and an empty version, and that no service manager started it

### Requirement: timber reads its version from its installer's file

timber SHALL read its version when it runs from `timber.version` in the
folder of its executable, found through each link. A file that is absent
or holds anything but one version SHALL be no version, which is older
than every version. The process SHALL keep the version that it read as
it started
(`a-tool-reads-its-version-from-the-package-that-installed-it`).

#### Scenario: A linked binary

- **WHEN** `timber` on the path is a link to a binary with `timber.version` holding `0.51.0` beside it
- **THEN** timber's version is `0.51.0`

#### Scenario: The file replaced while the process runs

- **WHEN** an installer writes `0.52.0` over the `timber.version` of a process that started as `0.51.0`
- **THEN** that process still gives `0.51.0`, and a command of `0.52.0` finds it older

### Requirement: A newer command has an older process end

A command that finds the process, on its socket or at its address, SHALL
ask it one time to end where the command's version is newer than the
process's and not older than the newest that has run. The process SHALL
then end. This SHALL hold for each command that asks the process
anything, a read among them
(`an-older-client-never-ends-a-newer-resident`).

#### Scenario: An update of timber

- **WHEN** a process of 0.50.0 answers, and a command of 0.51.0 asks it for a drive's store
- **THEN** the process of 0.50.0 ends, and the command is answered by a process of 0.51.0

#### Scenario: The page asked by a newer timber

- **WHEN** a process of 0.50.0 answers, and `timber status --page` of 0.51.0 runs
- **THEN** the process of 0.50.0 ends, and the page's address is answered by a process of 0.51.0

#### Scenario: A process of no version

- **WHEN** a process whose hello gives an empty version answers, no version has run on the host, and a command of 0.51.0 asks it
- **THEN** the process ends, and the command is answered by a process of 0.51.0

### Requirement: An older command never ends a newer process

A command whose version is not newer than the process's, or that has
none, SHALL use the process as it is and SHALL ask it nothing that ends
it. Where the two speak different protocols, the command SHALL be
unreadable, naming both and saying which timber to run. The process
SHALL refuse a command's ask to end where the command has no version, or
one not newer than its own and than the newest that has run.

#### Scenario: An older command

- **WHEN** a process of 0.51.0 answers, and a command of 0.50.0 with the same protocol asks it for a drive's store
- **THEN** the process answers, and runs on by the same process id

#### Scenario: A build with no version

- **WHEN** a process of 0.51.0 answers, and a command with no version asks it
- **THEN** the process answers, and runs on by the same process id

#### Scenario: A newer protocol

- **WHEN** the process's hello names a later protocol than the command's, and the command is older
- **THEN** the command is unreadable, naming both protocols and the process's version, and the process runs on

#### Scenario: An ask to end that the process refuses

- **WHEN** a client of 0.50.0 asks a process of 0.51.0 to end
- **THEN** the answer is refused, naming both versions, and the process runs on

### Requirement: A command waits for the service manager's new process

Where the hello said that a service manager started the process, the
command that had it end SHALL wait for the next process to answer, up to
30 seconds from its ask, and SHALL start none. Where none answers by
then, it SHALL be unreadable, saying that the service manager started no
new one and what to look at. Where a newer version than the old
process's has run, it SHALL name both and say to update the service.

#### Scenario: The service manager starts the new one

- **WHEN** a command of 0.51.0 has a process of 0.50.0 started with `--managed` end, and a process of 0.51.0 answers four seconds later
- **THEN** the command is answered by the new process, and the command started none

#### Scenario: The service manager starts none

- **WHEN** a command has such a process end and none answers in 30 seconds
- **THEN** the command is unreadable saying so, naming `serve.log`, and started none

#### Scenario: The service manager's timber is older than one that has run

- **WHEN** a command has such a process of 0.50.0 end, 0.51.0 has run since that process started, and none answers in 30 seconds
- **THEN** the command is unreadable naming 0.50.0 and 0.51.0, and says to update the service

#### Scenario: The service manager starts the old one again

- **WHEN** a command of 0.51.0 has such a process of 0.50.0 end, and a process of 0.50.0 answers next
- **THEN** the command asks it no second time to end, uses it as it is where the protocols agree, and says on standard error that the service manager still starts 0.50.0, which is older than 0.51.0, and to update the service

### Requirement: A command starts its own process where no service manager does

Where the hello said that no service manager started the process, the
command that had it end SHALL start its own once the first has let the
lock go, unless another process answers first. A read SHALL do so too, since it ended a process that ran. The
new process SHALL lead each store in which the old one had an event that
waits to sync.

#### Scenario: A read after an update

- **WHEN** a process of 0.50.0 that no service manager started answers, and `timber status` of 0.51.0 reads the drive `d1`
- **THEN** the old process ends, one process of 0.51.0 is started, and status is answered by it

#### Scenario: An event that waits at a hand-over

- **WHEN** the old process holds an event of `timber_d1` that waits to sync, and a newer command that asks for the drive `d2` has it end
- **THEN** the new process leads `timber_d1` and sends the event

#### Scenario: A service manager's process answers first

- **WHEN** a newer command has a process that a command started end, and a process started with `--managed` that asked for the lock meanwhile takes it
- **THEN** the command is answered by that process, and started none

### Requirement: A process that knows no ask to end is named to the person

A command that would have a process of protocol 8 or before end SHALL
say that the timber that runs is older and cannot be asked to end, that
it ends by itself once nothing has asked it for ten minutes and it
serves no layout, and that the person can end it and run the command
again. An act on a store SHALL be unreadable with these words. A command
that needs only the address SHALL say them on standard error and use the
process. timber SHALL signal no process.

#### Scenario: A store asked of an older protocol

- **WHEN** the process's hello names protocol 7, and a command of 0.51.0 records a publish
- **THEN** the command is unreadable with those words, starts no process, and the old one runs on

#### Scenario: The page asked of an older protocol

- **WHEN** the process's hello names protocol 8, and `timber status --page` of 0.51.0 runs
- **THEN** it prints the page's address and says those words on standard error

### Requirement: The process writes why it ends

Before it ends, the process SHALL write one line to `serve.log` in
timber's state folder, however it was started, naming the moment and
why: idle for its limit, the version that takes over, the service
manager's process that asked, the signal, or the error in its words. The start after a run that wrote none SHALL write
that the last run ended with no line (`a-resident-writes-why-it-ends`).

#### Scenario: Idle

- **WHEN** a process ends after ten minutes with no question
- **THEN** the last line of `serve.log` says that it ends, idle for 600 seconds

#### Scenario: A newer timber takes over

- **WHEN** a command of 0.51.0 has the process end
- **THEN** the last line of the old process names 0.51.0 as what takes over

#### Scenario: A service manager's process takes its place

- **WHEN** `timber serve --managed` of 0.51.0 has a command's process end
- **THEN** the last line of that process names 0.51.0 and the process id of the one that asked

#### Scenario: A signal

- **WHEN** the service manager stops the process with SIGTERM
- **THEN** the last line names SIGTERM, and the lock is let go

#### Scenario: An error

- **WHEN** the process holds the lock and its address cannot be bound
- **THEN** the last line names the error and the address, and the exit is 3

#### Scenario: A killed process

- **WHEN** a process is killed, and another starts
- **THEN** the second writes that the last run, naming its process id, ended with no line

### Requirement: An end finishes the asks in progress

A process that ends SHALL take no new connection, SHALL answer each ask
that it has begun, for up to ten seconds, and SHALL then close each
connection. On each with no ask in progress it SHALL first say that it
ends, and an ask with that line in place of its answer SHALL NOT be
recorded. An ask that waits for a store another command holds SHALL be
given up at once, with that line. The process SHALL let its lock go only
after its stores are shut.

#### Scenario: A record in progress at a hand-over

- **WHEN** one command's record of a publish is in progress as a newer command has the process end
- **THEN** the first command is answered, and the new process reads the publish

#### Scenario: An ask that waits for a held store

- **WHEN** an ask waits for a store that a command holds alone, and SIGTERM comes
- **THEN** the process says that it ends in place of an answer, records nothing of the ask, and ends within ten seconds

#### Scenario: An ask still in progress after ten seconds

- **WHEN** an ask that has begun has no answer ten seconds after the process is asked to end
- **THEN** its connection is closed with no line that says that the process ends

### Requirement: An older timber than the newest that has run starts no process

The host SHALL keep the newest version that has run as its process, and
never lower it. A `timber serve` of an older version, or of none once a
version has run, SHALL start nothing and exit 3, naming the newer
version, its binary and the file that a person removes to run the older
one on purpose (`an-older-client-never-ends-a-newer-resident`).

#### Scenario: An older serve

- **WHEN** a process of 0.51.0 has run and ended, and `timber serve` of 0.50.0 runs
- **THEN** it exits 3 naming 0.51.0 and the file, and binds nothing

#### Scenario: A build with no version on a host where none has run

- **WHEN** no version has run, and `timber serve` of a build with no version runs
- **THEN** it serves

#### Scenario: The page asked by an older timber where none answers

- **WHEN** a process of 0.51.0 has run and ended, and `timber status --page` of 0.50.0 runs
- **THEN** it is unreadable with those words, and starts nothing
