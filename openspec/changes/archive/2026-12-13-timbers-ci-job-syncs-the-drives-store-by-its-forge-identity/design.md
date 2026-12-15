# Design

## Context

See proposal.md for why. The design builds on the accepted decision
`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`,
points 2, 3 and 5; point 1, the dispatch naming the drive, and point 4,
`timber.publish` for main's own workflow, are the cloud's.

What stands on the branch (main at `62d80a15`):

- `profiles/ledger/drive/open.rs` opens a drive's store through
  weir-resident's `Opening`, with `attached: Option<Attached>`, built by
  `Accounts::attached` from the first account whose `host.toml` names the
  drive. `HostCredentials` reaches the host's key store at each ask.
- `profiles/ledger/drive/client.rs`'s `Client` asks the serving process
  on `keeper.sock`, starts it for a write to a drive that a `host.toml`
  names (`synced`), and otherwise opens the store alone with no backend
  (`Alone::open(.., None, ..)`), waiting 30 seconds for a held store.
- `bindings::KeeperPlace` carries the state folder, the accounts folder
  beside the bindings file, and the serving process's starter. `bind_in`
  builds the keeper as `Client::of(.., place.accounts, place.start)` for
  every command; the store opens at its first operation, never in
  binding it.
- `profiles/ledger/drive/keeper.rs`'s `read_of` reads a synced store from
  its source while its sync is connected with nothing waiting, else as
  last read, else unreadable with the sync's words.
- `profiles/signer/workflow/mod.rs`'s `Job` asks the job's ID token of
  `ACTIONS_ID_TOKEN_REQUEST_URL` with `ACTIONS_ID_TOKEN_REQUEST_TOKEN`,
  for the audience `sigstore` alone, with `ureq` and a 10-second bound
  (`WITHIN`).
- timber takes weir's crates at `7660469`, which has no sync of a tool's
  own. weir's main took it at `f06753b0`
  (`a-store-syncs-with-the-sync-its-tool-gives`), and boom takes weir at
  `966eb7f1`, after it. weir-resident's `Opening` gained
  `given: Option<Given>`: an origin, a principal and an
  `Arc<dyn Tokens>`. It refuses an opening that gives both `attached`
  and `given`, asks the tool's `Tokens` only where the token it holds is
  due or is for another store, keeps a `Failure::Refused` under 500 as
  the store's token refusal for an hour, and leaves every other failure
  to LiveStore's backoff. weir-attach holds no call for the trade, and
  `SyncToken::new` builds a token from its parts.
- The cloud's `POST /ci/v1/sync-token` (boomdrive-cloud's spec
  `job-sync-tokens`) takes a GitHub Actions identity token whose `aud` is
  the origin the call reached, as its bearer, and a closed body
  `{ store }`. It answers 200 `{ token, store, expires_at }` with a
  `bdj1.` token for fifteen minutes, or `{ refused, words }`: 400 `body`,
  401 `identity`, 404 `store`. It takes each identity token's `jti` once.
  It names the job's principal `job:gh-repo-<repository_id>`.

## Goals / Non-Goals

**Goals:**

- A command in a GitHub Actions job reads and writes its drive's store
  with the cloud's object as its source, with no `host.toml`, no host key
  and no stored token.
- A job that cannot reach its store fails before it pushes, tags or
  moves anything, with the cloud's words where the cloud refused.
- Each event a job writes reaches the cloud before the command answers,
  since the runner ends with the job.

**Non-Goals:**

- A job's sync through the serving process.
- A retry of the trade inside timber: weir's rule of a source's failure
  stands.
- A job's view of a store as last read across runs: each runner's state
  folder is new.

## Decisions

### 1. A job is a process where `GITHUB_ACTIONS` is `true`

GitHub sets `GITHUB_ACTIONS=true` in every step of a job. In a job,
timber reads no `host.toml` and builds no `Accounts` for the keeper, so
it reads and makes no host key, and a drive other than `local` syncs by
the job's identity. A self-hosted runner that is also an attached host
syncs its job's store by the job's identity, as the claim says a job
does.

