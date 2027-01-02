# installation-credentials Specification

## Purpose
How an apply gets each credential that an installation's target names:
by a SecretSpec name, through SecretSpec's Rust library, from the
installation's own store, for the one run, on a host and in a CI job
alike, with a keyed fingerprint of each for the signed report
(`timber-gets-each-credential-through-secretspec`).

## Requirements

### Requirement: A target names a credential by its SecretSpec name

A target's table SHALL name each credential by a SecretSpec name:
letters, digits and underscores, beginning with no digit. The name
`TIMBER_FINGERPRINT_KEY` SHALL be timber's own. A name of another form,
or timber's own, SHALL make desired, current, apply and `credentials`
unreadable naming the installation and the key, with the name's text in
no words, since it may be the credential
(`timber-gets-each-credential-through-secretspec@d5d0a6b47446`).

#### Scenario: A name that SecretSpec takes

- **WHEN** an installation names `credentials = { CLOUDFLARE_API_TOKEN = "CLOUDFLARE_SITES" }`
- **THEN** the target answers the credential `CLOUDFLARE_SITES`

#### Scenario: A name with a hyphen

- **WHEN** an installation names `credentials = { CLOUDFLARE_API_TOKEN = "cloudflare-sites" }`
- **THEN** apply answers unreadable naming the installation and `credentials`, says that a name is letters, digits and underscores, holds no `cloudflare-sites`, and runs no program

#### Scenario: timber's own name

- **WHEN** an installation names `credential = "TIMBER_FINGERPRINT_KEY"`
- **THEN** apply answers unreadable naming the installation and `credential`, and no program is run

### Requirement: SecretSpec reads each credential by a declaration timber builds

timber SHALL read each key through SecretSpec's Rust library, by a
declaration it builds from the policy: the project `timber`, the profile
`default`, each name that the installation's target table gives, and the
address and the sign-in of its place. It SHALL read no `secretspec.toml`,
and no variable of SecretSpec's SHALL choose a project, a profile, a scope
or a store
(`timber-gets-each-credential-through-secretspec@0b5dbea34b20`).

#### Scenario: No list in the repository

- **WHEN** the installation `live` of `site` names `CLOUDFLARE_SITES`, and the checkout holds a `secretspec.toml` that declares another project
- **THEN** SecretSpec is asked for `CLOUDFLARE_SITES` of the project `timber` and the profile `default`, and nothing of the file is read

#### Scenario: Another profile in the host's variables

- **WHEN** an apply runs on a host with `SECRETSPEC_PROFILE` and `SECRETSPEC_PROVIDER` set
- **THEN** neither changes which store or which profile is read

### Requirement: SecretSpec's keychain store is not in timber

timber SHALL be built with each store of SecretSpec's but its keychain
store, since a key kept on a machine is weir's to keep
(`a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec@d71dea200f4b`).

#### Scenario: SecretSpec's keychain store

- **WHEN** the installation's store is `keyring://`
- **THEN** apply answers unreadable naming the credential with SecretSpec's words, and no keychain is read through SecretSpec

### Requirement: Each read says its reason and its caller

Each read SHALL give SecretSpec the reason
`timber apply <component>/<installation>`, and the caller `timber` with
the operation `apply` and the resource `<component>/<installation>`, so
that SecretSpec's audit log keeps them.

#### Scenario: The audit log's line

- **WHEN** `live` of `site` is applied
- **THEN** SecretSpec's audit log names `CLOUDFLARE_SITES`, the reason `timber apply site/live` and the caller `timber`, and holds no value

### Requirement: A credential that cannot be read is unreadable, naming it and where timber looked

A credential the store does not hold, one of whitespace alone, or one
that SecretSpec cannot read SHALL answer unreadable, never refused or
absent, naming the credential, the installation and the store SecretSpec
read, with SecretSpec's own words where it gave any
(`an-apply-that-cannot-read-its-credential-changes-nothing@3d131708456e`).

#### Scenario: A credential the store lacks

- **WHEN** the vault `boomdrive-site-live` holds no `CLOUDFLARE_SITES`
- **THEN** apply answers unreadable naming `CLOUDFLARE_SITES`, `live` and that vault, and nothing is applied

#### Scenario: An empty credential

- **WHEN** the store gives a newline alone for `CLOUDFLARE_SITES`
- **THEN** apply answers unreadable naming `CLOUDFLARE_SITES`, and nothing is applied

#### Scenario: The store's tool not installed

