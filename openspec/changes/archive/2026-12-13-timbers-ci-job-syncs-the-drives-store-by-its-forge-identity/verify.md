# Verify

The verify stage's report on `change/timbers-ci-job-syncs-the-drives-store-by-its-forge-identity`
at `5577b8f0`, cut from `bolt/timbers-ci-jobs-reach-the-drives-store` at
`62d80a15`.

**Outcome: the checks pass, every task is done, the change validates
strictly, and the work meets each requirement and scenario of its two
specs.**

## The checks

`sluice exec bolt/timbers-ci-jobs-reach-the-drives-store`, run once in the
place with no command after it, ran the checks that the head's changes
affect since `62d80a1`. It exited 0: 17 tasks passed, and their results
are recorded under their keys for `5577b8f`.

| task | outcome |
|---|---|
| `nix:lint`, `nix:typecheck` | passed |
| `cli:lint`, `cli:typecheck`, `cli:schema-generated` | passed |
| `core:lint`, `core:typecheck` | passed |
| `conformance:lint`, `conformance:typecheck` | passed |
| `fakes:lint`, `fakes:typecheck` | passed |
| `seams:lint`, `seams:typecheck` | passed |
| `verify:lint`, `verify:typecheck` | passed |
| `root:format`, `root:lint-cargo-deny` | passed |

`root:lint-cargo-deny` printed `no-license-field` warnings for LiveStore's
seven crates. They are `deny.toml`'s clarified crates, and LiveStore's
revision does not move in this change.

## OpenSpec

- `openspec instructions apply --change timbers-ci-job-syncs-the-drives-store-by-its-forge-identity --json`:
  state `all_done`, each of the 11 tasks, 1.1 to 4.1, done.
- `openspec validate timbers-ci-job-syncs-the-drives-store-by-its-forge-identity --strict`:
  `Change 'timbers-ci-job-syncs-the-drives-store-by-its-forge-identity' is valid`.

## The specs against the work

### ci-job-sync

| requirement | scenario | where the work meets it |
|---|---|---|
| A job syncs its drive's store by its identity | A job on a runner that holds a host.toml | `KeeperPlace::of` builds no accounts in a job, `Client::of` takes no `host.toml` as synced in one, and `open::open` opens with `Opening.given` (`SyncBy::Job`); `client::tests::a_jobs_opening_passes_over_a_host_toml_that_names_its_drive`, `open::tests::a_jobs_store_syncs_with_its_object_at_the_jobs_cloud_as_the_job` (`Backend::Given` as `job:gh-repo-7`) |
| | The drive local in a job | `open::tests::a_jobs_local_store_has_no_backend_and_asks_its_source_nothing` |
| | No token on disk | `client::tests::no_file_holds_a_jobs_tokens`: the trade's token rides the sync's bearer, and no file under the home or the state folder holds it or the identity token |
| The cloud's address is TIMBER_CLOUD, else timber's cloud | No TIMBER_CLOUD | `job::tests::a_job_that_sets_no_timber_cloud_syncs_at_timbers_cloud`, `open::tests::a_job_that_sets_no_timber_cloud_syncs_with_timbers_cloud` |
| | An address over plain http | `bind_in` asks `JobSync::cloud` first for a drive other than `local`; `bindings::tests::a_jobs_status_with_a_timber_cloud_over_plain_http_is_refused_naming_it_before_anything_is_read`, and no `stores/timber_d1/` |
| Each trade asks a new identity token for the cloud's address | A trade given | `job::tests::a_trade_given_sends_the_jobs_identity_token_for_the_clouds_origin`: audience, bearer, content type, body `{"store":"timber_d1"}`, the token's store and end |
| | Two trades | `job::tests::each_trade_asks_and_sends_an_identity_token_of_its_own`: `Bearer id-1`, `Bearer id-2` |
| The cloud's refusal of a trade is kept with its words | A repository the drive does not hold | `job::tests::the_clouds_refusal_of_a_trade_names_its_status_its_check_and_its_words` (`Failure::Refused { 404, store, words }`); weir keeps it as the token refusal, and `client::tests::the_clouds_refusal_of_the_trade_ends_the_first_act_at_once_with_its_words` shows the words reach the act |
| | The cloud busy | `job::tests::a_busy_cloud_is_no_refusal` (`Failure::Busy { 503 }`) |
| A job that gives no identity token reaches no store | A job without the permission | `client::tests::a_job_that_gives_no_token_url_reads_nothing_naming_the_setting_and_opens_no_store`: unreadable naming `timber_d1` and `ACTIONS_ID_TOKEN_REQUEST_URL`, no store folder |
| A job's command holds its store alone | A write in a job | `client::tests::a_jobs_command_holds_its_store_alone_and_neither_asks_nor_starts_the_serving_process`: a serving process on `keeper.sock` is not asked and no start is counted; in a job `Client::alone` waits out a held store without connecting |
| A job's command reaches its store before it acts | The cloud refuses a job's publish | `end_to_end::ci_job::a_jobs_publish_whose_trade_the_cloud_refuses_exits_3_before_it_tags_or_names_anything`; `bind_in` reaches the store for publish, rebuild, promote, follow, apply and policy (`bindings::tests::a_jobs_follow_binding_whose_trade_the_cloud_refuses_is_unreadable_with_its_words`), and status reaches it at its first act (`a_jobs_status_binding_binds_and_opens_no_store`) |
| | A read on a new runner | `job::reached` waits until the sync is connected with nothing waiting, by `read_of`'s rule; `job::tests::a_store_not_connected_then_connected_with_nothing_waiting_is_read_from_its_source`, and the client runs it before its first act |
| A job's write waits until its object takes it | A push the cloud refuses | `job::taken`; `job::tests::a_push_refusal_ends_the_writes_wait_at_once_naming_the_event_and_the_reason` |
| | A push taken | `job::tests::a_write_is_taken_once_no_event_waits_and_not_before`; `Client` runs `taken` after each write it answers alone in a job |

