# command-line Specification

## Purpose
The command line as timber's first surface: `timber publish`,
`timber verify` and `timber status` each call the one core and
render its answer, as text for a person or as the answer itself for a
program.

## Requirements

### Requirement: Each command calls the one core and renders its answer

`timber publish`, `timber verify`, `timber status`, `timber
sync`, `timber push`, `timber rebuild`, `timber promote`,
`timber policy` and `timber init` SHALL each turn their arguments into
one question to the core and render the core's answer; no command SHALL
read a seam, a file of the record or the history itself, or compute a
version, a digest, a signer or a channel of its own (56, core.31).

#### Scenario: The same answer through the command line

- **WHEN** a version is published over the fakes through the command line with `--json`, and the same question is put to the core directly over an identical binding
- **THEN** the printed JSON is the core's answer, value for value

### Requirement: Every answer is readable by a program on request

Each command SHALL print, with `--json`, its answer as one JSON document:
for an answer, `answer` `"ok"` and `value`, with the digests, versions and
claims in the statement's words (57); otherwise `error`, one object whose
`kind` is `absent`, `refused` or `unreadable`, and no `answer`
(`every-tool-prints-an-error-in-one-json-form`). A part, a row or an entry
that is answered on its own SHALL take the same two forms.

#### Scenario: A refusal as JSON

- **WHEN** a publish of a revision not landed is asked with `--json`
- **THEN** the output is one JSON document whose `error` has the `kind` `refused` and names the branch, the revision and the landing as the source, and it holds no `answer`

#### Scenario: One part that cannot be read

- **WHEN** `timber status --json` answers, and the chain of `beta` is unreadable with the words `connection reset`
- **THEN** the document's `answer` is `ok`, the `at` of `beta` holds an `error` of the `kind` `unreadable` with those words, and every other channel's `at` holds `answer` `ok`

### Requirement: Absent, refused and unreadable are three exits

Each command SHALL exit 0 on an answer, 1 on a refusal, 3 on an
unreadable answer and 4 on an absence, and 2 on arguments it cannot
read, but that `timber apply` exits 5 in a CI job whose run has no
recorded end (`apply-runs`); a refusal or an unreadable answer SHALL print the source's own
words verbatim beside timber's (58, 59, core.19).

#### Scenario: Three answers, three exit codes

- **WHEN** a publish is asked of a revision not landed, a verify of a version never published, and a verify while the fake store's claims-of is unreadable with the words `connection refused`
- **THEN** they exit 1, 4 and 3 in turn, and the third prints `connection refused` verbatim

### Requirement: A name from outside is printed on one line

A command SHALL print each name that it reads from a ref, a tag or a record,
such as a record's path, a check or a build, with each control character
escaped, a line's end among them, with no `##`, and with no `::` at its
beginning, so no part of a name begins a line or is a command of a CI job. So
SHALL each line that names a record that could not be read be printed, the
parser's words among it. A document that `--json` prints SHALL hold each name
as JSON writes it.

#### Scenario: A record's path that holds a line's end

- **WHEN** a file that is no record is at a path that holds a line's end and then `::warning::`
- **THEN** the command names it on one line, with the line's end as `\n`, and no line that it prints begins with `::`

#### Scenario: A name that begins as a command

- **WHEN** a build whose name is `::warning::c`, or that name after spaces, begins a line of an answer
- **THEN** the line's first `::` is printed with its second character escaped, and the rest of the name as it is

### Requirement: A name from outside turns no line

A command SHALL print each of the twelve marks that set a text's
direction, and U+2028 and U+2029, in a name from outside as its escape.

#### Scenario: A name that holds a direction mark

- **WHEN** a name that holds U+202E is printed on a line of an answer
- **THEN** the line holds `\u{202e}` in its place, and the rest of the name as it is

### Requirement: Publish and verify take what the statement gives them

`timber publish [revision]` SHALL take the revision, by default the newest
merged commit of the branch, `--branch` (by default `main`) and
`--component` (by default every component the landing touched); `timber verify <version>` SHALL take the version,
`--component` (needed only where more than one is declared), `--branch`
and `--policy <audience>` (by default acceptance). No command SHALL take
a version to publish (21, core.13).

#### Scenario: No version given to a publish

- **WHEN** `timber publish` is given a `--version` argument
- **THEN** it exits 2 naming the argument it cannot read, and the core is not asked

#### Scenario: A revision given

- **WHEN** `timber publish 4f2c9e1` runs, and the policy names no build for a publish
- **THEN** that revision is published, no channel is moved, and the answer has the form that it had

### Requirement: Status needs no seam

`timber status` SHALL answer in any checkout of a repository, bound to
the landing, the policy and the drive store alone, by the host's bindings
file or, where the host has none, as 118 binds a host with no file, and
SHALL ask no store, signer or target (60). It SHALL take `--branch` (by
default `main`) for the channels, `--component` to narrow both parts,
`--revision` to narrow the record's part, `--drive`, and `--json`.

#### Scenario: Status from the installed binary

- **WHEN** the built binary runs `timber status --json` in a repository whose drive's store holds one publish of it, and whose head its landing has not landed
- **THEN** it prints that publish's component, version, revision and index's digest in the record's part, the landing's refusal of the head in the channels' part and the installations' part alike, and exits 0

#### Scenario: A broken bindings file

- **WHEN** the built binary runs `timber status --json` on a host whose bindings file is not well formed
- **THEN** the channels' part is unreadable naming the file with the parser's words, the record's part answers, and the exit is 0

#### Scenario: Status in no repository

- **WHEN** the built binary runs `timber status` in a directory that is no git repository
- **THEN** it exits 3 naming the directory

### Requirement: A host with no bindings file is bound to the defaults

A host with no bindings file SHALL be bound as 118 binds it, to the
given store, landing and its remote, and signer, and the drive store of the
drive's store (host-bindings), for `publish`, `verify`, `sync`, `push`,
`rebuild`, `promote`, `follow` and `status` alike. Where the file is
there, each command SHALL be bound to the seams it names and the given
ones for the tables it leaves out, and render a broken file's
unreadable answer in its own form, as text or with `--json` (58, 59).

#### Scenario: Publish with nothing bound

- **WHEN** the built binary runs `timber publish HEAD` in a repository on a host with no bindings file, whose branch has not landed `HEAD`
- **THEN** it exits 1 refusing `HEAD` as not landed, no tag, layout, key or bindings file is written, and the drive's store holds the refusal

#### Scenario: Verify with nothing written

- **WHEN** the built binary runs `timber verify 0.1.0 --json` on a host with no bindings file and no given layout yet
- **THEN** it exits 3 unreadable naming the given layout's path, and no directory is made

#### Scenario: Several remotes and no origin

- **WHEN** the built binary runs `timber publish HEAD` on a host with no bindings file, in a checkout whose remotes are `github` and `gitlab`
- **THEN** it exits 3 naming both remotes and `[landing]` in the bindings file, and nothing is written

#### Scenario: A broken file as JSON

- **WHEN** the built binary runs `timber verify 0.1.0 --json` on a host whose bindings file is not well formed
- **THEN** it prints one JSON document saying unreadable, naming the file and carrying the parser's words, and exits 3

#### Scenario: Status with no file

- **WHEN** the built binary runs `timber status --json` on a host with no bindings file, in a repository whose drive's store holds one publish and one promotion of it
- **THEN** it prints that publish and the promoted channel, and exits 0

### Requirement: Sync fills the checkout's cache from a landed revision

`timber sync [revision]` SHALL take the revision whose verdicts name
the entries and whose policy judges the layouts, by default the newest
revision of the branch the checkout descends from, `--branch` (by
default `main`) and `--json`; it SHALL be bound as verify is, by the
host's bindings file or the defaults where it has none, trusting the
host's own signer and the signers the file trusts, never making the
store it is bound to (118).

#### Scenario: A sync with one entry gone
- **WHEN** `timber sync --json` runs over the fakes for a landed revision whose verdicts name two build identities, one of which the store holds no entry for
- **THEN** the printed JSON names one as rendered and the other as absent, and the exit is 0

#### Scenario: A sync on an unbound host

- **WHEN** the built binary runs `timber sync --json` on a host with no bindings file and no given layout yet
- **THEN** it answers unreadable naming the given layout's path, exits 3, and writes no cache, layout or bindings file

#### Scenario: A sync with a version refused
- **WHEN** `timber sync --json` runs over the fakes in a checkout whose lockfile pins one version the policy admits, one it refuses and one the store does not name
- **THEN** the printed JSON is the core's answer value for value, naming the first held, the second refused with its version and the claim found wanting, and the third absent, and the exit is 1

#### Scenario: A sync whose layout cannot be refreshed
- **WHEN** `timber sync` runs over the fakes while the store's resolve is unreadable with the words `connection refused`, in a checkout whose layout was rendered before
- **THEN** it prints what the layout holds and when it was rendered, prints `connection refused` verbatim, and exits 3

### Requirement: Push takes a landed revision

`timber push [revision]` SHALL take the landed revision to push, by
default the local branch's head, `--branch` (by default `main`) and
`--json`, and ask the build what its working tree left. Bound by the
host's bindings file, or the defaults where it has none, it SHALL need
no `[signing]` and make no key. It SHALL answer each build identity as
written, held already, absent, or its write's refusal or unreadable
answer, and exit 0 when every one not written or held is absent (54,
57, 118, 139).

#### Scenario: A push with one archive missing

- **WHEN** `timber push --json` runs over the fakes for a landed revision whose verdicts pass on two build identities, which the fake build scripts the checkout as having left, one of which has no archive on the host
- **THEN** the printed JSON names one as written with its digest and the other as absent, its JSON is the core's answer value for value, and the exit is 0

#### Scenario: A push in a checkout whose run left nothing

- **WHEN** `timber push --json` runs over the fakes for a landed revision whose verdicts pass on two build identities, in a checkout the fake build scripts as having left nothing
- **THEN** the printed JSON names both as absent naming the checkout, the store was asked to put nothing, and the exit is 0

#### Scenario: A push on an unbound host

- **WHEN** the built binary runs `timber push --json` on a host with no bindings file, in a repository whose branch has not landed its head
- **THEN** it answers refused naming the head as not landed, exits 1, and writes no record, key or bindings file

### Requirement: Rebuild takes a landed revision

`timber rebuild [revision]` SHALL take the landed revision whose
policy file declares the components, by default the local branch's
head, `--branch` (by default `main`), `--drive` and `--json`; it SHALL
be bound by the host's bindings file as verify is, never making the
store it names, and SHALL answer each publish and report it rebuilt as
recorded or held, or the refusal its record gave, appending no promotion
(57, 63).

#### Scenario: Rebuild after the record is deleted

- **WHEN** a version is published, the drive's store is deleted, and `timber rebuild --json` runs
- **THEN** it prints the version's publish as recorded, exits 0, and `timber status --json` then prints what it printed before the deletion

### Requirement: Promote takes a version and a channel

`timber promote <version> --to <channel>` SHALL take the version,
bare of its component's prefix, the channel, `--from <version>` where
the asker expects the channel at a version, `--component` (needed only
where more than one is declared), `--branch` (by default `main`),
`--drive` and `--json`, and ask the move; `timber promote --back --to
<channel>` SHALL take no version and ask the move to the version the
channel's head moved from.
#### Scenario: A promotion as JSON

- **WHEN** `timber promote 0.2.0 --to stable --json` runs over the fakes for a version every claim counts for
- **THEN** the printed JSON is the core's answer value for value, holding the statement's payload type and payload, the exit is 0, and the chain holds nothing new

#### Scenario: A stale start

- **WHEN** `timber promote 0.3.0 --to stable --from 0.1.0` runs while `stable` is at 0.2.0
- **THEN** it exits 1 naming 0.2.0 as where `stable` is

#### Scenario: A version and --back together

