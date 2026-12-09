## Context

The decision `timber-meets-each-system-through-an-adapter` and the
narrative `how-timber-applies-an-environment` settle what an adapter is
and where its definitions come from; see proposal.md for why. The
research they cite, `design/research/2026-12-07-where-each-deploy-runs`
in `boomdrivedev/blueprints` at 757662b, sketches two definitions,
`terraform.adapter.toml` and `fly.timber.toml`, with `settings`,
`credentials`, `env`, `apply` and `read`, and `{{name}}` placeholders.
It leaves open how a credential is handed, how a read answers, and where
a program's own files come from.

What is built that this change stands on:

- An environment's `target` is a table of one key, carried by the policy
  profile as written (`TargetTable { profile, settings }`), and the core
  finds the target bound under that key in `Seams.targets`
  (`crates/timber-core/src/apply.rs`, step 2).
- The core's apply asks a target, in order: `desired` with the chain's
  head, `current`, then, unless the environment runs the head, the
  judgment of the head's claims, `apply` with the verified version, and
  `report`. The judgment comes after `current`.
- `crates/timber/src/profiles/target/mod.rs` binds four code profiles,
  `clan`, `dash0`, `github_release` and `nix_cache`, for `timber apply`
  alone, each over a store binding of its own, the checkout's path, the
  checkout's repository and the host's `Credentials`.
- `profiles/run.rs` runs a program found on `PATH` with variables
  dropped by name or by prefix ending `*`, and variables set after the
  drop. In unit tests a program is answered by a `StandIn`, and
  `under_env` sets the host's variables.
- `profiles/target/file_artifact.rs` reads a verified version's index
  and each file artifact's bytes by digest. The file projection packs
  one file per output and opens no archive.
- `profiles/target/token.rs` reads a credential's file at use, for the
  targets whose tool takes no file.
- `profiles/policy/file/givens.toml` is a TOML file embedded in the
  binary with `include_str!`, under taplo like every other TOML file.
- Alchemy 2.0.0-beta.88, as Boomdrive Cloud pins it, read on 2026-12-08:
  `alchemy deploy [entrypoint] --stage <stage> --yes` applies a stage
  without asking; a stack's output is kept in its state at
  `<stack>/<stage>/output` once a deploy succeeds; `alchemy state read
  <path> --config <entrypoint>` prints that path's value as JSON, from
  the state store the entrypoint configures; `ALCHEMY_HOME` names the
  folder of its profiles; the Cloudflare provider reads
  `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`. Boomdrive Cloud's
  stack is `Alchemy.Stack("control-plane", ...)` in
  `workers/control-plane/alchemy.run.ts`, the same name as its
  component.

## Goals / Non-Goals

**Goals:**

- One reader of definitions, the same for timber's own, the host's and
  the repository's, and one target that runs a definition.
- The core stays naming no system: a definition crosses it as data.
- The `alchemy` adapter deploys a stage of a program at the version's
  revision and reads what the stage runs.

**Non-Goals:**

- A definition's shape. Every definition here is a push adapter: its
  desired is the head. The pointer and self shapes add a key when their
  first adapter comes.
- Renaming `TargetProfile` or the `profile` key of the policy's
  machine-readable answer (D9).
- A change to the order in which the core asks a target (D3).

## Decisions

### D1. A definition's form

```toml
[adapters.<name>]
at_revision = true                  # optional, default false
folder = "{{folder}}"               # optional, the checkout's root
credentials = "value"               # optional: "path" or "value"
drop = ["ALCHEMY_*"]                # optional: names, or prefixes ending *
env = { ALCHEMY_HOME = "{{scratch}}" }   # optional
apply = [["alchemy", "deploy", "{{program}}", "--stage", "{{stage}}", "--yes"]]

[adapters.<name>.settings]          # optional
stage = {}                          # required
stack = { default = "{{component}}" }

[adapters.<name>.read]              # optional
run = [["alchemy", "state", "read", "{{stack}}/{{stage}}/output", "--config", "{{program}}"]]
index = "/timber/index"             # JSON pointer
at = "/timber/at"                   # JSON pointer
```