- **WHEN** the store is 1Password and no `op` is on `PATH`
- **THEN** apply answers unreadable naming `CLOUDFLARE_SITES`, with SecretSpec's words on `op`

### Requirement: A fingerprint is keyed by a secret of the installation's store

A credential's fingerprint SHALL be the HMAC-SHA-256 of its name and its
value, keyed by `TIMBER_FINGERPRINT_KEY` of the installation's store, and
written `hmac-sha256:` and 64 hexadecimal digits. SecretSpec SHALL make
the key, 32 random bytes, where the store lacks it and takes a write. A
store that lacks the key and takes no write SHALL answer unreadable
naming the key and the store. The key SHALL be in no answer
(`each-report-names-a-fingerprint-of-each-credential-it-used@2453ac80da5c`).

#### Scenario: The first use

- **WHEN** a store that takes a write lacks the key, and its installation is applied twice with one credential
- **THEN** the first apply leaves the key in the store, and both name the same fingerprint

#### Scenario: Two installations

- **WHEN** two installations' stores each hold the same value for `CLOUDFLARE_SITES`
- **THEN** their fingerprints of it differ

#### Scenario: A vault whose token reads alone

- **WHEN** a job's token may only read a vault that lacks `TIMBER_FINGERPRINT_KEY`
- **THEN** apply answers unreadable naming `TIMBER_FINGERPRINT_KEY` and the vault, and nothing is applied

### Requirement: An apply reads each key at the address the policy gives

An apply SHALL read each key at the address of its installation's place, as
`[secrets]` at the landed head gives it and once it is held to the kept one
(`installation-apply`). It SHALL read no other place, and no entry of
SecretSpec's own file SHALL name one, on a host or in a CI job
(`timber-gets-each-credential-through-secretspec@0b5dbea34b20`).

#### Scenario: The site's place

- **WHEN** the policy's store is `onepassword+token://acme-{installation}`, and `live` of `site` names `CLOUDFLARE_SITES`
- **THEN** `CLOUDFLARE_SITES` is read from the vault `acme-site-live`

#### Scenario: An entry in SecretSpec's own file

- **WHEN** a host's own file of SecretSpec's names `site-live = "dotenv:///srv/other.env"` and a default provider, and the policy's store gives another address
- **THEN** each key is read at the policy's address, and neither of the file's is read

### Requirement: SecretSpec is handed the place's sign-in by its own name

Where `sign_in` names what opens the place, timber SHALL hand SecretSpec
each one's value under the name that `sign_in` gives, for the one read. A
sign-in so handed SHALL be used in place of any that the provider would
find by itself. A name that SecretSpec's provider does not take SHALL
answer unreadable with SecretSpec's words
(`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`).

#### Scenario: One sign-in

- **WHEN** `sign_in` is `["service_account_token"]`, the place is a 1Password vault, and the installation's sign-in is `ops_a`
- **THEN** the provider's program is run with the token `ops_a`

#### Scenario: Another in the variables

- **WHEN** the apply's own variables hold `OP_SERVICE_ACCOUNT_TOKEN=ops_b` beside that sign-in
- **THEN** the provider's program is run with `ops_a`, and never with `ops_b`

#### Scenario: A name the provider does not take

- **WHEN** `sign_in` is `["access_token"]`, and the place is a 1Password vault
- **THEN** apply answers unreadable naming the credential, with SecretSpec's words that name `access_token` and `service_account_token`, and nothing is applied

### Requirement: A job's sign-in comes from its variables

In a GitHub Actions job, timber SHALL take each name of `sign_in` from the
job's variable `TIMBER_SIGN_IN_<NAME>`, the name in capitals, which GitHub
fills from the installation's own secrets. It SHALL ask weir's store
nothing.

#### Scenario: A job's token

- **WHEN** a job applies `live` of `site` with `TIMBER_SIGN_IN_SERVICE_ACCOUNT_TOKEN` set, and `sign_in` is `["service_account_token"]`
- **THEN** SecretSpec opens the place with that value, and weir's store is not asked

### Requirement: A host's sign-in comes from weir's store

On a host, outside a CI job, timber SHALL read each name of `sign_in` from
weir's store, where `timber init` kept it on that host for the repository
and the installation, for the one read of an apply. A variable of the
host's SHALL not be read in its place
(`a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec@aea8219f2ebd`).

#### Scenario: What the setup kept

