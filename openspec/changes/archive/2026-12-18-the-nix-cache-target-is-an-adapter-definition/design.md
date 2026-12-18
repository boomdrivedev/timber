# Design

## Context

See proposal.md, Why.

**The target today.** `crates/timber/src/profiles/target/nix_cache/` is
a profile in code, bound in `code()` of `profiles/target/mod.rs` as
`NixCache::new(store, credentials)`. `table.rs` reads `attic`,
`cachix`, `credential` and `closures`. `apply` reads the version's
index and each closure's roots through `nix_closure`, checks every root
valid in the host's store with `nix-store --check-validity`, reads the
Cachix token through `token`, and runs `attic push` or `cachix --config
<empty folder>/cachix.dhall push`.

**The adapter in this branch.** `adapter::definition` is the one reader
of a definition. A setting is a string, required or given a default.
`credentials = "value"` hands each credential's text in the variable
that the installation's `credentials` table names. `drop` removes host
variables, by name or by a prefix ending `*`, before `env` and the
credentials are set. `at_revision = true` refuses an apply unless the
checkout's head is the index's revision with no change to a tracked
file. An apply writes each file artifact of the version under its name
in `{{files}}`, and every run is given `{{component}}`,
`{{installation}}` and `{{scratch}}`, the operation's own empty folder.
A definition with no `read` answers current and report unread. A run
that exits other than zero answers unreadable, naming its program and
every argument, and carrying its standard error. timber's own
definitions are listed in `SHIPPED` (`profiles/target/mod.rs`), each a
TOML file that a module of `adapter/` embeds, as `alchemy.rs` embeds
`alchemy.toml`. In the library's unit tests, every program a run starts
is answered by a stand-in (`timbers-unit-tests-answer-each-program-with-a-stand-in`).

**The work before this one.** Pull request 116, merged into the bolt
`the-nix-cache-target-builds-the-versions-list` at commit 5cac250 and
never landed on main, gave the profile in code a `build` key: it made a
detached worktree at the version's revision, made every package of
`<build>.<system>` with one `nix build`, compared the paths with the
list, and pushed them. Its decision,
`the-nix-cache-target-makes-the-lists-paths-at-the-versions-revision`,
was withdrawn, naming this change as the one that carries the
behaviour. Its acceptance test and its delta spec's scenarios carry over
here.

**main's adapter.** This bolt was cut from main before
`the-github-release-target-is-an-adapter-definition` landed. main's
reader adds typed settings, a definition's `code` and its one
`credential`. This design uses only what both readers take: string
settings, the installation's `credentials` table, `drop`,
`at_revision`, `{{files}}` and `{{scratch}}`.

## Goals / Non-Goals

**Goals:**

- The Nix cache target is one definition timber ships, and timber holds
  no code of the target's own.
- An apply on a fresh machine of a system makes the version's list at
  its revision, refuses a list that differs, and pushes only the list.
- The Cachix token reaches `cachix` alone, never `nix`.

**Non-Goals:**

- No change to the adapter's reader, its runs or its answers.
- No apply that pushes only what the host holds. Every apply builds.
- No signing key for Cachix and no new credential
  (`timber-keeps-no-credential`).

## Decisions

### 1. One definition timber ships, and the profile in code is deleted

`crates/timber/src/profiles/target/adapter/nix_cache.toml` holds
`[adapters.nix_cache]`. `adapter/nix_cache.rs` holds `NAME`,
`DEFINITION = include_str!("nix_cache.toml")`, a module comment saying
what the definition runs, and its unit tests, as `alchemy.rs` does.
`SHIPPED` lists it beside `alchemy`, so `bound` binds it on every host,
and a host's or a repository's `[adapters.nix_cache]` stands over it.
`code()` binds `dash0`, `github_release` and `clan` alone.