The reader is `crates/timber/src/profiles/target/adapter/definition.rs`.
It takes a TOML table and where it is written, `.config/timber.toml at
<revision>`, the bindings file's path, or `timber's own <name>`, and
answers a definition or the words that make it unreadable: the table,
where it is written, and the key or the placeholder. It checks every
placeholder against the settings and against where it stands (D4, D6).
Settings are strings only, since every one is put into an argument or
a variable.

The environment's table, `target.<name>`, holds the settings and
`credentials`, a table of variable to host credential name. The
definition says once how every credential goes: `path` puts the file's
path in the variable, `value` puts the file's trimmed text there, read
at the moment of the operation through `token.rs`.

- Not taken: the research's two forms, `credentials = { path_in = "*" }`
  and `credentials.token = { value_in = "FLY_API_TOKEN" }`. One mode
  for each definition, with the variable named by the environment,
  covers both examples with one form, and the same environment table
  names a credential whatever the adapter.
- Not taken: a credential's path in an argument. No definition here
  needs one. Dash0, which does, stays code.
- Not taken: settings of any TOML type. A list or a table has no one
  way into an argument.

### D2. Three sources, made at two moments

- **timber's own and the host's** are bound by name when `timber apply`
  binds its targets. `profiles/target/mod.rs` binds the four code
  profiles and each definition timber ships, read from TOML files
  embedded in the binary, today `adapter/alchemy.toml`. Then each of the
  host's `[adapters.<name>]` replaces any of timber's own of that name.
  A definition of the host's that does not read makes every command
  bound by the file unreadable, as a broken `[credentials]` does, since
  the binding reads the file for every command. The bindings module
  reads the table and hands each definition to the reader. It names no
  tool.
- **The repository's** is read at the landed revision, as the rest of
  the policy is (`the-policy-is-read-from-a-landed-revision`). The
  policy profile reads `[adapters]` as a table of tables and carries the
  definition of the environment's adapter with its target, as
  `TargetTable.definition: Option<serde_json::Value>`, read in no part.
  The core hands it to the binding's maker, `Seams.adapters`, which
  reads it and answers a target. So the repository's definition stands
  over the host's and timber's own, and a definition is taken whole.
- Not taken: the binding reading the repository's file from the
  checkout. The checkout may be at another revision than the landed
  head that names the environment.
- Not taken: a policy operation that answers every definition. The core
  needs the one its environment names, and the target table already
  travels from the policy to the core.

For every command but apply, the binding's maker answers unreadable,
saying the command binds no adapter, as the target map is empty there
today.

### D3. A read knows no version, and the core's order stays

The core asks `current` before it judges the head's claims, and hands a
target no version there. So a read's runs may name the settings,
`{{component}}`, `{{environment}}` and `{{scratch}}`, and never the
version or its files. The Alchemy read needs only the checkout's
program, which locates the stage's state store.

- Not taken: judging the claims before `current`, and handing `current`
  and `report` the verified version. It changes the target seam for the
  four code profiles, the fakes and the suite, and makes an apply of an
  environment that already runs the head judge claims it never needed.
  It would let a read run the version's own files. The research's
  `terraform` read used `{{files}}`. Its change reads with the
  checkout's module, or makes this change of order then.

### D4. The runs run in the checkout, at the version's revision where a definition says so

Every run runs in the checkout `timber apply` runs in, or in `folder`
inside it. `folder` is a path inside the checkout once its placeholders
are filled, and anything else is unreadable. Where a definition names
`at_revision = true`, its apply first asks git, in the checkout, for its
head and for the tracked files' changes
(`git rev-parse HEAD`, `git status --porcelain --untracked-files=no`),
and refuses unless the head is the revision the verified index names and
nothing is changed. An Alchemy program is the repository's own source:
the program at another revision would deploy another stage than the
version's.

- Not taken: a detached worktree at the version's revision, as the clan
  push profile makes. A worktree holds none of the program's installed
  packages, so a program in JavaScript cannot start there.
- Not taken: the program as one of the version's files. The file
  projection packs one file for each output and opens no archive.
- The read runs before the claims are judged, in the checkout. The
  checkout is the operator's own, and timber already runs in its shell.
  The version's own files reach a run only after the judgment, in
  `{{files}}`.

### D5. A run's variables

A run sees the host's variables less `drop`, then `env`, then the
credentials, then, for an apply, `TIMBER_INDEX`, `TIMBER_VERSION`,
`TIMBER_TAG`, `TIMBER_FILES` and `TIMBER_AT`. This is `run.rs`'s
`env_drop` and `env_set` as they are. `{{scratch}}` is an empty folder
made for the operation and removed after it. A definition points its
tool's own home there, `ALCHEMY_HOME` for Alchemy, so no profile of the
host's is read. A credential's variable may not be `PATH`, `HOME`,
`TMPDIR`, one `env` sets, or one beginning `TIMBER_`.

- Not taken: an empty environment. A program in a devenv or Nix shell
  needs the shell's variables, such as `SSL_CERT_FILE`, and the code
  profiles drop their tool's prefixes, `GH_*` and `CACHIX_*`, rather
  than clear the environment.
- Every apply's runs are handed the version in `TIMBER_*`, so a
  definition need not pass it and a program reads it one way under any
  adapter.

### D6. An apply's placeholders and its files

`{{index}}` is the index's digest as `sha256:<hex>`, `{{version}}` the
version, `{{tag}}` the tag the core made, `{{at}}` the moment of the
apply's first run from `crate::clock`, RFC 3339 in UTC to the second,
and `{{files}}` a folder of the apply's own. Before the first run, the
apply writes each file artifact the index holds there, under its name,
read through the target's store binding by digest with
`file_artifact`. The folder is removed after the last run.

### D7. The target that runs a definition

`crates/timber/src/profiles/target/adapter/mod.rs` holds `Adapter`, a
`Target` over a definition, its name, the checkout's path, a store
binding of its own and the host's `Credentials`:

1. Every operation reads the environment's table against the
   definition first: each key a setting or `credentials`, each setting a
   string, each required setting there, each credential's variable
   allowed. Desired then answers the head and runs nothing.
2. Current and report resolve the credentials, run the read's runs in
   order, and read the last run's standard output as JSON, taking the
   digest at `index` and the text at `at`. A definition with no `read`
   answers unreadable, saying the adapter reads nothing of what runs.
3. Apply resolves the credentials, checks the revision where the
   definition asks, writes `{{files}}`, and runs each run in order. The
   first run that exits other than zero answers unreadable naming its
   program, with its standard error verbatim.

A run is never passed through a shell: each list is the program and its
arguments, each placeholder filled inside one argument.

### D8. The alchemy adapter

`crates/timber/src/profiles/target/adapter/alchemy.toml`, embedded:

```toml
[adapters.alchemy]
at_revision = true
folder = "{{folder}}"
credentials = "value"
drop = ["ALCHEMY_*", "CLOUDFLARE_*"]
env = { ALCHEMY_HOME = "{{scratch}}", ALCHEMY_TELEMETRY_DISABLED = "1" }
apply = [["alchemy", "deploy", "{{program}}", "--stage", "{{stage}}", "--yes"]]

