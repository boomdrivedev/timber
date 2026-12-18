# Verify

The verify stage of `the-nix-cache-target-is-an-adapter-definition`, on
`change/the-nix-cache-target-is-an-adapter-definition` at `bdedcc99a`,
cut from `bolt/timbers-nix-cache-is-an-adapter-definition` at
`0c0ebe4dc`, on 2026-12-18.

Verdict: the checks pass and the work holds. The change is archived.

## The checks

`sluice exec bolt/timbers-nix-cache-is-an-adapter-definition`, run once
with the host's sluice 0.133.0, exited 0: `passed: 20 tasks`, recorded
under their keys for `bdedcc9`. These are the checks the repository names
for what the head touched against the bolt's `0c0ebe4`:

| project | tasks |
|---|---|
| root | `format`, `lint-actionlint`, `lint-biome`, `lint-cargo-deny`, `lint-shellcheck` |
| cli | `typecheck`, `lint`, `schema-generated` |
| core | `typecheck`, `lint` |
| seams | `typecheck`, `lint` |
| verify | `typecheck`, `lint` |
| fakes | `typecheck`, `lint` |
| conformance | `typecheck`, `lint` |
| nix | `typecheck`, `lint` |

These are the bolt gate's `check-static` checks, and they run no tests.
The tests each task names are that task's own check, run by the apply
stage. The verify stage did not run them again.

## OpenSpec

- `openspec instructions apply --change the-nix-cache-target-is-an-adapter-definition --json`:
  `state: all_done`, 13 of 13 tasks complete.
- `openspec validate the-nix-cache-target-is-an-adapter-definition --strict`:
  `Change 'the-nix-cache-target-is-an-adapter-definition' is valid`.

## The specs against the work

**nix-cache-target.**

- **The Nix cache target is a definition timber ships.**
  `crates/timber/src/profiles/target/adapter/nix_cache.toml` is embedded
  by `nix_cache.rs` (`NAME`, `DEFINITION`) and named in `SHIPPED`.
  `crates/timber/src/profiles/target/nix_cache/` is deleted, and no
  `NixCache` stays in code.
  - `the_shipped_definition_reads` covers the definition as read.
  - `an_apply_runs_sh_once_in_the_checkout_with_the_settings_as_its_arguments`
    covers the bindings by profile name.
  - `the_hosts_definition_stands_over_timbers_shipped_nix_cache` covers
    the host's definition over timber's.
- **The table names the cache, the build and the list.** The settings
  are `attic` and `cachix`, each defaulting to `""`, and `build` and
  `list`, both required.
  - The reader refuses `token`, `closures` and `credential`
    (`a_key_the_definition_does_not_read_runs_nothing`).
  - The script refuses neither cache, both caches, an attic with no
    server and a credential beside attic, each in the scenario's words
    (`nix_cache_script::` tests 2.2).
- **A closure's artifact names its roots.** The list is the file of the
  output that `list` names, one root per line. The script reads it from
  `$files/$list`.
- **The list's form is checked before Nix runs.** The script refuses an
  empty file, an empty line, a line that is no absolute path and a
  repeated line, each naming the list and the version, before any run
  of `nix`.
  - Covered by `a_list_line_that_is_no_path_is_refused` and
    `an_empty_list_is_refused`.
- **Apply reads the version's list from its files.**
  - An empty `list`, `.`, `..` or a `list` holding `/` is refused
    naming it.
  - An output the version lacks is refused naming it and the version.
  - Covered by `a_list_the_version_lacks_is_refused`,
    `a_list_outside_the_folder_of_files_is_refused` and
    `a_list_holding_a_shells_words_runs_none_of_them`.
- **Attic push and its credential.** The push is
  `attic push "$attic" <list's paths>`, with no token in its arguments
  or variables (`the_made_list_is_pushed_to_attic`). The cache realised
  from attic alone is
  `nix_cache::a_closure_made_at_the_revision_is_realised_from_the_cache_alone`.
- **current and report are unread.** The definition has no `read`.
  `current_and_report_are_unread_and_read_no_credential` asserts the
  adapter's words and that no program runs.
- **A Cachix cache is named by its name, with the host's credential.**
  - A cachix address is refused in the scenario's words.
  - Cachix with no `CACHIX_AUTH_TOKEN` is refused in the scenario's
    words.
  - The credentials asked are covered by
    `the_credentials_asked_are_the_tables`.
