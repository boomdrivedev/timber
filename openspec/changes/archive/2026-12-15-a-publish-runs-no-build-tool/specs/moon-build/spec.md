## ADDED Requirements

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

Restore SHALL answer, for an output at a revision and a build identity,
that build identity, a pass, and the files that the archive of that hash
in moon's outputs directory holds outside `.moon/`, each written from the
archive into the revision's checkout over what is there, with no run of
moon. Where the directory holds no archive of the hash, or the archive
holds no file outside `.moon/`, restore SHALL answer absent naming the
output.

#### Scenario: An archive made on another host

- **WHEN** the archive of an output's task hash, made on another host, is placed in the outputs directory of the checkout the build is bound over, and restore is asked for that output at the revision with that hash, on a host with no moon
- **THEN** the output's declared files in the revision's checkout hold the bytes the other host's build wrote, and the answer names that hash, a pass and those files

#### Scenario: No archive of the hash

- **WHEN** restore is asked for an output with a hash whose archive the outputs directory does not hold
- **THEN** the answer is absent naming the output, and nothing is written in the checkout

#### Scenario: An archive of logs alone

- **WHEN** the archive of the hash holds moon's logs and no other file
- **THEN** the answer is absent naming the output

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

## MODIFIED Requirements

### Requirement: Report reads moon's own record

Report SHALL answer, for an output at a revision, the hash moon gave its
task as the build identity, a pass where moon ran it to success or from
its cache and a fail where it failed, and for a pass the files that the
archive of that hash holds outside `.moon/` and the revision's checkout
holds, with no run of moon (75, C.3). An output whose task moon has no record of there,
or whose passing task left no archive, SHALL be answered absent naming
the output.

#### Scenario: A failed task's report

- **WHEN** a task fails after writing its declared files, and its output is reported
- **THEN** report answers the task's hash, a fail and no files, since moon archives no task that fails

#### Scenario: Nothing ensured

- **WHEN** report is asked of an output at a revision no ensure has run moon for
- **THEN** the answer is absent naming the output

#### Scenario: A passing task's files

- **WHEN** a task passes, and its archive holds its declared file and moon's logs, and its output is reported
- **THEN** report answers the task's hash, a pass and the declared file alone, where the checkout holds it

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

### Requirement: Left reads moon's run report and outputs directory

Left SHALL answer, for a checkout, each task moon's run report in that
checkout records with a hash whose archive moon's outputs directory
holds, grouped by hash: the hash as the build identity, the tasks with
that hash, a pass, and the files the archive holds outside `.moon/` that
are there; it SHALL read nothing of timber's and run no moon (139, C.3).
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

- **WHEN** a task passes and its archive is removed from the outputs directory before left is asked
- **THEN** left does not name its hash