- **WHEN** `timber init` kept the sign-in `access_token` of `docs/live` on a host, and that host applies `docs/live`
- **THEN** SecretSpec opens the place with the value that was kept

#### Scenario: A variable of the host's

- **WHEN** a host's shell sets `TIMBER_SIGN_IN_ACCESS_TOKEN`, and weir's store holds no `access_token` for `docs/live`
- **THEN** apply answers unreadable, and the variable's value reaches no program that reads a key

### Requirement: A sign-in that is missing is unreadable, and nothing is asked

Where a name of `sign_in` has no value where the apply runs, or one of
whitespace alone, apply SHALL answer unreadable naming the credential, the
installation, the sign-in, where timber looked for it, and `timber init`.
SecretSpec SHALL not be asked, so no session of a person's or of the
machine's is used in its place
(`an-apply-that-cannot-read-its-credential-changes-nothing@3d131708456e`).

#### Scenario: A job with none

- **WHEN** a job applies `live` with `TIMBER_SIGN_IN_SERVICE_ACCOUNT_TOKEN` empty and `OP_SERVICE_ACCOUNT_TOKEN` set
- **THEN** apply answers unreadable naming `CLOUDFLARE_SITES`, `TIMBER_SIGN_IN_SERVICE_ACCOUNT_TOKEN` and `timber init`, the provider's program is not run, and nothing is applied

#### Scenario: One of two on a host

- **WHEN** `sign_in` is `["role_id", "secret_id"]`, and weir's store holds the first alone for `docs/live`
- **THEN** apply answers unreadable naming `secret_id` and weir's store, and SecretSpec is not asked

### Requirement: A place with no sign-in is opened by the provider's own session

Where `sign_in` is empty, timber SHALL hand SecretSpec no sign-in and look
for none. The provider SHALL open the place as it does by itself, by the
session, the role or the variables that the host or the job has, which
timber SHALL leave as they are.

#### Scenario: A role of the machine's

- **WHEN** the policy holds `store = "awssm://eu-west-1"` and `sign_in = []`, and a host applies with `AWS_PROFILE` set
- **THEN** the process in which SecretSpec reads has that `AWS_PROFILE`, and weir's store is asked for no sign-in

#### Scenario: A file

- **WHEN** the policy holds `store = "dotenv:///srv/keys/{installation}"` and `sign_in = []`
- **THEN** each key is read from the installation's file

### Requirement: timber names no provider and no provider's variable

No code of timber SHALL name a provider of a repository's keys, or a
variable that a provider reads. An address of another provider SHALL need
no change of timber
(`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`).

#### Scenario: Two providers

- **WHEN** a repository's `[secrets]` moves from a 1Password vault with `sign_in = ["service_account_token"]` to a Vault mount with `sign_in = ["role_id", "secret_id"]`, and `timber init` ran after
- **THEN** the same timber hands SecretSpec the two sign-ins by those names, and reads each key from the mount

### Requirement: The sign-in reaches SecretSpec's read alone

A sign-in SHALL reach the one process in which SecretSpec reads, and the
provider's own program that SecretSpec runs. In a job, timber SHALL take
every variable `TIMBER_SIGN_IN_*` out of its own before it runs any
program. A sign-in SHALL be in no argument, no file, no answer and no
variable of any other program (`timber-keeps-no-credential@9f1fbdd83602`).

#### Scenario: The target's tool sees no sign-in

- **WHEN** a job with `TIMBER_SIGN_IN_SERVICE_ACCOUNT_TOKEN` set applies an installation through a stand-in tool
- **THEN** the provider's program sees the token, and no run of the target's tool or of git holds its value or its variable

#### Scenario: A host's sign-in

- **WHEN** a host's apply reads the sign-in of `docs/live` from weir's store
- **THEN** no run of the target's tool sees it, and no argument of any program holds it

### Requirement: No answer and no record repeats a key that timber read

Each answer, each record of the store and each signed report SHALL hold `<secret>` in
the place of each key, sign-in and job's token that timber read, in a job and on a
computer alike (`no-tool-repeats-a-secret-or-a-private-name`): the whole, each of its
lines, and each of these as JSON, Base64 and an address write it, where it has four
characters or more. What a place's store says of a failed read SHALL hold none either.
What a program shows by itself at a person's terminal stays its own.

#### Scenario: A tool that repeats its key in its error

- **WHEN** the target's tool is handed the key `00aa11bb22cc33dd44ee55ff66778899` and fails with `the key 00aa11bb22cc33dd44ee55ff66778899 is not taken`
- **THEN** the answer, as text and as JSON, says `the key <secret> is not taken`, and the drive's store holds no part of the key