- **Cachix push.**
  - The push is `cachix --config "$scratch/cachix.dhall" push "$cachix"
    <paths>`.
  - cachix's words on a failure are the answer
    (`cachixs_words_on_a_refused_push_are_the_answer`).
  - The config folder is removed whether cachix exits 0 or fails
    (`the_config_folder_is_removed_after_the_push`).
- **The Cachix token is the host's, and reaches cachix alone.**
  - The definition sets `credentials = "value"` and drops `CACHIX_*` and
    the seven `GIT_*` variables.
  - The script copies the token into an unexported variable and unsets
    `CACHIX_AUTH_TOKEN` before anything runs. It sets the token again on
    `cachix`'s one command.
  - Covered by
    `the_run_sees_the_token_and_none_of_the_hosts_cachix_or_git_variables`,
    `a_cachix_credential_the_host_cannot_give_runs_nothing` and
    `the_made_list_is_pushed_to_cachix_with_the_token_alone`. The last
    asserts that no run of `nix` sees the token.
- **The live Cachix proof, by hand.** `live/cachix.rs` applies through
  the definition. It runs only by hand under `cli:cachix` with
  `TIMBER_TOOLS_CACHIX`, so the verify stage did not run it.
- **The table's build is one attribute.** A `build` holding `.` is
  refused as naming a system. A `build` that is no name is refused
  (`a_build_naming_a_system_is_refused`,
  `a_build_that_is_no_name_is_refused`).
- **Apply is one run of a script that takes its settings as arguments.**
  The apply is one `sh -c <script>`. Its arguments after the script are
  `nix_cache` and the eight placeholders, and the script holds no `{{`.
  A setting holding a shell's words runs none of them.
- **Apply makes the flake in the checkout at the version's revision.**
  The definition sets `at_revision = true`.
  - `a_checkout_at_another_commit_runs_nothing` and
    `an_index_naming_no_revision_runs_nothing` cover the refusals.
  - `every_package_is_made_in_one_nix_build_of_the_checkouts_flake`
    asserts that `nix` runs in the checkout.
- **Apply makes every package of the attribute.** One `nix build` runs
  with `nix-command flakes`, `--no-link`, `--print-out-paths`,
  `--accept-flake-config`, `--no-update-lock-file` and each
  `.#<build>.<system>."<name>"`.
  - An attribute with no package is refused before `nix build`.
  - Nix's words on a failure are the answer.
- **Apply pushes only the version's list, made.**
  - A list root that Nix did not make is checked first.
  - A path made that the list does not name is checked next.
  - Each refusal names the path, the version and `<build>.<system>`, and
    no push runs.
- **The REMOVED requirements.** The profile's host-held push, its target
  group and the old realisation test are gone with the profile.

**adapter-definitions.** `the_hosts_definition_stands_over_timbers_code`
now uses the host's `[adapters.dash0]`. The scenario over the shipped
definition is
`the_hosts_definition_stands_over_timbers_shipped_nix_cache`.

**seam-contracts.** A cache on Attic answers no credentials. A cache on
Cachix answers `cachix-boomdrive` with no file opened
(`the_credentials_asked_are_the_tables`).

**actions-workflow and command-line.** Each test's table is now
`{ cachix, build, list, credentials = { CACHIX_AUTH_TOKEN =
"cachix-boomdrive" } }`:

- `with_cache_darwin` in `crates/timber/src/commands/command_line.rs`;
- `cache_darwin` in `crates/timber-core/tests/core/actions.rs`;
- the later head's table in `actions_two_heads_of_one_policy`, with
  `list = "set-x86_64-linux"`.

**conformance-suite.** No Nix cache code or group stays in
`crates/timber-conformance`.

**The site.** `guides/integrations/targets.mdx` describes the
definition's table, its refusals, its apply order, the token's path and
the adapter's words for current. In `guides/self-hosting.mdx`, the cache
names `credentials = { CACHIX_AUTH_TOKEN = "cachix-boomdrive" }`.

**Boom.** Task 4.1's decision
`the-nix-cache-target-makes-the-lists-paths-at-the-versions-revision`
has version `19063cbbd2d1` proposed, citing the claims the task names.
It waits on the person's acceptance.

## Observations

These do not block, since no scenario names them:

- The script refuses a `CACHIX_AUTH_TOKEN` credential beside `attic`.
- A credential of another variable's name passes through:
  - Beside `attic`, the adapter hands it to the run, and attic sees it.
  - Beside `cachix`, `nix` sees it as well.
- The definition cannot limit which variables `credentials` names. That
  is the adapter's general mechanism (design decision 6), not this
  definition's code.
