# Spec Delta

## MODIFIED Requirements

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

### Requirement: Init actions' answer is readable by a program

With `--json`, `timber init actions` SHALL print one JSON document
naming which of the four answers it is: for an answer, the file's path,
whether it was written or left as timber writes it, and each
installation applied in CI with the credentials its store holds; for a
refusal, its words, a file left as it is naming its path and the line it
is left for. For a file left, its `next` and its words SHALL name the
command that writes the file asked for, with the branch as it was asked.

#### Scenario: A written file as JSON

- **WHEN** `timber init actions --json` writes the file for a policy whose installation `cache-darwin` applied in CI names `CACHIX_BOOMDRIVE`
- **THEN** it prints one JSON document naming ok, the path `.github/workflows/timber.yml`, that it was written, and `cache-darwin` with `CACHIX_BOOMDRIVE`

#### Scenario: A file left as JSON

- **WHEN** `timber init actions --json` leaves a file that differs at its line 3
- **THEN** it prints one JSON document whose `error` has the `kind` `refused`, the `next` `["timber init actions --force"]`, and `left` with the path, and line 3 with what it holds and what timber writes there, and exits 1

#### Scenario: A file left for another branch

- **WHEN** `timber init actions --branch trunk` leaves a file that differs, with `--json` and without
- **THEN** `next` is `["timber init actions --branch=trunk --force"]`, the text names that command, and running it writes the file that `timber init actions --branch trunk` writes where there is none

#### Scenario: A file left for a branch whose name starts with a dash

- **WHEN** `timber init actions --branch=-x` leaves a file that differs
- **THEN** `next` is `["timber init actions --branch=-x --force"]`, and running it writes the file that `timber init actions --branch=-x` writes where there is none

## ADDED Requirements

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
statement to sign and a record of the host or of a store SHALL keep the form
they have.

#### Scenario: A move in status

- **WHEN** `timber status --json` answers `beta` moved at 2026-01-01T00:00:02Z
- **THEN** the promotion at `beta`'s head holds `moved_at` `2026-01-01T00:00:02Z` and no `at`, and the answer's `asked_at` is text in UTC

#### Scenario: A cache entry kept

- **WHEN** `timber prune --json` keeps an entry pushed at 2026-01-01T00:00:00Z for thirty days
- **THEN** its value holds `pushed_at` `2026-01-01T00:00:00Z` and `expires_at` `2026-01-31T00:00:00Z`

#### Scenario: A move to sign

- **WHEN** `timber promote 0.2.0 --to stable --json` answers with a move for a member to sign
- **THEN** its `promotion` holds `moved_at` as text, and the `payload` of its `statement` holds the claim with `at` in seconds, as the claim is signed