- **WHEN** `timber promote 0.2.0 --back --to stable` is run
- **THEN** it exits 2 naming the arguments it cannot take together, and the core is not asked

#### Scenario: A promote with no ledger or signing written

- **WHEN** `timber promote --signed` runs with a move a member signed on a host whose file names no `[signing]` and no `[landing]`, in a checkout whose one remote is `origin`
- **THEN** the move is appended to the chain in `timber_local`, no host key is read or made, and nothing is pushed to `origin`

### Requirement: Promote says that the channel held the version before

Where the channel held the version before, by a move that counted, the answer
of `timber promote --back` and of `timber promote <version>` SHALL say so in
one sentence: since when, and that no soak and no check is asked again. Its
JSON SHALL name that move under `held_before`, by its `claim` and `moved_at`.

#### Scenario: Back to a version held before

- **WHEN** `stable` moved to `0.1.0` and then `0.2.0`, and `timber promote --back --to stable` or `timber promote 0.1.0 --to stable` is run
- **THEN** the answer says that `stable` held `0.1.0` before, since the moment of its first move there, and that no soak and no check is asked again

### Requirement: Status names the page

`timber status --page` SHALL answer the address of the checkout's
repository's own page, `http://127.0.0.1:7420/<owner>/<name>/status`, after naming the
repository to the host and finding or starting the host's serving
process; it SHALL answer unreadable where the repository has no remote
that names an owner and a name, or the port answers as something else,
and SHALL exit with its answer's code (57, 114, 132).

#### Scenario: The page's address

- **WHEN** `timber status --page --json` runs in a checkout whose landing's remote is `https://example.com/o/r.git`
- **THEN** it prints the address ending `/o/r/status` and exits 0

### Requirement: Status says that another holds the address

Where the serving process of the home runs and another holds the core's
address, `timber status` SHALL say so once, as a warning and in the
`warnings` of its JSON answer: who holds it, that no package is to be
installed through it, and what to do. Its exit code SHALL be as without
the warning. It SHALL start no process to find out.

#### Scenario: A second home's status

- **WHEN** the process of another home has the address, and `timber status --json` runs in a home whose own process runs
- **THEN** `warnings` holds one text naming the timber of another user or home, and the exit is 0

#### Scenario: The address had

- **WHEN** the home's own process has the address, and `timber status --json` runs
- **THEN** the document has no `warnings` of the address

### Requirement: Serve is a command

`timber serve` SHALL take no argument that moves its address. It SHALL
take `--managed`, which says that the host's service manager started it,
and SHALL run as the host's serving process until it ends as
`serving-process` says, exiting 0 where the host's process already holds
the lock, and 3 naming the address and the system's words where the port
cannot be bound for another reason than that it is taken (114).

#### Scenario: An argument that would move it

- **WHEN** `timber serve --port 8080` is run
- **THEN** it exits 2 naming the argument it cannot read, and binds nothing

#### Scenario: The flag's help

- **WHEN** `timber serve --help` is run
- **THEN** it says that `--managed` is for a service manager that starts timber again each time it ends, and names no service manager and no other product

### Requirement: Policy shows the policy in force

`timber policy` SHALL take `--branch` (by default `main`) and `--json`,
and SHALL print the policy for acceptance, and at the branch's landed
head the policy for a layout and every channel the channels answer
lists, the givens beside the repository's own, each with its component,
its policy, its binding, whether it takes prereleases, the claims its
policy requires, its promoters and who may sign a person's move of it
(C.10, 131, 82).

#### Scenario: The givens beside a line

- **WHEN** `timber policy --json` runs in a repository whose landed head holds a policy file with `[acceptance]` and `[channels.stable]` requiring a rebuild
- **THEN** the printed JSON is the core's answer value for value, listing `beta` auto with releases alone and `stable` manual and bound to `beta` requiring the rebuild, and the exit is 0

#### Scenario: No given held off

- **WHEN** `timber policy` runs at a head whose file writes no channel and declares no component
- **THEN** it shows `beta`, auto, and `stable`, manual and bound to `beta`, and nothing held off, since the shipped givens hold no channel off, and with `--json` the same channels answer, value for value with the core's

#### Scenario: The givens held off, beneath the table

- **WHEN** the policy's channels answer holds two givens held off, `canary`, which would be auto with prereleases and which `[channels.canary]` switches on, and `extended`, which would be manual and bound to `stable` and which `[channels.extended]` switches on
- **THEN** beneath the channels in force it shows `canary`, auto, prereleases too, switched on by `[channels.canary]`, and `extended`, manual, bound to `stable`, switched on by `[channels.extended]`, and with `--json` the same channels answer, held givens and all, value for value with the core's

#### Scenario: A given switched on leaves the held part

- **WHEN** the policy's channels answer lists `canary` among the channels in force and holds `extended` alone off
- **THEN** `canary` is shown among the channels in force and not beneath them, and `extended` alone is shown held off

#### Scenario: alpha and its approvers shown

- **WHEN** `timber policy` runs at a head whose file holds `[channels.alpha]` naming `prereleases = true`, and `[channels.stable]` naming `approvers = ["@release"]`
- **THEN** it shows `alpha` auto with prereleases, and `stable` manual, signed for a person by a member of `@release`, saying timber reads no team's members, so no one counts, and with `--json` `stable`'s approvers name `@release`

#### Scenario: A channel that names no approvers shown

- **WHEN** `timber policy` runs at a head whose file lets `main` and `desk` claim a promotion and names no `approvers`
- **THEN** it shows `beta` and `stable` each promoted by `main` and `desk`, and signed for a person by any member that may claim a promotion, and names no gate

#### Scenario: No layout policy

- **WHEN** `timber policy` runs at a head whose file holds no `[layout]`
- **THEN** the layout is shown absent naming the audience, the channels are shown, and the exit is 0

#### Scenario: A head not landed

- **WHEN** the landing answers that the branch has not landed its head
- **THEN** it exits 1 naming the branch and the revision, and the policy is not asked

### Requirement: Policy shows which artifacts a claim is asked of

`timber policy` SHALL show, beside each required claim the policy asks
of built artifacts alone, that it is asked of built artifacts alone, and
nothing beside a claim asked of every artifact, as the policy's answer
carries it (82, 134, core.31); `--json` SHALL print it as the core's
answer value for value.

#### Scenario: A verdict asked of built artifacts

- **WHEN** `timber policy` runs at a head whose `[acceptance]` requires provenance from `laptop` and a verdict of `cli:test` from `box`
- **THEN** it shows `provenance by laptop` as written and `verdict of cli:test by box` marked asked of built artifacts alone, and the exit is 0

### Requirement: Sync makes a served layout reachable

After the layouts are rendered, `timber sync` SHALL answer, for each
layout whose projection serves it, the address its clients read it at,
and, where there is one, SHALL name the checkout's repository to the
host and find the host's serving process at the core's address or start
it where none answers, as `timber status --page` does, and answer that
it serves or why it cannot (114, 132). A layout whose projection serves
none SHALL name no address and start nothing.

#### Scenario: A sync of an npm layout
- **WHEN** `timber sync --json` runs in a checkout of `agentplot/consumer` whose npm projection rendered a layout, with no process answering at the address
- **THEN** the answer names the layout's address `http://127.0.0.1:7420/agentplot/consumer/npm/`, the host's file names the checkout for `agentplot/consumer`, one process was started, and a second sync starts none

#### Scenario: A sync with no served layout
- **WHEN** `timber sync` runs in a checkout whose only rendered layouts are of projections that serve none
- **THEN** the answer names no address, the host's file is unchanged, and no process is started

#### Scenario: A remote that names no owner
- **WHEN** `timber sync` renders an npm layout in a checkout whose landing remote is `/srv/consumer.git`
- **THEN** the layout is rendered, the answer is unreadable naming the remote and its address in place of the address, and the exit is 3

### Requirement: Push takes what the checkout left with --left

`timber push --left` SHALL push what the checkout it runs in left,
taking no revision and no `--branch`, and `--json`; it SHALL ask no
landing, SHALL answer each build identity as `timber push` does, and
SHALL exit 0 when the only build identities not written or held are
absent (54, 57, 139). A revision or `--branch` given beside `--left`
SHALL exit 2 naming the argument, with the core not asked.

#### Scenario: A check job's push

- **WHEN** `timber push --left --json` runs over the fakes in a checkout the fake build scripts as having left two passing build identities
- **THEN** the printed JSON names the checkout and both build identities as written with their digests, its JSON is the core's answer value for value, the landing was asked nothing, and the exit is 0

#### Scenario: A revision beside --left

- **WHEN** `timber push --left HEAD` runs
- **THEN** it exits 2 naming the revision it cannot take with `--left`, and the core is not asked

### Requirement: Push takes the folder of a run's files

`timber push <folder>` SHALL take an argument that is an absolute path as
a folder, never a revision, and `--json`; it SHALL ask no landing, and
SHALL exit 0 only when every file of the folder is held, the signed result
among them. The first file not held SHALL give the exit code of its
answer. Without `--json`, why it is not held SHALL be printed on standard
error, which the merge queue gives as the run's outcome
(`a-run-ends-with-the-push-of-its-cache-entries@62a8b66bb680`).

#### Scenario: One file of two refused

- **WHEN** `timber push /srv/run/files` runs over two archives and a signed result, and the store refuses the second archive
- **THEN** standard error names that archive with the store's words, the exit is 1 and no result is written, and a second run writes the archive and the result and exits 0

#### Scenario: An empty folder

- **WHEN** the folder holds no file
- **THEN** the command says so, writes nothing and exits 0

### Requirement: Publish fills the checkout it runs in

`timber publish` SHALL render the cache entries it reads from the
store into the working tree of the checkout it runs in, and SHALL answer
absent naming the working tree where the checkout has none, before
anything is read of the store or asked of the landing (135).

#### Scenario: A bare repository

- **WHEN** `timber publish` runs in a repository with no working tree, for a landing with verdicts
- **THEN** it answers absent naming the working tree it would render into, and the store and the landing are asked nothing

### Requirement: Apply binds the repository's targets

`timber apply` SHALL be bound with the store opened and never made and
every target profile built, the repository's installations picking among
them (92), and SHALL keep no credential (rule core.21).

#### Scenario: The cache target bound

- **WHEN** `timber apply` runs in a repository whose installation names `target.nix_cache`
- **THEN** the Nix cache target is reached, with no credential read, since it names none, and none written by timber

### Requirement: Apply's exit is the worst of its parts

The exit code SHALL be the worst of the apply's answer and the
report's (58).

#### Scenario: A report the target answers unread

- **WHEN** the update converges but the target's report is unread
- **THEN** the answer carries the unread report in place of the claim, no channel is moved, and the exit is the unreadable exit

### Requirement: The binary names its installed version, its tree and its build

`timber --version` and `timber -V` SHALL print one line, `timber
<version>, tree <tree>, built by <build>`: the installed version, the
tree id of the files that it was built from, by the crate
`weir-git-tree`, and the compiler and target that made it
(`a-rule-two-tools-apply-has-one-owner`). With no installed version, the
line SHALL be `timber tree <tree>, built by <build>`.

#### Scenario: The built binary names itself

- **WHEN** the built binary runs `timber --version` with no `timber.version` beside it
- **THEN** it prints `timber tree <the tree id of its files>, built by <compiler> for <target>` on one line, names no version, and exits 0

### Requirement: The installed version is read beside the executable

timber's installed version SHALL be the one line of the file
`timber.version` in the folder of its executable, once every link to it
is followed. A file that is missing, or that holds anything else, gives
none (`a-tool-reads-its-version-from-the-package-that-installed-it`).

#### Scenario: An installed timber

- **WHEN** `timber.version` beside the executable holds `0.31.0-bolt.a-name.2`, and the program is run through a link from another folder
- **THEN** its line begins `timber 0.31.0-bolt.a-name.2, tree `

#### Scenario: A file that gives no version

