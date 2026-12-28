# Verify

The change `timber-opens-each-place-by-the-sign-in-its-secrets-table-names`
on the branch `change/timber-opens-each-place-by-the-sign-in-its-secrets-table-names`
at `50b0fb378`, cut from
`bolt/timber-sets-up-and-opens-each-place-by-the-repositorys-settings` at
`4861d5a2a`.

Verdict: the checks pass and the work holds. The program `end_to_end` was
not run in this stage; see [What was read and not run](#what-was-read-and-not-run).

## The checks

`sluice exec bolt/timber-sets-up-and-opens-each-place-by-the-repositorys-settings`,
run once on the head as it stood, exited 0: "passed: 30 tasks", "recorded 30
results under their keys for 50b0fb3". No test failed and none was ignored.

| task | tests passed |
|---|---|
| `cli:test` | 1030 and 63 |
| `core:test` | 445 and 15 |
| `conformance:test` | 41 and 11 |
| `verify:test` | 95 and 1 |
| `seams:test` | 79 |
| `fakes:test` | 14 |

`root:changes`, `root:commits`, `root:format`, `site:build`,
`plugin-claude-code:validate`, `conformance:coverage`, `nix:typecheck` and
each touched crate's lint and typecheck were among the 30. sluice left out
`cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`, `cli:dist-aarch64-darwin`
and `site:release`, which run only in the forge.

## OpenSpec

- `openspec instructions apply --change <change> --json`: 20 of 20 tasks
  done, 0 remaining.
- `openspec validate <change> --strict`: the change is valid.

## The requirements against the work

Each test named here passed in the run above, unless it is marked `e2e`.

### installation-credentials

| requirement | what meets it |
|---|---|
| An apply reads each key at the address the policy gives | `place::checked` answers the `Place` that `core::apply` hands the reader; `a_file_is_read_with_no_sign_in_whatever_secretspecs_own_file_names` sets a default provider, `site-live` and an entry of the declaration's own name in SecretSpec's file, and none is read |
| SecretSpec is handed the place's sign-in by its own name | `each_sign_in_is_handed_by_its_name_from_its_own_variable`, `a_name_the_provider_does_not_take_is_answered_in_secretspecs_words`; e2e `a_vault_is_opened_by_a_sign_in_that_op_alone_sees`, with another `OP_SERVICE_ACCOUNT_TOKEN` set |
| A job's sign-in comes from its variables | `a_jobs_sign_ins_come_from_its_variables_in_the_policys_order`; a job's `SignIns` holds no way to weir's store |
| A host's sign-in comes from weir's store | `a_hosts_sign_in_is_what_the_setup_kept`, `a_hosts_own_variable_is_not_read`; the reader's run drops `TIMBER_SIGN_IN_*` |
| A sign-in that is missing is unreadable, and nothing is asked | `one_of_two_missing_is_named_with_where_it_was_looked_for`, `a_blank_one_is_missing`, `a_missing_sign_in_runs_no_reader_and_names_the_credential` |
| A place with no sign-in is opened by the provider's own session | `no_name_asks_nothing`, `a_place_with_no_sign_in_leaves_the_hosts_own_session_to_the_provider`, `a_place_with_no_sign_in_is_handed_none` |
| timber names no provider and no provider's variable | a search of `crates/*/src` finds a provider's name or variable only in tests and in one example of the policy file's account. `env://` stands in `reader.rs` as the source of a sign-in in the reading process, as design 2 says, and as no place of a key |
| The sign-in reaches SecretSpec's read alone | `a_jobs_sign_ins_are_taken_and_every_other_variable_left`, `the_reader_sees_each_sign_in_in_its_variable_and_no_argument_holds_it`; `main` takes them before it reads its command line; e2e for the target's tool and git |
| A GitHub release's credential in a job is the job's own token | `a_jobs_token_is_read_from_its_variable_with_no_fingerprint`, `a_blank_token_and_one_outside_a_job_name_the_credential`, `a_release_in_a_job_takes_the_jobs_own_token_and_reports_no_credential`, `a_job_that_holds_no_token_applies_nothing` |
| SecretSpec reads each credential by a declaration timber builds | `reader.rs` takes the project and the profile from `profiles/setup/mod.rs`; the reader's run drops SecretSpec's four variables, as `the_reader_sees_each_sign_in…` asserts |

The five removed requirements have no code left: `credentials/host.rs`,
`credentials/store.rs` and the table of tokens are gone.

### The other specs

| spec | what meets it |
|---|---|
| `installation-apply` | `a_policy_that_names_no_store_is_refused_naming_the_table_and_the_setup`, for a kind, for GitHub and for neither, with the kept address unasked; `a_policy_that_names_no_store_applies_a_target_of_no_credential` |
| `installation-reports` | `the_jobs_own_token_has_no_fingerprint`, `report_credentials_names_the_fingerprint_and_no_value`, `report_credentials_absent_from_a_report_of_before_leave_it_counted`, and the release in a job, whose body holds no `credentials` |
| `actions-workflow` | `actions_two_sign_ins_in_the_policys_order` and its snapshot, `actions_an_empty_sign_in_and_no_secrets_name_none`, `actions_a_github_releases_credential`, `actions_one_installations_credential`, `actions_an_installation_a_host_applies` |
| `command-line` | `init_actions_the_caches_credential_named`; the words for a release's token, "is the job's own token, which no place holds", read in `init.rs`, and e2e `init_actions_writes_and_keeps_the_workflow` |
| `github-release-target` | the two acts of the reader above; the target's own runs of `gh` are unchanged |
| `adapter-definitions` | the scenario's words alone changed; `a_token_and_a_key_in_timbers_variables_reach_no_run` still passes |

The self-hosting guide, the targets guide and the skill `setting-up-places`
say what the code does, `OP_CONNECT_*` and `timber init actions --force`
among it.

Task 4.2 changed no file of `crates/timber-conformance`: no scenario there
applies an installation through a policy that needed `[secrets]` added, and
`conformance:test` passes.

## What was read and not run

The checks that sluice names do not run `crates/timber/tests/end_to_end`,
the layer `check-tools`, and this stage runs no wider layer. `cli:lint` and
`cli:typecheck` compiled it with every feature. So the tests of tasks 6.1 to
6.3 were read here and not run: that they pass rests on the apply stage's
ticks. They are the only tests of these facts over the built binary:

- 1Password's `op` is run with the sign-in and never with the job's own
  `OP_SERVICE_ACCOUNT_TOKEN`.
- No run of the target's tool or of git holds the sign-in.
- `timber init actions` says that a release's token is the job's own.
