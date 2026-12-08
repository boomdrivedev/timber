## Why

timber reaches a system only through a target profile written in code, so
each new system waits for a release of timber, and an operator cannot add
one. The accepted decision `timber-meets-each-system-through-an-adapter`
makes each system an adapter: a definition in TOML of the program the
apply runs, its settings, its credentials and how to read what runs.
timber ships its own definitions, and a host or a repository adds more
under `[adapters.<name>]`. An environment names an adapter and its
settings, never a command line. The narrative
`how-timber-applies-an-environment` gives Boomdrive Cloud's stages as the
first example: each stage of its Alchemy program is an environment that
names `alchemy` and its stage. This change builds the definitions and
ships the `alchemy` adapter.

## What Changes

- **An adapter definition** is a table of TOML: the settings its
  environments give, each required or with a default; how the
  environments' credentials reach its programs, by their paths or by
  their values, each in a variable that the environment names; the
  host's variables its programs must not read; the variables it sets;
  the runs of the apply, in order; and the read of what runs, its runs
  and where its answer holds the index and the time. A definition reads
  `{{name}}` placeholders for its settings and for what timber gives.
  Anything else in it is unreadable, naming it (45, C.12).
- **Three sources, one name.** timber's own adapters are its code
  profiles and the definitions it ships. A host defines adapters under
  `[adapters.<name>]` in its bindings file, and a repository under
  `[adapters.<name>]` in `.config/timber.toml` at the landed revision.
  The repository's definition stands over the host's, and the host's
  over timber's own, whole and never merged.
- **An environment names an adapter.** `target.<adapter>` names the
  adapter, and its table holds the adapter's settings and, under
  `credentials`, which host credential goes in which variable. The
  policy carries the repository's definition of that adapter beside the
  environment's target, as written.
- **A definition's runs.** Each run is a program found on `PATH`, run in
  the checkout, with the host's variables less those the definition
  drops, and with the definition's variables and the credentials set
  for that run alone. A credential handed by value is read from its file
  at the moment of use and given to no other program (118). An apply's
  runs are also given the verified version: its index, version, tag, the
  moment the apply started, and a folder of its own that holds the
  version's file artifacts, each under its name. A definition that says
  its runs read the repository's files at the version's revision has its
  apply refused unless the checkout is at that revision with no change
  to its tracked files. The first run that fails stops the apply, and
  its words are the answer (59).
- **What runs is read by the definition's read.** `current` and `report`
  run the read and take the index and the time from its answer, a JSON
  document, at the pointers the definition names. A read knows no
  version, since the core asks `current` before it judges the head's
  claims. A definition with no read answers current and report
  unreadable, as a target that holds no marker does (89, 91, 119).
- **timber ships `alchemy`**, the adapter for a stage of an Alchemy
  program: `alchemy deploy <program> --stage <stage> --yes` in the
  program's folder of the checkout at the version's revision, and
  `alchemy state read <stack>/<stage>/output` to read what the stage
  runs. The program records `TIMBER_INDEX` and `TIMBER_AT` in its
  stack's output under `timber`. Its settings are `stage`, and `stack`,
  `folder` and `program`, which default to the component's name, the
  checkout's root and `alchemy.run.ts`.
- **The core makes a target from a repository's definition.** The
  binding holds one maker of targets from definitions beside the targets
  bound by name. The core asks it where the policy carries a definition
  for the environment's adapter, and otherwise finds the target bound
  for that name.
- **The bindings file and its module.** The host's file takes
  `[adapters.<name>]`, and a definition it cannot read makes every
  command bound by the file unreadable, as a broken `[credentials]`
  does. The flake's module declares `settings.adapters.<name>`.

## Capabilities

### New Capabilities

- `adapter-definitions`: the form of an adapter definition, its three
  sources and their order, an environment's settings and credentials
  read against its definition, and how a definition's runs apply a
  version and read what runs.
- `alchemy-adapter`: timber's own definition for a stage of an Alchemy
  program, its settings, its runs and what the program records for the
  read.

### Modified Capabilities

- `policy-file`: the repository's `[adapters.<name>]`, carried as
  written with each environment whose target names that adapter; an
  environment's target names an adapter.
- `host-bindings`: the host's `[adapters.<name>]`, a broken one binding
  nothing, and every adapter bound by its name with the host's
  definition over timber's own.
- `host-bindings-module`: the module declares `settings.adapters.<name>`.
- `environment-apply`: apply reaches the adapter the environment names,
  the repository's definition first, then the binding's.
- `seam-contracts`: the policy's environments carry the repository's
  definition of an environment's adapter, and the binding holds one
  maker of targets from definitions.
- `seam-fakes`: the fake binding makes a target from a definition and
  records each definition it is handed.

## Impact

- `crates/timber-seams`: the target table carries a definition; the
  binding gains the maker of targets from definitions.
- `crates/timber-core/src/apply.rs`: the target found through the maker
  or by name.
- `crates/timber-fakes`: the fake maker.
- `crates/timber/src/profiles/target/adapter/`: a new module, the
  definition's reader, the target that runs a definition, and
  `alchemy.toml`, embedded; `profiles/target/mod.rs` binds timber's own
  definitions and the host's.
- `crates/timber/src/profiles/policy/file/`: `[adapters]` read and
  carried.
- `crates/timber/src/bindings/`: `[adapters]` read; `[targets]` stays
  unreadable.
- `nix/modules/options.nix` and `nix/tests/`: the module's option and its
  file.
- `site/src/content/docs/guides/integrations/targets.mdx`: adapters and
  the `alchemy` adapter.
- Boom: decisions for the definition's form and the `alchemy` adapter.

## Out of scope

- The pointer and self shapes, `flux`, `argocd` and `nix_switch`, and the
  other push adapters, `terraform`, `hcp_terraform`, `cloudformation`
  and `paymaster`: each is a later change of its own, which adds its
  definition, or its code where it reads more than one run says. A
  definition here is a push adapter.
- Moving `nix_cache`, `clan`, `github_release` or `dash0` into
  definitions. Each reads more than one run says, so each stays code
  (`timber-meets-each-system-through-an-adapter`, item 4).
- What runs the apply, an environment's `runs`: the change
  `each-environments-policy-names-what-runs-its-apply`.
- A proof of `alchemy` against a live Alchemy stage. It waits on Boomdrive
  Cloud binding its stages through timber in a change of its own, whose
  program records `timber` in its output and whose CI job runs timber's
  action. Here the adapter is proved with a stand-in `alchemy`.
