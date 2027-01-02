# serving-process Specification

## Purpose
The host's one serving process, `timber serve`: at the core's one fixed
address, answering each repository a checkout named under its remote's
owner and name with its status page and JSON, every repository the host
knows together at the root, and each served layout under its
repository's path; started by the first asker that finds none, under one
lock (114, 115, 132, core.36).

## Requirements

### Requirement: One process answers a host at one fixed address

`timber serve` SHALL answer HTTP at `127.0.0.1` port `7420`, the
core's name and port, which no setting, flag or variable moves, on
every host (114, core.36). It SHALL answer `GET /serving.json` with a
JSON document naming itself as timber's serving process, its installed
version where it has one, its tree, its build and its process id, asking
no repository, so an asker tells it from anything else on the port.

#### Scenario: The address on every host

- **WHEN** `timber serve` runs on a host
- **THEN** it answers `GET http://127.0.0.1:7420/serving.json` with a document naming timber, its tree, its build and its process id, and no flag or setting is read that would move the address

### Requirement: A taken address stops no command

A process that finds another listening at the address SHALL stay up, SHALL
lead its stores and SHALL answer its socket as one that has the address
does. Its `hello` SHALL say in `address_taken` who holds the address,
`timber` or `program`, and SHALL leave the member out where the process has
the address.

#### Scenario: A second home

- **WHEN** the process of one home answers at the address, and `timber serve --managed` runs in another home on the computer
- **THEN** the second process stays up, a publish and a status of its home are answered, and its `hello` gives `address_taken` as `timber`

#### Scenario: A program that is no timber

- **WHEN** a program that is no timber listens at the port, on `127.0.0.1` or on every address
- **THEN** the process stays up, and its `hello` gives `address_taken` as `program`

### Requirement: The process takes the address once it is free

A process without the address SHALL try for it each second and SHALL take it
once nothing listens there, with no restart. It SHALL NOT take the address
from a process that listens there, on that address or on every address, and
its tries SHALL NOT keep another timber from ending idle.

#### Scenario: The first home's process ends

- **WHEN** the process that holds the address ends while a second home's process runs
- **THEN** the second answers at the address within seconds, by the same process id, and its `hello` leaves out `address_taken`

#### Scenario: A program that goes on listening

- **WHEN** another program listens at the port on every address, and the process has tried for the address three times
- **THEN** that program is still given each connection

### Requirement: A command that needs the address says who holds it

A command that needs the address SHALL use only the process on its own
home's socket. Where another holds the address, it SHALL be unreadable
naming the address, who holds it and what to do. Where no process of its
home runs, it SHALL then start none. No command that needs no address SHALL
say anything of it, but `timber status`.

#### Scenario: The page of a second home

- **WHEN** another home's process answers at the address, and `timber status --page` runs
- **THEN** it exits 3 saying that the timber of another user or home answers there, and prints no page

#### Scenario: A publish of a second home

- **WHEN** another home's process answers at the address, and `timber publish` runs
- **THEN** it publishes, and says nothing of the address

#### Scenario: A deploy of a second home

- **WHEN** another home's process answers at the address, and a launch hands `timber apply` a start in a home whose own process runs without the address
- **THEN** the version is applied, its begin and its end are recorded under the start in the home's own store, and the other home's process is sent nothing

### Requirement: An older and a newer timber read one serving document

`/serving.json` SHALL give the tree under `revision` too, which an asker
older than the tree needs, and an asker SHALL read a document that gives
`revision` and no tree.

#### Scenario: An older serving process

- **WHEN** an asker reads `{"serving":"timber","revision":"4f2a9c1","pid":42}`
- **THEN** it finds timber's serving process, and starts none

### Requirement: The hello tells the serving process's tree and build

Beside its version, the serving process's `hello` on `drive-store.sock`
SHALL give its tree and its build, as `timber --version` prints them
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).
Neither SHALL choose whether a command uses the process or has it end,
and a `hello` that leaves them out SHALL be read.

#### Scenario: A serving process of another build

- **WHEN** a command reads a `hello` of its own protocol and version with another tree, or with no tree
- **THEN** it asks that process, which runs on

### Requirement: The repository is in the path, by its remote's owner and name

The process SHALL answer a repository under `/<owner>/<name>/`, its owner
and name the last two parts of the path of the address its landing's
remote has in the repository's git configuration, without a trailing
`.git`, never a directory or a name an operator chose (49, 114). A
remote whose address does not end in an owner and a name SHALL make the
repository unnamed, unreadable naming the remote and its address.

#### Scenario: An HTTPS and an SSH remote

- **WHEN** the landing's remote is `https://example.com/agentplot/timber.git`, and in another checkout `git@example.com:agentplot/timber`
- **THEN** both are named `agentplot/timber`

#### Scenario: A remote that names no owner