`profiles/target/nix_cache/` is deleted whole: `mod.rs`, `table.rs`,
`tests.rs`, `wrong/` and `snapshots/`. `nix_closure.rs` keeps what the
clan push target calls, `store_dir`, `index`, `file_of`, `bytes` and
`roots`, and loses `artifact_of`, which only the Nix cache target
called. Its comment, `token.rs`'s and `profiles/target/mod.rs`'s stop
naming the Nix cache target.

- Not taken: the definition with a `code` of timber's own. The target
  reads nothing that one run does not say: the system, the names, the
  make, the check and the push are all one machine's, in one run
  (`timber-meets-each-system-through-an-adapter`, point 4).
- Not taken: two definitions, one for attic and one for Cachix. An
  installation names `nix_cache`, as the family's decision writes it,
  and one script holds the one check before either push.

### 2. The table: `attic` or `cachix`, `build`, `list` and `credentials`

```toml
[adapters.nix_cache.settings]
attic = { default = "" }
cachix = { default = "" }
build = {}
list = {}
```

An installation on Cachix, and one on attic:

```toml
[installations.flake.cache-aarch64-darwin-beta]
channel = "beta"
target.nix_cache = { cachix = "boomdrive", build = "packages", list = "set-aarch64-darwin", credentials = { CACHIX_AUTH_TOKEN = "cachix-boomdrive" } }

[installations.swancloud-srv.cache]
channel = "beta"
target.nix_cache = { attic = "fleet:swancloud", build = "packages", list = "swancloud-srv" }
```

The reader refuses another key, such as `token`, `closures` or
`credential`, and a setting that is no string, naming the installation
and the key, before any program runs. The script checks each setting's
form (decision 4).

This departs from the table that
`the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`
shows, `credential = "cachix-boomdrive"` and `closures =
["set-aarch64-darwin"]`. This branch's reader takes neither a list
setting nor a definition's one `credential`.

- Not taken: `closures`, a list of outputs. A setting here is a string,
  and the family's decision gives one list for each system.
- Not taken: `build` defaulting to `packages`. The installation names
  the attribute, as the family's decision writes it.
- Not taken: `list` read from every file of the version. The version of
  the flake carries one list for each system, and the script must know
  which one is its machine's.

### 3. The apply is one run of `sh`, its settings its arguments

```toml
[adapters.nix_cache]
at_revision = true
credentials = "value"
drop = [
  "CACHIX_*",
  "GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR",
  "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES", "GIT_PREFIX",
]
apply = [[
  "sh", "-c", '''<the script>''', "nix_cache",
  "{{component}}", "{{installation}}", "{{attic}}", "{{cachix}}",
  "{{build}}", "{{list}}", "{{files}}", "{{scratch}}",
]]
```

The script reads `$1` to `$8` into variables; `nix_cache` is its `$0`.
Its text holds no placeholder, so the reader fills nothing in it, and a
setting's words reach the script only as one argument's value, never as
its code. The script uses POSIX `sh`, `grep`, `sort`, `uniq` and
`printf`, beside `nix`, `attic` and `cachix`, each found on the run's
`PATH`. `drop` removes the host's `CACHIX_*`, and the variables that
point git at another repository, which a run inside a git hook sees and
which would point Nix's reading of the flake at another tree
(`GIT_REPOSITORY_ENV` in `profiles/run.rs`).

The script must not hold `{{`, since the reader reads it as a
placeholder; nothing in it needs one. A TOML literal string `'''`
holds it with no escape.

- Not taken: `sh -c 'eval "$NIX_CACHE"'`, the script in a variable that
  `env` sets, so that a failed run's answer names a short command. The
  definition's `apply` would no longer show what runs.
- Not taken: a script file in the repository. A definition names
  programs on `PATH`, and timber's own definition must run in any
  checkout.

### 4. The script, in order

1. **The token.** `token=${CACHIX_AUTH_TOKEN-}`, then `unset
   CACHIX_AUTH_TOKEN`, before anything else runs.
