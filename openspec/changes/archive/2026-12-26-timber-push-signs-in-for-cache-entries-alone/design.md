# Design

## Context

See proposal.md for why. What stands on the bolt, at `8fc6ca588`:

- `bindings::bind_in` binds an account's drive in a job by
  `signed_in_registry`, and answers unreadable for an attached host.
- `profiles::store::SignIn` holds at most one `Hosted`: the registry's
  host, the cloud's origin and the `JobSync` whose identity token answers
  each challenge. `Client::authorize` posts it as `grant_type=refresh_token`
  after `Hosted::admits` held the realm to the origin. `Client::send`
  signs in again at each 401.
- A push's store already writes `cache/<build>` and `cache/runs` alone.
- weir at `f107dcc803` gives `OpenStore::registry(within)` and
  `RegistryStatements::statement(host_toml, origin, halt)`.
- The held commit `bb9bd00f2` holds the socket's ask for the registry, the
  binding on an attached host and their tests. It does not compile, and its
  pins and its reads of the host's key are older than the bolt's.

The cloud's side: `POST /registry/token` takes `grant_type=refresh_token`
with `refresh_token=host.<key>.<time>.<signature>`, signed over the origin
that the call reached and good for 300 seconds. A host that asks
`pull,push` on `<account>/<drive>/<owner>/<name>/cache/<build>` gets `pull`
and `create`, for 5 minutes. A name that stands at another digest answers
403.

## Goals / Non-Goals

**Goals:**

- A push on an attached host needs no setting and no login, and holds a
  credential that writes cache entries alone.
- A pool's run pushes with the grant that its merge queue gives it.
- One code path signs in to the cloud's registry, in a job and on a host.

**Non-Goals:** see proposal.md, out of scope.

## Decisions

### 1. The held fix is taken by its hunks, not by a merge

Take from `bb9bd00f2` the hunks of `bindings/`, `job.rs`, `live.rs`,
`protocol.rs`, `client.rs` (`attached_registry` alone). Leave its hunks of
`Cargo.toml`, `Cargo.lock`, `nix/git-crates.nix`, `open.rs`,
`conformance.rs` and `commands/serve/drive_store.rs`: the bolt has the pins
and reads the host's key through weir's children in a form of its own.

### 2. The serving process answers two new asks, in protocol 10

- `registry`: the drive's registry as the cloud names it with the sync
  token, `{name, path, hosted}` or `null`. `LiveDriveStore::registry` asks
  `OpenStore::registry` within 20 seconds. The client reads the answer with
  `JobRegistry::of`, as it reads a trade's.
- `registry_statement`, with `origin`: the host's statement for that
  origin. `Leading::ask` answers it before it takes the store's lock, by
  `RegistryStatements` over the keys and labels of its `Accounts` and the
  `host.toml` that names the drive. So a long read of a store never holds a
  push's sign-in back.

The statement is a credential. The process writes it to the asker alone and
to no log, and the client's type for it prints no text of it. A store that
a command holds alone answers `registry_statement` unreadable: the serving
process alone reads the host's key.

The asker does not choose who the statement is for. The process signs for
the origin of its own cloud alone, read from its own `TIMBER_CLOUD` as it
starts, else `https://app.timber.dev`, and reads no key for another. The
cloud takes a statement only for the origin that the call reached, so one
is worth nothing at any other address. A command starts the process
without `TIMBER_CLOUD`, since the process serves every later command of the
host. Another cloud is served by a `timber serve` that a person starts with
the variable, and the refusal says so.

The process's state folder is 0700 and its socket 0600 whatever the umask.
Each end of the socket reads the other's user from the system, by one
function: the process answers only an asker of its own user, and a command
writes nothing to a process of another. `Answer` and `Put` print no text of
what was answered.

Not taken: the command signs by itself. weir's resident reads the key as
its child, and a tool signs no statement of its own
(`a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach`).

### 3. `Hosted` takes its token from a job or from a host

`Hosted` holds an `Asks` in place of its `JobSync`: `Job(JobSync)`, or
`Host(Client)`, whose token is the statement asked of the serving process
at each challenge, within the read's end. `admits`, the form and the
redaction of what was sent stay one path. A push longer than 5 minutes
meets a 401, and signs in again with a new statement.

A store opened from a record takes the sign-in and the end by two builders,
`signing_in` and `ending`, in `opened` and in `Recorded::bound_for`. One
test opens each with both.

The origin is timber's cloud, `TIMBER_CLOUD`'s or
`https://app.timber.dev`, on a host as in a job. It is not `host.toml`'s
`cloud_origin`: a host attaches at `https://app.boomdrive.dev`, and the
registry's token service is at `https://app.timber.dev`. A statement signed
for the first would be refused at the second. `JobSync::reading` and the
host read the variable through one function. The serving process holds its
statements to the same origin; `host.toml` names no origin of a registry's
token service.

