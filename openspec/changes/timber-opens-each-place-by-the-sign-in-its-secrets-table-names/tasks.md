# Tasks

Every command runs from the place's root, inside `devenv shell --`. The
headings are for reading; each task's check is its own. No unit test
reaches a provider, GitHub, this machine's keychain or its own SecretSpec
file. Each task leaves the workspace building, with the callers of what it
changed following it. A line that holds GitHub's word for its set of secrets
carries Boom's marker on the same line: `// boom: allow environment` in Rust
and `{/* boom: allow environment */}` in MDX.

## 1. What the seams say

- [ ] 1.1 In `crates/timber-seams/src/secrets.rs`, add `Place { address, sign_in }` and take `sign_in_variable` and its prefix from `crates/timber/src/profiles/setup/mod.rs`, whose callers follow (designs 1 and 3). Tests: the variable of `service_account_token`, and that each accepted form of a name gives a variable's name. Verify: `moon run seams:test-files -- secrets` passes, running each
- [ ] 1.2 In `crates/timber-seams/src/credential.rs`, let `Given` hold a credential with no fingerprint, and have `fingerprints()` answer those there are (design 4). Tests: a mix of the two, and the job's token alone, whose fingerprints are none. Verify: `moon run seams:test-files -- credential` passes, running each

## 2. Where a sign-in is found

- [ ] 2.1 In `crates/timber/src/profiles/setup/`, add the read of a sign-in's value beside `holds_sign_in`, in wiped memory, over weir's store in `host.rs`. Tests over the store in memory: one kept and read back, none kept, a store that cannot be read, another repository's and another installation's not read. Verify: `moon run cli:test-files -- profiles::setup::host` passes, running each, with no run of `/usr/bin/security`
- [ ] 2.2 In `crates/timber/src/credentials/job.rs`, have `main` take every variable `TIMBER_SIGN_IN_*` out of the process in a job, before any thread or program, and hold each in wiped memory (design 3). Keep the choice of what to take a function over given variables. Tests: two taken and others left, none in a job without one, nothing taken outside a job. Verify: `moon run cli:test-files -- credentials::job` passes, running each
- [ ] 2.3 Add `crates/timber/src/credentials/sign_in.rs`, which finds a value for each name of `sign_in` in order, in a job from what 2.2 holds and elsewhere from 2.1, with the whitespace at its end cut (design 3). Its words for a missing or blank one name the sign-in, where it was looked for and `timber init`, and never a value. Tests: a job, a host, a job that asks no store, a host with the variable set, one of two missing, a blank one, no name that asks nothing, a store that cannot be read. Verify: `moon run cli:test-files -- credentials::sign_in` passes, running each

## 3. The read

- [ ] 3.1 In `crates/timber/src/credentials/reader.rs`, take the address and the names of the sign-in in the request, and declare one alias with a credential source for each name, `env://` at its `TIMBER_SIGN_IN_<NAME>` (design 2). Take out the store made for the one run, and take `PROJECT` and `PROFILE` from `profiles/setup/mod.rs`. Tests: the declaration of two sign-ins and of none, and, over a `dotenv://` file in a scratch folder, a name that the provider does not take, whose words list what SecretSpec gives. Verify: `moon run cli:test-files -- credentials::reader` passes, running each
- [ ] 3.2 Change `Credentials::read` to take the `Place`, and add `job_token` to the trait (designs 1 and 4). Make them in `crates/timber/src/credentials/secretspec.rs` over 2.3 and 3.1: the reader run with each sign-in in its variable, less SecretSpec's four variables and every other `TIMBER_SIGN_IN_*`, and with every provider's variable as it is. Give the fake reader in `crates/timber-fakes/src/credentials.rs` both acts, recording the place. Tests with a stand-in reader: a sign-in in its variable alone and in no argument, `AWS_PROFILE` left as it is, a missing sign-in that runs no reader and names the credential and the installation, the job's token read, blank and outside a job. Verify: `moon run cli:test-files -- credentials::secretspec` passes, running each
- [ ] 3.3 Take out what design 5 says goes: `credentials/host.rs`, `credentials/store.rs`, and the table of tokens and its functions in `credentials/mod.rs`, with their tests, and say in the module's account what it now does. Verify: `git grep -nE 'OP_[A-Z]|BWS_|VAULT_|DOPPLER_|token_variable|take_token' -- crates/timber/src/credentials crates/timber/src/main.rs crates/timber-core/src crates/timber-seams/src` prints nothing but tests' lines, and `moon run cli:typecheck` passes