- Not taken: a job wherever `ACTIONS_ID_TOKEN_REQUEST_URL` is set. A job
  without the `id-token: write` permission would then be taken for a
  host, and its writes would stay on a runner that ends.
- Not taken: `host.toml` first and the job's identity where none names
  the drive. A job would then sync as a host on a runner that holds a
  `host.toml`, against the claim's "the job holds no host key".

### 2. The cloud's address is `TIMBER_CLOUD`, else `https://app.timber.dev`

`bind_in`, for a job whose drive is not `local`, reads `TIMBER_CLOUD`
through `weir_attach::Origin::of_address`, which takes an `https` origin
or an `http` origin on a loopback host, and refuses the command naming
the variable and weir's words before anything is read, as a drive of no
drive's form is refused. Unset or empty, the address is
`https://app.timber.dev`, the origin of timber's cloud. The audience of
each identity token is the origin's ASCII form, as the cloud compares it
with the origin the call reached.

- Not taken: `TIMBER_CLOUD` required. sluice's and boomdrive's publish
  jobs set `TIMBER_DRIVE` alone, and each would need a variable more to
  reach the one cloud they use.
- Not taken: a `[cloud]` table in the bindings file. The file binds the
  host's seams, and a job's other setting of its drive, `TIMBER_DRIVE`,
  is a variable that ops sets at the repository's registration.

### 3. The trade is timber's own source of tokens

A new module, `profiles/ledger/drive/job.rs`, holds `JobSync`: the
cloud's origin, the principal `job:gh-repo-<GITHUB_REPOSITORY_ID>`, and
the job's `Job`. Its `Tokens` implementation, on each ask:

1. asks the job's ID token with the origin as its audience, through
   `Job`;
2. sends `POST <origin>/ci/v1/sync-token`, `Authorization: Bearer
   <identity token>`, `content-type: application/json`, the body
   `{"store":"timber_<drive>"}`, within `WITHIN`;
3. reads 200 as `{ token, store, expires_at }` into
   `SyncToken::new(token, store, end)`, the end in RFC 3339;
4. reads any other status whose body is `{ refused, words }` as
   `CallError::Failed { call: Call::SyncToken, failure:
   Failure::Refused { status, refused, words }, tries: 1 }`, so weir
   keeps it as the token refusal with the cloud's words in its own;
   429, 502, 503 and 504 as `Failure::Busy`, no connection as
   `Failure::Unreached`, and any other answer as `Failure::Unreadable`.

The blocking `ureq` call runs on tokio's blocking pool, and the store's
halt ends the ask's future. Each ask asks its own identity token, since
the cloud takes each `jti` once. The token stays in weir's memory, as a
host's does. A `GITHUB_REPOSITORY_ID` that is not digits makes each act
on the store unreadable naming it.

- Not taken: a call in weir-attach. The accepted weir decision leaves
  the trade to the tool (`a-store-syncs-with-the-sync-its-tool-gives`),
  and the cloud's body is timber's store alone.
- Not taken: `reqwest`. timber's calls are `ureq`'s, and the trade is one
  call per fifteen minutes.

### 4. The job's ID token is asked for an audience

`Job` gains `identity_token(audience)`, the ask that the workflow signer
makes today with `sigstore`. The signer keeps its audience and its
words; the job's sync asks with the cloud's origin. One reader of the
job's token endpoint serves both.

### 5. A job's command holds its store alone, with the job's sync

`KeeperPlace` gains `job: Option<JobSync>`, set by `KeeperPlace::of`
where `GITHUB_ACTIONS` is `true`, its accounts then none; a test builds
its own. `Client` in a job never connects to `keeper.sock` and never
starts the serving process. Its way is `Alone`, opened with
`Opening.given` from `JobSync` for a drive other than `local`, and with
no backend for `local`. `open::open` takes the store's sync as one value,
the host's `Attached` or the job's `Given`, never both. `Reading` takes
the job's store as synced, never as a synced drive held alone with no
backend.

