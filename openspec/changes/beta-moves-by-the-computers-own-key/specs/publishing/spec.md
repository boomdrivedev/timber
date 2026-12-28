# Spec Delta

## ADDED Requirements

### Requirement: A publish takes the result that its landing commit names

Where the landing commit names signed results for an output's check, a publish
SHALL take the output's build and file only from a recorded pass that is one
of them, by its digest, and that counts by the policy at the judging revision.
Where none is recorded, counts and pushed a file, the version SHALL be refused
naming the output, the check and each digest named, and nothing is offered. A
commit that names none for the check leaves the choice as it was.

#### Scenario: Two passes that count

- **WHEN** two passes of `site:release` that count are recorded, and the landing commit names the second
- **THEN** the publish packs the file that the second names

#### Scenario: The named result is not recorded

- **WHEN** the landing commit names a digest for `site:release` that no recorded pass has
- **THEN** the publish is refused naming the output, `site:release` and that digest, and nothing is offered

#### Scenario: The named result is not recorded, beside a stray ref

- **WHEN** the landing has no verdict, its commit names a digest for `site:release`, and a signer's ref points at no commit
- **THEN** the publish is refused naming the output, `site:release`, that digest and the ref, and the build is asked for nothing

#### Scenario: The named result does not count

- **WHEN** the named pass was signed by a key that the judging revision's policy does not list for `site:release`
- **THEN** the publish is refused saying why that pass does not count, and another pass that counts is not taken in its place

### Requirement: A provenance names the signed result that its file came from

Where the landing commit names a signed result, each output's provenance SHALL
name the check that made the output and, where the commit names a result for
that check, the digest of the result and of the file taken from it, and SHALL
carry that result as made. Where the commit names none, the provenance SHALL
name neither check nor result.

#### Scenario: A result named

- **WHEN** a version is published from a landing whose commit names a result for `site:release`
- **THEN** the site's provenance names `site:release`, that result's digest and the file's digest, and carries the result's envelope byte for byte

#### Scenario: No result named

- **WHEN** a version is published from a landing whose commit names none
- **THEN** no provenance of the version names a check that made its output, or a signed result

#### Scenario: A check that the commit does not name

- **WHEN** the commit names a result for `cli:dist` alone, and the site is made by `site:release`
- **THEN** the site's provenance names `site:release` and no result

### Requirement: Each provenance states its executor

Each provenance that a publish signs, an output's and the notes' alike, SHALL
state in its signed body the executor that made it: the name of the signer
that the publish signs as, and that the executor was not confined. A publish
SHALL state no confined executor, whatever machine it runs on, and SHALL name
no host (`a-channels-policy-says-which-executors-it-trusts`).

#### Scenario: A computer's publish

- **WHEN** a host that signs as `studio` publishes `0.2.0`
- **THEN** the provenance of each output and of the notes states the executor `studio`, not confined

#### Scenario: A workflow's publish

- **WHEN** a workflow's run that signs as `main` publishes `0.2.0`
- **THEN** each provenance states the executor `main`, not confined, in the same form
