# Verify: the-github-release-target-is-an-adapter-definition

Verified on `change/the-github-release-target-is-an-adapter-definition`
at `f1cc39dc2`, cut from `bolt/timbers-github-release-is-an-adapter-definition`
at `2cbefac`, on 2026-12-17.

**Outcome: the checks pass and the work holds, so the change goes to
`openspec archive`.**

## The repository's checks

`sluice exec bolt/timbers-github-release-is-an-adapter-definition`
(sluice 0.133.0, the host's), run once with no command, ran the checks
that the branch's changes since `2cbefac` affect. It exited 0:

| task | outcome |
|---|---|
| `root:format` | passed |
| `cli:lint` | passed |
| `cli:typecheck` | passed |
| `nix:typecheck` | passed |
| `cli:schema-generated` | passed |

`passed: 5 tasks`, recorded under their keys for `f1cc39d`.

## OpenSpec

- `openspec instructions apply --change the-github-release-target-is-an-adapter-definition --json`:
  state `all_done`, 20 of 20 tasks done.
- `openspec validate the-github-release-target-is-an-adapter-definition --strict`:
  `Change 'the-github-release-target-is-an-adapter-definition' is valid`.

## Requirements and scenarios

### adapter-definitions

| requirement | scenarios | met by |
|---|---|---|
| A definition holds its keys and no other | A command line in a definition; A definition with no apply | `definition.rs` reads `code` and `runs` among its keys; `wrong/definitions/` `a-key-it-does-not-hold`, `no-apply` (snapshot names `apply` or `code`) |
| A definition's settings are named, each required or given a default | A default from the component; A setting named credentials; A default of another type | `a_definition_reads_in_full`; `wrong/definitions/` `a-setting-named-credentials`, `a-setting-named-credential`, `a-default-of-another-type`, `a-setting-holding-a-key-but-type-and-default` |
| An installation's target table gives the definition's settings and no other | A key the adapter does not read; A required setting left out | `table.rs` reads each setting by its type; `wrong/tables/` `a-key-the-adapter-does-not-read`, `a-required-setting-left-out` |
| Placeholders name the settings and what timber gives | A placeholder that names nothing; The version in an apply's run | `wrong/definitions/a-placeholder-naming-nothing`; `runs.rs` `an_apply_sees_the_version_and_a_read_does_not` |
| A read knows no version | A read that names the files; A role run outside an apply that names the tag | `wrong/definitions/` `a-read-naming-the-versions-placeholders`, `a-read-naming-the-notes`, `a-folder-naming-the-notes`, `a-role-outside-an-apply-naming-the-tag` (names `{{tag}}` and `runs.latest`) |
| The definition says how its credentials are handed | A credential by its path; A credential by its value; Credentials an adapter does not take | `runs.rs` `a_credential_is_handed_by_its_path_or_by_its_value_and_in_no_argument`; `wrong/tables/credentials-where-the-adapter-takes-none` |
| An apply runs its runs in order and stops at the first that fails | A run that fails | `tests.rs` `the_runs_run_in_order_and_the_first_that_fails_stops_the_apply` |
| Current and report run the read | A stage that runs a version; A stage that records no index | `tests.rs` `current_and_report_read_the_digest_and_the_time_at_the_pointers`, `a_pointer_that_finds_nothing_is_unread_naming_it` |
| A definition with no read holds no marker | An adapter that reads nothing | `an_adapter_with_no_read_keeps_the_targets_contract`; `mod.rs` `the_hosts_definition_stands_over_timbers_code` |
| A setting's type is a string, a boolean or a list of outputs | A type the reader does not know; A placeholder of a boolean | `wrong/definitions/` `a-type-the-reader-does-not-know`, `a-placeholder-naming-a-boolean` |
| A boolean setting is true or false | A boolean given as text; A boolean left out | `wrong/tables/a-boolean-given-as-text` (names `draft`, not the value); `table.rs` property test reads a `draft` left out as false |
| An outputs setting names outputs every system keeps by their names | A name with a space; A name given twice; No output | `wrong/tables/` `an-output-holding-a-space` (names `assets` and the name), `an-output-named-twice`, `an-output-that-is-no-name`, `outputs-that-are-no-list`; property tests read lists from empty up |
| An apply refuses an output the version holds no file of | An output the version does not carry | `tests.rs` `an_output_the_version_holds_no_file_of_is_refused` |
| A definition may name its one credential's variable | A token in the definition's variable; Credentials where the definition names the variable; A credential's name with whitespace; A credential in PATH | `table.rs` property test; `gh.rs` `GH_TOKEN` asserts; snapshot "where the adapter takes one credential" of `credentials-that-are-no-table-of-strings` and `a-credential-holding-whitespace`; `wrong/definitions/` `a-credential-in-path`, `a-credential-in-a-timber-variable`, `a-credential-in-a-variable-env-sets`, `a-credential-with-no-credentials` |
| The checkout's repository is given to every run | The repository in a run; A checkout whose repository is unread | `tests.rs` `the_checkouts_repository_is_given_to_every_run`, `an_unread_checkout_repository_stops_an_operation_that_names_it` |
| An apply hands its runs the version's notes | The notes in an apply's run; A version published before notes | `tests.rs` `the_versions_notes_are_handed_to_the_runs_and_removed_after`, `a_version_with_no_notes_is_refused_where_the_definition_names_them` |
| A definition may name timber's code and its runs by role | A code timber does not hold; A role left out; A code and an apply; A setting the code reads, of another type | `code.rs` lists `github_release`; `wrong/definitions/` `a-code-timber-does-not-hold`, `a-role-left-out` (names `runs` and `latest`), `a-code-and-an-apply`, `a-code-and-a-read`, `a-setting-the-code-reads-of-another-type` (names `settings.draft`), `a-role-the-code-does-not-ask-for`, `a-setting-the-code-reads-left-out` |
| A code fills its own placeholders, a list as whole arguments | A list of files; A list inside an argument | `tests.rs` `a_roles_run_fills_a_list_as_arguments_and_answers_any_exit` (two files, and none for an empty list); `wrong/definitions/a-list-inside-an-argument` |
| A code answers current, report and apply through the definition's runs | A host's run for a role; The head of a code definition | `tests.rs` `a_code_definitions_current_report_and_apply_are_its_codes` (a code definition whose runs name another program; desired and credentials run none); `runs.rs` `the_hosts_variables_are_seen_less_those_dropped_and_env_is_set_after`; `mod.rs` `timbers_own_github_release_is_its_definition` |

### github-release-target

| requirement | scenarios | met by |
|---|---|---|
| The GitHub release target is timber's own definition an installation names by `github_release` | An installation names the GitHub release target; The shipped definition reads | `adapter/github_release.toml` in `SHIPPED`, `code()` binding `clan`, `dash0` and `nix_cache`; `github_release.rs` `the_shipped_definition_reads`; `mod.rs` `timbers_own_github_release_is_its_definition`; `github_release/tests.rs` over `Adapter::with_code` on timber's own definition |
| The definition holds the credential, the settings and the variables of every run | A table written before; A draft table written before | `github_release/tests.rs` `a_table_reads_as_its_credential_assets_and_draft_were_written`, `each_wrong_table_answers_as_its_snapshot`; `gh.rs` `the_hosts_own_gh_settings_reach_no_run` |
| Every run of `gh` is one of the definition's runs | The draft made by the definition's run; A host's own run of a read | `gh.rs` `a_draft_is_made_only_on_the_tag_titled_by_it_with_the_notes`, `the_latest_release_is_read_with_its_tag_and_when_it_was_updated`; the code in `github_release/gh.rs` and `mod.rs` outside its tests names no `Command`, `Tool`, `gh`, flag or `GH_*` variable; `tests/end_to_end/live/github_release.rs` reads timber's own definition as a host's with each run's program the pinned `gh` |

The spec's other requirements of the GitHub release target hold through
its tests carried over: the 63 tests of `github_release/` before the
change (`gh.rs`, `tests.rs`, `table.rs`) are all present after it under
the same names, the target group run twice among them, and none is
dropped.

### Claims

- `an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version`:
  a new version, `c47f7d3193ae`, proposed (task 2.7).
- `a-definition-names-timbers-code-and-each-run-by-its-role`: proposed,
  `d3c094e2eba5` (task 2.8).

Each stays proposed until a person accepts it in Boom.

## Not run here

- The live run against GitHub (`check-github-release`) needs a token a
  person makes, and runs by hand; task 3.6 built it with
  `--features tools --no-run`.
- No suite or layer beyond the checks `sluice exec` named.