- **WHEN** `timber.version` holds `v0.31.0`, or nothing
- **THEN** the line begins `timber tree `

### Requirement: The binary's bytes name no commit and no version

timber's binary SHALL hold no commit's id and no version. Two commits of
the same files SHALL give one compiler and one target the same binary,
byte for byte, so the binary that the checks made is used again
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: A commit that changes no file

- **WHEN** the binary is built, a commit that changes no file follows, and the binary is built again
- **THEN** the two binaries are the same, byte for byte

### Requirement: Status answers each part on its own, and exits 0 whenever it answers

A binding status cannot make SHALL be the channels' answer, in its own
form, and the record's part SHALL still answer. Status SHALL exit 0
whenever it answers, each part carrying its own answer, and exit with
the code of its answer only where it cannot read the repository at all.

#### Scenario: A bindings file that cannot be read

- **WHEN** `timber status --json` runs on a host whose bindings file names a table that the file does not bind, in a repository whose host record holds one entry
- **THEN** the channels' part is that binding's answer, the record's part names the entry, and the exit is 0

### Requirement: A default that cannot be made binds nothing

The installed binary SHALL answer absent or unreadable for the binding
only where a default cannot be made: absent naming `XDG_CONFIG_HOME`
and `HOME` where neither is set, and unreadable naming the repository's
remotes and `[landing]` in the bindings file where the checkout has
several and none is `origin`; it SHALL then offer, read or write
nothing (118).

#### Scenario: Neither home set

- **WHEN** the built binary runs `timber publish HEAD` with neither `XDG_CONFIG_HOME` nor `HOME` set
- **THEN** it answers absent naming both, and offers, reads and writes nothing

### Requirement: Sync's answer and its exit

Sync SHALL answer, as one answer of the core, each build identity as
rendered, absent, or the refusal or unreadable answer its render gave,
and each layout as refreshed, naming every pin held, refused with its
claim found wanting, or absent, or as what it still holds and when it
was rendered beside what could not be read. It SHALL exit 0 when the
only entries and pins not rendered or held are absent, and otherwise
with the worst code among them (51, 54, 57, 99).

#### Scenario: A sync whose misses are all absent

- **WHEN** `timber sync` runs over the fakes for a revision whose verdicts name one build identity the store holds no entry for, in a checkout whose lockfile pins one version the store names nothing of
- **THEN** it answers the entry and the pin absent, and exits 0

### Requirement: Promote is bound by the host's bindings and signs nothing but its store's head

`timber promote` SHALL be bound by the host's bindings file or the
givens: the landing, the policy, the store opened and never made, the
drive store of the drive's store, the host's signer to sign its store's
head alone, and every other signer profile verify-only. It SHALL sign no
claim, and SHALL make no host key (118, `only-the-gate-accepts-or-promotes`).

#### Scenario: A promote with a ledger and a signer written

- **WHEN** `timber promote --signed` runs with a move a member signed on a host whose file names a `[signing]` signer
- **THEN** the move is appended to the chain in the drive's store, that signer signs no claim, and the store it is bound to is not made

### Requirement: Promote prints the move

`timber promote --signed` SHALL print the channel, the version and
index moved to and from, the promotion claim's digest and its
predecessor's, the member who signed it, and how the store followed,
with the store's own answer beside where it was not written (33, 57).

#### Scenario: A move the store did not follow

- **WHEN** `timber promote --signed` records a move of `stable` from 0.1.0 to 0.2.0 over the fakes, and the store's attach is unreadable
- **THEN** it prints `stable`, 0.2.0 and 0.1.0 with their indexes, the claim's digest and its predecessor's, the member, and the store's unreadable answer beside

#### Scenario: An earlier version's store that took no claim

- **WHEN** the store of 0.2.0 followed that move, and the store of 0.1.0, another one, refused the claim of the move before it
- **THEN** it prints that the store followed, and beneath it that the store of an earlier version took no copy of its move, with that store's refusal

### Requirement: Policy shows the givens held off beneath the table

Beneath the table of channels, `timber policy` SHALL print each given
held off, with how it would move and the line that would switch it on,
as the same channels answer carries them apart from the channels in
force, so a reader sees what one line would give them (C.10 as amended
at boomdrivedev/blueprints b1267d7, 131 as amended at 1ae1cc5).

#### Scenario: One component's givens held off

- **WHEN** `timber policy` runs at a head whose file declares `lib` and `web` and holds `[channels.lib.alpha]`
- **THEN** beneath the table it shows `alpha` of `web`, switched on by `[channels.web.alpha]`, and `lts` of each with its component's line

### Requirement: Each part of policy's answer is its own

Each part of `timber policy`'s answer SHALL carry its own answer, so an
absent layout, a channel whose policy cannot be read, or an unreadable
channels answer leaves the rest shown, the last shown once in place of
the channels and the givens held off (58).

#### Scenario: An unreadable channels answer

- **WHEN** `timber policy` runs at a head whose channels answer is unreadable
- **THEN** that answer is shown once in place of the channels and the givens held off, and the policy for acceptance and for a layout is shown

### Requirement: Policy is bound as status is, writes nothing, and exits 0 when it answers

`timber policy` SHALL be bound as status is, asking the landing, the
policy and the drive store's signed policies. It SHALL also bind each signer
profile to verify alone, which opens no connection for a member's
listing. Without `--signed` it SHALL write nothing (60, core.32). It SHALL
exit 0 whenever an answer is made, and with the answer's own code where
the branch's head cannot be resolved or has not landed.

#### Scenario: Policy asks nothing else

- **WHEN** `timber policy` runs on a host whose bindings file names a store and a signer
- **THEN** it asks the store nothing, signs nothing, writes nothing, and exits 0

#### Scenario: A store that cannot be reached

- **WHEN** `timber policy` runs while the drive store answers the signed policies as last read
- **THEN** it shows each channel's counted approvers as read, saying when the signed policies were last read, and exits 0

### Requirement: A remote that names no owner and name is answered beside the layouts

Where the checkout's landing remote names no owner and name, `timber
sync` SHALL answer unreadable naming the remote and its address beside
the layouts, and name and start nothing. The exit SHALL count that
answer as it counts a layout's (57).

#### Scenario: Nothing named or started

- **WHEN** `timber sync` renders an npm layout in a checkout whose landing remote is `/srv/consumer.git`, and no process answers at the core's address
- **THEN** the host's file is unchanged, and no process is started

### Requirement: Prune takes a landed revision and removes what has passed its time

`timber prune [revision] [--branch <name>] [--json]` SHALL ask the core
to prune at the revision, by default the local branch's head, with the
host's clock as the moment. Its text SHALL name the keeping time, each
branch's newest landing and each entry's answer, `--json` SHALL print
the answer as one document, and its exit SHALL be the worst of the
entries' answers (145, 57).

#### Scenario: The text of a prune

- **WHEN** prune removes one entry and keeps another
- **THEN** the text names the keeping time, the removed entry with its push moment, and the kept entry with the moment its time passes, and the exit is 0

#### Scenario: An entry that cannot be read

- **WHEN** one entry is answered unreadable and the rest are removed
- **THEN** the exit is unreadable's, and the JSON answer carries each entry's answer

#### Scenario: An entry a newest landing names

- **WHEN** prune keeps an entry that the newest landing of `bolt/x` names
- **THEN** the text names `bolt/x` at its newest revision, and the entry kept, named by `bolt/x`, and the exit is 0

### Requirement: Policy shows how long cache entries are kept

`timber policy` SHALL show the keeping time in force beneath what
acceptance and a layout require, and whether it is given or written,
and its JSON SHALL carry it as `cache` (145, C.10).

#### Scenario: The given time shown

- **WHEN** the policy file writes no `[cache]` table and `timber policy` runs
- **THEN** the text says cache entries are kept thirty days from their push, given

### Requirement: Verify names a listing that no bound signer profile reads

`timber verify` SHALL answer unreadable, naming the signer and its
listing, where an entry it counts a claim through lists a signer whose
verifier no signer profile the host binds reads, and SHALL exit 3
(58, `a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A signer listed by a key named hello

- **WHEN** the built binary runs `timber verify 0.1.0 --json` on a host binding the host key and the key service, where the policy file at the branch's landed head, which is the version's revision, lists `[signers.x]` with `key = "hello"` among the signers its acceptance requires
- **THEN** it prints an unreadable answer naming `x` and `hello`, and exits 3

### Requirement: Each command that records or reads takes its drive

`publish`, `promote`, `follow`, `apply`, `rebuild` and `status` SHALL
each take their drive from `--drive`, else `TIMBER_DRIVE`, else as
`drive-store` says of a command that names none, and each other command
that the drive store binds SHALL take its drive so from `TIMBER_DRIVE` on.
Each of the six SHALL answer which drive
it read or recorded in where its binding was made: last in its text, and
with `--json` as a member `drive` of its document.

#### Scenario: A drive from the environment

- **WHEN** `TIMBER_DRIVE=d1 timber status --json` runs
- **THEN** its answer's `drive` is `d1`, read from the store `timber_d1`

#### Scenario: A drive named on the command line

- **WHEN** `timber status --drive d1 --json` runs with `TIMBER_DRIVE` naming another drive
- **THEN** its answer's `drive` is `d1`, and its member `store` is `timber_d1`

#### Scenario: Follow records in the drive it names

- **WHEN** `timber follow 0.2.0 --drive d1 --json` runs with `TIMBER_DRIVE` naming another drive, and moves `beta`
- **THEN** `beta`'s promotion is appended to the chain in the store `timber_d1`, and its answer's `drive` is `d1`

### Requirement: Follow takes a version, or none for the reports

`timber follow <version>` SHALL take the version, bare of its
component's prefix, `--component` (needed only where more than one is
declared), `--branch` (by default `main`), `--drive` and `--json`, and
ask the core for the policy's move on that version's publish. With no
version it SHALL ask for the policy's move on the reports and the
requirements, `--component` narrowing it to one component's channels.
It SHALL take no channel, and compute no channel, signer or version
(56, core.31).

#### Scenario: A move on a publish as JSON

- **WHEN** `timber follow 0.2.0 --json` runs over the fakes after 0.2.0 is published, `beta` following each publish and the host's signer among its promoters
- **THEN** the printed JSON is the core's answer value for value, naming `beta` moved to 0.2.0's index and the promotion claim's digest, and the exit is 0

#### Scenario: A move on reports as JSON

- **WHEN** `timber follow --json` runs over the fakes, `second` coming after `first` and `first`'s newest report naming 0.4.0's index
- **THEN** the printed JSON is the core's answer value for value, naming `second` moved to 0.4.0's index, and the exit is 0

#### Scenario: A channel named to follow

- **WHEN** `timber follow 0.2.0 --to beta` is run
- **THEN** it exits 2 naming the argument it cannot read, and the core is not asked

#### Scenario: A move on requirements as JSON

- **WHEN** `timber follow --json` runs over the fakes, `stable` auto, bound to `beta` and requiring a soak of `staging` for `48h` that holds for `1.4.1`
- **THEN** the printed JSON is the core's answer value for value, naming `stable` moved to 1.4.1's index, and the exit is 0

### Requirement: Follow exits 0 where every channel moved, was there or was held

`timber follow` SHALL exit 0 where every channel its answer names moved,
was there already, was held or waits, and otherwise with the worst of
the channels' answers, a refusal 1, unreadable 3 and absent 4, as
promote and apply exit (58). An answer made before any channel, as for
a version whose name resolves to nothing, SHALL exit with its own code.

#### Scenario: Every channel there already

- **WHEN** `timber follow 0.2.0` runs a second time
- **THEN** each channel's line says it is there already, nothing is appended, and the exit is 0

#### Scenario: A channel held

- **WHEN** `timber follow` holds `eu`, whose installations disagree, and answers no other channel
- **THEN** the exit is 0

#### Scenario: One of two channels refused

