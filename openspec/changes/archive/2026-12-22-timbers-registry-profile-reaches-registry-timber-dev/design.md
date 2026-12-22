# Design

## Context

See proposal.md for why. The design rests on these accepted claims:

- `docker-credential-timber-signs-in-to-the-clouds-registry@6f2fe340fbd2`:
  timber ships the helper, and in a job it answers with GitHub's token.
- `a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token@3a96759e4bcd`:
  app.timber.dev trades the job's token for a token of one repository
  and 5 minutes.
- `timber-sends-a-file-over-64-mib-to-a-registry-in-parts@ad3807fcd735`
  and `boomdrive-runs-its-own-registry-on-cloudflare@8ee81e6a619f`: the
  cloud's registry is a Worker, which takes a body of 100 MB at most.
- `a-registry-path-keeps-its-account-and-drive-names@084ba76feece`: a
  repository there is `<account>/<drive>/<owner>/<name>`, which the job's
  binding already writes.
- `timber-keeps-no-credential`: a credential is reached at use, held in
  the process's memory alone, and written nowhere.

The cloud's side, as boomdrive-cloud's main serves it (the
`registry-tokens` and `registry-protocol` specs):

- Each 401 carries `Bearer realm="<the stage's token service>",service="<host>",scope="repository:<name>:<actions>"`.
  The realm is `https://app.timber.dev/registry/token` in production, at
  the cloud's own origin.
- `POST /registry/token` takes a form of `grant_type=refresh_token`,
  `refresh_token`, `service` and `scope`. A refresh token that is a JWS
  of three parts is read as GitHub Actions' identity token, checked as
  the CI trade checks it, with the origin the call reached as its
  audience. One identity token serves each ask until its end.
- A token names one repository. A mount from another repository starts a
  plain upload, 202. Uploads in chunks are served.

What stands on the bolt, at `e6edd1c`:

- `job.rs`: `JobSync` holds the cloud's origin (`TIMBER_CLOUD`, else
  `https://app.timber.dev`), the job's settings, and the newest trade
  answer's `JobRegistry`. `JobRegistry::Named(SignedIn { name, path, hosted })`.
  `hosted` changes no act.
- `bindings::signed_in_registry` binds `[store] registry = <name>/<path>`
  as a `Table`. `profiles::store::bind_for`, `bind`, `left` and the
  `Recorded` opener each build a `Registry` from a table's text or a
  record's text.
- `registry/client.rs`: `Client::credential()` reads Docker's
  configuration through `docker_credential`. With an identity token,
  `authorize` posts `grant_type=refresh_token&client_id=timber` with the
  challenge's `service` and the scope to the realm. With a password it
  gets the realm with `Basic`. Each repository's `Bearer` is held in
  memory by the client.
- `registry/mod.rs`: `upload` opens an upload with `POST`, and
  `upload_to` sends the whole blob in one `PUT ?digest=`. `mount` falls
  back to `upload_to` when the registry declines the mount.
- `signer/workflow`: `Job::identity_token(audience)` asks the job's token
  URL, within `WITHIN`.
- timber's action writes a Docker configuration whose `auths` holds its
  `registry` input's host, with GitHub's token as a password. timber's
  own `timber.yml` names `registry: ghcr.io/...`.

## Goals / Non-Goals

**Goals:**

- A job whose sign-in names the hosted registry publishes there with no
  secret of its own, whatever Docker configuration its step wrote.
- The identity token reaches only the cloud's token service.
- Every registry takes a file over 64 MiB.
- `docker-credential-timber` gives docker and every other tool that
  reads Docker's configuration the same answer in a job.

**Non-Goals:**

- A host's or a person's answer, and a host's binding of an account's
  drive's registry. See proposal.md, out of scope.
- Any change to timber's action or to the cloud.
- A pool's run job's push, whose credential writes cache entries alone.

## Decisions

### 1. The helper is a second binary of the crate

`crates/timber/Cargo.toml` gains
`[[bin]] name = "docker-credential-timber"`, at
`src/bin/docker_credential_timber.rs`. Its `main` reads the verb from its
arguments and its standard input, calls
`timber::profiles::store::registry::helper::run`, prints what that
answers and exits with its code. Every answer is made in the library and
tested as a unit there (`logic-is-tested-as-units-and-few-tests-run-the-binary`).
The helper names GitHub and the registry, so its logic lives in the
registry profile (`the-core-names-no-outside-system`).

- Not taken: one binary that answers as the helper when it is run by the
  name `docker-credential-timber`, through a link in the archive. A link
  in a tar archive and in the flake's `bin/` is one more form for each
  installer, timber's action and Boomdrive's set among them, to carry.
- Not taken: a `timber` subcommand behind a script named for the helper.
  The archive would hold a script, which no check of its builds.

### 2. What the helper answers

`helper::run(verb, input, job: Option<JobSync>)` answers
`Ran { code, out, err }`:

