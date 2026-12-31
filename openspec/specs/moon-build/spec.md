# moon-build Specification

## Purpose
The build seam bound to moon (C.3): which moon task makes each declared
output, how one asking runs them, and how the task hash becomes the
build identity a landing's verdicts and timber's provenance share.

## Requirements

### Requirement: The repository names the task that makes each output

The moon build SHALL run, for each output, the moon task it is handed
beside the output, which the core takes from the policy seam's
declarations at the revision asked about, where each output is named
with the task's target (65, 92, C.3). It SHALL read no policy file
(`the-policy-seam-answers-the-repositorys-declarations`). An output
handed no task SHALL be refused by ensure as one the build could not
make, and answered absent by report.

#### Scenario: An output and its task

- **WHEN** ensure is asked for `site` at a revision, handed the task `web:build`
- **THEN** moon runs `web:build`, and report of `site` handed `web:build` answers that task's hash

#### Scenario: An output with no task

- **WHEN** ensure is asked for an output handed no task
- **THEN** ensure is refused naming that output among those the build could not make

#### Scenario: A checkout's edit is not read

- **WHEN** the publisher's checkout changes the task named for an output, uncommitted, and ensure is asked of the landed revision
- **THEN** moon runs the task it is handed, which the policy at the landed revision names

#### Scenario: The policy file is not read

- **WHEN** the policy file at the revision names the task `web:lint` for the output `site`, and ensure is asked for `site` handed the task `web:build`
- **THEN** moon runs `web:build` and not `web:lint`

#### Scenario: A revision with no policy file

- **WHEN** the revision holds no policy file, and ensure is asked for `site` handed the task `web:build`
- **THEN** moon runs `web:build`, and ensure answers `site` present

#### Scenario: The moon build names no policy file

- **WHEN** the moon build profile's sources are searched for `.config/timber.toml`
- **THEN** it appears in none of them

### Requirement: Ensure is one run of the declared tasks at the revision

Ensure SHALL run moon once over the tasks of every output asked, in a
checkout holding exactly the revision asked and nothing of any other
checkout but moon's outputs directory, which it shares with the
checkout the build is bound over, as every checkout on a host shares it,
continuing past a task that fails, and replaying what moon has cached
(74, C.3). timber SHALL never run an output's command itself (15,
core.10).

#### Scenario: Three outputs in one asking

- **WHEN** ensure is asked for three outputs whose tasks pass, pass and fail, each leaving its declared files
- **THEN** moon is run once over the three tasks, and ensure answers the outputs present

#### Scenario: Outputs the build could not make

- **WHEN** ensure is asked for three outputs of which two tasks leave none of their declared files
- **THEN** ensure is refused naming exactly those two outputs, after the third task has run

#### Scenario: The same revision ensured again

- **WHEN** ensure is asked again for outputs already made at the revision
- **THEN** moon answers each task from its cache, and report answers the same build identity as before

#### Scenario: An archive placed in the bound checkout is replayed

- **WHEN** the archive of an output's task hash, made on another host, is placed in the outputs directory of the checkout the build is bound over, and ensure is asked for that output at the revision in a repository where the task has never run
- **THEN** moon answers the task from its cache without running its command, and the output's declared files hold the bytes the other host's build wrote

### Requirement: A revision's checkout stays for the next asking

The checkout of a revision SHALL be a detached worktree at
`timber/builds/<commit>` under the repository's common git directory. Ensure and
restore SHALL make it where it is not there, and use it as it is where it is,
and no command SHALL remove it, since a report reads the run that moon recorded
in it.

#### Scenario: A build and an apply after it

- **WHEN** a version is built on a computer, and an apply of it ends there
- **THEN** the checkout of the version's revision is there, and the next asking of that revision uses it

### Requirement: A task is made again where its archive is gone

Where moon holds neither an archive nor a manifest of what the run before
made in the revision's checkout, as in another worktree of the repository,
ensure SHALL take away moon's record of the tasks it ran there before it
runs moon, so moon replays each task or runs it. Where moon holds one of
the two for each output's task, ensure SHALL keep that record.

#### Scenario: Another worktree of the repository

- **WHEN** an output is ensured at a revision in one worktree of a repository, and then ensured and reported in a second worktree whose outputs directory is empty, the first one there or removed
- **THEN** report answers the same build identity and the output's files, and the second worktree's outputs directory holds the archive

#### Scenario: The archive is still held

