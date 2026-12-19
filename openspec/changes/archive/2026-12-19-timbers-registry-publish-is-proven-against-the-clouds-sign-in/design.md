# Design

## Context

See proposal.md for why. The design rests on these accepted claims:

- `timber-binds-the-registry-of-the-checkouts-drive@91e962547a77`, which
  amends the brief's `@172500e05fa2` with no change for a job: a job
  learns its drive's registry only from the cloud at sign-in.
- `a-published-version-stays-where-it-was-published@34e1ca977684` and
  `a-change-of-registry-takes-effect-at-the-next-publish@e9edcb58c069`:
  each publish writes to the registry that the sign-in names then, and
  its record names that registry.
- `an-outside-registry-is-reached-with-the-callers-own-credential@0ad8ce46f894`
  and `timber-keeps-no-credential`: a job reaches an outside registry
  with its forge's own identity, which timber reads from Docker's
  configuration at use.
- `a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@2b1b322c2671`,
  `a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@d0b19605ecdb`
  and `no-gate-check-needs-a-persons-sign-in@cc29446f3bf2`, which shape
  the live check.

The cloud's contract is the proposed decision
`a-timber-sync-tokens-answer-names-the-drives-registry@c9a9c123b0c8`, as
the cloud's main serves it (boomdrive-cloud `dad8b27f`). The decision is
not yet accepted, so this design reads the cloud's published schema,
`calls/host/schema/v6/SyncTokenAnswer.schema.json`.
`POST /ci/v2/sync-token` takes version 1's body and answers that schema.
For timber's store, `registry` is `null` or
`{ name, path, hosted }`, with no other property. A repository's name in
it is `<name>/<path>/<owner>/<repository>`. Version 1 of the trade
answers as before and names no registry. The schema's examples are
`{ "name": "registry.timber.dev/acme", "path": "shop", "hosted": true }`
and `{ "name": "ghcr.io/acme-inc", "path": "shop", "hosted": false }`.

What stands on the bolt, from
`2026-12-17-timber-publishes-where-sign-in-names-and-records-the-registry`:

- `job.rs`: `TRADE` is `/ci/v1/sync-token`. `Traded.registry` keeps the
  answer's value, `null` among them. `JobRegistry::of` takes a string
  that `Registry::new` takes as `Named(String)`, `null` as `None`, and
  anything else as `Unnamed(Option<String>)`. Each 200 writes the job's
  shared `Arc<Mutex<JobRegistry>>`.
- `bindings::signed_in_registry` binds `Named(path)` as
  `[store] registry = path`, refuses `None` with `Why::NoRegistry`, and
  answers `Unnamed` unreadable naming the cloud's origin and the value.
- A record names the store as `named` writes it, `registry <host>/<root>`.
- `JobSync::answered` stands a job in for the binding's tests.
- `live/actions_workflow.rs` clones a repository with a token file,
  commits a policy and the workflow `timber init actions` writes, pushes,
  finds the push's run, prints its jobs, and removes its files after.
  Its helpers are private to it.

## Goals / Non-Goals

**Goals:**

- A job's trade takes the registry from the answer that the cloud's
  main gives, and binds the same `[store] registry` text as before, so
  records, status and every reader are unchanged.
- One check, run by hand, shows the whole path on staging: the sign-in
  names the account's registry, the publish writes there, and its
  answer names that store.

**Non-Goals:**

- Any act that `hosted` would change. See proposal.md, out of scope.
- A fallback to version 1 of the trade.
- Deleting what the check publishes. A published version stays where
  it was published.

## Decisions

### 1. The trade posts version 2

`TRADE` becomes `/ci/v2/sync-token`. The body, the bearer, the identity
token's audience, and the reading of 429, 502, 503, 504 and of a
refusal's `{ refused, words }` stay as they are. The 200 answer's
`token`, `store` and `expires_at` are read as now.

- Not taken: version 2, and version 1 where version 2 answers 404.
  Version 1 names no registry, so an account's drive could not bind
  anything from it. A cloud with no version 2 now answers 404 with its
  words, and that answer is the trade's failure, as any other is.

### 2. The registry is read as the cloud writes it

`JobRegistry::Named` holds a `SignedIn { name, path, hosted }`, all its
fields public, with `root()`, `<name>/<path>`. `JobRegistry::of` takes:

- an object with exactly the keys `name` (string), `path` (string) and
  `hosted` (boolean), whose `root()` `Registry::new` takes, as
  `Named`;
- `null` as `None`;
- no key as `Unnamed(None)`;
- anything else as `Unnamed(Some(<the value as JSON text>))`. This
  includes a string (the form this bolt read before), an object that
  lacks a key or holds another key, a key of another type, and a
  `root()` that `Registry::new` refuses, such as a `name` of
  `https://ghcr.io`.

The reader is a serde struct with `deny_unknown_fields`, decoded from
the kept `Value`. So a field the cloud adds later goes into a new
version, as the cloud's schema rule says
(`a-released-schema-version-only-grows`).

`signed_in_registry` binds `Named(signed)` as
`[store] registry = signed.root()`. The bound `Source`, and so every
record, reads `registry <name>/<path>`, as before. The unreadable words
for `Unnamed(Some(value))` become: "`<origin>` named `<value>`, which is
not a registry's `name`, `path` and `hosted`, as
`/ci/v2/sync-token` answers one". The words for `Unnamed(None)` are
unchanged.

- Not taken: keeping the string form beside the object. No cloud ever
  served the string. It was this bolt's reading before the cloud's
  design, and a second form would keep a reader that nothing answers.
- Not taken: binding `name` alone and joining the path in the registry
  profile. The registry profile binds a host and a root. The join is the
  cloud's rule, `<name>/<path>`, and it is made once, where the answer
  is read.

