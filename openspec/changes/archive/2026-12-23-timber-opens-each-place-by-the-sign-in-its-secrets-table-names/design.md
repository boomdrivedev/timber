# Design

## Context

See proposal.md for why. The design rests on the claims that proposal.md
names, and on these facts:

- `timber init` keeps each installation's sign-ins and address where its
  deploy runs: on GitHub as the secrets `TIMBER_SIGN_IN_<NAME>` and the
  variable `SECRETSPEC_PROVIDER`, and on a host in weir's store, through
  `ThisHost` of `crates/timber/src/profiles/setup/host.rs`.
- `core::apply` calls `place::checked` before it reads a credential, so the
  policy's address is already held to the kept one there. It calls it only
  where the target names a credential that is not the job's own token.
- `crates/timber/src/credentials/` reads each credential in a process of
  timber's own binary, `timber __read-credentials`, the one process in which
  SecretSpec reads. `secretspec.rs` runs it, and `reader.rs` is it.
- SecretSpec 0.22's library has no call that takes a sign-in's value. It
  takes one through a provider alias: `Spec::builder(..).provider(name,
  ProviderAlias::leaf(address, credentials))`, where each credential is
  SecretSpec's name for it and a `CredentialSource`, a provider and a place
  in it. `Secrets::set_provider(name)` then chooses the alias. A project's
  alias comes before one of the user's own file.
- A sign-in given that way comes before the provider's own variable. A name
  that the provider does not take is an error that lists those it does. A
  source that holds none is an error, and no session is tried in its place.
- SecretSpec's store `env` reads a variable of the process, and a source of
  it may name the variable: `NativeAddress { item: "<variable>" }`.

## Goals / Non-Goals

**Goals:**

- One path for a host and a job, which differ only in where the sign-in is
  read.
- Every name that `timber init` writes and an apply reads is made once.

**Non-Goals:**

- Choosing among the ways a provider's own tool signs in when `sign_in` is
  empty. The provider decides.

## Decisions

### 1. The core hands the reader the place

`place::checked` answers the place that it checked, `Place { address,
sign_in }`, in `timber-seams` beside `Secrets`. `Credentials::read` takes it
between the installation and the names. The reader so never reads the
policy, and no address reaches it but one that the check passed.

`place::checked` turns "the policy names no store" from an answer that
nothing is to check into a refusal, `Why::Said`, that names the
installation, `[secrets]`, its `store` and `sign_in`, and `timber init`.
`core::apply` still calls it only where there is a key to read.

- Not taken: the reader takes the address from `SECRETSPEC_PROVIDER` or
  weir's store. It is the same text, but the check would then hold by
  agreement of two reads and not by the one value.

### 2. The sign-in goes to the reading process in variables of timber's name

`secretspec.rs` finds a value for each name in `sign_in`, in order, and runs
the reader with each in the variable `TIMBER_SIGN_IN_<NAME>`. The request on
its stdin holds the address and the names of the sign-in, and no value. The
reader declares one alias, whose uri is the address and whose credentials
map each name to the source `env://` at that variable. With `sign_in = []`
the alias has no credentials, and the provider opens as it does by itself.

The run takes timber's own variables less SecretSpec's four that choose
(`SECRETSPEC_PROVIDER`, `_PROFILE`, `_SCOPE`, `_REASON`) and less every
`TIMBER_SIGN_IN_*` that timber did not set for it. It drops no provider's
variable, since timber knows none.

- Not taken: a table in timber of each provider's variable. A provider then
  waits for a version of timber.
- Not taken: a file as the source. The sign-in would be on a disk.
- Not taken: SecretSpec in timber's own process. Its variables would then
  reach every program that timber runs, and changing them is a race.

`env` in this decision is where the reading process finds the sign-in, and
no provider of a repository's keys. It is the one store that timber's code
names.

### 3. Where each sign-in is found

| where | how |
|---|---|
| a GitHub Actions job | `main` takes every variable `TIMBER_SIGN_IN_*` out of the process before any thread or program starts, and holds each in wiped memory |
| a host | `Local::sign_in(installation, name)`, a read beside `holds_sign_in`, of what `timber init` kept in weir's store |

A process is in a job where `GITHUB_ACTIONS` is `true`, as `Kept` reads it.
A job never asks weir's store, and a host never reads the variable. The
prefix alone picks what `main` takes, so it needs no policy.

A value has the whitespace at its end cut. One that is missing or blank
answers unreadable naming the first credential, the installation, the
sign-in's name, where it was looked for and `timber init`, and the reader is
not run. So an apply never falls back to a person's own session where the
policy names a sign-in.

