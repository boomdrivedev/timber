# Design

## Context

See proposal.md for why. The design rests on these accepted claims:

- `timber-gets-each-credential-through-secretspec@d5d0a6b47446`
- `timber-keeps-no-credential@9f1fbdd83602`
- `a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec@d71dea200f4b`
- `an-apply-that-cannot-read-its-credential-changes-nothing@3d131708456e`
- `each-report-names-a-fingerprint-of-each-credential-it-used@2453ac80da5c`
- `a-targets-credential-is-a-file-the-host-names@3cbffe84a71c`
- `a-changed-credential-reaches-a-waiting-installation-by-a-signed-move@d88e5d14d85c`,
  for the fingerprint's key.

What stands: `Target::credentials` answers the names an installation's
table gives. `bindings::Credentials` maps each name to a path, and each
target profile holds that map and reads the file through
`profiles/target/token.rs`. `core::apply` asks desired, current, apply
and report. `profiles/run.rs`'s `Tool` runs every program with timber's
variables less a drop list.

SecretSpec 0.22.0, read in its source and compiled into timber:

- It takes a store's token from the store's own variable in its own
  process. 1Password's store runs `op` with it.
- Its order for a store is the one set in code, then
  `SECRETSPEC_PROVIDER`, then its file's default. An alias of its file
  resolves in code too.
- `env` is a store that reads the process's variables and takes no write.
- `Generation::hex()` makes a missing secret and writes it to its store.
  The store `null` lets one be made and kept nowhere.
- With every store but the keychain's it compiles beside timber's crates
  with no OpenSSL.

## Goals / Non-Goals

**Goals:** the claims' behaviour on a host and in a job through one path;
no token or credential in a variable of a program that is not its own.

**Non-Goals:** those that proposal.md names as out of scope.

## Decisions

### 1. The core reads the credentials once, and hands them to the target

`timber-seams` gets `CredentialName::of(text)`, which takes SecretSpec's
form alone and refuses `TIMBER_FINGERPRINT_KEY`; `Secret`, bytes wiped on
drop whose debug form is `Secret(..)`; `Fingerprint`; and `Given`, each
name's `Secret` and `Fingerprint`. `Seams` gets
`credentials: Box<dyn Credentials>`, whose one act is
`read(&Installation, &[CredentialName]) -> SeamResult<Given>`. It is no
seam of the statement's, so its answers name `Seam::Host` and the profile
`secretspec`. `Target::current`, `apply` and `report` each take `&Given`.

`core::apply` asks `credentials`, then `read` where a name was answered,
after desired and before current, since current runs the target's tool.
A refused head reads nothing. Each profile's own read goes away, so no
target can start its tool with part of its credentials.

Not taken: each target reads its own, as now. The rule would then be kept
in each profile, and the core could not name the fingerprints.

### 2. SecretSpec runs in a process of timber's own binary

SecretSpec reads a store's token from its process's variables, and
timber's process has threads by then, so setting a variable there is a
race and leaks to each program timber runs. So `read` runs timber's own
executable again, as `timber __read-credentials`, through `Tool::fed`.

- Standard input: one JSON object of the store, as an alias or an
  address, whether a job asks, the component, the installation and the names.
- Variables: timber's own, less `SECRETSPEC_PROVIDER`,
  `SECRETSPEC_PROFILE`, `SECRETSPEC_SCOPE`, `SECRETSPEC_REASON`,
  `OP_CONNECT_*` and `OP_SESSION_*`, 1Password's other ways to sign in,
  and each variable of decision 4's table, then the store's one variable
  set. Where the store is `env`, a variable that is a credential's own
  name stays, since the store is those variables.
- SecretSpec's own file: SecretSpec's library reads it whenever it is
  made, and has no way to be told not to. In a job, the reader makes it
  with `HOME` and `XDG_CONFIG_HOME` at an empty folder and
  `XDG_STATE_HOME` at the job's own, so the audit log stays in its place.
  It sets the job's own back before it reads, so a store's tool sees
  them. The reader has one thread then, so the change is no race.
- Standard output: one JSON object, each name's value in base64 with its
  fingerprint, or what could not be read, where SecretSpec looked, as its
  credential-free address, and its words.