| verb | answer |
|---|---|
| `get`, in a job that gives its token | `{"ServerURL": <input, trimmed>, "Username": "<token>", "Secret": <the identity token>}`, code 0 |
| `get`, no job, or a job that gives no token URL or bearer | out `credentials not found in native keychain`, err naming why, code 1 |
| `get`, a cloud's address of no origin, or a token not had | err naming `TIMBER_CLOUD` or the token URL's words, code 1 |
| `store`, `erase` | err `docker-credential-timber keeps no credential`, code 1 |
| `list` | `{}`, code 0 |
| `version`, `--version` | `docker-credential-timber ` and `timber::VERSION_LINE`, code 0 |
| anything else | err naming the verbs, code 1 |

`main` passes `JobSync::process()`. `JobSync` gains
`identity_token(&self) -> Result<String, Unasked>`, which asks the job's
token with the cloud's origin, `self.cloud()?.as_str()`, as its
audience, as the trade asks it. `docker_credential` reads
`credentials not found` as no credential, as Docker does.

- Not taken: answer for the server's address only where it is the
  cloud's registry. The helper cannot tell the registry's host from the
  cloud's origin without a rule of the cloud's. Docker's
  `credHelpers` names it for one host.

### 3. The registry profile signs in as the job for the hosted host

`registry/hosted.rs` holds
`pub struct Hosted { host: String, cloud: Origin, job: JobSync }`. Its
`token()` is `job.identity_token()`, unreadable naming the job's token
for the cloud's origin where it cannot be had.

`Registry::signing_in(self, sign_in: &SignIn) -> Registry` hands the
client the `Hosted` whose `host` is the registry's own host, and nothing
for any other host. In the client:

- `credential()` answers `DockerCredential::IdentityToken(hosted.token()?)`
  for a client that holds a `Hosted`, and reads no Docker configuration.
  Every other client reads Docker's configuration as before.
- `authorize` checks a `Bearer` challenge's realm before it asks for the
  token: the realm, read as a URL, must have the cloud's origin. Else
  the request is refused, `Why::Said`, naming the realm and the cloud's
  origin, and no token is asked.
- A `Basic` challenge from the hosted host is answered with no
  credential, so the challenge is the answer.
- The identity token is asked at each challenge, once for each
  repository the client reaches, and held only inside the `Bearer` the
  realm answers. So no token outlives its end in the client.

- Not taken: the realm's origin as the token's audience. A registry
  could then steer a token to an origin of its choosing.
- Not taken: one identity token for the client's life. GitHub's token
  ends within minutes, and a long publish would send one past its end.

### 4. The binding hands each store its sign-in

`profiles::store::SignIn` is `Default`, which signs in nowhere, or holds
one `Hosted`. `bind_for`, `bind` and `left` take `&SignIn`, and each
registry they build is built `.signing_in(sign_in)`. `Recorded` gains
`.signing_in(SignIn)`, and signs in each registry a record names, and
the binding's own, with it.

`bindings::signed_in_registry` answers the `SignIn` beside the table:
`Hosted` where the job's registry is `Named(signed)` with
`signed.hosted`, its `host` the part of `signed.name` before its first
`/`, its `cloud` the job's cloud, and its `job` the place's `JobSync`.
Every other answer, and every binding outside a job, gives
`SignIn::default()`. Only commands whose binding trades read a
`Named` registry: publish, rebuild, push, `push --left`, prune, promote,
follow, apply and policy (host-bindings).

- Not taken: the sign-in as a field of the `[store]` table. A table is
  what the host's file says, and a record's store has no table.
- Not taken: the client reading `GITHUB_ACTIONS` and the job's answer
  itself. The profile would read the process's settings, and a unit test
  could not hand it a job.
- Not taken: writing `credHelpers` into the job's Docker configuration.
  That file is timber's action's. Its `auths` for the same host would
  stand beside it, and timber would write a client's configuration.

### 5. A blob over 64 MiB goes in parts

`registry/mod.rs` gains `const PART: usize = 64 * 1024 * 1024`, and the
`Registry` a `part` size, `PART` but in a unit test, which
`#[cfg(test)] pub(crate) fn in_parts_of(n)` sets. `upload_to`:

1. A blob of `part` bytes or fewer: one `PUT <location>?digest=`, as now.
2. A larger one: for each part in order, a `PATCH` of the latest
   location, its absolute form, with `content-type: application/octet-stream`,
   `content-range: <start>-<end>`, the end inclusive, and the part as its
   body. A 202 with a `Location` gives the next location. A 5xx is
   unreadable in the registry's words, any other status is refused in
   the registry's words, and a 202 with no `Location` is unreadable, each
   naming the upload, with nothing more sent. Then a `PUT <location>?digest=` with an
   empty body, read as the single `PUT` is.

