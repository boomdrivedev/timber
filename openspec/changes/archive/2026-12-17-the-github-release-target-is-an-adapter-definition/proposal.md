## Why

The accepted decision `timber-meets-each-system-through-an-adapter`
makes each system an adapter: a definition in TOML of the program the
apply runs, its settings, its credentials and how to read what runs.
timber holds code for an adapter only where it reads more than one run
says, or where its apply reconciles across versions (its point 4, and
C.12). The GitHub release target, `github_release`, is still a profile
written wholly in code: every run of `gh`, its variables and its token
are code, and so is the reading of its table. A host or a repository
cannot change one argument of it without a release of timber. This
change makes it a definition timber ships, with code for its reads and
the reconcile they drive alone.

## What Changes

- **timber ships `github_release` as a definition**, read by the one
  reader of definitions and bound under that name on every host, as
  `alchemy` is. It names `gh` and each run's arguments, the settings
  `assets` and `draft`, the credential handed by value in `GH_TOKEN`,
  the host's `GH_*` and `GITHUB_*` dropped, and `GH_CONFIG_DIR` the
  operation's own empty folder. A host's or a repository's
  `[adapters.github_release]` stands over it whole.
- **A definition may name timber's code.** `code` names a part of
  timber's own code that reads the system where one run does not say
  enough, today `github_release` alone. Such a definition names, under
  `runs`, each run that code asks for by its role, and no `apply` or
  `read`. The code picks which run runs, fills the placeholders that
  only a read can answer, and reads each run's answer. It holds no
  program, argument, variable or credential.
- **Settings of a type.** A setting may be a `boolean`, or `outputs`: a
  list of the component's output names, each once, each a name every
  system keeps as given. An apply refuses an output the version holds no
  file of. A string stays the setting's type where it names none.
- **One credential by its variable.** A definition may name
  `credential`, the variable its one credential is handed in. Its
  installations then name the host's credential by `credential`, and no
  `credentials`.
- **What timber gives.** Every run may name the checkout's repository,
  `{{repository}}`, and its owner and name. An apply's runs may name
  `{{notes}}`, a file of the apply's own that holds the version's notes.
- **Every behaviour of the target holds.** An installation's table keeps
  its form, `credential`, `assets` and `draft`, so timber's own policy
  and sluice's read as they do today. Each read of GitHub, each refusal,
  the draft found and finished, the assets uploaded only where the
  release lacks them, `v<major>` moved from the object read, and current
  and report hold as the spec states them. The target's tests carry over
  to the adapter.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `adapter-definitions`: a definition's keys gain `code`, `runs` and
  `credential`; a setting gains its type; placeholders gain the
  checkout's repository and the version's notes; current, report and
  apply of a definition that names code are that code's.
- `github-release-target`: the target is timber's own definition named
  `github_release` over code for its reads, and every run of `gh` is the
  definition's.

## Impact

- `crates/timber/src/profiles/target/adapter/`: the reader takes `code`,
  `runs`, `credential` and typed settings; the table reader reads them;
  the target hands a code definition's current, report and apply to its
  code; `github_release.toml` is shipped beside `alchemy.toml`.
- `crates/timber/src/profiles/target/github_release/`: its table reader
  goes; its reconcile stays, reaching GitHub through the definition's
  runs by role; its tests carry over to the adapter.
- `crates/timber/src/profiles/target/mod.rs`: `github_release` is bound
  from the shipped definition, not among the code profiles.
- `crates/timber/tests/end_to_end/live/github_release.rs`: the by-hand
  run builds the adapter from timber's own definition.
- `site/`: the targets page says `github_release` is a definition with
  code for its reads, and documents `code`, `runs`, `credential` and a
  setting's type.
- Boom: a decision for how a definition names timber's code, proposed by
  a task of this change.

## Out of scope

- `dash0`, `nix_cache` and `clan` stay profiles in code. Each becomes a
  definition over code of its own, in this change's form, in a later
  change of its own.
- A removal program, which an adapter names only where its installation
  follows a channel pattern. `github_release` follows none.
- Credentials through SecretSpec (`timber-gets-each-credential-through-secretspec`):
  the definition hands its credential as the host's `[credentials]`
  gives it today, and the change that builds SecretSpec changes every
  adapter's source of credentials at once.