### 3. `hosted` is kept and changes no act

The binding reaches either kind of registry with the credential that
Docker's configuration gives for its host, read at use. So a job binds
`registry.timber.dev/acme/shop` as it binds `ghcr.io/acme-inc/shop`.
The registry answers a job that holds no credential for it in its own
words, naming the registry, as it does now. `hosted` stays on the job's
registry, so the change that gives a job a credential for the cloud's
own registry reads it there, and not from a second reader of the
trade's answer.

- Not taken: refusing `hosted: true` in a job before anything is put.
  It would block a job whose step logged in to that host, and it would
  guess at a sign-in that a later change defines.

### 4. The live check, `live::sign_in_registry`

A test in `crates/timber/tests/end_to_end/live/sign_in_registry.rs`,
behind the `tools` feature. It runs by hand as `cli:sign-in-registry`,
tagged `check-sign-in-registry`, with `options: {cache: false}`, so a
run always reaches GitHub.

Its settings, from the host's `devenv.local.nix`:

| setting | holds |
|---|---|
| `TIMBER_TOOLS_SIGN_IN_REPOSITORY` | `<owner>/<name>`, a repository registered with a staging drive |
| `TIMBER_TOOLS_SIGN_IN_REGISTRY` | `<name>/<path>`, the drive's registry as the sign-in names it, such as `ghcr.io/acme-inc/shop` |
| `TIMBER_TOOLS_SIGN_IN_TOKEN` | the path of a file holding only a token that may push to the repository, write its workflows, run its actions, and read its packages in that registry |

It also uses `TIMBER_TOOLS_GH_CLI` and `TIMBER_TOOLS_GIT`, the tree's
pins. Before anything reaches GitHub, it reads all three settings and
fails naming each that is missing. It then reads the repository's
variable `TIMBER_DRIVE` with `gh variable get`, and fails naming the
repository and `TIMBER_DRIVE` where the repository sets none.

The run:

1. It clones the repository with the token alone, under a sealed home,
   as `actions_workflow` does. It refuses a default branch
   that already holds timber's policy file or workflow, as
   `actions_workflow` does.
2. It commits a policy file that declares nothing, so the one component
   is the repository, with no output (`a-publish-runs-no-build-tool`).
   It also commits a file of the run's own under `proof/`, with the
   subject `fix(proof): <nonce>`, so the publish derives a new version.
3. It runs the built binary's
   `timber init actions --branch <default branch>`, then adds two lines
   by hand, as timber's own `timber.yml` holds one:
   - the job's `env: {TIMBER_CLOUD: https://timber.codecorral.dev}`,
     staging's address;
   - the step's `registry: <host>/<first segment of name>/timber-input`.
     timber's action requires this input, and logs in to its host with
     the job's own token. It is a root that the account does not name,
     so an answer that names the input's root, and not the sign-in's,
     fails the check.
4. It pushes, finds the push's run by its head commit, and waits for the
   run to end, within 15 minutes.
5. It reads the run's log with `gh run view --log`. There, timber's
   action prints timber's answer. It takes the publish's answer of the
   repository's component, and requires `published: "version"`, a
   `store` of `registry <TIMBER_TOOLS_SIGN_IN_REGISTRY>`, and an
   `index`. Where the store is another, it fails naming both.
6. It reads that index in `<registry>/<owner>/<name>` through timber's
   registry profile. A Docker configuration in the test's own folder
   gives the token for the registry's host, through `DOCKER_CONFIG` for
   the test's process alone. It requires an index of that digest.
7. Whatever the run answered, it pushes a commit that removes the files
   it added, and says where it could not. The published version stays.
   The check prints its version, tag and registry.

`actions_workflow.rs`'s clone, git, `gh`, run-finding and job-printing
helpers move into `live/github.rs`, a module that both tests use. What
`actions_workflow` does is unchanged.

- Not taken: run the check in this change's apply stage with a fix
  build of this change. A fix build is only for the workflows that a
  stuck version stops, and the planner chose to keep to that claim.
- Not taken: a dispatch in place of a push. Only a push of the
  repository's own timber workflow on its default branch carries
  `timber.publish`
  (`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity`).
- Not taken: read the record with `timber status` from the host. The
  host is not attached to staging's account. The publish's answer names
  the store that it handed the drive store as the record's
  (`Published.store` is the `Ask`'s store, which `record` writes).

### 5. The claims these decisions serve

Decisions 1 to 4 are timber's construction choices, and they stay in
this design
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).
They serve the three source claims of the brief. They depart from none.

## Risks / Trade-offs

- [A released timber that reads version 1 runs against a cloud that
  serves both versions] → Its jobs stay unreadable for an account's
  drive, as they are today. A drive of no account is unaffected.
- [timber's action logs in only to the host of its `registry` input] →
  A repository whose workflow names no `registry` has no credential for
  an outside registry, and its publish is refused in the registry's
  words. The check names the input by hand. Logging in to the host that
  the sign-in names is a change to timber-action, which this design
  hands to the planner.
- [The check's settings or the staging drive are missing when ops run
  it] → It fails before anything reaches GitHub, naming each missing
  setting, and the repository's `TIMBER_DRIVE`.
- [Each run publishes a version that stays in the registry] → A small
  file artifact and its index each time. The repository is the proof's
  own, and no channel depends on it.
- [The log's form of timber's action changes] → The check fails naming
  what it could not find, and prints the log's lines of the step.

## Migration Plan

- No data moves, and no record changes form.
- Order: this change lands on the bolt. The bolt lands on main, timber
  publishes it, and timber's action takes that version. Ops then run
  `moon run cli:sign-in-registry` with the three settings.
- Rollback: a workflow pins the version before this one. Its jobs read
  version 1 and bind no registry for an account's drive, as today.
