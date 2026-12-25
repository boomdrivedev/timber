# Tasks

Each check runs inside the shell, `devenv shell -- <command>`.
`cli:test-files`, `core:test-files` and the like are `cargo test` narrowed
to the tests that the task names. Each new test is named for its
scenario. No test reads or writes the host's own SecretSpec file, weir
store or keychain.

## 1. The dependencies

- [x] 1.1 Add `secretspec` and `file-lease` to `Cargo.toml` and `crates/timber/Cargo.toml` as design decision 9 says, with a comment that names the claim and why `keyring` is left out, and take `hmac` 0.12 and `zeroize` as workspace dependencies. Check: `cargo check -p timber --bin timber` passes, and `cargo tree -p timber -i keyring` finds no such package.
- [x] 1.2 Name `tiny-keccak`, `bip39`, `bitcoin_hashes`, `hex-conservative` and `colored` in `deny.toml` as exceptions, each with the crate that brings it. Check: `moon run root:lint-cargo-deny` passes.

## 2. The seam, the apply and the report

- [x] 2.1 In `crates/timber-seams`, add `CredentialName::of`, `Secret`, `Fingerprint`, `Given` and the trait `Credentials` of decision 1, and `credentials` in `Seams`. Rewrite the docs that name `[credentials]`. Test the name's form, the reserved name, and that the debug forms hold no value. Check: `moon run seams:test-files -- credential` passes.
- [x] 2.2 Give `Target::current`, `apply` and `report` a `&Given`, in the trait, `timber-fakes`'s target, `timber-conformance` and every profile, each profile still reading as before. Add `FakeCredentials` to `timber-fakes`, which gives the values a test sets, answers unreadable for a name it lacks and counts its reads. Check: `cargo check --workspace --all-targets --all-features` passes.
- [x] 2.3 In `crates/timber-core/src/apply.rs`, ask `credentials` and read them after desired and before current. In `tests/core/apply.rs`, add tests named `apply_credentials_*` for the three scenarios of "Apply reads every credential before the target's tool starts", asserting that current, apply and report were not asked and that nothing was signed. Check: `moon run core:test-files -- --test core apply_credentials` passes.
- [x] 2.4 Add `credentials` to `Reported`, left out where empty, and fill it from `Given`. Add tests named `report_credentials_*` for the three scenarios of "A report names a fingerprint of each credential, never the credential", asserting that the envelope and the answer's JSON hold no value. Check: `moon run core:test-files -- report_credentials` passes.
- [x] 2.5 In `crates/timber-conformance/src/seams/target.rs`, add a scenario to the target's group for "A target is handed the credentials it answered": the rig gives the values, and the target's tool sees each and no other. Check: `moon run conformance:test-files -- target` passes.

## 3. The read through SecretSpec

- [x] 3.1 Add `crates/timber/src/credentials/mod.rs` with the table of decision 4 and `store.rs`, which finds the store and its token: a job's from a reader of variables, a host's from SecretSpec's file and a `&dyn SecretStore` of weir's, with `host::token_name`. Test each scenario of "A host reads the store that SecretSpec's own file names", "A host's store token comes from weir's store" and "A CI job reads the store its variables name", over a file in a scratch folder and a store in memory, and that `token_name` is a name weir takes for an entry of any length. Check: `moon run cli:test-files -- --lib credentials::store::` passes.
- [x] 3.2 Add `credentials/reader.rs`: the declaration of decision 3, the key and fingerprint of decision 5, the request and the answer of decision 2, and `maybe_read()`. Test the fingerprint against a known HMAC-SHA-256 vector, that the name changes it, and that each error of SecretSpec's becomes the answer's name, place and words. Check: `moon run cli:test-files -- --lib credentials::reader::` passes.
- [x] 3.3 Add `credentials/secretspec.rs`, the `Credentials` that runs the reader through `Tool::fed` with the variables of decision 2, and binds it for apply alone. In `main.rs`, call `file_lease::maybe_run_helper()`, `reader::maybe_read()` and the removal of a job's store token, in that order, before the command line is parsed. Test with a stand-in run that the store's one variable is set, that the others of the table and SecretSpec's own are removed, and that no argument holds a token. Check: `moon run cli:test-files -- --lib credentials::secretspec::` passes.
- [x] 3.4 Add `crates/timber/tests/end_to_end/credentials.rs`, which runs the built binary under a sealed `HOME` and XDG folders. Cover a `dotenv://` store on a host, applied twice, whose key is made once and whose fingerprints agree; two stores of one value; no entry; a credential missing and an empty one; `keyring://`; `SECRETSPEC_PROFILE` and a checkout's `secretspec.toml` changing nothing; and the audit log's line. In a job, cover `env://`, with a key and with none; an empty `SECRETSPEC_PROVIDER`; and a stand-in `op`, named by `SECRETSPEC_OPCLI_PATH`, that sees the token where the target's stand-in tool and git do not, that takes no write, and that is absent. Check: `moon run cli:test-files -- --features tools --test end_to_end credentials::` passes.

## 4. The targets