The 60-second bound of both waits is `job::WAIT`, and
`job::tests::a_wait_past_its_limit_ends_with_the_syncs_words` ends each
wait past it with the sync's words.

### drive-store

| requirement | scenario | where the work meets it |
|---|---|---|
| A drive's store syncs while an account's host.toml names it | A host with no host.toml; A host.toml that names the drive | unchanged outside a job: `client::tests` and `open::tests` of a host pass with `job: None` |
| | A host.toml in a job | `client::tests::a_jobs_opening_passes_over_a_host_toml_that_names_its_drive`: an unreadable `host.toml` naming `d1` is not read, and the trade is made |
| The serving process leads timber's stores | Two commands and the serving process; No serving process | unchanged outside a job |
| | A serving process in a job | `client::tests::a_jobs_command_holds_its_store_alone_and_neither_asks_nor_starts_the_serving_process`: `timber_d1` is held alone with the job's sync while a serving process answers, which is not asked |

## Readings

- **A refusal's status.** The requirement "The cloud's refusal of a trade
  is kept with its words" reads any answer other than 200 with a body
  `{ refused, words }` as the cloud's refusal, and its scenario "The cloud
  busy" reads a 503 as none. The work follows design decision 3: 429, 502,
  503 and 504 are busy whatever their body, and any other status with that
  body is a refusal. The cloud's `job-sync-tokens` refuses with 400, 401
  and 404 alone, and weir keeps a refusal only under 500, so the two
  readings part only at a 429 with a refusal's body, which the cloud does
  not send.
- **Before anything else.** A job's writing command reaches its store in
  `bind_in` after the bindings file, the signer, the store and the landing
  are bound and before the core asks the landing, pushes or tags, as
  design decision 7 says. The end-to-end test shows the publish ending
  with no tag and no layout made.

## Tasks

Each of tasks 1.1 to 4.1 is ticked and stands in the branch's commits.
The claim of task 4.1,
`a-ci-jobs-command-holds-its-drives-store-alone-and-waits-for-its-push`,
is in Boom as one version, `c4b74d8b4ace`, proposed, binding timber, with
the four sources the task names. It stays proposed until the person
accepts it.