`sign_in_variable(name)` moves from `profiles/setup/mod.rs` to
`timber-seams`' `secrets.rs`, since the workflow of `timber-core`, the setup
and the reader all make that name.

### 4. The job's own token is no key

`takes_the_job_token` already says which installation's credential is the
job's own token: a `github_release` target's that `github-actions` runs.
There, `core::apply` asks the reader's second act,
`job_token(&Installation, &[CredentialName]) -> SeamResult<Given>`, which
reads the job's variable of the credential's name, as the workflow sets it.
Outside a job, or where the variable is blank, it answers unreadable naming
the credential and that GitHub gives it in a job alone. It runs no reader
and asks no `[secrets]`.

`Given` holds each fingerprint as an `Option`, and `fingerprints()` answers
those there are, so a report names none for the job's own token.

- Not taken: the store `env://` for that installation. `[secrets]` gives one
  store for the repository, and a release would need another.

### 5. What goes from `src/credentials/`

| part | what becomes of it |
|---|---|
| `TOKENS`, `token_variable`, `token_variables` in `mod.rs` | go |
| `host.rs`, a host's entry and the name of its token | goes |
| `store.rs`: SecretSpec's own file, `in_job`, `on_host`, `Found` | goes; `blank` and `trimmed` move to what calls them |
| `OP_CONNECT_*` and `OP_SESSION_*` in `CHOOSING` | go |
| the store made for the one run, where the address is `env` | goes with decision 4 |
| the empty home in a job, so SecretSpec's own file is not read there | stays |
| the declaration, the fingerprint, the reason and the caller | stay |
| `file.rs`, a credential held in memory for a tool that takes a path | stays |

`reader.rs` takes `PROJECT` and `PROFILE` from `profiles/setup/mod.rs`, so an
apply reads under the names that the setup stored under.

### 6. The workflow

`actions` asks the policy for `[secrets]` at the head, beside the commit of
timber's action. The job's `env` is `SECRETSPEC_PROVIDER`, then
`TIMBER_SIGN_IN_<NAME>: ${{ secrets.TIMBER_SIGN_IN_<NAME> }}` for each name
in `sign_in`, in the policy's order, then each credential that is the job's
own token. The job is one for every installation, so the lines are there
whatever each one needs, and GitHub fills them from the installation's own
secrets. A policy with no `[secrets]` gets no such line.

### 7. The tests of the built binary run as a job

A host's sign-in and kept address are in weir's store, this machine's
keychain, which no test may write. So each test of `tests/end_to_end` whose
installation names a key runs the binary with `GITHUB_ACTIONS=true` and
`SECRETSPEC_PROVIDER`, over a `dotenv://` file with `sign_in = []`, or over
the stand-in `op` with a sign-in. The host's path is proven by unit tests
over a store in memory. The test of an adapter that asks at a terminal,
which only a host does, takes an installation with no credential.

## Risks / Trade-offs

- [1Password's `op` takes a Connect server's variables, `OP_CONNECT_HOST`
  and `OP_CONNECT_TOKEN`, before the token that it is handed. A host that
  sets them reads there] → timber names no provider's variable, so it cannot
  drop them. The skill tells the person to leave them unset where an apply
  runs.
- [The provider's own tool, such as `op`, sees `TIMBER_SIGN_IN_<NAME>` beside
  its own variable] → It is the one program that the sign-in is for.
- [With `sign_in = []`, a deploy may open its place by a person's session
  that reads more] → The policy says so in one line, and a reviewer sees it.
- [A sign-in that ended opens nothing] → The apply is unreadable in the
  provider's words, and changes nothing.
- [A name in `sign_in` that the provider does not take is found only at the
  first apply] → SecretSpec's words list the names that it takes.
- [A host that applies by an entry of SecretSpec's own file stops] → The
  refusal names `[secrets]` and `timber init`, before anything is applied.

## Migration Plan

1. Land the bolt. timber's own workflow runs an earlier timber by its
   commit, so its deploys go on.
2. In each repository whose apply reads a key, a person writes `[secrets]`,
   lands it, runs `timber init` where each deploy runs, and then
   `timber init actions --force`, and lands the workflow.
3. A person deletes the secrets `OP_SERVICE_ACCOUNT_TOKEN` and
   `TIMBER_CREDENTIALS`, and on a host the entry in SecretSpec's own file.

To go back, a repository runs the earlier version of timber, whose secrets
and entry stay until step 3.
