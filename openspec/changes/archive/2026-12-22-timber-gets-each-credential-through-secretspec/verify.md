# Verification

The repository's checks pass, OpenSpec's hold, and each requirement of the
change's specs is met by the work. Verified at `42b30286d` against
`bolt/timber-reads-each-credential-through-secretspec`, at `2653a68cc`.

## The checks

`sluice exec bolt/timber-reads-each-credential-through-secretspec`, run
once: exit 0, "passed: 40 tasks (27 replayed)", "recorded 13 results under
their keys for 42b3028". It left out the three `cli:dist-*` archives and
`site:release`, which run only in the forge.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 28 of 28 tasks.
- `openspec validate --strict`: "Change
  'timber-gets-each-credential-through-secretspec' is valid".

## The tasks of section 8

- **8.1, the conformance suite:** `fakes::the_core_applies_over_the_fakes`
  passes in the checks. `Watched` asks the target it wraps for its
  credentials, and apply is read as the fourth call.
- **8.2, the variables of Dash0's CLI:** each run, the dry run among them,
  drops `DASH0_*`, `TIMBER_*` and the credential's own name. The unit test
  uses `OBSERVABILITY_TOKEN`, which `DASH0_*` does not drop, and passes in
  the checks.
- **8.3, SecretSpec's own file in a job:** `Secrets` is made with `HOME`
  and `XDG_CONFIG_HOME` at an empty folder, and both are set back before a
  read. SecretSpec 0.22.0 loads its file only there
  (`src/secrets.rs:3129`). Seen with a binary built from the apply stage's
  tree, `timber __read-credentials` over `env://` with a malformed
  `secretspec/config.toml`: with `in_job` true the credential is read, the
  file is unchanged and the audit log is at the job's own place; with
  `in_job` false the file's parse error is the answer.

## Requirements read against the work

Read in the code and in the tests that name them.

| spec | what was read | |
|---|---|---|
| `installation-credentials` | `credentials/`: the names, the declaration, the store and its token on a host and in a job, the reason and caller, the fingerprint and its key; `Cargo.toml`, with no keychain store | met |
| `installation-apply`, `installation-reports` | `timber-core/src/apply.rs`: one read, after desired and before current; `credentials` in the report's body, left out where empty | met |
| `seam-contracts` | `Given` handed to current, apply and report alone; no value in a debug form | met |
| `adapter-definitions`, `alchemy-adapter`, `cloudflare-workers-adapter` | `adapter/runs.rs` and the shipped definitions: by path in memory or by value, each credential's own name dropped | met |
| `github-release-target`, `nix-cache-target` | the shipped definitions: `GH_TOKEN` alone, and a Cachix token taken before Nix runs and handed to cachix alone | met |
| `dash0-target` | `dash0/cli.rs` and `mod.rs`: the token by a file in memory, in no argument or variable | met |
| `host-bindings`, `host-bindings-module` | `[credentials]` refused with none of its text; `settings.credentials` fails evaluation | met |
| `actions-workflow`, `command-line` | `timber-core/src/actions.rs`, `.github/workflows/timber.yml` and the tests of `init actions` | met |
| `policy-file`, `releases`, `site` | `.config/timber.toml` and `check-release.sh`, which holds `TIMBER_RELEASES` and `CLOUDFLARE_SITES` | met |

## Not run here

The binary tier, `check-tools`, with `end_to_end/credentials.rs` in it,
and the live checks are run by hand and are no part of the checks above.
What they alone show, such as `op` seeing the store's token and no other
program seeing it, was read in the tests and rests on the apply stage's
own runs.