#### Scenario: A store that repeats a sign-in

- **WHEN** the place's store fails at the second of two keys, and its words hold the first key and the place's sign-in
- **THEN** the answer and the run's end hold `<secret>` in the place of each

### Requirement: A tool's facts are read before a key is taken out

timber SHALL read a fact from what a tool printed before it takes a key out of it: the
time that an installation converged, and that nothing is there yet. A time of RFC 3339
SHALL stay as the tool gave it, whatever key stands in it.

#### Scenario: A key that stands in the tool's time

- **WHEN** a credential is `2026`, and the target's tool says that the version converged at `2026-11-05T09:00:00Z`
- **THEN** the report is signed with that time, and the exit is 0

#### Scenario: A key that stands in the words for an empty place

- **WHEN** a credential is `1000`, and wrangler fails with `[code: 10007]`
- **THEN** nothing is live there yet, and the first deploy goes on

### Requirement: A key of fewer than four characters is not hidden

A key, a sign-in or a job's token of fewer than four characters, such as `1` or `443`,
is in too many words: timber SHALL leave it in each answer and record, and ask for no
mask of it. Where timber reads one for an apply, it SHALL say once, on standard error
and with the key's name: `This key is shorter than four characters. Timber can't keep
it out of its words.`

#### Scenario: A port

- **WHEN** the credential `PORT` is `443`, and the target's tool fails with `no route to port 443`
- **THEN** the answer holds the tool's words as they are, and standard error holds one line that names `PORT` and never its value

### Requirement: A job has each key masked before a program has it

In a GitHub Actions job, timber SHALL have its action mask each line, of four characters
or more, of each key of the installation's place before it hands a key to any program.
Where the action does not answer `masked` within ten seconds, the apply SHALL be
unreadable and hand on no key. timber SHALL print no key
(`no-tool-repeats-a-secret-or-a-private-name`). It leaves the job's own token, which
GitHub masks. On a computer it SHALL ask for nothing.

#### Scenario: No answer

- **WHEN** the action closes the socket, answers another word or says nothing for ten seconds
- **THEN** the apply names the key and what went wrong, never its value, and no program of the target runs

#### Scenario: The same key on a computer

- **WHEN** a kind applies the same installation on a computer
- **THEN** timber asks for no mask, and the tool runs

### Requirement: A key of more lines is masked whole in Base64 too

Of a key of more lines than one, timber SHALL have masked the Base64 of the whole too,
which is that of no line: with the line's end that the key ends with, and without. A
line of fewer than four characters SHALL get no mask of its own there.

#### Scenario: A key of two lines

- **WHEN** a job reads a key whose value is `made` and `up-b` on two lines, with no line's end after them
- **THEN** timber asks for a mask of `made`, of `up-b` and of `bWFkZQp1cC1i`, and the target's tool runs only after each is answered

#### Scenario: A key in JSON

- **WHEN** a job reads a key that is JSON over several lines, the first of them `{`
- **THEN** timber asks for no mask of `{`, which would put `***` all over the log

### Requirement: timber and its action speak of a mask over a socket of their own

The action SHALL start timber with an open stream socket and give its number, in
decimal, in the variable `TIMBER_MASKS_FD`. For each text to mask timber SHALL write `mask `,
the text in Base64 with its padding, and a newline, one at a time. The action SHALL
answer `masked` and a newline once it gave GitHub the mask. timber SHALL take the
variable out of its own variables and close the socket for every program it starts.

#### Scenario: A mask asked for

- **WHEN** a key is `made-up`
- **THEN** timber writes `mask bWFkZS11cA==` and a newline, and goes on once it read `masked` and a newline

#### Scenario: A program that timber starts

- **WHEN** the target's tool runs
- **THEN** it has neither the variable nor the socket

### Requirement: A job whose action can mask no key reads none

Where a job has no `TIMBER_MASKS_FD`, or one that names no open socket, an apply of an
installation with a key SHALL be absent before the place is asked, and SHALL say
how to update the action and how to ask for the deploy once more. No timer tries its
start again, since no wait makes an older action newer
(`a-refused-apply-starts-again-only-on-a-new-fact`). A key that a log showed can't be
taken back. An apply with no key of a place SHALL go on.

#### Scenario: An older action

- **WHEN** a job's action sets no `TIMBER_MASKS_FD`, and the policy names a key for `live`
- **THEN** the apply names `TIMBER_MASKS_FD` and `timber init actions --force`, exits 4, its start ends `absent`, and neither the place nor the target's tool is asked anything

### Requirement: A GitHub release's credential in a job is the job's own token

The credential of a `github_release` target that `github-actions` runs
SHALL be the job's own token, read from the job's variable of the
credential's name and not through SecretSpec, with no fingerprint. With
none there, or outside a job, apply SHALL answer unreadable naming the
credential and that GitHub gives it to a job
(`a-github-release-target-runs-gh-with-a-token-read-at-use@6911c2c07610`).

#### Scenario: A release in a job

- **WHEN** a job applies `github` with `TIMBER_RELEASES` set to the job's token, and the policy holds no `[secrets]`
- **THEN** the release is made with that token, and SecretSpec is asked nothing

#### Scenario: The same installation by hand

- **WHEN** a person applies `github`, run by `ci = "github-actions"`, on their own machine
- **THEN** apply answers unreadable naming `TIMBER_RELEASES` and that it is the job's own token, and nothing is applied

#### Scenario: A release table with no credential, by hand

- **WHEN** a person applies `cli/github`, run by `ci = "github-actions"`, on their own machine, and its table names no `credential`
- **THEN** apply answers unreadable naming `TIMBER_GITHUB_TOKEN` and that it is the job's own token, and nothing is applied

### Requirement: A release in a job that names no credential takes the job's token by timber's name

Where `github-actions` runs a `github_release` target whose table names no
`credential`, and the repository defines no `github_release` of its own,
its credential SHALL be `TIMBER_GITHUB_TOKEN`, the job's own token. Where
anything else runs it, the table SHALL name its `credential`, and one
missing SHALL be unreadable naming the installation and `credential`
(`a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys`).

#### Scenario: A release table with no credential in a job

- **WHEN** a job with `TIMBER_GITHUB_TOKEN` set to its own token applies `cli/github`, whose table names no `credential`, and the policy holds no `[secrets]`
- **THEN** the release is made, each run of `gh` has the token in `GH_TOKEN` and no `TIMBER_GITHUB_TOKEN`, and SecretSpec is asked nothing

#### Scenario: A release table with no credential on a host

- **WHEN** `[integrations.github.releases.cli]` names `runs = { kind = "timber/apply" }` and no `credential`
- **THEN** `timber check` is refused naming `cli/github` and `credential`

#### Scenario: A credential that the table names

- **WHEN** `github-actions` runs `cli/github`, whose table names `credential = "CLI_RELEASES"`
- **THEN** its credential is `CLI_RELEASES`, set by the job to its own token

### Requirement: An apply gets the same credentials whatever runs it

An apply that a kind runs on a computer SHALL get each credential as one in a
GitHub Actions job does: by the name that the installation gives it, from the one
place that `[secrets]` gives, for the one run. Only where the sign-in and the kept
address come from SHALL differ, as the requirements on a job's and a host's say
(`an-apply-reads-its-credentials-the-same-way-wherever-it-runs`,
`timber-gets-each-credential-through-secretspec`, `timber-keeps-no-credential`).

#### Scenario: One policy, applied both ways

- **WHEN** one policy's `live` names `credentials = { CLOUDFLARE_API_TOKEN = "CLOUDFLARE_SITES" }`, and it is applied once in a job and once by the words of `timber/apply@1` on a computer
- **THEN** the target's tool is handed `CLOUDFLARE_API_TOKEN` with the same value both times, and both reports name the same fingerprint of `CLOUDFLARE_SITES`

#### Scenario: One credential missing

- **WHEN** the place holds no `CLOUDFLARE_SITES`, and the same policy is applied both ways
- **THEN** both answer unreadable in the same words, which name `CLOUDFLARE_SITES`, `live` and the place, and neither runs the target's tool or signs a report

### Requirement: A computer's own variables give no credential

An apply on a computer SHALL take no value of the computer's own variables for a
credential or a sign-in that the policy names
(`an-apply-reads-its-credentials-the-same-way-wherever-it-runs`).

#### Scenario: A computer with values of its own

- **WHEN** the kind applies `live` on a computer whose own variables `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_SITES` and that of the place's sign-in hold other values
- **THEN** the place is opened by the sign-in that `timber init` kept, and the target's tool is handed the place's value; and where the place holds no `CLOUDFLARE_SITES`, the apply is unreadable and runs no tool