- **WHEN** the landing's remote is `/srv/timber.git`
- **THEN** the repository is unreadable naming the remote and that address, and no entry is written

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

### Requirement: The root answers every repository it knows together

The process SHALL answer `GET /status.json` with every repository the
host's file names, ordered by owner and name, each as the core's row of
its status answer in its checkout, computed anew on the request, and
`GET /` with a page rendering those rows: each repository linked to its
own page, every channel's head, and the installations' four counts or
the answer given in their place (132). The root SHALL write nothing but
the host's copy each status writes, and ask no signer or target (60).

#### Scenario: Two repositories together

- **WHEN** two checkouts of two repositories have each named theirs, and `/status.json` and `/` are asked
- **THEN** the JSON holds two rows, each equal to the core's row of that repository's status but for the moment asked, and the page names both repositories, every channel's head and each row's four counts

#### Scenario: One checkout gone

- **WHEN** one of two named repositories' checkouts has been removed
- **THEN** its row is unreadable naming the path, and the other row is shown

#### Scenario: Nothing named yet

- **WHEN** the host's file is absent and `/status.json` is asked
- **THEN** the answer is an empty list of repositories, status 200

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

### Requirement: The process serves each served layout under its repository's path

The host's one serving process SHALL answer a request under
`/<owner>/<name>/<ecosystem>/` by handing it, with the base address it
was asked at, to the projection the checkout that last named the
repository binds for that ecosystem, over that checkout's layout of it,
and SHALL answer the projection's response as it is, bytes included
(86, 114, 132). The process SHALL hold no layout of its own and start
no second process (core.36).

#### Scenario: A served layout asked through the process
- **WHEN** a checkout of `agentplot/consumer` has synced its npm layout and named its repository, and `GET /agentplot/consumer/npm/@family%2fwidget` is asked of the process
- **THEN** the answer is the npm projection's response from that checkout's layout, with `application/json`

#### Scenario: A tarball's bytes through the process
- **WHEN** a tarball the layout holds is asked through the process
- **THEN** the response's body is the tarball's bytes exactly, and its length is theirs

#### Scenario: Two checkouts on one host
- **WHEN** two checkouts of one repository on one host each sync, and each one's `npm install` asks the host's address
- **THEN** both are answered by one process, of one process id, and neither checkout started one of its own

#### Scenario: An ecosystem nothing serves
- **WHEN** `GET /agentplot/consumer/file/notes.txt` is asked, the checkout's file projection serving none
- **THEN** the answer is `404` naming the ecosystem, and nothing is rendered

### Requirement: The process reads the host's file on each request

The process SHALL read the host's file of repositories on each request,
SHALL answer a repository no entry names absent, saying no command run
in a checkout of it on this host has named it, and an entry whose
checkout is gone unreadable naming the path (58).

#### Scenario: A named checkout gone

- **WHEN** the file names `agentplot/timber` at a checkout that has since been removed, and `GET /agentplot/timber/status.json` is asked
- **THEN** the answer is unreadable naming the checkout's path

#### Scenario: A repository named while the process runs

- **WHEN** a checkout names its repository after the process started, and its status is then asked of the process
- **THEN** the process answers it, with no restart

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

### Requirement: The root answers each repository on its own

An entry whose checkout is gone or whose status cannot be asked SHALL
be its own row's unreadable answer, naming the path, and every other row
SHALL be shown (58). A host whose file names no repository SHALL answer
an empty list, and a file that cannot be read SHALL be the root's
unreadable answer naming the file with the parser's words.

#### Scenario: A file of repositories that cannot be read

- **WHEN** the host's file of repositories holds what its parser cannot read, and `/status.json` is asked
- **THEN** the root's answer is unreadable naming the file, with the parser's words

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

### Requirement: A version a served layout lacks is rendered in its checkout on the request

A version the layout lacks SHALL be rendered by the core on the
request, in the checkout that last named the repository, a public
package read or fetched through the pull-through cache as that
checkout's sync would (115).

#### Scenario: A miss through the process

- **WHEN** a checkout's npm layout lacks `@family/widget` 1.3.0, which the policy admits, and the process is asked for it
- **THEN** the core renders 1.3.0 into that checkout's layout on the request, and the process answers the npm projection's response for it

#### Scenario: A public package missed through the process

- **WHEN** a checkout's npm layout lacks `left-pad` 1.3.0, which the registry holds under neither name, the host binds an npm upstream, and the process is asked for its tarball
- **THEN** the core fetches it from that upstream once, keeps it, judges it under the policy for upstream packages and renders it into that checkout's layout, and the process answers its bytes

### Requirement: A request no projection can answer

A repository none named SHALL be answered absent as its status is; an
ecosystem the checkout binds no projection for, or one whose projection
serves none, SHALL be `404` naming the ecosystem; a checkout that cannot
be bound SHALL be its binding's answer (58).