- **WHEN** an output is ensured again in the worktree that holds its archive
- **THEN** moon's record of the run before is kept

### Requirement: moon runs with no setting of the host's environment

Every run of moon SHALL have no `MOON_*` variable of timber's own
environment but two: `MOON_BUILTIN_REGISTRY_NAMESPACE`, which says where
moon's own plugins come from and sets nothing of the repository's, and
`MOON_HOME`, by which timber finds the store that worktrees share. moon's
home is `MOON_HOME`, else `moon` in `XDG_DATA_HOME`, else `~/.moon`. timber
SHALL write no workspace file and set no variable that changes how moon
keeps outputs.

#### Scenario: moon's variables

- **WHEN** ensure runs moon where timber's environment sets `MOON_BUILTIN_REGISTRY_NAMESPACE`, `MOON_HOME`, `MOON_CACHE` and `MOON_EXPERIMENTS_CAS_OUTPUTS_CACHE`
- **THEN** moon's environment holds the first two with their values, and neither of the others

### Requirement: Report reads moon's own record

Report SHALL answer, for an output at a revision, the hash moon gave its
task as the build identity, a pass where moon ran it to success or from
its cache and a fail where it failed, and for a pass the files that moon
holds of that hash outside `.moon/` and the revision's checkout holds,
with no run of moon (75, C.3). An output whose task moon has no record of
there, or whose passing task left neither an archive nor a manifest, SHALL
be answered absent naming the output.

#### Scenario: A failed task's report

- **WHEN** a task fails after writing its declared files, and its output is reported
- **THEN** report answers the task's hash, a fail and no files, since moon archives no task that fails

#### Scenario: A passing task that left neither

- **WHEN** a task passes, and moon holds no archive and no manifest of its hash, and its output is reported
- **THEN** the answer is absent naming the output

#### Scenario: Nothing ensured

- **WHEN** report is asked of an output at a revision no ensure has run moon for
- **THEN** the answer is absent naming the output

#### Scenario: A passing task's files

- **WHEN** a task passes, and its archive holds its declared file and moon's logs, and its output is reported
- **THEN** report answers the task's hash, a pass and the declared file alone, where the checkout holds it

### Requirement: A hash with no archive is read from moon's store by digest

Where moon's outputs directory holds no archive of a task's hash, report
SHALL read moon's manifest of that hash, at `manifests/` with its first two
digits, `/` and the rest, and each file's bytes, at `blobs/` with its SHA-256
split so, beside it, and name the files as it names an archive's, in the same
order. An archive SHALL be taken before a
manifest, and no setting of the workspace SHALL be read to choose.

#### Scenario: A task kept by digest

- **WHEN** the workspace sets `experiments.casOutputsCache: true`, a task passes, and its output is reported
- **THEN** report answers the task's hash, a pass and its declared file, and moon holds no archive of the hash

#### Scenario: An archive and a manifest of one hash

- **WHEN** moon holds both an archive and a manifest of a hash, that name other files, and the output is reported
- **THEN** report names the archive's files

### Requirement: A manifest's paths are held as an archive's are

A path of a manifest that is absolute or leaves the checkout SHALL be
refused naming the entry.
A link that a manifest names, and a file under `.moon/`, SHALL be no file
of the task.

#### Scenario: A manifest's path that leaves the checkout

- **WHEN** the manifest of the hash names a file or a link at `../outside.txt`
- **THEN** report is refused naming that entry

#### Scenario: A manifest that names a link

- **WHEN** the manifest names the file `web/dist/site.txt` and a link to it at `web/dist/latest.txt`
- **THEN** report answers the file alone

### Requirement: Each file of a manifest is held to its digest and its size

Report SHALL hold the bytes of each file that a manifest names outside
`.moon/` to its SHA-256 and its size before a file is answered. A file whose bytes are missing or differ SHALL be refused naming
the file and the hash. A file of size 0 SHALL need no bytes in the store,
since moon can hold none for it.

#### Scenario: A file's bytes are missing

- **WHEN** the store holds the manifest of the hash and not the bytes of one file that it names
- **THEN** report is refused naming that file and the hash

#### Scenario: A file's bytes differ

- **WHEN** the store holds other bytes than the manifest's SHA-256 or size names for a file
- **THEN** report is refused naming that file and the hash

### Requirement: A manifest in a form that timber does not know is unreadable