## 4. The apply

- [ ] 4.1 In `crates/timber-core/src/place.rs`, have `checked` answer the `Place`, and refuse where the policy holds no `[secrets]` (design 1). In `apply.rs`, hand the place to the read, and read a release's credential through `job_token` where `takes_the_job_token` holds. Put `[secrets]` and a kept address in the worlds of the tests that read a key. Tests: no `[secrets]` with a key and with none, the place handed as the policy gives it, a release in a job with no `[secrets]` whose report holds no `credentials`, a missing token. Each refusal leaves current, apply and report unasked and no report signed. Verify: `moon run core:test-files -- apply::` passes, running each
- [ ] 4.2 Hold the scenarios of `crates/timber-conformance` that apply an installation with a credential to a `[secrets]` and a kept address, where they set none. Verify: `moon run conformance:typecheck` passes

- [ ] 4.3 Hold the words of `crates/timber/src/profiles/target/dash0/cli.rs`'s test of a token among timber's own variables to a job's own variables, with no store of them; what it proves stays. Verify: `moon run cli:test-files -- a_token_and_a_key_in_timbers_variables_reach_no_run` passes

## 5. The workflow

- [ ] 5.1 In `crates/timber-core/src/actions.rs`, ask the policy for `[secrets]` at the head and write the job's `env` as design 6 gives it, with the header's words following. Snapshots and tests: two sign-ins in the policy's order, an empty `sign_in`, no `[secrets]`, a GitHub release after the sign-ins, no provider's variable in any. Verify: `moon run core:test-files -- actions::` passes, running each
- [ ] 5.2 In `crates/timber/src/commands/init.rs`, hold the words of `init actions` to the command-line delta: the job's own token with no `SECRETSPEC_PROVIDER`, and no provider's name. Verify: `moon run cli:test-files -- init_actions` passes

## 6. The built binary

- [ ] 6.1 Rewrite `crates/timber/tests/end_to_end/credentials.rs` for `[secrets]`, each run a job (design 7): a `dotenv://` place with `sign_in = []` read under one key at two applies; two installations' places and two fingerprints; SecretSpec's own file never opened; no `[secrets]` refused; a missing key; and the stand-in `op` with a sign-in, which sees the token while the target's tool, git and every argument do not, never sees the job's own `OP_SERVICE_ACCOUNT_TOKEN` in its place, and is not run where the sign-in is empty. Verify: `moon run cli:test-files -- --features tools --test end_to_end credentials::` passes
- [ ] 6.2 In `crates/timber/tests/end_to_end/adapter.rs`, run the applies that read a key as a job over `[secrets]`, and give the tests that ask at a terminal an installation with no credential. Verify: `moon run cli:test-files -- --features tools --test end_to_end adapter::` passes
- [ ] 6.3 Hold `crates/timber/tests/end_to_end/init_actions.rs` to a policy with `[secrets]` and one sign-in, its line in the workflow and the words of 5.2. Verify: `moon run cli:test-files -- --features tools --test end_to_end init_actions::` passes

## 7. The guides and the skill

- [ ] 7.1 In `site/src/content/docs/guides/self-hosting.mdx`, rewrite "Each installation's credentials": `[secrets]`, the place, where the sign-in comes from on a host and in a job, a place with no sign-in, what answers when each is missing, and what a host with an entry in SecretSpec's own file does now. In the section on `timber init`, say that an apply opens each place with these sign-ins, in place of the paragraph that says it does not take them. Take out the table of tokens. Hold the workflow shown there, its settings and the output of `init actions` to what 5.1 and 5.2 write. Verify: `moon run site:build` passes
- [ ] 7.2 In `site/src/content/docs/guides/integrations/targets.mdx`, hold what it says of a credential's store, of the report's fingerprint and of a GitHub release's token to the deltas. Verify: `git grep -nE 'env://|own file names' -- site/src/content/docs/guides/integrations/targets.mdx` prints nothing, and `moon run site:build` passes
- [ ] 7.3 In `plugins/claude-code/skills/setting-up-places/SKILL.md`, add the step that writes the workflow again with `timber init actions --force` where a deploy runs in GitHub Actions, since `sign_in` gives its lines, and in 1Password's section that `OP_CONNECT_HOST` and `OP_CONNECT_TOKEN` are unset where an apply runs. Verify: `moon run plugin-claude-code:validate` passes

## 8. The specs

- [ ] 8.1 Hold this change's specs to what was built, editing a requirement here where the code had to differ. Verify: `moon run root:changes` passes