- **WHEN** two channels follow each publish, and the host's signer is among the promoters of the first alone
- **THEN** the first moves, the second's line is refused, and the exit is 1

#### Scenario: A version never published

- **WHEN** `timber follow 0.9.0` runs, and the version's name resolves to nothing
- **THEN** it exits 4 naming the name, and no channel is answered

#### Scenario: No channel takes the prerelease

- **WHEN** `timber follow 1.3.0-pre.2` runs, and no channel of the component takes prereleases
- **THEN** it answers no channel, and the exit is 0

#### Scenario: A channel that waits

- **WHEN** `timber follow` answers `stable` waiting on a soak of `staging`, and answers no other channel
- **THEN** the exit is 0

### Requirement: Publish's answer names no gate

`timber publish` SHALL print each component's answer, and with `--json`
the core's publish answer value for value, with no `gate` member and no
`gate:` line, since a publish tells nothing of what it offered and moves
no channel. Its exit SHALL be the worst of the components' answers and
the policy's answer (57, 58,
`publish-offers-only-what-the-verdicts-name-and-moves-nothing`).

#### Scenario: A publish where beta follows each publish

- **WHEN** `timber publish --json` offers 0.2.0 in a repository where `beta` follows each publish
- **THEN** the component's entry holds the publish's answer and no `gate` member, `beta`'s chain in the drive's store holds no new promotion, and the exit is 0

#### Scenario: One of two components refused

- **WHEN** `timber publish` offers `lib` and answers `web` refused
- **THEN** `lib`'s lines and `web`'s refusal are printed with no `gate:` line, and the exit code is that of a refusal

#### Scenario: A policy that cannot be read

- **WHEN** `timber publish` offers `lib` while the policy's installations are unreadable
- **THEN** `lib`'s lines are printed with the policy's unreadable answer, and the exit code is that of an unreadable answer

### Requirement: Apply's answer carries the report and moves no channel

`timber apply`'s answer SHALL carry, beside what the core's apply
answers, the report claim's digest or the answer given in its place, in
the core's one form in the JSON answer (57). It SHALL carry no `after`
member and no `after:` line: apply moves no channel, and a channel an
`after` makes moves only at `timber follow`
(`an-after-channel-moves-only-to-what-every-environment-last-reported`). <!-- boom: allow environment -->

#### Scenario: srv applied with a channel after it

- **WHEN** `timber apply srv --json` converges `srv`, and one channel comes after `srv`
- **THEN** the JSON names the report claim's digest and holds no `after` member, that channel's chain holds no new promotion, and the exit is 0

#### Scenario: The text of an apply

- **WHEN** `timber apply srv` converges `srv`
- **THEN** it prints the report claim's digest, and no `after:` line

### Requirement: Publish prints the policy it handed the drive store

`timber publish` SHALL print, after the root's line and before the
components, one line naming the landed revision and how many
installations and channels its policy declares, or the policy's answer
where it handed the drive store none; and with `--json`, the core's answer as
its member `policy` (57).

#### Scenario: The policy's line

- **WHEN** `timber publish` offers `0.2.0` of a revision whose policy declares two installations and three channels
- **THEN** a line before `0.2.0`'s names the revision, two installations and three channels, and `--json` holds the policy as `policy`, value for value

### Requirement: Publish prints each version's link

`timber publish` SHALL print, beneath each version's line and before its
artifacts, one line naming the version's link by its signer and its
envelope's digest; and with `--json`, the core's answer, each version's
link as its member `link` (19, 57, 144).

#### Scenario: The link's line

- **WHEN** `timber publish` offers `0.2.0`, whose link the host `main` signed
- **THEN** the line beneath `0.2.0`'s names the link, `main` and the link's envelope digest, and `--json` holds the link as `link`, value for value

#### Scenario: The link in the built binary's answer

- **WHEN** the built binary publishes a landed revision with `--json`
- **THEN** the version's `link` names the kind `link`, the host's signer, an envelope digest and the index's digest, and the claims the store holds beside the index include an envelope of that digest

### Requirement: Promote's ask exits 0 and moves nothing

`timber promote` asked for a version or back SHALL exit 0 where it
answers the move to sign, and SHALL print in text the channel, the
versions and indexes it moves to and from, its predecessor and the
policy's revision, and in JSON the core's answer, the statement to sign
among it, value for value (57).

#### Scenario: An ask in text

- **WHEN** `timber promote 0.2.0 --to stable` runs over the fakes for a version every claim counts for, while `stable` is at 0.1.0
- **THEN** it prints `stable`, 0.2.0 and 0.1.0 with their indexes, the head's digest as the predecessor and the policy's revision, the exit is 0, and the chain holds nothing new

### Requirement: Apply converges one installation

`timber apply <installation>` SHALL ask the core's apply for that
installation by the policy that governs it, taking `--branch` as
promote does and `--component <name>` where the repository declares
components, and SHALL render the core's answer and nothing of its own,
with `--json` printing it in its machine-readable form (56, 57, rule
core.31). Absent, refused and unreadable SHALL be three exits (58).

#### Scenario: An installation applied

- **WHEN** `timber apply cache --component swancloud-srv` runs, and the cache installation's channel has its head at `0.4.0` with every claim its policy requires
- **THEN** it prints `cache` of `swancloud-srv`, its channel, `0.4.0` and its index, the target's report and the report claim's digest, and exits 0

#### Scenario: A claim found wanting

- **WHEN** `timber apply prod` runs and the head of the channel `prod` follows lacks a claim its policy requires
- **THEN** it prints the refusal naming that claim, exits as a refusal, and no target was asked to apply

#### Scenario: Apply makes no store

- **WHEN** `timber apply` runs on a host with no bindings file and no given layout
- **THEN** the given layout is not made

### Requirement: Apply prints each preview of a pattern

Where apply is made for each open branch, the command SHALL print each answer,
and ask a person for each, one refused or declined stopping no other. `--json`
SHALL print one document, whose value holds `pattern` and `channels`, each
channel's answer with its `channel` and `branch`, and its `start` and `run` where it
has them. The exit SHALL be the worst.

#### Scenario: Two previews as JSON

- **WHEN** `timber apply preview --json` runs with `alpha/x` and `alpha/y` each at a version
- **THEN** its `channels` hold the answer for `alpha/x` of `bolt/x`, then the one for `alpha/y` of `bolt/y`

### Requirement: Apply asks at a terminal before it puts a version live

Where its stdin and its stdout are a terminal, and it runs in no CI job,
`timber apply` SHALL print what the apply changes, each name and each line of
the policy on one line, and ask before the version is put live. `y` and `yes`
SHALL be a yes. Any other answer, or none, SHALL be a no, which exits as a
refusal.

#### Scenario: The question

- **WHEN** `timber apply live` runs at a terminal, `web.live` runs `0.4.0`, and its channel is at `0.5.0`, built by `studio`
- **THEN** it prints:

```
web.live   v0.4.0 -> v0.5.0
built by   studio, not sealed, 27 December 10:41 PM
timber.toml, 2 lines changed since v0.4.0
  + [signers.studio]
  - policy = "manual"
Put v0.5.0 live? [y/N]
```

#### Scenario: An unchanged policy

- **WHEN** the policy did not change since `0.4.0`
- **THEN** it prints `timber.toml unchanged since v0.4.0`

#### Scenario: A first release

- **WHEN** nothing ran on `web.live` yet
- **THEN** it prints `first release, v0.5.0`, and the whole tables of `web.live` and of its channel

### Requirement: Apply asks nothing with yes or with no terminal

`timber apply --yes` at a terminal SHALL print the lines of the question and
ask nothing. With `--json`, in a job or with no terminal, with `--yes` or
without, `timber apply` SHALL print and ask nothing before its answer.

#### Scenario: No terminal

- **WHEN** `timber apply live` runs with no terminal
- **THEN** it puts the version live and prints its answer alone

#### Scenario: Yes beside the command

- **WHEN** `timber apply live --yes` runs at a terminal
- **THEN** it prints the lines, asks nothing and puts the version live

### Requirement: Follow prints one line for each channel its answer names

`timber follow` SHALL print one line for each channel the core's answer
names, in its order: moved, naming the version and index it moved from
and to and the promotion claim's digest; there already; held, naming
each installation it comes after and what that one last reported;
waiting, naming the version and the requirement it wants; or refused,
absent or unreadable, naming why with the source's words verbatim (57,
58). An answer made before any channel SHALL be printed whole in their
place.

#### Scenario: Two channels follow a release

- **WHEN** `timber follow 1.3.0` runs, and `alpha` and `beta` follow each publish of the component
- **THEN** it prints one line for `alpha` and one for `beta`, each naming the version and index it moved from and to and its claim's digest

#### Scenario: A channel whose installations disagree

- **WHEN** `timber follow` runs, and `eu` comes after `us` and `asia`, which last reported 0.4.0 and 0.3.0
- **THEN** `eu`'s line says it is held, naming `us` at 0.4.0 and `asia` at 0.3.0

#### Scenario: A signer that may not move the channel

- **WHEN** `timber follow 0.2.0` runs on a host whose signer is not among `beta`'s promoters
- **THEN** `beta`'s line is refused naming the host's signer and `beta`'s promoters, and nothing is appended

#### Scenario: stable waits on its soak

- **WHEN** `timber follow` runs, and `stable` waits for `1.4.3` on a soak of `staging` for `48h` that has run `20h`
- **THEN** `stable`'s line says it waits, naming `1.4.3`, the soak of `staging`, `48h` and `20h`

### Requirement: Verify checks an export with what it is given alone

`timber verify --export <folder> --trust <file>` SHALL take the export's
folder, the trusted root's file and `--json`, and no version,
`--component`, `--branch`, `--policy` or `--drive`. It SHALL read no
bindings file and no policy file, ask the core's one check of an export,
and render its answer (142).

#### Scenario: No bindings file

- **WHEN** `timber verify --export <folder> --trust <file>` runs on a host with no bindings file
- **THEN** it answers the export, and does not answer absent naming the bindings file

#### Scenario: A version beside the export

- **WHEN** `timber verify 1.2.0 --export <folder> --trust <file>` is run
- **THEN** it exits 2, naming the argument it cannot take, and the core is not asked

#### Scenario: No trusted root

- **WHEN** `timber verify --export <folder>` is run with no `--trust`
- **THEN** it exits 2, naming `--trust`, and the core is not asked

### Requirement: Verify of an export exits by the worst of its stores

`timber verify --export` SHALL exit 0 where the export holds, 1 where a
check of a store fails or a head is unproved, 3 where a document or the
trusted root cannot be read, and 4 where the folder is absent or holds
no document (58). Its text SHALL name each store and each check that
does not hold, and its JSON SHALL carry the core's answer whole (57).

#### Scenario: A failed head

- **WHEN** one head of one store of an export fails and every other check holds
- **THEN** `timber verify --export` exits 1, and its text names the store and the head's size

#### Scenario: An unreadable document

- **WHEN** one document of an export cannot be read and every other store holds
- **THEN** `timber verify --export` exits 3, naming the document's file

#### Scenario: An export that holds

- **WHEN** every check of every store of an export holds
- **THEN** `timber verify --export` exits 0, and `--json` prints the answer with each store as holding

### Requirement: Policy shows the counted approvers and each change that waits

`timber policy` SHALL show who may sign a person's move of each channel
as its counted approvers: a member of each team it names, saying timber
reads no team's members, or any member that may claim a promotion.
Beneath the table it SHALL show each change that waits: the head's
revision and the policy's digest, and for each channel what it adds,
removes or changes and who may sign it. With `--json`, it SHALL print
the core's answer, the statement to sign among it.

#### Scenario: A change that waits shown

- **WHEN** `timber policy` runs at a head that lets `alice` claim a promotion beside `chuck`, `stable` naming no approvers and its counted approver `chuck`, with no signed policy over it
- **THEN** it shows `stable` signed for a person by any member that may claim a promotion, and beneath the table the head's revision and the policy's digest, `alice` added to `stable` and `chuck` as who may sign it