A manifest with a field that timber does not know, or without one that moon
writes, SHALL be unreadable naming the manifest, since moon promises
nothing of its layout.

#### Scenario: A manifest in another form

- **WHEN** the manifest of the hash is not JSON, lacks a field or holds one that timber does not know
- **THEN** report answers unreadable naming the manifest

### Requirement: The checkout's store is read before the shared one

A manifest SHALL be looked for in `.moon/cache` of the revision's checkout,
then in the store that linked worktrees share
(`cache.unstable_sharedWorktreeCache`): `.moon/cache` of the repository's
own checkout, then `cache/shared` in moon's home. A link at any of them
SHALL be followed, and the bytes read from the store that held the
manifest.

#### Scenario: Each place

- **WHEN** the manifest and the bytes of a hash are in the revision's checkout, in the repository's own checkout or in `cache/shared` of moon's home, and nowhere else
- **THEN** report answers the output's files from there

#### Scenario: A shared store that is a link

- **WHEN** `cache/shared` in moon's home is a link to another directory, which holds the manifest and the bytes
- **THEN** report answers the output's files from there

### Requirement: One build identity on every host

The same revision SHALL give the same build identity for an output on
any host and in any checkout, and the build identity SHALL be the key
sluice's verdicts carry for the same task, so a verdict names the build
whose outputs are offered (13, 76, C.3).

#### Scenario: Two checkouts

- **WHEN** the same revision is ensured in two clones of one repository in two directories
- **THEN** both report the same build identity for each output

#### Scenario: The landing's key is the build's identity

- **WHEN** sluice lands a revision whose check is the task that makes an output, and the moon build ensures and reports that output at the landed revision
- **THEN** the build identity report answers is the key sluice's verdict for that check carries

### Requirement: A build that cannot be run is unreadable

Where the repository cannot be reached, every operation SHALL answer
unreadable naming the build, and where moon cannot be run, ensure SHALL;
each carries the words the tool or the operating system gave, verbatim,
and is never refused or absent (58, 59, core.19). Report, left and
restore run no moon, and answer from the checkout where moon cannot be
run.

#### Scenario: moon is not there

- **WHEN** the program the build runs as moon does not exist, and ensure and report are asked
- **THEN** ensure answers unreadable carrying the operating system's words unchanged, and report answers absent naming the output, since nothing was ensured

#### Scenario: The repository is not there

- **WHEN** the repository's directory does not exist, and ensure, report and restore are asked
- **THEN** each answers unreadable carrying git's words unchanged

### Requirement: moon's build group passes

The conformance suite's build group SHALL pass over the moon build in
a scratch repository, every scenario on a repository of its own (93,
core.33).

#### Scenario: The build group over moon

- **WHEN** the suite's build group runs over a rig binding the moon build to a scratch repository
- **THEN** the report names the profile `moon` and every scenario passed

### Requirement: Left reads moon's run report and outputs directory

Left SHALL answer, for a checkout, each task moon's run report in that
checkout records with a hash whose archive moon's outputs directory
holds, or that passed and whose manifest moon holds, grouped by hash: the
hash as the build identity, the tasks with that hash, a pass, and the files
moon holds of it outside `.moon/` that are there; it SHALL read nothing of timber's and run no moon (139, C.3).
A checkout with no run report SHALL answer an empty list.

#### Scenario: A run that passed one task and failed another

- **WHEN** moon runs two tasks in a checkout, one passing with declared outputs and one failing, and left is asked of that checkout
- **THEN** left names the passing task's hash with that task, a pass and the files its archive holds, does not name the failing task, whose archive moon did not write, and runs no moon

#### Scenario: A task with no declared outputs

- **WHEN** moon runs a task that passes and declares no outputs, and left is asked
- **THEN** left names its hash with the task, a pass and no files, since its archive holds moon's logs alone

#### Scenario: A checkout that ran nothing

- **WHEN** left is asked of a checkout with no run report
- **THEN** it answers an empty list and runs no moon

#### Scenario: An archive removed after the run

- **WHEN** a task passes, its archive is removed from the outputs directory before left is asked, and moon holds no manifest of its hash
- **THEN** left does not name its hash

### Requirement: Left names a task that moon keeps by digest alone

Where moon holds no archive of the hash of a task that passed, left SHALL
look for its manifest in the places where report does, and SHALL name the
hash with the files that the manifest names. It SHALL leave the check of
the files' bytes to the pack, so one build whose bytes are gone stops no
other's push.