[adapters.alchemy.settings]
stage = {}
stack = { default = "{{component}}" }
folder = { default = "." }
program = { default = "alchemy.run.ts" }

[adapters.alchemy.read]
run = [["alchemy", "state", "read", "{{stack}}/{{stage}}/output", "--config", "{{program}}"]]
index = "/timber/index"
at = "/timber/at"
```

A program records what it runs by returning, among its stack's outputs,
`timber: { index: process.env.TIMBER_INDEX, at: process.env.TIMBER_AT }`.
Alchemy keeps the output only once a deploy succeeds, so the read
answers the version of the last deploy that finished. `alchemy` is found
on `PATH`, as `dash0`, `gh` and `clan` are: `timber apply` runs in the
repository's shell, which pins the CLI the program is tested with.

- `--yes`: the signed move is the yes, and each apply checks it before
  it runs anything. Boomdrive Cloud's own `apply-staging` task, which
  refuses `--yes`, is replaced by timber in its adoption.
- `stack` defaults to the component's name, so Boomdrive Cloud's
  `[environments.control-plane.production.target.alchemy]` with `stage`
  alone reads `control-plane/production/output`. Its `folder` is
  `workers/control-plane`.
- Not taken: reading what runs from the Worker or another resource. The
  stack's output is the one place every Alchemy program has, whatever
  its providers.

### D9. Seams and words

`timber-seams`: `TargetTable` gains `definition`, serialized only where
present. `Seams` gains `adapters: Box<dyn Adapters>`, whose one
operation is `defined(name, definition) -> SeamResult<Box<dyn Target>>`.
`timber-core`'s apply asks it where the target carries a definition,
otherwise `seams.target(name)`. `timber-fakes` gains the fake maker.

The code keeps `TargetProfile` and the `profile` key of the policy's
machine-readable answer: an adapter's name is what an environment's
target table names, and renaming the type and the key would change the
JSON every surface reads, for no change of behaviour. Specs, comments
and the site say adapter.

### D10. Tests

- The reader: one table of cases for every refusal, each answer a
  snapshot, as `wrong-input-is-one-table-of-cases-for-each-input`
  binds, under `adapter/wrong/`.
- The target: unit tests over `StandIn`s for the programs and git, and
  `under_env` for the host's variables, as the code profiles' tests are
  (`timbers-unit-tests-answer-each-program-with-a-stand-in`). The
  conformance suite's target group runs over it in a submodule `group`.
- The maker: the conformance suite's `adapters` group runs over the
  fake maker and over `adapter::Made`, and the fake has no tests of its
  own (`a-fake-is-proved-by-its-seams-suite-alone`).
- The binary: one test in `crates/timber/tests/end_to_end/` applies an
  environment through a definition the repository writes, its runs a
  script in the scratch repository, through `timber apply`.
- A live Alchemy stage is not run (proposal, out of scope).

## Risks / Trade-offs

- [A program that does not record `timber` in its output reads as
  holding no marker.] → current is unreadable, never a guess, and every
  apply deploys again; the site's page says what the program returns.
- [Alchemy is a beta, and `state read`'s path or its output may change.]
  → The definition is data: a host or a repository can stand a
  definition of its own over timber's until timber ships a new one.
- [`at_revision` refuses a host's apply in a checkout ahead of the
  version.] → The refusal names both revisions. What runs the apply
  checks out the version's revision, as the binding change gives it.
- [A credential's variable named by the environment can shadow a
  variable the program relies on.] → `PATH`, `HOME`, `TMPDIR`, `env`'s
  names and `TIMBER_*` are refused; the rest is the operator's own
  choice, in the repository they review.
- [The read runs the checkout's program before the claims are judged.]
  → The checkout is the operator's own and runs timber's shell already.
  No file of the version reaches a run before the judgment.

## Migration Plan

Nothing moves. Every environment that names `clan`, `dash0`,
`github_release` or `nix_cache` reaches the same code profile, since no
host or repository defines those names today. A bindings file with no
`[adapters]` binds as before. Rollback is a revert: an environment that
names `alchemy` is then absent naming it, and nothing else changes.