- [x] 4.1 Add `credentials/file.rs`, a file in memory by `file-lease` with a stand-in on a unit test's thread, and hand each credential from `Given` in `profiles/target/adapter/runs.rs`: by value, trimmed, or by such a file. Drop each variable named as a credential of the installation. Cover the scenarios of `adapter-definitions` that this change writes. Check: `moon run cli:test-files -- --lib target::adapter::runs::` passes.
- [x] 4.2 In `adapter/table.rs`, read each name by `CredentialName::of`, its text in no words, and rewrite the words that name `[credentials]`. Move the wrong tables and their snapshots, and add a hyphened name and timber's own name. Check: `moon run cli:test-files -- --lib target::adapter::table::` and `moon run cli:test-files -- --lib every_wrong_table_is_refused_in_its_own_words` pass.
- [x] 4.3 Move the tests of `alchemy`, `cloudflare_workers` and `nix_cache` to `Given` and SecretSpec names, and the words of `nix_cache.toml`'s script to the installation's credential. Check: `moon run cli:test-files -- --lib target::adapter::` and `moon run cli:test-files -- --features tools --test end_to_end nix_cache_script::` pass.
- [x] 4.4 Move `github_release` to `Given`, with its table's snapshots. Check: `moon run cli:test-files -- --lib target::github_release::` passes.
- [x] 4.5 Move `dash0` to `Given`: `--auth-token-file` names a file in memory for the operation, and the table takes a SecretSpec name. Check: `moon run cli:test-files -- --lib target::dash0::` passes.
- [x] 4.6 Move `tests/end_to_end/adapter.rs` to a `dotenv://` store, with a definition that hands a credential by path: the tool reads the bytes at the path, and no file is there after the apply. Check: `moon run cli:test-files -- --features tools --test end_to_end adapter::` passes.
- [x] 4.7 Move the live checks `live/github_release.rs`, `live/dash0.rs`, `live/cachix.rs` and `live/actions_workflow.rs`, and `nix_cache.rs`, to `Given` made from the operator's token file, or to the job's store. Check: `cargo clippy -p timber --features tools --test end_to_end -- -D warnings` passes.

## 5. The host's file

- [x] 5.1 In `bindings/mod.rs`, remove `Credentials` and its reader, and every parameter that carried it, and delete `profiles/target/token.rs`. Refuse `[credentials]` by decision 8's words. Replace the two wrong files of `[credentials]` with one of a path and one of a credential's text, and update the snapshots that list the tables. Check: `moon run cli:test-files -- --lib bindings::` passes.
- [x] 5.2 In `nix/modules/options.nix`, remove the option `credentials` and its assertions, and fail evaluation where it is set, as `ledger` and `gate` do. Update `nix/tests/settings.nix` and `nix/tests/file.nix`, and delete `nix/tests/files/credentials.toml`. Check: `moon run nix:test` passes.

## 6. The job

- [x] 6.1 In `crates/timber-core/src/actions.rs`, write the job's `env` and the step's inputs as `actions-workflow` says, with the header's words, and keep the word GitHub's syntax needs under its allowance. Update `tests/core/actions.rs` and its snapshots for each scenario. Check: `moon run core:test-files -- --test core actions_` passes.
- [x] 6.2 In `commands/init.rs` and `init/reading.rs`, say what each installation's store holds and which credential is the job's own token, in words and in `--json`. Check: `moon run cli:test-files -- --lib init_actions` and `moon run cli:test-files -- --features tools --test end_to_end init_actions::` pass.
- [x] 6.3 Rename the credentials in `.config/timber.toml` to `TIMBER_RELEASES` and `CLOUDFLARE_SITES`, and rewrite their comments. Write `.github/workflows/timber.yml` as `timber init actions` does, keeping its one line written by hand, `registry`. Hold both in `check-release.sh` and its cases, and in the policy file's test. Check: `moon run root:release root:release-cases root:lint-actionlint` and `moon run cli:test-files -- --lib timbers_own_policy_reads` pass.

## 7. The site

- [x] 7.1 In `site/src/content/docs/guides/integrations/targets.mdx`, rewrite how a credential reaches a target and each target's own section: the SecretSpec name, the installation's store, the file in memory, the unreadable answer and the report's fingerprint. Check: `moon run site:build` passes, and `grep -c '\[credentials\]' site/src/content/docs/guides/integrations/targets.mdx` prints 0.
- [x] 7.2 In `site/src/content/docs/guides/self-hosting.mdx`, write how an operator names a store on a host in SecretSpec's file with its token in weir's store, what a job's settings hold, which variable each store's token takes, and that `[credentials]` is refused with what to do. Update the workflow's text there. Check: `moon run site:build` passes, and `grep -c 'TIMBER_CREDENTIALS' site/src/content/docs/guides/self-hosting.mdx` prints 0.

## 8. What verification found

- [x] 8.1 In `crates/timber-conformance/src/core/apply.rs`, have `Watched::credentials` ask the target it wraps, and read the apply's call after the `credentials` and `current` calls. Check: `moon run conformance:test-files -- the_core_applies_over_the_fakes` passes.
- [x] 8.2 In `profiles/target/dash0/cli.rs`, drop the credential's own name and `TIMBER_*` from each run of the CLI, the dry run among them, beside `DASH0_*`. Test it with the credential `OBSERVABILITY_TOKEN` and `TIMBER_FINGERPRINT_KEY` in timber's variables. Check: `moon run cli:test-files -- --lib target::dash0::` passes.
- [x] 8.3 In `credentials/reader.rs`, keep SecretSpec's own file, and its older place on macOS, from a job's read, as design decision 2 says. Test in `tests/end_to_end/credentials.rs` that a job reads `env://` with a malformed file at each place, leaves both as they were and still writes the audit log, and that `op` sees the job's own `HOME` and `XDG_CONFIG_HOME`. Check: `moon run cli:test-files -- --features tools --test end_to_end credentials::` passes.

## Workflow follow-up

- The planner: `boomdrivedev/timber-action` drops its `credentials` input,
  installs `op`, and passes the job's variables to timber.
- Ops, before the bolt lands on main: the Migration Plan's step 2.
- The change that makes each installation's vault uses
  `credentials::host::token_name`, the entry `<component>-<installation>`
  and this change's declaration, and makes `TIMBER_FINGERPRINT_KEY`.