#### Scenario: A task kept by digest alone

- **WHEN** a task passes, and moon holds the manifest of its hash and no archive, in the checkout's store or in the one that worktrees share
- **THEN** left names its hash with the task, a pass and the manifest's files that are there

#### Scenario: A failed task with a manifest

- **WHEN** the run report records a task as failed, and moon holds a manifest of its hash
- **THEN** left does not name its hash

### Requirement: Ensure answers the outputs present, or refused naming those it could not make

Ensure SHALL answer the outputs present, or refused naming every output
whose task declared files the run left absent or whose task did not
run (74, C.3).

#### Scenario: An output whose task did not run

- **WHEN** ensure is asked for two outputs, and moon's run leaves the task of one of them not run
- **THEN** ensure is refused naming that output, and not the other

### Requirement: Only ensure runs moon

Every operation SHALL first read the repository's common git directory.
Ensure, the one operation that makes or replays an output, SHALL then
read moon's version before it runs a task. Report, left and restore SHALL
run no moon and read no version of it, so a host with no moon reads a
checkout and restores an output
(`a-publish-runs-no-build-tool@425b9e23a77d`).

#### Scenario: The reads run no moon

- **WHEN** moon is a program that keeps each asking, and an output is ensured, then reported, then left is asked of the revision's checkout, then the output is restored with the hash report answered
- **THEN** moon's record holds the version and the run that ensure asked, and nothing that report, left or restore asked

#### Scenario: Ensure reads the version first

- **WHEN** moon's version exits non-zero and ensure is asked for an output
- **THEN** ensure answers unreadable carrying moon's words, and moon runs no task

### Requirement: Restore takes an output from its rendered archive

Restore SHALL answer, for an output at a revision and a cache entry, the
entry's build identity, a pass, and the files that the archive of that hash
in moon's outputs directory holds outside `.moon/`, each written from the
archive into the revision's checkout over what is there, with no run of
moon. Where the directory holds no archive of the hash, or the archive
holds no file outside `.moon/`, restore SHALL answer absent naming the
output.

#### Scenario: An archive made on another host

- **WHEN** the archive of an output's task hash, made on another host, is placed in the outputs directory of the checkout the build is bound over, and restore is asked for that output at the revision with that hash, on a host with no moon
- **THEN** the output's declared files in the revision's checkout hold the bytes the other host's build wrote, and the answer names that hash, a pass and those files

#### Scenario: No archive of the hash

- **WHEN** restore is asked for an output with a hash of which the outputs directory holds no archive
- **THEN** the answer is absent naming the output, and nothing is written in the checkout

#### Scenario: An archive of logs alone

- **WHEN** the archive of the hash holds moon's logs and no other file
- **THEN** the answer is absent naming the output

### Requirement: Restore writes the files of its entry's bytes alone

Restore SHALL refuse an archive whose bytes are not those of the entry it is
given, naming both digests, before a file is written, and SHALL write each
file from the bytes that it compared.

#### Scenario: An archive of other bytes than the entry's

- **WHEN** the archive of the hash is written again with other files after its entry was rendered, and restore is asked with that entry
- **THEN** restore is refused naming the archive's digest and the entry's, and nothing is written in the checkout

### Requirement: Restore takes nothing of moon's store by digest

Restore SHALL answer absent naming the output where moon holds a manifest of
the hash and no archive, and SHALL write nothing: a manifest is the host's own
word, and nothing shows its files to be the bytes of the entry
(`a-pass-names-the-digest-of-each-file-its-check-made`).

#### Scenario: A manifest and no archive

- **WHEN** moon holds the manifest and the bytes of the hash and no archive, and restore is asked with an entry of that hash
- **THEN** the answer is absent naming the output, and the checkout holds what it held

### Requirement: Restore writes nothing outside the checkout

Restore SHALL refuse a build identity that is not a task hash, a
non-empty string of lower-case hexadecimal digits, naming it, before the
checkout is made, and an archive whose entry's path is absolute, leaves
the checkout or leads through a link in it, naming the entry; it SHALL
write nothing for either.

#### Scenario: A build identity with a path in it

- **WHEN** restore is asked with the build identity `../escape`
- **THEN** it is refused naming that build identity, and no file is written

#### Scenario: An entry that leaves the checkout

- **WHEN** the archive of the hash holds an entry `../outside.txt`
- **THEN** restore is refused naming that entry, and no file is written outside the checkout
