# Spec Delta

## MODIFIED Requirements

### Requirement: A run says whether it pushed its files

A run in which a result names a file MAY say in `pushed` whether it pushed
them, and one signed before its push says nothing. A run whose results
name none SHALL have no `pushed`, and a record with one SHALL be
unreadable, naming the record and saying so. In a record under
`refs/sluice/runs`, a file's digest SHALL count only where `pushed` is
true.

#### Scenario: Files with no word of the push

- **WHEN** a run under a signer's ref names a file and has no `pushed`
- **THEN** the record reads, and its verdicts carry no file's digest

#### Scenario: A push of no file

- **WHEN** a run names no file and has `pushed`, true or false
- **THEN** the record is unreadable, saying that the run names no file and says whether it pushed them

## ADDED Requirements

### Requirement: A landing commit names a signed result in its line

The landing SHALL read each `Sluice-Signed-Result` trailer of a landing
commit, by git's trailer rules, as `<check>@<system> sha256:<64 lowercase
hex digits>`, split at the last `@`, and answer them in the commit's order. The one
value `none` SHALL be an empty set: no required check makes files. It SHALL
read no ref, no remote and no record of sluice's for them.

#### Scenario: Two systems of one check

- **WHEN** a landing commit has the line `cli:build@linux-x64 sha256:` with one hash and `cli:build@darwin-arm64 sha256:` with another
- **THEN** the landing answers two results of `cli:build`, each with its system and hash

#### Scenario: No check that makes files

- **WHEN** a landing commit has the line `Sluice-Signed-Result: none`
- **THEN** the landing answers that it names no result, and not that it says nothing of them

#### Scenario: No answer from the remote

- **WHEN** the remote does not answer, and the repository holds a landing commit with one line
- **THEN** the landing answers that result

### Requirement: A line in another form is unreadable

A landing commit with a `Sluice-Signed-Result` line in another form, with
two lines of one check on one system, or with `none` beside another line,
SHALL be unreadable, naming the
commit and the line, never a landing that names no result
(`absent-refused-and-unreadable-are-three-answers`).

#### Scenario: A line that names no hash

- **WHEN** a landing commit's line is `cli:build@linux-x64`, `cli:build sha256:` and a hash, or has a hash of 63 digits or with an uppercase one
- **THEN** the answer is unreadable, naming the commit and that line

#### Scenario: One check twice

- **WHEN** two lines of a landing commit name `cli:build@linux-x64`
- **THEN** the answer is unreadable, naming the commit and `cli:build@linux-x64`

#### Scenario: None beside a result

- **WHEN** a landing commit has the line `none` and a line of `cli:build@linux-x64`
- **THEN** the answer is unreadable, naming the commit

### Requirement: A landing with no line after one with a line is told apart

Where a landing commit has no `Sluice-Signed-Result` line, the landing
SHALL answer the newest landing commit before it, on its first-parent
line, that has one of any value, or that none has. Only landing commits
SHALL count.

#### Scenario: An older sluice lands

- **WHEN** a landing has a line, `none` or a result's, and the next landing has none
- **THEN** the landing answers for the second that it says nothing of its results, naming the first

#### Scenario: An owner's commit with a line

- **WHEN** a commit that is no landing commit carries a line, and the landing after it has none
- **THEN** the landing answers that no landing says anything of results

### Requirement: A stored result is read in both of sluice's forms

The landing SHALL read the bytes of a signed result as it reads a run
record: a DSSE envelope, or a Sigstore bundle that holds one, over the
in-toto statement of one run. It SHALL answer each result that ran in it
with the digests of the files that it names, whatever `pushed` says or
does not say, and leave out each that was replayed.

#### Scenario: A host's and a pool's result

- **WHEN** a run with no `pushed`, whose `cli:build` passed and names one file, is read as a bare envelope and as the bundle around it
- **THEN** both give `cli:build` with its key, its pass, that file's digest and the run's system, and the bundle's signature carries the bundle whole

#### Scenario: A replayed result

- **WHEN** the run's `site:archive` was replayed
- **THEN** the answer has no `site:archive`

#### Scenario: A statement that is no run's

- **WHEN** the envelope holds a statement of another predicate type
- **THEN** the answer is unreadable, naming that type

### Requirement: The command that makes a result again is sluice's

The landing SHALL give the command as `sluice check <commit> --check
<check> --again`, with the commit's full id, and with `--branch <branch>`
unless the repository's copy of the remote names that branch its default
one. Where the repository does not know the default branch, the command
SHALL name the branch, which is right for any.

#### Scenario: The default branch

- **WHEN** `refs/remotes/origin/HEAD` names `main`, and the command is asked for `cli:build` at a landing of `main`
- **THEN** it is `sluice check <commit> --check cli:build --again`

#### Scenario: A bolt

- **WHEN** the command is asked for `cli:build` at a landing of `bolt/x`
- **THEN** it ends with `--again --branch bolt/x`

#### Scenario: A clone that names no default branch

- **WHEN** the repository has no `refs/remotes/origin/HEAD`, and the command is asked at a landing of `main`
- **THEN** it ends with `--again --branch main`