#### Scenario: A layout of a repository none named

- **WHEN** `GET /agentplot/none/npm/x` is asked, and the host's file names no `agentplot/none`
- **THEN** the answer is absent as its status would be, says that the timber there can be another home's and that `timber status` tells, and nothing is rendered

### Requirement: A repository's page and its JSON are its whole status answer

The process SHALL answer `GET /<owner>/<name>/status.json` with the
status answer the core gives in the named checkout, as `timber
status --json` prints it there, and `GET /<owner>/<name>/status` with a
page rendering that answer whole, as "A repository's page shows its
channels and its record" and "A repository's page shows its
installations" say (57, 132). A path the process does not answer SHALL
be 404, and a method other than `GET` 405.

#### Scenario: The page and the JSON agree

- **WHEN** the page and the JSON of one named repository are asked
- **THEN** the JSON is the status answer in that checkout, and the page names every channel, version and promotion the JSON names, and every installation with its state

#### Scenario: A promotion after the page was read

- **WHEN** a channel is promoted after the page was asked, and the page is asked again
- **THEN** the second page shows the new version, with no restart and no timer between

#### Scenario: The changelog beside the channel

- **WHEN** a channel was promoted to two versions and the repository's page is asked
- **THEN** beneath each promotion the page shows who asked and the notes of the version it moved to, escaped, the same text the JSON carries; and a version whose notes are unreadable shows the unreadable answer with the source's words in their place

#### Scenario: The notes of what this host published

- **WHEN** this host published a version and the repository's page is asked
- **THEN** the page shows that version's notes beneath its row in the record, the same text the JSON carries

#### Scenario: The notes between beside an installation that is behind

- **WHEN** an installation runs 0.2.0 and its channel is at 0.4.0, and the repository's page is asked
- **THEN** beneath the installation the page shows 0.3.0 and 0.4.0 with their notes, escaped, the same text the JSON carries, and the page holds no script

### Requirement: A repository's page shows its installations

A repository's page SHALL show the installations' four counts and every
installation with its state, what it should run, what it runs and when
it converged, what it waits on, and beside one that is behind the notes
of every version between beneath it (98, 132, 134).

#### Scenario: Every installation on the page

- **WHEN** a repository's status answers one installation running what it should and one waiting on a person, and its page is asked
- **THEN** the page shows the four counts, and each installation with its state, what it should run, what it runs and when it converged, and what the waiting one waits on

### Requirement: A page holds no script and shows each string as text

Each page that the serving process renders SHALL be one HTML document with its
styles inline and no script. It SHALL hold the answer in its HTML, each string
of it with every character that HTML gives a meaning escaped.

#### Scenario: Notes that hold markup

- **WHEN** a version's notes hold `<script>alert(1)</script>`, and the repository's page is asked
- **THEN** the page shows those words as text and holds no `<script`, as `an_installation_behind_shows_the_notes_between_escaped_and_its_json_is_status` holds

#### Scenario: A source's words that hold markup

- **WHEN** the drive store is unreadable with words that hold `<script>alert(1)</script>`
- **THEN** the page shows those words as text, as `the_page_names_every_channel_version_and_promotion_and_escapes_the_words` holds

#### Scenario: Any text

- **WHEN** any text is escaped for a page
- **THEN** it holds none of `<`, `>`, `"` and `'`, and reads back as the text, as `every_character_html_gives_a_meaning_is_escaped` holds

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
the number of the socket's protocol, 15 or later, the version of timber
that runs, empty where its installer wrote none, and whether a service
manager started it. The form of these four, of the ask to take over and
of the line that says that the process ends SHALL stay in each later
protocol, so a timber of any later protocol reads them.

#### Scenario: A service manager's process

- **WHEN** a client connects to a process of 0.51.0 started with `--managed`
- **THEN** the first line names `timber`, the number of its protocol, `0.51.0`, and that a service manager started it

#### Scenario: A build with no version

- **WHEN** a client connects to a process whose binary has no `timber.version` beside it, started without `--managed`
- **THEN** the first line names the number of its protocol and an empty version, and that no service manager started it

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

- **WHEN** the process holds the lock and its address cannot be bound, for another reason than that it is taken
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

### Requirement: An envelope crosses the socket as its bytes

The serving process and its client SHALL give each other an envelope as
the base64 of its own bytes, under a protocol number of its own, so the
envelope that the store holds is the one that the command signed or read.

#### Scenario: An envelope with another tool's spacing

- **WHEN** a client asks the process to record a move whose envelope's JSON has spaces and a member that timber does not know
- **THEN** the store holds those bytes, at their digest

### Requirement: The process names a drive's registry