`mount`'s fallback and `upload` both go through `upload_to`, so a
declined mount of a large blob goes in parts. No part is sent again.

The stub registry (`registry/stub.rs`) gains `PATCH` of an upload: it
appends the body where the range's start is the length held, answers
416 otherwise, and answers 202 with a new location. Its `PUT` of an
upload appends the body to what the `PATCH`es held. It keeps each
`PATCH`'s range beside the request, so a test reads each part's range.

- Not taken: stream the blob from its file. The store's `put` already
  holds the bytes in memory, and the seam takes bytes.
- Not taken: parts on the hosted registry alone. The claim holds for
  every registry, and zot and the reference distribution prove the same
  code.

### 6. The check on staging, `live::hosted_registry`

A test in `crates/timber/tests/end_to_end/live/hosted_registry.rs`,
behind the `tools` feature, run by hand as `cli:sign-in-hosted-registry`,
tagged `check-sign-in-hosted-registry`, `options: {cache: false}`. Its
settings, from the host's `devenv.local.nix`:

| setting | holds |
|---|---|
| `TIMBER_TOOLS_HOSTED_REPOSITORY` | `<owner>/<name>`, a repository registered with a staging drive whose account keeps the cloud's own registry |
| `TIMBER_TOOLS_HOSTED_REGISTRY` | `<name>/<path>`, the drive's registry as the sign-in names it, such as `registry.codecorral.dev/acme/shop` |
| `TIMBER_TOOLS_HOSTED_TOKEN` | the path of a file holding only a token that may push to the repository, write its workflows and run its actions |

It takes `live::sign_in_registry`'s run, steps 1 to 5 and 7, with these
settings. The steps that both tests take move into `live/github.rs`,
and `sign_in_registry` keeps what it does. Two things differ:

- The step's `registry` input is `<the registry's host>/<the first part
  of its root>/timber-input`, under the hosted host. So timber's action
  writes a password for the hosted host, and the publish passes only
  where timber sends none.
- It reads no index from the host. A host has no sign-in that the
  hosted registry takes until the later unit, and an unsigned read needs
  a repository marked public. The publish's answer is the proof: the
  registry profile reads each tag back after it puts it, so an answer
  that names the hosted store and an index was read there under the
  job's token. <!-- boom: allow registry store -->

### 7. The archive and the flake

`dist.sh` builds `-p timber`, which builds both binaries. It runs each
one's revision line, `timber --version` and
`docker-credential-timber version`, checks each on Linux for no program
interpreter and on macOS for libraries under `/usr/lib` and `/System`
alone, and packs both. The flake's `default` package builds `-p timber`
with `buildRustPackage`, whose install takes every binary of the build,
so `bin/docker-credential-timber` comes with no change to `flake.nix`
but its header's words. `withVersion` copies both.

### 8. The site

`guides/integrations/stores.mdx`: a member row for the cloud's registry;
in "Which store a drive binds", that a job whose sign-in marks the
registry hosted signs in there with its identity token for the cloud's
origin, sent only to the cloud's token service, and reads no Docker
configuration for that host; the helper, its `credHelpers` line and its
answers; and the upload in parts.

### 9. The claims these decisions serve

Decisions 1 to 8 are timber's construction choices, and they stay in
this design
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).
They serve the four source claims of the brief and depart from none.

## Risks / Trade-offs

- [The cloud's token route refuses the form's `client_id=timber`] → The
  live check fails in the route's words. Leaving the field out for the
  hosted host is one line in `authorize`.
- [The cloud gives `push` only to the publish job of the default branch]
  → A bolt's publish to the hosted registry is refused in the registry's
  words, though `every-merge-and-each-deploy-runs-one-timber-workflow`
  gives a bolt's push the rights of main's. That rule is the cloud's
  route. The final report of this stage names it for the planner.
- [A record names the hosted registry, and the job's sign-in now names
  another] → The record's store reads Docker's configuration for that
  host, and the registry refuses in its own words. A published version
  stays where it was published.
- [Docker sends the helper's answer to the realm its 401 names] → The
  token's audience is the cloud's origin alone, and `credHelpers` names
  the helper for the cloud's registry host alone.
- [An installer that takes the archive whole meets a second file] →
  timber's action extracts `timber` from the archive by its name, so it
  is unchanged. An installer that unpacks the whole archive gains the
  helper beside `timber`, which is where Docker looks for it.
- [A large blob's parts and the closing `PUT` are not retried] → The put
  is refused in the registry's words, as a single `PUT` is today. The
  next publish or push puts it again.

## Migration Plan

- No data moves, and no record changes form.
- Order: this change lands on the bolt. The bolt lands on main, timber
  publishes it, and timber's action takes that version. Ops then run
  `moon run cli:sign-in-hosted-registry` with its three settings.
- Rollback: a workflow pins the version before this one. Its jobs send
  the action's password to the hosted registry, which refuses, as today.