#### Scenario: The statement in JSON

- **WHEN** `timber policy --json` runs at the same head
- **THEN** the printed JSON is the core's answer value for value, holding the statement of the kind `policy_change` over the head's policy file, and the exit is 0

#### Scenario: Nothing waits

- **WHEN** `timber policy` runs at a head whose approvers of each channel are its counted approvers
- **THEN** it shows no change that waits

### Requirement: Sync names where each public package came from

Sync's answer SHALL name each public package held as fetched from its
upstream on this sync, naming the upstream, or read from the
pull-through cache, beside every other pin's answer, in its text and
its JSON alike (57, 99).

#### Scenario: A public package fetched, then read from the pull-through cache

- **WHEN** `timber sync --json` runs twice over the fakes in a checkout whose lockfile pins one public package, on a host that binds an upstream for its ecosystem
- **THEN** the first answer names the package held and fetched from that upstream, the second names it held and read from the pull-through cache, and both exit 0

### Requirement: Policy words each requirement in its kind's words

`timber policy` SHALL word each claim a channel requires by its kind
and what it names: a verdict of its check, a test of its suite on its
installation, a report of its installation, and a soak as `soak of
<installation> for <soak time>`, each by its signers; and with `--json`
SHALL print each with its suite, installation and soak time as the
core answers them (57, C.10).

#### Scenario: stable's suite and soak

- **WHEN** `timber policy` runs at a head whose `[channels.stable]` requires a test of `e2e` on `staging` by `qa` and a soak of `staging` for `48h` by `deployer`
- **THEN** `stable`'s lines show `test of e2e on staging by qa`, then `soak of staging for 48h by deployer`

#### Scenario: eu's report of us

- **WHEN** `timber policy` runs at a head whose `eu` comes after `us` and names no `soak_time`
- **THEN** `eu`'s lines show `report of us` by the signers that may claim a report

### Requirement: Init actions leaves a workflow as timber writes it

Where the file's bytes are those timber writes, `timber init actions`
SHALL leave it, say it is as timber writes it, and exit 0, with
`--force` or without.

#### Scenario: Run again on the same policy

- **WHEN** `timber init actions` runs twice in a checkout whose policy does not change
- **THEN** the second run leaves the file's bytes as the first wrote them, says it is as timber writes it, and exits 0

### Requirement: Init actions leaves a workflow that differs, unless forced

Where the file differs from what timber writes, `timber init actions`
SHALL leave it, name the first line that differs, what it holds there
and what timber writes there, and exit 1. With `--force` it SHALL write
timber's file in its place and exit 0.

#### Scenario: A workflow kept by hand

- **WHEN** `.github/workflows/timber.yml` holds a workflow that timber did not write
- **THEN** `timber init actions` leaves it, names its first line that differs, says `--force` writes it, and exits 1

#### Scenario: A rewrite after the policy changes

- **WHEN** the file names `branches: [main]`, and the checkout's policy now declares `alpha/*` naming `bolt/*`
- **THEN** `timber init actions` leaves it naming that line and exits 1, and `timber init actions --force` writes the file naming `branches: [main, 'bolt/**']`, says it is written, and exits 0

#### Scenario: A file with a step of its own

- **WHEN** the file is as timber writes it but for one step of the repository's own before timber's action
- **THEN** `timber init actions` leaves it naming that step's first line and exits 1, and `timber init actions --force` writes timber's file, whose job holds no step but timber's action

### Requirement: Init actions is bound to the landing, the policy, the targets and the tools alone

`timber init actions` SHALL be bound to the landing and the policy as
`timber policy` is, to every target profile built as apply binds them, and
to the binding's tools, which it asks what credential the run of a deploy
gives each tool told of it, with no store opened, no signer bound to sign
and no credential read; and SHALL write nothing but the workflow
(`timber-keeps-no-credential`).

#### Scenario: Nothing but the file

- **WHEN** `timber init actions` runs on a host whose bindings file names a store and a signer
- **THEN** it opens no store, signs nothing, reads no credential and asks SecretSpec nothing, and writes only `.github/workflows/timber.yml`

### Requirement: Init actions writes nothing where an answer it needs is missing

Where the checkout's policy, or a target asked the credentials of an
installation applied in CI, answers refused, unreadable or absent,
`timber init actions` SHALL write nothing, print the answer with the
source's own words, and exit as that answer does.

#### Scenario: A target that cannot read its settings

- **WHEN** an installation applied in CI names `target.github_release` with `token = "ghp_abc"` beside its two keys
- **THEN** it exits 3 naming the installation and `token`, its words hold no `ghp_abc`, and nothing is written

#### Scenario: A target profile not bound

- **WHEN** an installation applied in CI names a target profile that no definition and no code profile gives
- **THEN** it exits 4 naming the profile, and nothing is written

#### Scenario: A policy file that cannot be read

- **WHEN** the checkout's `.config/timber.toml` is not well formed, and the one at the branch's landed head is
- **THEN** it exits 3 naming `.config/timber.toml` and the checkout, with the parser's words, and nothing is written

### Requirement: Init actions' answer is readable by a program

With `--json`, `timber init actions` SHALL print one JSON document,
an answer or an `error`: for an answer, the file's path,
whether it was written or left as timber writes it, and each
installation applied in CI with the credentials its store holds; for a
refusal, its words, a file left as it is naming its path and the line it
is left for. For a file left, its `next` and its words SHALL name the
command that writes the file asked for, with the branch as it was asked.

#### Scenario: A written file as JSON

- **WHEN** `timber init actions --json` writes the file for a policy whose installation `cache-darwin` applied in CI names `CACHIX_BOOMDRIVE`
- **THEN** it prints one JSON document whose `answer` is `ok`, with the path `.github/workflows/timber.yml`, that it was written, and `cache-darwin` with `CACHIX_BOOMDRIVE`

#### Scenario: A file left as JSON

- **WHEN** `timber init actions --json` leaves a file that differs at its line 3
- **THEN** it prints one JSON document whose `error` has the `kind` `refused`, the `next` `["timber init actions --force"]`, and `left` with the path, and line 3 with what it holds and what timber writes there, and exits 1

#### Scenario: A file left for another branch

- **WHEN** `timber init actions --branch trunk` leaves a file that differs, with `--json` and without
- **THEN** `next` is `["timber init actions --branch=trunk --force"]`, the text names that command, and running it writes the file that `timber init actions --branch trunk` writes where there is none

#### Scenario: A file left for a branch whose name starts with a dash

- **WHEN** `timber init actions --branch=-x` leaves a file that differs
- **THEN** `next` is `["timber init actions --branch=-x --force"]`, and running it writes the file that `timber init actions --branch=-x` writes where there is none

### Requirement: Publish prints the cache entries it carried

`timber publish`'s text SHALL name, where its store moved, the store
left, the store bound and how many entries it carried and found held
already, with a line for each entry the store left did not hold, and
its `--json` SHALL carry the move as `moved` (57).

#### Scenario: The text of a carry

- **WHEN** a publish carries two entries and one is not held in the store left
- **THEN** the text names both stores, two entries carried, and the build identity the store left did not hold

### Requirement: Init sets up each installation

`timber init` with no subcommand and no key of an owner's SHALL set up each
installation of the policy, and take `--branch` (by default `main`), `--drive` and `--json`.
Its drive SHALL be `--drive`, else `TIMBER_DRIVE`, else as `drive-store`
says of a command that names none. It SHALL
write no file of the checkout, and `timber init actions` SHALL stay a
command of its own
(`timbers-setup-makes-each-installations-github-environment`). <!-- boom: allow environment -->

#### Scenario: Init alone

- **WHEN** `timber init` runs in a checkout whose landed policy declares an installation
- **THEN** it sets up that installation, and the working tree is as it was

#### Scenario: Init actions beside it

- **WHEN** `timber init actions` runs
- **THEN** it writes the workflow, and reaches no place and nothing on GitHub

#### Scenario: A flag of the setup before the subcommand

- **WHEN** `timber init --drive d1 actions` runs
- **THEN** it exits 2, and nothing is written

### Requirement: Init is bound to the landing, the policy, the targets and the tools

`timber init` SHALL be bound as `timber init actions` is, the binding's tools
asked the same, with no store of artifacts opened, no signer bound to sign
and no drive's store opened.

#### Scenario: Nothing of a publish's

- **WHEN** `timber init` runs on a host whose bindings file names a store and a signer
- **THEN** it opens no store, signs nothing and reads no credential's value

### Requirement: Init prints one line for each installation

`timber init` SHALL print for each installation its name, as
`<component>/<installation>`, where its deploy runs, how many of its keys
its place holds, and where its sign-in is. After them it SHALL print each
key and each sign-in still missing, each address that changed with the one
kept before, each refusal or unreadable answer in the source's own words,
and each GitHub environment it removed. <!-- boom: allow environment -->

#### Scenario: Three installations

- **WHEN** `control-plane/staging` has all it needs, `control-plane/production` lacks one of two keys, and `docs/live` runs by a kind
- **THEN** the lines say in turn `2 of 2` and `control-plane-staging`, `1 of 2` and `control-plane-production`, and `1 of 1` and this host's weir store, and `WORKOS_API_KEY for control-plane/production is missing` follows them

#### Scenario: A changed address

- **WHEN** `site/live` kept `vault://a.acme.dev/kv`, and the setup now keeps `vault://b.acme.dev/kv`
- **THEN** a line names `site/live` and both addresses

#### Scenario: No installation

- **WHEN** the policy declares no installation
- **THEN** it says so, and exits 0

### Requirement: Init's exit is the worst of its installations

`timber init` SHALL exit 0 where nothing is missing at its end, 4 where a
part is absent, 1 where a key or a sign-in is missing or a part is refused,
and 3 where a part is unreadable. Where they differ it SHALL exit as the
worst: unreadable over refused over absent.

#### Scenario: A key missing

- **WHEN** every part stands but one key that no one gave
- **THEN** it exits 1

#### Scenario: A refusal and an unreadable place

- **WHEN** one installation is refused, and the place of another cannot be read
- **THEN** it exits 3

### Requirement: Init's answer is readable by a program

With `--json`, `timber init` SHALL ask nothing and print one JSON document:
the branch, the revision, the drive, each installation with where it runs,
its place's address, its missing keys, where its sign-in goes and which are
missing, or the answer that was not one, and each GitHub environment <!-- boom: allow environment -->
removed. It SHALL hold no value of a key or a sign-in.

#### Scenario: A key missing as JSON

- **WHEN** `timber init --json` runs in a terminal, and `control-plane/production` lacks `WORKOS_API_KEY`
- **THEN** it asks nothing, prints one JSON document whose installation `control-plane/production` names `WORKOS_API_KEY` as missing, and exits 1

### Requirement: Init actions names what each installation's store holds

Where it writes the file or leaves it as timber writes it, `timber init
actions` SHALL name each installation applied in CI, by component and
then name, with each key that its place holds, or that it names none, and
each credential that is the job's own token and needs no place. It SHALL
print no value and name no provider
(`every-merge-and-each-deploy-runs-one-timber-workflow`,
`timber-keeps-no-credential`).

#### Scenario: The cache's credential in its store

- **WHEN** the policy's installation `cache-darwin`, run by `ci = "github-actions"`, names a Nix cache target with `credentials = { CACHIX_AUTH_TOKEN = "CACHIX_BOOMDRIVE" }`
- **THEN** it names `cache-darwin`, its place and `CACHIX_BOOMDRIVE`, and its words hold no value of the credential

#### Scenario: A GitHub release's token

- **WHEN** the policy's installation `github`, run by `ci = "github-actions"`, names a GitHub release target with `credential = "GH_RELEASE"`
- **THEN** it says that `GH_RELEASE` is the job's own token, and its words name no `SECRETSPEC_PROVIDER` for `github`

