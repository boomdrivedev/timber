# Proposal

## Why

timber meets each system through an adapter, a definition in TOML, and
keeps code for one only where it reads more than one run says
(`timber-meets-each-system-through-an-adapter@b2406fa04d2d`, point 4).
The Nix cache target is still a profile in code, and it pushes only the
paths that the applying host holds, so a cache installation on a fresh
CI machine pushes nothing
(`the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`).
One run of a short script can make the version's list, check it and
push it, so timber keeps no Nix cache code.

## What Changes

- **timber ships `nix_cache` as a definition.**
  `crates/timber/src/profiles/target/adapter/nix_cache.toml`, embedded
  as `alchemy.toml` is, read by the one reader of definitions, and bound
  on every host by the name `nix_cache`. A host's or a repository's
  `[adapters.nix_cache]` stands over it.
- **BREAKING: the installation's table.** It names one cache, `attic`
  (`<server>:<cache>`) or `cachix` (the cache's name on Cachix); `build`,
  the flake attribute whose packages the apply makes, such as
  `packages`; and `list`, the output whose file is the version's list of
  store paths. A Cachix cache's token is named as any adapter's
  credential is, `credentials = { CACHIX_AUTH_TOKEN = "<host's name>" }`.
  `closures` and `credential` are no longer read.
- **The apply is one run of `sh`.** The run is `sh -c <script>` with
  the component, the installation, each setting, the version's files'
  folder and the operation's scratch folder as its arguments. No setting
  stands in the script's text.
- **The script makes the list's paths and pushes them.** It checks the
  settings, reads the version's list, reads the machine's system from
  Nix, lists the packages of `<build>.<system>`, makes them with one
  `nix build`, and compares the paths made with the list. It refuses
  before any push, naming the first path that differs. Then it runs
  `attic push` or `cachix push` with the list's paths.
- **The token.** The Cachix token is handed by value. The host's
  `CACHIX_*` variables are dropped, and the script unsets
  `CACHIX_AUTH_TOKEN` before any run of `nix`, and hands it back to
  `cachix` alone.
- **In the checkout, at the version's revision.** The definition names
  `at_revision = true`: the apply runs in the CI checkout at the
  version's revision, with no worktree of its own.
- **BREAKING: every apply makes the list.** An apply that pushes only
  the paths that the host holds goes; a path that the host holds is not
  built again.
- **Removed.** `crates/timber/src/profiles/target/nix_cache/`
  (`mod.rs`, `table.rs`, `tests.rs`, `wrong/`, `snapshots/`) and
  `NixCache`'s binding.
- **Tests.** The acceptance test
  `a_closure_made_at_the_revision_is_realised_from_the_cache_alone`, from
  timber's commit 5cac250 (pull request 116), carries over with the
  scenarios of that commit's delta spec for `nix-cache-target`. The
  script's other scenarios run against stand-in programs in the tools
  tier. The live Cachix proof takes the definition.
- **The site** says what the definition reads and runs.
- **Boom** takes a decision for the `nix_cache` definition.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `nix-cache-target`: the target is timber's own definition; its table
  reads `attic` or `cachix`, `build`, `list` and `credentials`; its apply
  is one run of a script that makes the list's paths at the version's
  revision, checks them and pushes them; the profile's own requirements
  in code go.
- `adapter-definitions`: the scenario of a host's definition over
  timber's code names `dash0`, which stays a profile in code.
- `seam-contracts`: the scenario of an attic cache's credentials names
  the table as the definition reads it.
- `actions-workflow`: the scenario of one installation's credential
  names the table as the definition reads it.
- `command-line`: the scenario of the cache's credential named by
  `timber init actions` names the table's `credentials`.
- `conformance-suite`: the target group no longer runs over a Nix cache
  profile of its own; the adapter's own group covers a definition with
  no read.

## Impact

- `crates/timber/src/profiles/target/adapter/`: `nix_cache.toml` and
  `nix_cache.rs`, its name, its text and its unit tests.
- `crates/timber/src/profiles/target/mod.rs`: `SHIPPED` holds
  `nix_cache`; `code()` binds three profiles; the module's comment.
- `crates/timber/src/profiles/target/nix_cache/`: deleted.
  `nix_closure.rs` and `token.rs` lose what only the Nix cache target
  called, and their comments name it no more.
- `crates/timber/tests/end_to_end/nix_cache.rs` and
  `crates/timber/tests/end_to_end/live/cachix.rs`: the target is the
  adapter over timber's own definition. A new
  `crates/timber/tests/end_to_end/nix_cache_script.rs` runs the script
  against stand-in programs. `crates/timber/moon.yml`: the comment of
  `cachix`.
- `crates/timber/src/commands/command_line.rs`: one test's table.
- `site/src/content/docs/guides/integrations/targets.mdx` and
  `site/src/content/docs/guides/self-hosting.mdx`.
- No schema, no event, no seam and no command's words change.

## Out of scope

- **A table's `credential`.** main's adapter reads `credential`, one
  credential named by the host's name, since
  `the-github-release-target-is-an-adapter-definition` landed. This bolt
  was cut before it, so the `nix_cache` table names `credentials`. A
  definition naming `credential = "CACHIX_AUTH_TOKEN"` waits on the bolt
  taking main.
- **A flake in a folder of the checkout.** The script makes the flake at
  the checkout's root. A `folder` setting waits on an installation that
  needs one.
- **The answer's words of a failed run.** An adapter's failed run is
  answered naming its command whole, so the script's text stands in the
  answer beside the script's own words. A shorter name for a run waits
  on a change to the adapter's runs.
- **The lists and the installations.** boomdrive's merge checks write
  `set-<system>`, and boomdrive's policy declares the cache's
  installations with `build = "packages"`, in boomdrive's changes.