Where the job gives no means to ask an ID token, the client opens no
store, and each act on a store of a drive other than `local` is
unreadable naming the store and the setting not set, in the words the
workflow signer uses.

- Not taken: the serving process in a job. It is detached from the
  command and outlives it, and a runner kills it with the job, so an
  event it holds may never go.

### 6. A job's command waits for its source, and each write for its push

A pure function of the sync's health decides each wait:

- **Before the first act**, the client waits until the store would be
  read from its source (`read_of`'s rule: connected with nothing
  waiting), looking every 100 ms, up to 60 seconds. A token refusal ends
  the wait at once. Past the wait, the act is unreadable naming the store
  with the sync's words, as `read_of` gives them.
- **After each write**, the client waits until no event waits to go, up
  to 60 seconds. A push refusal ends the wait at once, unreadable naming
  the store, the event and the cloud's reason. Past the wait, unreadable
  with the sync's words.

60 seconds covers a token ask, the trade, a connection and a pull on a
new runner. Outside a job neither wait runs.

- Not taken: no wait. A first read on a new runner would be unreadable as
  never read, and a write would be lost with the runner.
- Not taken: one wait at the command's end. Each command's exit path
  would need it, and a write's answer would say recorded before it was.

### 7. A job's writing commands reach the store in binding

In a job, `bind_in` for `For::Publish`, `For::Rebuild`, `For::Promote`,
`For::Follow`, `For::Apply` and `For::Policy` asks the keeper to reach
its store, `Client::reach`, which takes the way and runs the first wait
of decision 6, before it returns the binding. Its failure is the
binding's, so the command exits 3 naming the store with the sync's
words, before the core asks the landing, pushes an artifact or makes a
tag. Every other command, `status` among them, reaches the store at its
first act, as on a host.

- Not taken: the reach at the first act alone. A publish hands its
  policy to the keeper and stops no component where that fails, so it
  would push and tag each version before its record failed.

### 8. weir at `966eb7f1`

timber takes weir's crates at `966eb7f1`, the landing of
`bolt/weir-builds-from-the-published-schemas`, which boom takes, and
which holds the given sync. Its livestore revision is timber's,
`fc59ceea`, and it adds no crate that timber takes. `Cargo.toml`'s four
weir crates and their comment, `Cargo.lock`, and the five weir entries
of `nix/git-crates.nix`, each revision with its hash, move in one
commit. Where weir's generator at `966eb7f1` writes other Rust for
`schema/v1/`, the generated events are written again in the same
commit.

- Not taken: `f06753b0`, the landing of the given sync alone. The
  comment holds timber and boom at one revision of weir.

### 9. The claim

A decision claim, `a-ci-jobs-command-holds-its-drives-store-alone-and-waits-for-its-push`,
binding timber, is proposed to Boom with decisions 1, 2, 5, 6 and 7 and
the paths not taken, citing the claims this design builds on. It stays
proposed until the person accepts it.

## Risks / Trade-offs

- [A new store reads as from its source once its sync is connected,
  before its first pull may have landed, as LiveStore reports a
  connection at the socket's open] → The job takes the rule a host's
  serving process reads by
  (`timbers-store-is-read-from-its-source-only-while-its-sync-is-connected-with-nothing-waiting`).
  A signal that the first pull reached the object's head is weir's to
  give, and the proposal names it out of scope.
- [A job's command takes up to 60 seconds more where the cloud is
  unreachable] → The cloud's refusal ends each wait at once, and only an
  unreachable cloud runs the wait out.
- [A self-hosted runner that is an attached host syncs its job's store
  as the job, not as the host] → As the claim says. A host's own
  commands outside a job are unchanged.
- [weir's `966eb7f1` brings changes of its own to weir-attach and
  weir-schema] → Task 1.1 checks the workspace, the generated events, the
  licenses and the flake's hashes at the new revision.

## Migration Plan

Nothing migrates. A host's stores, `host.toml` and the serving process
are as they were outside a job. A job that ran timber before this change
kept its store on its runner, which ended with it, so there is nothing to
carry. Rollback is a revert of the change's commits.