### Requirement: Init actions writes the workflow from the checkout's policy

`timber init actions` SHALL take `--branch` (by default `main`), the
branch whose pushes the workflow runs on, `--force` and `--json`. It
SHALL read the policy in the checkout it runs in, committed or not, ask
the landing nothing, and write `.github/workflows/timber.yml` under the
checkout's root, making `.github/workflows` where there is none
(`every-merge-and-each-deploy-runs-one-timber-workflow`,
`the-policy-is-read-from-a-landed-revision`).

#### Scenario: A new repository

- **WHEN** `timber init actions` runs in a repository with no commit, whose working tree holds a `.config/timber.toml` and no `.github` folder
- **THEN** it writes `.github/workflows/timber.yml` from that file, says that it is written from the policy in the checkout, and exits 0

#### Scenario: A policy edited and not landed

- **WHEN** the working tree's policy file declares a channel pattern that the file at the landed head does not
- **THEN** the workflow's `push` names that pattern's branches

#### Scenario: A head not landed

- **WHEN** `main`'s head is a commit that the branch has not landed
- **THEN** it writes the workflow and exits 0, and the landing is asked nothing

#### Scenario: Another branch

- **WHEN** `timber init actions --branch trunk` runs in a repository that holds no branch `trunk`
- **THEN** the workflow's `push` names `branches: [trunk]`

#### Scenario: Every other command reads the landed policy

- **WHEN** the working tree's policy file declares a channel that the file at the landed head does not, and `timber policy` runs
- **THEN** its answer does not name that channel

### Requirement: Publish prints what was new in each version

Beneath each version's line, `timber publish` SHALL print whether the
version holds a change of its own, and each version it took by its
repository and name. With `--json` it SHALL give the causes as the index
names them. Each version taken that was not read, and a remote that
did not say whether the repository is public, SHALL be printed with why
and with what follows for the version.

#### Scenario: A version that only took another

- **WHEN** a version whose one change took `lint:lint-v0.2.0` of `acme/tools` is published
- **THEN** the text says that it took `lint:lint-v0.2.0` of `acme/tools` and names no change of its own, and the JSON's `causes` equals the index's

#### Scenario: A version taken that was not read

- **WHEN** the registry of a version taken does not answer
- **THEN** the text names that version, the registry's words, and says that the new version counts as new to every repository that uses it, and the exit is the publish's own

### Requirement: Policy shows the acceptance that judges the landed head's version

`timber policy` SHALL show the policy for acceptance as a new move to the
landed head's version is judged by it: the claims at that landing's
judging revision, or at the landed head where the landing names none,
each with its signers' entries at the landed head
(`each-check-of-a-move-works-out-the-acceptance`). It SHALL name
the revision the claims were read at, and `--json` SHALL carry it as
`acceptance_at`.

#### Scenario: A landing that adds a claim

- **WHEN** the branch's landed head `7b0e3d9` adds a review to `[acceptance]` and names `4f2a9c1` as its judging revision
- **THEN** `timber policy` shows acceptance without the review, saying it was read at `4f2a9c1`, which judged `7b0e3d9`, and with `--json` `acceptance_at` is `4f2a9c1`

#### Scenario: A head that names no judging revision

- **WHEN** the landed head's landing names no judging revision
- **THEN** the acceptance shown is the landed head's own, and `acceptance_at` is the landed head

#### Scenario: A signer the head no longer lists

- **WHEN** `4f2a9c1` requires provenance by `laptop` and by `main`, and the head lists `main` alone
- **THEN** acceptance shows the provenance by `main` alone

#### Scenario: No signer left

- **WHEN** `4f2a9c1` requires provenance by `laptop` alone, and the head does not list it
- **THEN** acceptance shows the provenance as counted by no signer

#### Scenario: A judging revision with no acceptance

- **WHEN** `4f2a9c1` holds no `[acceptance]`
- **THEN** the acceptance is shown absent naming `4f2a9c1`, the other parts are shown, and the exit is 0

### Requirement: Verify names the revision it read the policy at

`timber verify` SHALL name, in its first line and in its JSON as
`policy_at`, the revision it read the audience's policy at.

#### Scenario: Acceptance at a judging revision

- **WHEN** `timber verify 0.2.0` runs, and `0.2.0`'s landing names `4f2a9c1` as its judging revision
- **THEN** the first line says the policy for acceptance was read at `4f2a9c1`, and with `--json` `policy_at` is `4f2a9c1`

### Requirement: Push says the hash of the signed result

`timber push <folder>` SHALL answer, where it wrote or found the signed
result, the SHA-256 of its bytes, in a line of its own and as `result` in
the JSON: the hash that a landing commit names it by.

#### Scenario: The result in the answer

- **WHEN** `timber push /srv/run/files --json` pushes one archive and a signed result
- **THEN** `entries` has the archive alone, and `result` has the SHA-256 of `signed-result.json` and whether the store held it already

#### Scenario: A folder with no result

- **WHEN** the folder holds archives and no `signed-result.json`
- **THEN** each is written, the JSON has no `result`, and the exit is 0

### Requirement: Apply names on standard error what a tool never took

`timber apply` SHALL print one line on standard error for each state that a
tool never took, naming the integration, the installation, the version, the
state and the tool's last words, and one line for each tool that it did not
tell, naming why. Standard output, `--json`'s one document among it, and the
exit SHALL be as they are with no integration (`deploy-telling`).

#### Scenario: A tool that is down

- **WHEN** `timber apply production --component site --json` deploys `1.2.0`, and `tracker` answers each try with `503`
- **THEN** standard error names `tracker`, `site/production`, `1.2.0`, `succeeded` and `503`, standard output is one JSON document that names no `tracker`, and the exit is 0

#### Scenario: A deploy that fails, with a tool that is down

- **WHEN** the target fails, and `tracker` takes nothing
- **THEN** standard error names what `tracker` never took, and the exit is the target's answer's

#### Scenario: An installation that GitHub does not show

- **WHEN** `[integrations.github]` names `deployments = true`, and `timber apply` deploys to an installation with no address
- **THEN** standard error says once that GitHub shows no deploy of it since it names no `address`

### Requirement: Apply prints the note of its target

`timber apply` SHALL print the note of the target's report under the line of
what runs, and SHALL hold it in the JSON answer's report of what runs. The
exit SHALL be as it is with no note.

#### Scenario: A version that was not sent

- **WHEN** `timber apply jira --component cli` applies `1.2.1`, whose commits name no issue of `SHOP`
- **THEN** it prints that `cli-v1.2.1` was not sent to Jira since its commits name no issue of `SHOP`, and exits 0

#### Scenario: The same as JSON, on a second run

- **WHEN** the same command runs again with `--json`
- **THEN** the one document holds that note, and names nothing as applied

### Requirement: An address in a reason is printed as it is

A command SHALL print each part of a name or a reason that ends no line,
moves no terminal and is no command of a CI job unchanged. A `::` within the
text, as an IPv6 address holds it, SHALL be printed as it is, since a CI job
reads one only at the beginning of a line.

#### Scenario: A reason that names an IPv6 address

- **WHEN** a store at `https://[::1]:5000/v2/` cannot be read, and the reason names that address
- **THEN** the command prints `https://[::1]:5000/v2/` in the reason, character for character

### Requirement: Policy shows the trust domains it pins

`timber policy` SHALL show, beneath the keeping time, each root that
pins a trust domain, with its name and the domain's digest, or that the
policy pins none, and its JSON SHALL carry them as `domains`, value for
value with the core's answer
(`a-policy-pins-its-trust-domain-by-its-first-entry`).

#### Scenario: A pinned domain shown

- **WHEN** `timber policy` runs at a head whose policy file holds `[roots.local]` with `domain = "sha256:9be0…"`
- **THEN** it shows the root `local` pinning `sha256:9be0…`, and with `--json` the document's `domains` names `local` with that digest, and the exit is 0

#### Scenario: No domain pinned

- **WHEN** `timber policy --json` runs at a head whose policy file pins no domain
- **THEN** the document's `domains` answers `ok` with an empty list as its value, in the form of `cache` and `channels` beside it

### Requirement: Init with an owner's key takes no repository and no drive

`timber init` given `--key` or `--second-key` SHALL set up no installation,
take `--json` beside them and refuse `--branch` and `--drive`, read no
repository and no landing, and make or answer the host's local trust
domain whatever folder it runs in and whatever drive `TIMBER_DRIVE`
names.

#### Scenario: init outside any repository

- **WHEN** the built binary runs `timber init --second-key <file>` in a folder that is no git repository, on a host whose ledger holds no entry
- **THEN** it is refused naming `--key` and exits 1, and reads no repository

### Requirement: Policy shows each signer of every machine under its root

`timber policy` SHALL show, beneath each root that pins a trust domain,
each signer of every machine that names that root, saying that every
machine of the domain reports through it. Its JSON SHALL carry each such
signer among the layout's signers with its root and the domain's
digest, value for value with the core's answer
(`a-policy-signer-names-every-machine-of-its-domain-for-reports`).

#### Scenario: Every machine of local shown

- **WHEN** `timber policy` runs at a head whose policy file holds `[roots.local]` with `domain = "sha256:9be0…"`, and `[signers.machines]` with `machines = "local"` and `kinds = ["report"]`
- **THEN** it shows `local` pinning `sha256:9be0…` and, beneath it, every machine of it reporting through `machines`, and with `--json` the layout's signer `machines` names the root `local` and that digest, and the exit is 0

#### Scenario: A pinned root no signer names

- **WHEN** `timber policy` runs at a head whose policy file pins `sha256:9be0…` under `[roots.local]` and names no signer of every machine
- **THEN** it shows `local` pinning `sha256:9be0…` and nothing beneath it, as before

### Requirement: Promote records a signed move given as a DSSE envelope

`timber promote --signed <path>` SHALL read the file at `path`, a DSSE
envelope in JSON with one signature, and hand it to the core to record,
taking `--branch`, `--drive` and `--json` beside it and no version,
`--to`, `--back`, `--from` or `--component`. A file that cannot be read
or is no such envelope SHALL be unreadable naming the path, and the core
SHALL not be asked.

#### Scenario: A signed move recorded

- **WHEN** `timber promote --signed yes.json --json` runs over the fakes with a move `chuck` signed
- **THEN** the printed JSON is the core's answer value for value, naming the claim's digest, and the exit is 0

#### Scenario: A signed move and a version together

- **WHEN** `timber promote 0.2.0 --signed yes.json` is run
- **THEN** it exits 2 naming the arguments it cannot take together, and the core is not asked

#### Scenario: A Sigstore bundle

- **WHEN** `timber promote --signed yes.sigstore.json` runs, and the file holds a Sigstore bundle
- **THEN** it exits 3 naming the file, saying a signed move is a DSSE envelope, and the core is not asked

### Requirement: Policy records a signed policy given as a DSSE envelope

`timber policy --signed <path>` SHALL read the file at `path` as
`timber promote --signed` reads one, and hand it to the core to record,
taking `--branch`, `--drive` and `--json` beside it. It SHALL print the
revision, the policy's digest, the person who signed and each channel and
each installation that the signed policy counts for.

#### Scenario: A signed policy recorded

- **WHEN** `timber policy --signed yes.json` runs over the fakes with a signed policy that `chuck`, `stable`'s counted approver, signed over the head
- **THEN** it prints the head's revision, the policy's digest, `chuck` and `stable`, and the exit is 0

#### Scenario: A signed policy refused

- **WHEN** `timber policy --signed yes.json` runs with a signed policy that `alice`, who is no counted approver, signed
- **THEN** it exits 1, naming `alice` and, for `stable`, `chuck` as who may sign

#### Scenario: A file that is no envelope

- **WHEN** `timber policy --signed notes.txt` runs, and `notes.txt` holds no DSSE envelope
- **THEN** it exits 3 naming `notes.txt` with the parser's words, and the core is not asked

