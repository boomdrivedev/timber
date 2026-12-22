# Verification

**The change is not archived.** The repository's checks fail in one test,
and two requirements of the specs are not met. All three go back to the
apply stage. Verified at `d46931514` against
`bolt/timber-reads-each-credential-through-secretspec`.

## The checks

`sluice exec bolt/timber-reads-each-credential-through-secretspec`, run
once: exit 1, "Tasks: 40 completed, 1 failed", "failed:
conformance:test".

### 1. `conformance:test` fails: `fakes::the_core_applies_over_the_fakes`

"the apply group over the profile `fake`: 3 of 13 scenarios failed", all
in `crates/timber-conformance/src/core/apply.rs`. The core now asks
`credentials` between desired and current, and the scenarios follow that
only in part:

- `the head applied after its claims are judged` (line 317): left
  `[Desired, Current, Apply, Report]`, right `[Desired, Credentials,
  Current, Apply, Report]`. Its target `Watched` answers `credentials`
  itself with `Ok(vec![])` and does not ask `inner`, so the fake records
  no such call.
- `the repository's definition first` (line 715): "the target made was
  handed another index than the head's", left `Null`. It reads
  `made.calls()[2]`, which is now current; apply is `calls()[3]`.
- `an installation applied by CI` (line 808): "the target was handed
  another version than the head's", left `Null`. It reads
  `target.calls()[2]`, for the same reason.

The fault is in the suite's expectations. Nothing seen here shows the
core's order to be wrong: `core:test` passes, its `apply_credentials_*`
and `report_credentials_*` tests among it.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, every task ticked.
- `openspec validate --strict`: "Change
  'timber-gets-each-credential-through-secretspec' is valid".
- `openspec archive`: not run, since the checks fail and the work falls
  short.

Task 2.2's and 2.5's own checks did not catch the failure above: 2.2 only
compiles the suite, and 2.5 runs the tests named `target` alone.

## Requirements not met

### 2. Dash0's CLI can see the token in a variable

`dash0-target`, "The credential is the installation's, handed by a file
in memory": "No argument or variable of a run SHALL hold the token."

`crates/timber/src/profiles/target/dash0/cli.rs:42` drops `DASH0_*` alone,
and line 208 runs the CLI with timber's other variables. Where the store
is `env://`, the credential is one of those variables. A table with
`credential = "OBSERVABILITY_TOKEN"` thus leaves `OBSERVABILITY_TOKEN`,
with the token, in every run of the CLI, the dry run among them. A
`TIMBER_FINGERPRINT_KEY` that the job holds stays there too.

Adapters drop both (`adapter/runs.rs`, `DROPPED` and each credential's
name), and design decision 7 says that each run of the target drops every
variable named as a credential of the installation. The Dash0 target does
not. Its tests do not show it, since their credential is
`DASH0_DASHBOARDS`, which `DASH0_*` drops. Found by reading the code; no
run of the CLI was made.

### 3. A job's read opens SecretSpec's own file

`installation-credentials`, "A CI job reads the store its variables
name": "SecretSpec's own file and weir's store SHALL not be read."
`self-hosting.mdx` says the same: "SecretSpec's own file is not read
there."

`credentials/reader.rs` builds its `Secrets` by `Secrets::from_spec_at`,
which in SecretSpec 0.22.0 always calls `GlobalConfig::load()`
(`src/secrets.rs:3129`). `credentials/secretspec.rs` runs the reader with
the job's own `HOME` and `XDG_CONFIG_HOME`, so the file is found.

Seen with the built binary, `timber __read-credentials`, asked for
`OBS_TOKEN` of `env://` with `GITHUB_ACTIONS=true`, `XDG_CONFIG_HOME` a
scratch folder:

- with no file there, `OBS_TOKEN` is read;
- with a `secretspec/config.toml` holding `[defaults`, it is unread:
  "TOML parsing error: TOML parse error at line 1, column 10".

The answer also quotes the file's line, which `credentials/store.rs`
takes care not to do on a host, since a line may hold a credential.
`end_to_end/credentials.rs` does not show this: the file it writes is
sound, and its one check of the file is with no store named.

## Requirements read against the work

Read in the code, and in the tests that name them. No other shortfall was
found. The binary tier, `check-tools`, and the live checks were not run
here, so what they alone prove rests on the apply stage's own runs.

| spec | what was read |
|---|---|
| `installation-credentials` | the declaration, the store and the token on a host and in a job, the fingerprint and its key: met, but for finding 3 |
| `installation-apply`, `installation-reports` | `core/apply.rs`: one read, after desired and before current; `credentials` in the body, left out where empty: met |
| `seam-contracts` | `Given` handed to current, apply and report; desired and `credentials` handed none: met |
| `adapter-definitions`, `alchemy-adapter`, `cloudflare-workers-adapter` | `adapter/runs.rs` and `table.rs`: a file in memory, or the trimmed value; each credential's own name dropped: met |
| `github-release-target`, `nix-cache-target` | the definitions and their tests over `Given`: met |
| `dash0-target` | the file in memory, gone as the operation ends: met, but for finding 2 |
| `host-bindings`, `host-bindings-module` | `[credentials]` refused with none of its text; `settings.credentials` fails evaluation: met |
| `actions-workflow`, `command-line` | the job's three variables, and what `timber init actions` says: met |
| `policy-file`, `releases`, `site` | `TIMBER_RELEASES` and `CLOUDFLARE_SITES` in the policy, held by `check-release.sh`: met |