Asked on `drive-store.sock` for a drive's registry, the process SHALL
answer the registry that the cloud names with the sync token of that
drive's store, its `name`, its `path` and whether it is `hosted`, or none
where the cloud names none. Where the store has no sync or the cloud gives
no token, it SHALL answer unreadable in the sync's words.

#### Scenario: A drive with a registry

- **WHEN** a client asks for the registry of `d1`, and the cloud's sync token names `registry.timber.dev/acme`, `shop` and `hosted`
- **THEN** the process answers those three

#### Scenario: A drive with no sync

- **WHEN** a client asks for the registry of a drive that no `host.toml` names
- **THEN** the process answers unreadable, naming the drive's store

### Requirement: The process gives a registry statement to its asker alone

Asked for a registry statement for a drive and an origin, the process SHALL
answer the statement that weir signs with the key of the host that the
drive's `host.toml` attaches, for that origin and that moment. It SHALL
write the statement to the asker alone, keep none, and hold none in a file
of its state folder or in any debug text.
An ask SHALL wait on no store's lock
(`a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach`).

#### Scenario: A statement for an origin

- **WHEN** a client asks for a statement for `d1` and `https://app.timber.dev`, and then once more
- **THEN** each answer is a statement of its own that the host's key verifies for that origin, and no file in the process's state folder holds either

#### Scenario: A store that is busy

- **WHEN** another ask holds the lock of `d1`'s store, and a client asks for a statement for `d1`
- **THEN** the statement is answered while the lock is held

#### Scenario: A drive with no account

- **WHEN** a client asks for a statement for a drive that no `host.toml` names
- **THEN** the process answers unreadable naming the drive, and reads no key

#### Scenario: A host.toml that does not read

- **WHEN** a client asks for a statement for `d1`, and the one `host.toml` is no attachment
- **THEN** the process answers unreadable naming that file, and reads no key

### Requirement: The process signs a statement for its own cloud alone

The process SHALL sign a registry statement for one origin: that of the
cloud it serves, `TIMBER_CLOUD`'s as the process starts, else
`https://app.timber.dev`. Asked for any other origin, or for text that is
none, it SHALL read no key, and SHALL answer unreadable naming its own,
saying that another cloud is served by a `timber serve` that a person
starts with `TIMBER_CLOUD`.

#### Scenario: Another origin

- **WHEN** a client asks for a statement for `d1` and `https://tokens.example`, `http://app.timber.dev` or `https://app.timber.dev:8443`
- **THEN** the process answers unreadable naming `https://app.timber.dev` and `timber serve` with `TIMBER_CLOUD`, and the host's key is not read

#### Scenario: A process started for another cloud

- **WHEN** a person starts `timber serve` with `TIMBER_CLOUD` set to `https://timber.example`, and a client asks for a statement for `d1` and that origin, and then for `https://app.timber.dev`
- **THEN** the first answer is a statement that the host's key verifies for `https://timber.example`, and the second is unreadable naming `https://timber.example`

### Requirement: A process that a command starts takes no cloud

A command that starts the serving process SHALL start it without
`TIMBER_CLOUD`, whatever the command's own holds, since the process serves
every later command of the host.

#### Scenario: A command with another cloud

- **WHEN** a command whose `TIMBER_CLOUD` is `https://timber.example` finds no serving process and starts one
- **THEN** the process it starts has no `TIMBER_CLOUD`, and signs for `https://app.timber.dev` alone

### Requirement: The process answers its own user alone

timber's state folder SHALL have the mode 0700 and `drive-store.sock` the
mode 0600 whatever the umask of the process, a folder that others could
reach among them. The process SHALL read the user of each asker from the
system, and SHALL close the connection with no line written where it is
not the process's own user, or where the system gives none.

#### Scenario: An open umask

- **WHEN** the process starts with the umask 000 over a state folder of the mode 0755
- **THEN** the folder has the mode 0700, and the socket 0600

#### Scenario: Another user

- **WHEN** a process of another user connects to the socket
- **THEN** the connection is closed, it gets neither the `hello` nor an answer, and an ask that it wrote is not taken

### Requirement: A command speaks to its own user's process alone

A command that connects to `drive-store.sock` SHALL read from the system
the user of the process at the other end. Where that is not the command's
own user, or the system gives none, it SHALL write nothing to the process,
and SHALL answer unreadable, naming the socket and the two users that it
knows. A process that closed the connection after its `hello` is judged by
its user too, on macOS as on Linux, and what it said is read.

#### Scenario: Another user's process

- **WHEN** a process of another user listens on the socket, and a command of this user asks for a store
- **THEN** the command answers unreadable naming the socket and both users, and the process hears no line

#### Scenario: A process that closed after its hello

- **WHEN** a process of the command's own user that speaks another protocol writes its `hello` and closes the connection before the command reads its user
- **THEN** the command answers unreadable naming both protocols
