# adapter-definitions Delta

## ADDED Requirements

### Requirement: An apply hands its runs the version's proof

Before its first run, an apply SHALL write the proof that the verified version
carries (`version-proof`) to a file in a folder of the apply's own, apart from
`{{files}}`. `TIMBER_PROOF` SHALL name that file by its absolute path, the same
for each run of the apply. The runs of timber's own code by role SHALL see it
too.

#### Scenario: The proof in an apply's run

- **WHEN** an apply of `1.2.0` has two runs
- **THEN** each sees `TIMBER_PROOF` naming one file whose `indexes` holds the digest in `TIMBER_INDEX`, and `TIMBER_FILES` names a folder that holds the version's files alone

#### Scenario: A read and an install

- **WHEN** a definition names a `read` and an `install`, and `TIMBER_PROOF` is set where timber runs
- **THEN** neither the read's run nor the installer sees a `TIMBER_PROOF`

### Requirement: An apply with no proof runs no program

Where the verified version carries an unread answer in its proof's place, or
the proof cannot be written, the apply SHALL answer unreadable, naming the
version's proof and carrying that answer's words, with no program run.

#### Scenario: A proof that could not be read

- **WHEN** the store could not answer the build records of one file of `1.2.0`
- **THEN** the apply answers unreadable naming the proof of `1.2.0`, with the store's words, and no program is run

## MODIFIED Requirements

### Requirement: A run sees the host's variables less those the definition drops

Each run SHALL see the host's variables but those `drop` names, each a
variable's name or a prefix ending `*`, and those named as a credential
of the installation; then the definition's `env`; then
the credentials; then, for an apply's run, `TIMBER_INDEX`,
`TIMBER_VERSION`, `TIMBER_TAG`, `TIMBER_FILES` and `TIMBER_AT`, set to
the values of their placeholders, and `TIMBER_PROOF` (118,
`timber-keeps-no-credential`).

#### Scenario: A host's own setting dropped

- **WHEN** a definition names `drop = ["ALCHEMY_*"]` and `env = { ALCHEMY_HOME = "{{scratch}}" }`, and timber runs with `ALCHEMY_PROFILE` and `ALCHEMY_HOME` set
- **THEN** each run sees no `ALCHEMY_PROFILE`, and `ALCHEMY_HOME` is the operation's own empty folder

#### Scenario: The version in an apply's variables

- **WHEN** the version `1.2.0` of the component `web`, at index `i2`, is applied
- **THEN** each run of the apply sees `TIMBER_INDEX` `i2`, `TIMBER_VERSION` `1.2.0` and `TIMBER_TAG` `web-v1.2.0`, and no run of the read sees any of them

#### Scenario: A credential of the job's own variables

- **WHEN** a job's own variables hold `CF_PRODUCTION`, and the installation names `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION" }`
- **THEN** each run sees `CLOUDFLARE_API_TOKEN` and no `CF_PRODUCTION`

### Requirement: An operation's folders are removed after it

The folders an operation makes, `{{scratch}}`, an apply's `{{files}}`
and the one that holds its proof, SHALL be removed once its last run
exits, whatever it answers.

#### Scenario: A failed apply's folders

- **WHEN** an apply's run fails
- **THEN** neither its `{{scratch}}` nor its `{{files}}` folder remains, nor the file that `TIMBER_PROOF` named