2. **The settings.** Refused, in this order: no cache; both caches; an
   `attic` that is not `<server>:<cache>`, one `:`, neither side empty,
   the server beginning with no `-`; a token beside `attic`; a `cachix`
   that is not one or more of `a-z`, `0-9` and `-`, beginning with no
   `-`; `cachix` with no token; a `build` holding a `.`, saying the
   system is the machine's own; a `build` that is not a Nix identifier
   (`[A-Za-z_][A-Za-z0-9_'-]*`); a `list` that is empty, `.`, `..` or
   holds a `/`.
3. **The list.** `<files>/<list>`: absent, refused naming the output and
   `TIMBER_VERSION`; empty, refused saying it names no path; a line that
   does not begin `/`, an empty line among them, refused naming the
   line; a repeated line (`sort | uniq -d`), refused naming it.
4. **The system.** `nix eval --raw --impure --expr
   builtins.currentSystem`.
5. **The names.** `nix eval --raw --accept-flake-config
   --no-update-lock-file .#<build>.<system> --apply 'set:
   builtins.concatStringsSep "\n" (builtins.attrNames set)'`. None is
   refused naming `<build>.<system>`.
6. **The make.** One `nix build --no-link --print-out-paths
   --accept-flake-config --no-update-lock-file` with
   `.#<build>.<system>."<name>"` for each name, under `set -f` so a name
   is never a pattern, each name in double quotes so a name with a `.`
   is one attribute.
7. **The check.** The made paths, written to `<scratch>/made`. Each path
   of the list, in the list's order, that Nix did not print is refused
   first, then each printed path that the list does not name, in Nix's
   order. Both words name the list's output, `TIMBER_VERSION`,
   `<build>.<system>` and on which side the path is.
8. **The push.** `attic push <attic> <path>…`, or
   `CACHIX_AUTH_TOKEN=$token cachix --config <scratch>/cachix.dhall push
   <cachix> <path>…`, with the list's paths in its order. The variable
   is set for that one command; no file `cachix.dhall` is ever written.

Each `nix` run begins `--extra-experimental-features "nix-command
flakes"`, so a Nix that does not enable them by its own configuration
runs them. Each refusal prints one line, `nix_cache: <words>`, on
standard error and exits 2. The script runs under `set -eu`, so a run of
Nix, attic or cachix that fails ends it, with that program's own words
on standard error, which the adapter carries verbatim.

`.` is the flake of the run's folder, the checkout. `--no-update-lock-file`
makes the flake at the revision's own lock: an input that the lock does
not name is Nix's refusal, never a new lock. `--accept-flake-config`
takes the flake's own `nixConfig`, so a path that the family's cache
holds is fetched and not built (`the-set-reaches-a-host-from-the-familys-cache`).
`--no-link` leaves no `result` link in the checkout.

- Not taken: one `nix build` for each package. One run makes the
  packages side by side and prints every path in one answer.
- Not taken: `nix config show system`. `builtins.currentSystem` answers
  the same setting in every Nix that takes flakes.
- Not taken: a store path's full form checked in the script. A line that
  is no path the flake makes is refused by the check, naming it.

### 5. In the checkout at the version's revision, with no worktree

`at_revision = true`: the adapter refuses, before `sh` runs, an index
that names no revision, a checkout whose head is another commit, naming
both, and a checkout with a change to a tracked file. The script makes
the checkout's own flake. In CI, timber's action applies at the
version's revision (`an-installation-applied-in-ci-names-its-setup`),
so the checkout is there.

This departs from 5cac250's decision 2, which made a detached worktree
of the checkout so that a host whose checkout was at another commit
could apply. A worktree is a second tree that timber makes and keeps,
and the adapter already says where a definition's runs run
(`an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version`).
A host applies the cache from a checkout at the version's revision.

### 6. The token by value, dropped, and unset before Nix