### Requirement: A signed file is DSSE's JSON with the .sig file in it

The file SHALL hold `payloadType`, `payload` in standard base64, and
`signatures` with one entry, whose `sig` is the standard base64 of the text of
the `.sig` file as `ssh-keygen -Y sign` writes it, and whose `keyid`, where it
names one, is the key's fingerprint. timber SHALL keep those bytes in the
envelope, and SHALL refuse any other form of a signature. It SHALL take the
key from the signature, and SHALL refuse a `keyid` that names another.

#### Scenario: The page's committed vector

- **WHEN** the envelope of the cloud's committed vector is read
- **THEN** its payload, its one signature and its key's fingerprint are the vector's

#### Scenario: A signature in another form

- **WHEN** the file's `sig` is the base64 of the signature without its first and last lines
- **THEN** it is unreadable naming the file, saying that `sig` is not the text of a `.sig` file as `ssh-keygen` writes it

#### Scenario: Two signatures

- **WHEN** the file's `signatures` holds two entries
- **THEN** it is unreadable naming the path, saying a person's act holds one signature

#### Scenario: A key id of another key

- **WHEN** the file's `keyid` is not the fingerprint of the key that its signature carries
- **THEN** it is unreadable naming the path and both fingerprints

### Requirement: The asks give the bytes to sign

The JSON of `timber promote`'s ask, and of each change that waits in
`timber policy`, SHALL carry beside the statement the bytes that a person
signs, in base64: the DSSE encoding of the statement's payload type and
the statement.

#### Scenario: Signed at the machine

- **WHEN** the bytes of an ask's JSON are decoded into a file, `ssh-keygen -Y sign -n timber-claim` signs it with a security key that the ledger holds for `chuck`, and the envelope of the statement and that signature is given to `timber promote --signed`
- **THEN** the move is recorded as `chuck`'s

### Requirement: A command says how a person's act stands

`timber promote --signed`, `timber promote`, `timber policy --signed` and
`timber apply` SHALL say, for the person's act they answer, whether it
counts for good, with the ledger's entry, or waits for its store's head.
A move recorded that waits SHALL exit 0. An apply of a move that waits
SHALL exit as a refusal.

#### Scenario: A move that waits

- **WHEN** `timber promote --signed yes.json` records `chuck`'s move of `stable` to `0.2.0`, and no head that holds it is in the ledger
- **THEN** it prints that the move is recorded and waits for its store's head before `stable` moves, and the exit is 0

#### Scenario: An apply of it

- **WHEN** `timber apply prod` runs, `prod` following `stable`, before that head is in the ledger
- **THEN** it prints that the move waits for its store's head, and exits as a refusal

### Requirement: Verify checks a proof with what it is given alone

`timber verify --proof <file>` SHALL take `--policy channel:<name>`,
`--repository` and `--component`, and SHALL not start without each of them, nor
without one of `--from` and `--first`. It SHALL take one of `--policy-file` and
`--signer`, never both, and SHALL check nothing without one. It MAY take `--file`,
any number of times, `--branch` and `--json`. It SHALL take no version, `--export`, `--trust` or `--drive`, and SHALL read no bindings file.

#### Scenario: No repository

- **WHEN** `timber verify --proof <file>` is run with no `--repository`
- **THEN** it exits 2 naming `--repository`, and the file is not read

#### Scenario: Neither a move nor a first

- **WHEN** it is run with neither `--from` nor `--first`
- **THEN** it exits 2, its words name both, and no file is read

#### Scenario: An audience that is no channel

- **WHEN** it is run with `--policy acceptance`, or with no `--policy`
- **THEN** it exits 2, saying that a proof is checked for a channel

#### Scenario: A repository that is no address

- **WHEN** it is run with `--repository acme/shop`
- **THEN** it exits 2, showing the form `https://<host>/<path>`

#### Scenario: Another way to write the address

- **WHEN** it is run with `--repository https://github.com/acme/shop.git`
- **THEN** it answers as for `https://github.com/acme/shop`

#### Scenario: Two ways to say whom to trust

- **WHEN** it is run with `--policy-file` and `--signer`
- **THEN** it exits 2 naming both, and no file is read

#### Scenario: A file with no proof

- **WHEN** `timber verify 1.2.0 --file web.tar.gz` is run
- **THEN** it exits 2 naming `--proof`

### Requirement: Verify of a proof exits 0 exactly where its last move counts

`timber verify --proof` SHALL exit 0 exactly where the last move counts and each
file given matches. It SHALL exit 1 where the proof, its last move or a file given
is refused or that move is not checked, 2 where nobody to trust is given, 3 where
the proof, the policy file, the signer's file or a file given cannot be read, and 4
where one of them is absent (58).

#### Scenario: A soak that no file shows

- **WHEN** everything but a soak counts
- **THEN** it exits 1, and its text names the soak as not checked

#### Scenario: A file that is no proof

- **WHEN** the file is no JSON
- **THEN** it exits 3 naming the file

#### Scenario: A changed file beside a move that counts

- **WHEN** the last move counts, and a file given has other bytes than the version's
- **THEN** it exits 1

### Requirement: Verify of a proof says each answer apart

The text SHALL have a line for the index, each file, each file given, the last move's digest, each claim, each move, each record of an unknown type and each thing
not checked. In the JSON, `counts`, `refused` and `not_checked` SHALL be three
values of `answer`, so no reader takes one for another (57). Each file given SHALL
stand in `given`, with `matches` or `refused` as its `answer`, and `holds` SHALL be
true exactly where the exit is 0.

#### Scenario: Three answers in the JSON

- **WHEN** one claim counts, one is refused and one asks what no file can show
- **THEN** `--json` gives the three `answer` values `counts`, `refused` and `not_checked`, with the reason beside each of the last two

#### Scenario: A wrong file in the JSON

- **WHEN** the last move counts and one of two files given is refused
- **THEN** `last.answer` is `counts`, `given` holds `matches` for the one and `refused` with its reason for the other, and `holds` is false

### Requirement: An error's message is the reason in timber's words and the source's

`message` SHALL be the reason for a person: timber's own words, then on a
new line the words of the store, the signer,
the registry or other source that answered, unchanged, where it gave any
(`absent-refused-and-unreadable-are-three-answers`). Where the drive's store
could not record a refusal, `message` SHALL say so last, with the store's
words.

#### Scenario: A store's words

- **WHEN** a verify is asked with `--json` while the store cannot be read, and the store says `connection refused`
- **THEN** `message` names the store and what could not be read, and its next line is `connection refused`

#### Scenario: The same reason in text

- **WHEN** a publish of a revision not landed is asked with `--json` and without
- **THEN** `message` is the text that the command prints without `--json`, before the line that names the drive

### Requirement: An error names the commands that help

`next` SHALL be a list of commands, each written as a person types it. It
SHALL name `timber policy` where the policy declares no such channel or
installation, or says who may sign, and `timber status` where a channel is
not at the version that the question expected. It SHALL be empty where timber
knows no command that helps.

#### Scenario: A channel that the policy does not declare

- **WHEN** `timber promote 0.2.0 --to stabel --json` is asked, and the policy declares no `stabel`
- **THEN** `kind` is `absent` and `next` is `["timber policy"]`

#### Scenario: No command helps

- **WHEN** a verify is asked with `--json` while the store cannot be read
- **THEN** `next` is `[]`

### Requirement: An error's further members stand beside its message

An `error` SHALL hold, beside `kind`, `message` and `next`, its `source`,
with `what` for an absence or an unreadable answer and `why` for a refusal,
and `said` and `unrecorded` where there are any. What one command adds to an
error SHALL stand in `error` too: `file`, `entry` and `claim` of a rule that
`timber check` refuses, and `left` of `timber init actions`.

#### Scenario: A program tells one refusal from another

- **WHEN** a publish of a revision not landed is asked with `--json`
- **THEN** `error` holds the `source` with the seam `landing`, and a `why` whose one key is `not_landed`, with the branch and the revision

#### Scenario: A broken rule of timber check

- **WHEN** `timber check --json` refuses one rule of a release
- **THEN** the refusal's `error` holds `file`, `entry` and `claim` beside its `kind`, `message` and `next`

### Requirement: A command line that does not read prints its usage as text

Where timber cannot read its arguments, it SHALL print what is wrong and the
command's usage as text on standard error, print nothing on standard output,
and exit 2, with `--json` among the arguments too.

#### Scenario: An unknown argument beside --json

- **WHEN** the built binary runs `timber status --json --colour`
- **THEN** standard error names `--colour` and the usage as text, standard output is empty, and it exits 2

### Requirement: Each time in an answer is text in UTC

Each time that `--json` prints SHALL be RFC 3339 text in UTC, in a field
whose name ends in `_at`, and so SHALL each time of the serving process's
JSON (`a-recorded-time-is-rfc-3339-in-a-field-named-at`). A signed claim, a
statement to sign and an entry of the trust domain's ledger SHALL be given in
the form in which they are signed, whose own time is text in `at`.

#### Scenario: A move in status

- **WHEN** `timber status --json` answers `beta` moved at 2026-01-01T00:00:02Z
- **THEN** the promotion at `beta`'s head holds `moved_at` `2026-01-01T00:00:02Z` and no `at`, and the answer's `asked_at` is text in UTC

#### Scenario: A cache entry kept

- **WHEN** `timber prune --json` keeps an entry pushed at 2026-01-01T00:00:00Z for thirty days
- **THEN** its value holds `pushed_at` `2026-01-01T00:00:00Z` and `expires_at` `2026-01-31T00:00:00Z`

#### Scenario: A move to sign

- **WHEN** `timber promote 0.2.0 --to stable --json` answers with a move for a member to sign
- **THEN** its `promotion` holds `moved_at` as text, and the `payload` of its `statement` holds the claim with the same time as text in `at`, as the claim is signed

### Requirement: A keeping time is shown as a whole number and one unit

The text of `timber policy` and of `timber prune` SHALL show the keeping
time as a whole number and the largest of `d`, `h`, `m` and `s` that
holds it whole, so what a person reads is what the policy file takes.

#### Scenario: Thirty days

- **WHEN** `timber policy` runs where the file writes no keeping time
- **THEN** its text says that cache entries are kept `30d` from their push, given

#### Scenario: A day and a half

- **WHEN** `timber prune` runs where the file writes `expire_after = "36h"`
- **THEN** its text says that cache entries are kept `36h` from their push, written

### Requirement: The text of a prune says why each entry stays

The text of `timber prune` SHALL name, for an entry that a recent landing
alone names, that landing's revision, and for one pushed again since it was
listed, its new moment. It SHALL have a line for each lost result with its
check, its system, its hash and the landing that names it. None of these
SHALL change the exit, and `--json` SHALL carry each (57).

#### Scenario: An entry that a recent landing names

- **WHEN** prune keeps a file that only the landing `1a2d` of ten days ago names
- **THEN** its line says that it is kept, named by the landing `1a2d`, and the exit is 0

#### Scenario: An entry pushed again

- **WHEN** an entry was pushed again between the listing and its removal
- **THEN** its line says that it is kept, pushed again, with the moment, and the exit is 0

#### Scenario: A lost result

- **WHEN** a landing names a result that the store lacks
- **THEN** a line names the check, the system, the hash and the landing, the JSON holds the same under `lost`, and the exit is 0

### Requirement: The text of a prune says each line that cannot be read

The text of `timber prune` SHALL have a line for each line of a landing that
prune answers as one that cannot be read, with the landing and the line, its
control characters escaped, and SHALL say of one in a form that is not known
that no signed result is removed for it. A signed result kept for it SHALL
name that landing. Neither SHALL change the exit, and `--json` SHALL carry
each, the lines under `unread` (57).

#### Scenario: A form that is not known

- **WHEN** the landing `1a2d` has a line in a form that is not known, and a signed result is past its time
- **THEN** one line names `1a2d` and the line and says that no signed result is removed, the result's line says that it is kept since `1a2d` may name it, and the exit is 0

