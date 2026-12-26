# Spec Delta

## MODIFIED Requirements

### Requirement: A component that declares no outputs asks the build nothing

A publish of a component that declares no outputs SHALL ask the build
seam nothing, and SHALL resolve and render no build's cache entry,
whatever verdicts the landing carries; it SHALL offer the version with its
notes (`a-publish-runs-no-build-tool@425b9e23a77d`). The signed results
that the landing names SHALL be read all the same, for the version's link.

#### Scenario: No outputs and no verdicts

- **WHEN** the one component declares no outputs, and a revision landed with no verdicts is published
- **THEN** the fake build records no call, and the version is offered

#### Scenario: No outputs and passing verdicts

- **WHEN** the one component declares no outputs, and a revision landed with passing verdicts whose entries the store holds is published
- **THEN** the fake build records no call, no cache name is resolved, and the version is offered

## ADDED Requirements

### Requirement: A release takes each result that its landing names by its hash

Where the landing commit names signed results, a publish SHALL ask the
store for each by its hash, once, and its verdicts SHALL be the named
check's in each, and no other. A check that it does not name has no
verdict. It SHALL ask the landing for no verdict, compare no revision with a result's, since the
landing commit says that the result counts, and ask the build for no
ensure and no report.

#### Scenario: A version from two named results

- **WHEN** a landing names a result for each of two outputs' tasks, and the store holds both and their files
- **THEN** the version is published with each output's bytes from the entry at the digest in its result, and the fake build records no ensure and the fake landing no asking for verdicts

#### Scenario: A result of an earlier combination

- **WHEN** a landing names a result that an earlier landing named too
- **THEN** the publish takes it, whatever combination it says it ran on

#### Scenario: Another check of the same run

- **WHEN** the named result also holds a pass of `web:lint`, which no line names
- **THEN** the publish has no verdict of `web:lint`

### Requirement: A named result is taken only where it says what the line says

A publish SHALL take a named result only where its bytes give the hash,
where they say that the named check ran and passed on the named system and
made at least one file, and where a signer that the policy names for the
check, at the judging revision, made it
(`a-claim-counts-only-through-a-signer-the-policy-names`). Any other SHALL
refuse each version of the landing, naming the check, the hash and why,
before a name is claimed.

#### Scenario: A result that says something else

- **WHEN** the bytes give another hash, or say another system, no result of the check, a fail of it, or a pass of it with no file
- **THEN** the publish is refused naming the check and the hash and saying which, and no tag is claimed

#### Scenario: A signer that the policy does not name

- **WHEN** a result's signature is good and its signer is in no listing of the policy, or in none for the check
- **THEN** the publish is refused naming the check and the hash, and no tag is claimed

### Requirement: A lost result refuses the release with its repair

Where the store lacks a named result, a publish SHALL refuse each version
of the landing, a component's with no output among them, naming the check,
the hash and the whole command that makes the result again, before a name
is claimed and with nothing packed or offered.

#### Scenario: A result the store lacks

- **WHEN** a landing of `bolt/x` names a result of `web:dist` that the store does not hold
- **THEN** the publish is refused naming `web:dist`, the hash and the landing's command, and saying that the next landing must come within 7 days of its run, no tag is claimed, and the store records no put

#### Scenario: Another component's result

- **WHEN** the result that is gone is of a check that no output of the component names
- **THEN** the component's version is refused all the same, since its link names each verdict of the landing

### Requirement: A lost file refuses the release with its repair

Where the store lacks, at each digest that a named result gives for an
output's check, the entry of the check's build, a publish SHALL refuse the
version, naming the check, the result's hash, the file's digest and the
command that makes both again. A file that the result names for another
check SHALL refuse nothing.

#### Scenario: The output's file is gone

- **WHEN** the store holds the result of `web:dist`, and other bytes or none under the build's names
- **THEN** the publish is refused naming `web:dist`, the result, the file's digest and the command, and nothing is claimed or offered

#### Scenario: Another check's file is gone

- **WHEN** the same result names a file for `web:docs` that the store lacks, and no output is of `web:docs`
- **THEN** the version is published

### Requirement: A landing that says nothing of its results is refused after one that does

Where the landing says nothing of signed results, and an earlier landing
of the branch does, a publish SHALL refuse each version of the landing,
naming both revisions and saying that an older sluice made it, whatever
`refs/sluice/runs` holds, before a name is claimed.

#### Scenario: A landing of an older sluice

- **WHEN** the landing before names results, or says that it has none, and this one says nothing of them
- **THEN** the publish is refused naming both, the build is asked nothing, and no tag is claimed

#### Scenario: A landing that names one check of two

- **WHEN** a landing names a result of `web:dist` and none of `web:docs`, which an earlier landing named, and an output is of `web:docs`
- **THEN** that output is answered as one that no verdict names is

#### Scenario: A landing with no check that makes files

- **WHEN** the landing says that it has no result
- **THEN** it is published as a landing that carries no verdicts, and `refs/sluice/runs` is not read

### Requirement: A result in a root that the repository left is copied

Where the bound root lacks a result that the landing names, a publish
SHALL read it from each root that the repository left, the newest first,
and, where it takes the result, put each file that it names and that root
holds, and then the result, into the bound root. It SHALL copy no other
cache entry, and change nothing in the root left.

#### Scenario: The first landing after a rename

- **WHEN** a renamed repository's landing names a result that only the root left holds, with its file
- **THEN** the version is published, and the bound root holds the file and then the result, each at its own digest

#### Scenario: A result that no root holds

- **WHEN** neither the bound root nor a root left holds a named result
- **THEN** the publish is refused as for any lost result, and nothing is copied

#### Scenario: A result that is not taken

- **WHEN** the root left holds the result, and its signer is none that the policy names
- **THEN** the publish is refused, and nothing is copied

### Requirement: A carry passes over a landing that names signed results

After a move of the store, the carry SHALL take no cache entry of a newest
landing whose commit has a line of signed results, or that comes after one
that has. It SHALL ask that landing for no verdicts, and SHALL carry each
other newest landing's entries as before.

#### Scenario: A bolt whose landing names a result

- **WHEN** a publish of `main` binds another store than the newest record names, `main`'s landing has no line, and `bolt/x`'s newest landing names a result
- **THEN** `main`'s entries are carried, the answer names nothing of `bolt/x`'s, and the bound store holds none of its files

### Requirement: A landing from before the first line is read the old way

Where no landing of the branch up to it says anything of signed results, a
publish SHALL take the verdicts that the landing recorded, as before a
landing named results, and SHALL ask the store for no signed result.

#### Scenario: An old landing published again

- **WHEN** a landing with no line, whose signed run is under `refs/sluice/runs`, is published
- **THEN** it gives the version, the index and the artifacts that it gave before

### Requirement: A named result is carried as its signer wrote it

A version's provenance and link SHALL carry each named result as any other
verdict: its envelope byte for byte, under the name that the policy gives
its signer, with the store name it was read by as where it was found
(`timber-signs-only-what-its-own-party-observed`).

#### Scenario: A consumer's check of the version

- **WHEN** a version published from a named result is verified under an acceptance that requires the verdict of its output's task
- **THEN** the verdict counts, with no landing, no `refs/sluice/runs` and no signed result in the store asked