`credentials = "value"`: the adapter reads the file that the host's
`[credentials]` names when the apply begins, trims it, and sets it in
`CACHIX_AUTH_TOKEN` over the variables that `drop` left, so the host's
own `CACHIX_AUTH_TOKEN` and `CACHIX_SIGNING_KEY` are never seen. The
script takes it into a variable it never exports, unsets
`CACHIX_AUTH_TOKEN`, and sets it again for `cachix`'s one command. No
run of `nix` sees it; it is in no argument and no answer.
`--config <scratch>/cachix.dhall` names a file that does not exist in
the operation's own folder, which the adapter removes after, so no
configuration of the host's is read.

attic takes no token file, and reads its own configuration on the host
(`timber-keeps-no-credential`); a token beside `attic` is refused.

- Not taken: by path. cachix reads no token file
  (`the-nix-cache-target-pushes-to-cachix-and-to-attic`).
- Not taken: the token read only after the check, as the profile in code
  read it. Every credential of an adapter is read when its operation
  begins; the token then waits in the script's memory, where no program
  but `cachix` is handed it.

### 7. Tests

- **Unit, in `adapter/nix_cache.rs`.** Stand-ins answer `sh` and `git`,
  as `alchemy.rs`'s tests answer `alchemy` and `git` (`git_at`,
  `publish` of `adapter::tests`). They prove what timber does around
  the script: the shipped definition reads; the one `sh` run and its
  arguments; the variables it sees; that no placeholder stands in the
  script; the table's refusals; the revision's refusals; current, report
  and the credentials asked. They do not run the script.
- **The script, in the tools tier.** `crates/timber/tests/end_to_end/nix_cache.rs`
  runs the real `sh` over timber's own definition against stand-in
  programs `nix`, `attic` and `cachix`, scripts in a folder of the
  test's own that record their arguments and their variables and answer
  what the test sets. The test reads timber's own text,
  `nix_cache::DEFINITION`, sets `env.PATH` in it to that folder before
  the host's `PATH`, and reads it through `definition::read`, so the
  run finds the stand-ins and the process's own variables are not
  changed. Each test commits a scratch repository, publishes a version
  of that revision whose list is the test's, and applies it through
  `Adapter::new`.
- **The acceptance test.**
  `a_closure_made_at_the_revision_is_realised_from_the_cache_alone`,
  carried over from 5cac250 with its scratch flake, its attic server,
  its recording `attic`, now found first on the run's `PATH`, and the
  real `nix`. `a_closure_built_here_is_realised_from_the_cache_alone_and_the_target_group_passes`
  goes, with its rig.
- **The live Cachix proof.** `live/cachix.rs` takes the same scratch
  flake and the definition, with its token in `credentials`, and drops
  its rig.

## Risks / Trade-offs

- [A failed run's answer names the whole command, the script's text
  among it] → the script's own line, `nix_cache: …`, ends the answer and
  says what failed; a shorter name for a run is the adapter's change,
  out of scope.
- [The token is read when the apply begins, before the check] → it
  waits in a variable of the script's that no program but `cachix` is
  handed; a refused apply hands it to nothing.
- [The version's list names other outputs than `nix build` makes] → the
  apply refuses, naming the first path, and pushes nothing; the list is
  the paths that `nix build --print-out-paths` prints for each package.
- [A user whom the machine's Nix does not trust] → Nix ignores the
  flake's substituters and builds every path; the paths are the same,
  and the apply is slower.
- [A host's checkout at another commit] → refused naming both
  revisions; a host applies the cache from a checkout at the version's
  revision.
- [The bolt takes main] → the definition reads under main's reader too;
  `SHIPPED` and `code()` meet main's change for `github_release` in a
  few lines of `profiles/target/mod.rs`.

## Migration Plan

No installation of timber's own names `nix_cache`. A host's table with
`closures` or `credential` is refused naming the key; it is written
again with `build`, `list` and `credentials`. boomdrive's cache
installations, not yet declared, take the new table. Rollback is a
revert of the change: the profile in code comes back whole.