`main` asks `credentials::reader::maybe_read()` before it parses its
command line, and the word is in no help. The fingerprint's key never
leaves that process.

Not taken: `std::env::set_var` around the read, for the race. Not taken:
the `secretspec` program, since the claim names the library.

### 3. The declaration

`Spec::builder("timber")`, the profile `default`, each name
`Secret::required`, the store set by `set_provider`, the profile set, the
ambient scope ignored, the reason `timber apply <component>/<installation>`
and the caller `timber`, `apply`, `<component>/<installation>`. Each name
is read by `resolve_named_bytes_read_only`, in order, and the key last, by
`resolve_named_bytes`, so nothing is made where a credential is missing.
In 1Password a credential's item is thus
`secretspec/timber/default/CLOUDFLARE_SITES`, unless the store's address
gives another form.

### 4. Where the store and its token come from

A process whose `GITHUB_ACTIONS` is `true` is a job, as `JobSync` reads
it. Every other process is on a host.

- **Host:** the store is the alias `<component>-<installation>`, the
  claim's own `site-live`, which timber looks up in `[defaults.providers]`
  of SecretSpec's file first, so a missing entry never falls to a default.
  SecretSpec's library gives no reader of that file, so timber reads the
  one entry itself, at the place SecretSpec keeps it. The entry is an
  address, or a table of `uri` and SecretSpec's `ref` alone. One with a
  `cache` would keep the credential on the host, one with a `fallback` is
  more than one store, and one with `credentials` takes its token from
  elsewhere than weir's store, so each is unreadable.
- **Job:** the store is `SECRETSPEC_PROVIDER`. `main` removes that store's
  token variable from its own variables before any thread or program
  starts, and keeps it in memory for `read`. A name with no colon, such as
  `env`, is given to SecretSpec as `env://`, which is never an entry of
  its file.

One table maps a store's scheme to its token's variable:

| Store | Variable |
|---|---|
| `onepassword`, `onepassword+token`, `op` | `OP_SERVICE_ACCOUNT_TOKEN` |
| `bws` | `BWS_ACCESS_TOKEN` |
| `bw` | `BW_SESSION` |
| `doppler` | `DOPPLER_TOKEN` |
| `infisical` | `INFISICAL_TOKEN` |
| `vault` | `VAULT_TOKEN` |
| `openbao` | `BAO_TOKEN` |
| `cloudflare` | `CLOUDFLARE_API_TOKEN` |
| `scaleway` | `SCW_SECRET_KEY` |
| `kdbx` | `SECRETSPEC_KDBX_PASSWORD` |
| `age` | `AGE_IDENTITY` |
| `fly` | `FLY_ACCESS_TOKEN` |
| `dashlane` | `DASHLANE_SERVICE_DEVICE_KEYS` |

SecretSpec's store `keeper` is of the table too, by `KSM_CONFIG`. <!-- boom: allow keeper -->

A store of the table needs its token: with none, `read` answers
unreadable and asks nothing, so `op` never falls back to a person's own
sign-in and never waits on a prompt. A store outside the table signs in
as the machine does, takes more than one value to sign in, as Azure's
does, or takes no token. SecretSpec reads what such a store reads, and
weir is not asked.

On a host the token is weir's secret
`SecretName::of(<timber's configuration folder>, "timber", <name>)`.
weir takes 32 lowercase letters, digits and hyphens, so `<name>` is
`store-` and the first 26 hexadecimal digits of the entry name's SHA-256.
One function, `credentials::host::token_name(entry)`, gives it, and
`timber init` writes under the same.

### 5. The fingerprint and its key

`hmac-sha256:` and the hexadecimal HMAC-SHA-256 of the name, a zero byte
and the value as SecretSpec gave it. The name is in it so that two names
holding one value do not show it. The key is the SecretSpec secret
`TIMBER_FINGERPRINT_KEY`, `Generation::hex()` of 32 bytes.

SecretSpec makes the key on the first use of a store that takes a write.
The service account that a job and a host use reads alone
(`timbers-setup-makes-each-installations-github-environment`), so in such <!-- boom: allow environment -->
a vault the first use is setup's, under the operator's own sign-in.
`timber init` asks the same declaration for the key as it asks for each
key that the vault lacks. An apply that finds none answers unreadable
naming it.