#### Scenario: A broken line

- **WHEN** the landing `0b1c` has a plainly broken line
- **THEN** a line names `0b1c` and the line and says that it names no signed result, and the exit is 0

### Requirement: A prune in a clone that is not whole exits refused

`timber prune` in a clone that is shallow, partial or without a branch of
its remote SHALL exit as a refusal does, and its words SHALL say what the
clone lacks and how to make it whole (57).

#### Scenario: A shallow clone

- **WHEN** `timber prune` runs in a clone made with a depth of one
- **THEN** it exits 1, says that the clone is shallow and names `git fetch --unshallow`, and every entry is still in the store

### Requirement: Publish and apply read their arguments from a file

`timber publish --params <file>` and `timber apply --params <file>` SHALL read
their arguments from the file, one JSON object of strings with each of these
keys: `drive` and `branch` for a publish; `drive`, `component`, `installation`
and `start` for an apply. The command SHALL then do what it does with the same
arguments typed (`a-launch-carries-parameters-that-flume-never-reads`).

#### Scenario: A publish from a file

- **WHEN** `timber publish --params p.json --json` runs, and the file holds `{"drive": "d1", "branch": "main"}`
- **THEN** it publishes the newest merged commit of `main` and makes the policy's moves, as `timber publish --drive d1 --branch main --json` does

#### Scenario: An apply from a file

- **WHEN** `timber apply --params p.json` runs, and the file names the drive `d1`, the component `site`, the installation `live` and a start
- **THEN** it puts live what `timber apply live --component site --drive d1` would

### Requirement: An apply from a file goes by the default branch

The file of `timber apply --params` names no branch, so the apply SHALL go by the
repository's own default branch, as its landing answers it, and never by a branch
named `main` for want of a word. Where nobody can say which it is, the apply SHALL
be unreadable and change nothing.

#### Scenario: A repository whose default branch is trunk

- **WHEN** the remote names `trunk` as its default branch, and `timber apply --params p.json` runs under a start that counts
- **THEN** the version goes live by the policy of `trunk`, as with `--branch trunk`

### Requirement: A params file's drive is a named drive

The file's `drive` SHALL count as one that `--drive` names, before `TIMBER_DRIVE`
and the drive that keeps the repository
(`timber-takes-the-named-drive-else-its-repositorys-else-the-default`). The line on
standard error that says which drive the command takes SHALL say that the file of
`--params` names it.

#### Scenario: Another drive in the environment

- **WHEN** the file names the drive `d1`, and `TIMBER_DRIVE` names another
- **THEN** the command reads and records in the store `timber_d1`, and its answer's `drive` is `d1`

#### Scenario: Another drive that keeps the repository

- **WHEN** the drive `d1` keeps the repository, and the file of `timber publish --params p.json --json` names the drive `d2`
- **THEN** the command records in the store `timber_d2` alone, its answer's `drive` is `d2`, and standard error says that the file of `--params` names `d2`

### Requirement: An apply gives back the start that its file names

`timber apply --params` SHALL run the apply under the file's `start`, as `--start`
does, and SHALL give it in its answer: in a line of its text, and as the member
`start` with `--json`, whether it applied, had nothing to do or was refused. A
`start` that is no UUID version 7 SHALL be unreadable, naming the file and
`start`.

#### Scenario: The start in the answer

- **WHEN** `timber apply --params p.json --json` runs with the start `019b2f1e-7c40-7a11-9e2d-3b5f6a7c8d90`, once where that start counts and once where it does not
- **THEN** each answer's `start` is `019b2f1e-7c40-7a11-9e2d-3b5f6a7c8d90`

#### Scenario: A start of another form

- **WHEN** the file's `start` is `019b2f1e`
- **THEN** the command exits 3 naming the file and `start`, and opens no store

### Requirement: A params file outside its form is unreadable

Where the file can't be read, is no JSON object, lacks a key of the command, holds
another key, or gives a key a value that is no string or is empty, the command
SHALL answer unreadable, naming the file and each such key, and no value. It SHALL
do so before it opens a store, asks a target or signs, and with `--json` in the one form of an
error.

#### Scenario: A key that the command does not take

- **WHEN** `timber publish --params p.json` runs with a file that has each key of a publish and `revision`
- **THEN** it exits 3 naming `revision` and the keys that a publish takes, and nothing is published or recorded

#### Scenario: A missing key

- **WHEN** `timber apply --params p.json --json` runs with a file that has no `start` and no `drive`
- **THEN** it exits 3 with one JSON document whose error names the file, `drive` and `start`, and nothing is applied

#### Scenario: Each other wrong file

- **WHEN** the file is missing, holds `[]`, or gives `branch` the value `1` or `""`
- **THEN** `timber publish --params` exits 3 each time, naming the file, and `branch` for the last two

### Requirement: A params file stands alone

`--params` beside a revision, an installation, `--branch`, `--component` or
`--drive` SHALL be arguments that timber can't read, so no argument has two
sources. `--json`, and `--yes` for an apply, SHALL be taken beside it, since they
say how the command answers and not what it does.

#### Scenario: An argument typed beside the file

- **WHEN** `timber apply live --params p.json` runs, and then `timber publish --branch bolt/x --params p.json`
- **THEN** each exits 2 naming `--params` and the other argument, and the file is not read

#### Scenario: Yes and JSON beside the file

- **WHEN** `timber apply --yes --json --params p.json` runs with a file of an apply's keys
- **THEN** it puts the version live and prints one JSON document

### Requirement: Init takes a sign-in from standard input

`timber init --sign-in-stdin <component>/<installation>` SHALL read the
sign-in of that installation's place from standard input, one line for each
name of the policy's `sign_in`, in its order, and put it as one a person gave,
over one that stands. It SHALL ask nothing, make nothing by a definition, and
set up no other installation.

#### Scenario: A sign-in piped

- **WHEN** a program's output `abc` is piped to `timber init --sign-in-stdin site/live`, and `sign_in` names `service_account_token`
- **THEN** `abc` is kept with the address where `site/live` runs, and is in no output and no argument

#### Scenario: Two names

- **WHEN** `sign_in` names `role_id` and `secret_id`, and standard input holds two lines
- **THEN** the first is put as `role_id` and the second as `secret_id`

#### Scenario: One that stands

- **WHEN** a sign-in stands for `site/live`, and another is piped
- **THEN** the piped one stands in its place

### Requirement: A standard input that is no sign-in puts nothing

With `--sign-in-stdin`, `timber init` SHALL be refused, and replace nothing, where
standard input is a terminal, holds another number of lines than `sign_in`
names, or holds an empty one; where `sign_in` is empty; and where the policy
declares no such installation. The refusal SHALL say which, with no part of
what standard input held.

#### Scenario: Too few lines

- **WHEN** `sign_in` names two, and standard input holds one line
- **THEN** it is refused saying that two lines are needed and one was given, and the sign-in that stands is as it was

#### Scenario: A terminal

- **WHEN** `timber init --sign-in-stdin site/live` runs with standard input a terminal
- **THEN** it is refused saying to pipe the sign-in, and nothing is read

#### Scenario: An installation the policy lacks

- **WHEN** `--sign-in-stdin` names `site/other`, which the policy does not declare
- **THEN** it is refused naming `site/other` and each installation declared

### Requirement: Init says what it made

After its installations, `timber init` SHALL print one line for each place,
key and sign-in that it made, naming it, its provider, its account and its
installation, and `--json` SHALL hold the same under `made`, an empty list
where it made none. Neither SHALL hold a value.

#### Scenario: A whole place made

- **WHEN** `timber init` made the vault `acme-site-live`, the key `CLOUDFLARE_KEY` and a sign-in for `site/live`
- **THEN** three lines name them with 1Password, Cloudflare and the account of each, and the exit is 0

#### Scenario: Nothing made

- **WHEN** a second run finds all there and is asked for JSON
- **THEN** `made` is an empty list

### Requirement: An apply takes the start that it runs under

`timber apply --start <id>` SHALL run the apply under that start and write none, on
a host and in a CI job alike. The answer of each apply that had a start, given or its own, SHALL name
the start's id, and the run's where its begin was written, as a line of its text
with the version and the try, and as the members `start` and `run` with `--json`.

#### Scenario: A start given in a job

- **WHEN** a CI job runs `timber apply live --start <id> --json`, and the start counts
- **THEN** the answer's `start` is that id, and `run` is the id of the begin in the store

#### Scenario: An error after the start

- **WHEN** a host's apply wrote its start, and the store does not take the run's begin
- **THEN** the answer is unreadable with the store's words, and it names the start and no run

#### Scenario: An id of another form

- **WHEN** `--start` is given a value that is no UUID version 7
- **THEN** the command exits 2 naming `--start`, and opens no store

### Requirement: An apply that has nothing to start says why

Where an apply applies nothing and exits 0, `timber apply` SHALL print one line that
begins with `nothing:` and gives the reason, and with `--json` give the reason in
the member `nothing` of the one answer form. Where it applies nothing and exits 1,
3 or 4, the reason SHALL be its answer's error.

#### Scenario: A deploy that runs elsewhere

- **WHEN** another computer's run of `live` goes on
- **THEN** `timber apply live` prints a line that begins with `nothing:` and names the run, and exits 0

#### Scenario: A deploy waiting for its next try

- **WHEN** the newest start of `live` ended `unreadable`, and its wait ends at 14:15
- **THEN** `timber apply live --json` answers `unreadable` with words that name 14:15, holds no `nothing`, and exits 3

### Requirement: A person asks for a deploy once more

`timber apply <installation> --again` SHALL record an ask that names the
installation's newest start that counts, where that start lapsed or ended, a
converged one too, and then apply the channel's head as it stands then, its start
carrying the ask (`a-refused-apply-starts-again-only-on-a-new-fact`). Where that
start is out it SHALL record no ask and say so.

#### Scenario: Once more after a refusal

- **WHEN** `live`'s newest start ended `refused`, and `timber apply live --again` runs on a host
- **THEN** the store holds the ask, then a start at try 1 whose `asked` is the ask's id, then its begin

#### Scenario: Once more after the target lost the version

- **WHEN** `live`'s newest start converged, its target runs another version since, and `timber apply live --again` runs on a host
- **THEN** the channel's version is judged anew and applied, and the store holds the ask, a start, its begin and its end

#### Scenario: Once more while a run goes on

- **WHEN** `live`'s newest start is out
- **THEN** `timber apply live --again` names that start, exits 0, and records no ask

### Requirement: An ask with no start held is refused

Where the store holds no start of the installation that counts, `timber apply
<installation> --again` SHALL apply as without `--again` where the rule makes a
start or the store's policy lacks the installation, and name a run that another
branch's policy started. Otherwise it SHALL record nothing, exit 1 and say to move
the channel or wait for the next version. Under a pattern it SHALL say to name the
version by a move, or start the preview from its bolt.

#### Scenario: Once more where no start is held

- **WHEN** the store holds a report that `production-eu` runs its channel's version and no start of it, and `timber apply production-eu --again` runs on a host
- **THEN** it exits 1 with `No deploy of production-eu is recorded yet. Move its channel, or wait for the next version.`, and the store holds no new event

#### Scenario: Once more under a pattern

- **WHEN** `preview` follows `alpha/*`, no start of it is held, and `timber apply preview --again` runs on a host
- **THEN** it exits 1 with `Name the channel's next version by a move, or start its preview from its bolt.`, and the store holds no new event

### Requirement: An ask is made at a computer and names no start

`--again` in a CI job SHALL be refused, since a person asks at a computer or in the
inbox. `--again` beside `--start` SHALL be arguments that timber can't read.

#### Scenario: In a job, and beside a start

- **WHEN** `timber apply live --again` runs in a CI job, and `timber apply live --again --start <id>` on a host
- **THEN** the first exits 1 and the second exits 2 naming both options, and neither writes an event