`bind_in` makes the sign-in from the answer to `registry`, with one ask for
each binding, for the store it binds and each store a record names at that
host.

### 4. A push on an attached host refuses an outside registry in binding

Where the answer's `hosted` is false, `For::Push`, `For::Left` and
`For::Folder` are refused in binding, naming `<name>/<path>`. No Docker
configuration is read. Publish, rebuild and prune bind it and take the
host's own login, as the claim says. An outside registry is one that an
account names, so a drive of no account keeps pushing to its host file's
registry with that registry's own login: no cloud credential exists for it.

Not taken: a refusal for a drive of no account too. A team with no account
would then have no push at all.

### 5. A pool's run gives the address in `SLUICE_REGISTRY`

`timber push <folder>` gets a binding of its own, `For::Folder`, with
`For::Left`'s seams. `DriveStorePlace` carries the values of
`SLUICE_REGISTRY` and `DOCKER_CONFIG`, so a test gives its own. Where the
address is set and not empty, and the computer is attached to no account,
the binding is `[store] registry` of that address: no trade, no identity
token, no file's `[store]`. An address that is no UTF-8 text is one of
another form, and unreadable.

In a job, `timber push <folder>` with `SLUICE_REGISTRY` set and empty is
refused, naming the variable, and never signs in as the job. With the
variable not set, a job signs in by itself, as `push --left` does, except on
a computer that is attached to an account: there a push of a folder in a
job is refused as it is with the variable. Outside a job there is no job to
sign in as, and an empty address binds as none does.

The two settings are read together. The login is the one that the
`config.json` in `DOCKER_CONFIG`'s folder itself holds for the registry's
host: an `identitytoken` is traded at the realm for each repository, and an
`auth` is sent as a password. No helper is run and no other Docker
configuration is read, so a run's push never takes a person's login. With
no such login the push is refused in binding, before anything is sent.

`DOCKER_CONFIG` is an absolute path outside the checkout, the whole working
tree that the push runs in, and its `config.json` is a plain file and no
symlink: a check writes the checkout, and could put a login there. The
folder is held outside the tree by its names and once its symlinks are
followed. The file is held to its kind each time that it is read, at the
binding and at each challenge, and is opened so that no symlink put there
between is followed.

A computer is attached where its accounts folder holds a `host.toml`,
whether or not it reads. There no run's registry is bound, whatever the
drive. Outside a job the setting is ignored, and the push signs in with the
computer's key, so a value left there moves no push. In a job the push is
refused by name, whether the variable is set, empty or not set, with no
token asked and nothing sent: a run's push never
uses the job's identity, and going on to the trade would do that, or fail
on a missing token, which misleads. The variable itself is not tied to
`GITHUB_ACTIONS`, since a pool can run outside GitHub.

A `host.toml` that does not read may name the drive, so `Accounts::named`
answers unreadable, naming it, where no other file names the drive. A
command that writes a registry then binds nothing.

`timber-binds-the-registry-of-the-checkouts-drive@0530fb986adc` says that
no variable names the registry. This departs from it for this one command,
by the design agent's ruling on this unit: the push command of a pool's run
holds no identity token to learn the registry with, and the merge queue
hands it the address beside the credential.

### 6. A token's scope is the request's own

`Client::scope` forms the scope of a read as it does a write's, from the
repository of the request, and never from the challenge. It refuses a name
with a character that could end the repository's part of a scope.

### 7. The docs name one push

Every page names `[cache] push = "timber push {folder}"`. The run hands
over the files of its passed checks, and a pass is signed only after the
push exits 0. `timber push <revision>` and `--left` stay documented as
commands run by hand. The self-hosting page's step for a pool's run job,
which hands a key to the job that runs checks, goes. In its place the page
says what a run gives the command: `SLUICE_REGISTRY` and `DOCKER_CONFIG`.

## Risks / Trade-offs

- [A new timber meets an older serving process] → The protocol's number
  rises, and a newer command already has an older process end.
- [The cloud is away] → The bind answers unreadable in the sync's words
  within 20 seconds, the push does not exit 0, and no pass is signed.
- [An entry's name stands at another digest] → The cloud answers 403, and
  the push stops at that file in the registry's words. A folder's names
  hold the bytes' digest, so only `--left` and `push <revision>` can meet
  it, and both read the name first.
- [Prune on an attached host] → The cloud gives a host no `delete`, so a
  removal is refused in the registry's words, and nothing else changes.
- [A process on the host asks for a statement] → The socket is the
  person's own, the process signs for its own cloud alone, the statement is
  good for 300 seconds, and sluice keeps a check from the tools' sockets.

## Migration Plan

The bolt carries it. Nothing is stored in a new form, and a revert needs no
step. A repository changes its `.config/sluice.toml` when it takes the
release.

## Open Questions

None.