With the store `env`, the key's own store is `null` where the variables
hold no key: made for the one run. The credential there is of the run
too, such as a job's token, so no two runs' fingerprints are compared.

`Reported` gets `credentials: BTreeMap<CredentialName, Fingerprint>`,
left out where empty and empty where left out, so a report of before
reads as made and an older timber reads a new one.

### 6. How a credential reaches the tool

- `value`: the variable the definition or the table names, set for the
  operation's runs, trailing whitespace trimmed.
- `path`, and Dash0's `--auth-token-file`: a file of `file-lease`, a
  `memfd` on Linux and a volume in memory on macOS, made as the operation
  begins and released as it ends. `file-lease` watches timber's process,
  so a killed apply leaves none. Its helper is timber's own binary:
  `main` calls `file_lease::maybe_run_helper()` first of all. A file that
  cannot be made in memory is unreadable, never written to a disk.

A unit test starts no program, so the read and the file in memory each
take a stand-in on the test's thread, as `Tool` does.

### 7. A GitHub release keeps the job's own token

The installation `github` needs no kept credential: the job's token may
release in its repository. It comes through SecretSpec as well. The job
sets `TIMBER_RELEASES: ${{ github.token }}`, and GitHub's settings of
`github` give `SECRETSPEC_PROVIDER` `env://`. Each run of the target drops
every variable named as a credential of the installation, so `gh` sees
`GH_TOKEN` alone.

### 8. `[credentials]` is refused, not ignored

A `[credentials]` table is unreadable naming SecretSpec, as `[ledger]`
and `[gate]` are. Ignored, it would leave an operator with a file that
seems to work.

### 9. The dependencies

`secretspec = "=0.22.0"` with `default-features = false` and every store's
feature but `keyring` and `cli`, since the claim lets an installation name
any store that SecretSpec reads. `file-lease = "=0.2.1"`, the version
SecretSpec takes. The flake builds from `Cargo.lock`, so it pins both.
`deny.toml` names five crates, each for its own license alone:
`tiny-keccak`, `bip39`, `bitcoin_hashes` and `hex-conservative` under
CC0-1.0, and `colored` under MPL-2.0. A scratch copy with these resolved,
compiled and passed `cargo deny check licenses`.

### 10. A departure from an accepted claim's words

`a-github-release-target-runs-gh-with-a-token-read-at-use@9b7c38033575`
says that the token is read from its file. This change gives it through
SecretSpec, as the claims it rests on say. `@d83f5ccc5017`, with those words, is
proposed to Boom, caused by
`timber-gets-each-credential-through-secretspec`.

## Risks / Trade-offs

- [Two repositories on one host with an installation of one component and
  one name share an entry] → The claim fixes the entry's form. `timber
  init` writes no entry over one that names another store.
- [`a-b` with `c` and `a` with `b-c` give one entry] → The same rule of
  `timber init` finds it.
- [With `env://`, git sees the job's `TIMBER_RELEASES`, since the job gives
  it to the whole step] → The token ends with the job, and the target's
  runs do not see it.
- [SecretSpec adds about 260 crates to the build] → A check of the whole
  binary with them, from an empty target folder, took 72 seconds.
- [`file-lease` locks its pages, and a Linux host may allow few] → The
  answer is unreadable with the system's words.
- [An apply that already runs the head still reads its credentials] →
  current runs the target's tool, which needs them.

## Migration Plan

1. `boomdrivedev/timber-action` takes a version that installs this timber
   and `op`, and has no `credentials` input.
2. For `live` of `site`: a vault with `CLOUDFLARE_SITES` and
   `TIMBER_FINGERPRINT_KEY`, and in GitHub's settings of `live`,
   `SECRETSPEC_PROVIDER` and `OP_SERVICE_ACCOUNT_TOKEN`. For `github`:
   `SECRETSPEC_PROVIDER` `env://`.
3. The bolt lands on main.

Where the bolt lands before 1 or 2, a job's apply answers unreadable and
changes nothing, and a publish is not touched. Going back is the version
of before, whose `TIMBER_CREDENTIALS` stays until it is removed by hand.

## Open Questions

None.
