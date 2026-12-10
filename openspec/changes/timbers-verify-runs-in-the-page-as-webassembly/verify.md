# Verify: timbers-verify-runs-in-the-page-as-webassembly

Verified on `change/timbers-verify-runs-in-the-page-as-webassembly` at
`f1fed163`, cut from `bolt/timbers-verify-checks-a-drive-anywhere`.

**Verdict: the whole checks fail, so the change is not archived.**
`check-fast` fails at `core:test`. The cause is this change's
`preserve_order` on serde_json. Also, the `the-gate` delta's scenario
"The static checks" does not hold against the tree. Every task is
ticked and the change validates strictly. The work meets each
requirement and scenario of `verify-module` that these checks reached.

## The whole checks

Each layer ran once, as the repository's CLAUDE.md names them. Each ran
through `devenv shell -- moon run ':#<layer>'`, on the branch as it
stood with a clean tree. Nothing was fixed and no layer ran a second
time.

| layer | exit | outcome |
|---|---|---|
| `check-static` | 0 | passes: 19 tasks, none from the cache. `verify:typecheck` and `verify:lint` passed, and the lint's dependency check printed "timber-verify takes none of git2 libgit2-sys rusqlite libsqlite3-sys tokio mio socket2 hyper reqwest ureq aws-config aws-sdk-kms, for the machine or wasm32-unknown-unknown, and timber takes git2 and tokio". `cli:schema-generated` is among the 19 |
| `check-fast` | 1 | **fails at `core:test`**: 604 passed, 1 failed (below). Before moon stopped the run, these passed: `seams:test` 123, `core:test`'s library 24, `verify:module` 12 pass and 0 fail, `site:test` 20, `root:specs` 56, `plugin-herdr:test-dash` 29, `plugin-herdr:test-sh` 29, `plugin-claude-code:hooks` 0 failed, `nix:test`, `site:build`, `root:toolchain`, `root:targets`, `root:release`, `root:changes`, `root:format` and every lint and typecheck. moon stopped `verify:test`, `cli:test`, `conformance:test`, `fakes:test` and `conformance:coverage` while they compiled, so this run gives no result for them |
| `check-tools` | 0 | passes: `cli:tools`, 185 passed, 0 failed, 14 filtered out |

### The failure in `core:test`

```
---- render::a_checkout_is_synced_its_cache_and_then_each_layout_under_the_policy_at_the_landed_revision stdout ----
thread 'render::a_checkout_is_synced_its_cache_and_then_each_layout_under_the_policy_at_the_landed_revision' panicked at crates/timber-core/tests/core/render.rs:1747:5:
assertion `left == right` failed
  left: ["branch", "revision", "entries", "layouts"]
 right: ["branch", "entries", "layouts", "revision"]
test result: FAILED. 604 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 15.44s
```

The cause is in this change. Commit `3a309c7b` gives
`crates/timber-verify/Cargo.toml` the dependency
`serde_json = { workspace = true, features = ["preserve_order"] }`.
`timber-core` now depends on `timber-verify`, so cargo unifies the
feature into the core's build. The core's `serde_json::Map` then keeps
insertion order and no longer sorts its keys.
`cargo tree -p timber-core -e features -i serde_json` shows that
`preserve_order` reaches the core through `timber-verify` alone. On the
bolt, the core builds without it. The test reads the keys of
`serde_json::to_value(&synced)` and expects them sorted. The core now
writes them in the struct's order.

The apply stage decides the fix. Two ways are possible: the module's
answer gets the binary's member order without turning on
`preserve_order` for every crate that depends on `timber-verify`, or
the core's tests and outputs are made to hold under `preserve_order`.
The cut-short tests (`verify:test`, `cli:test`, `conformance:test`,
`fakes:test`) must pass in the next whole run.

## OpenSpec

- `openspec instructions apply --change timbers-verify-runs-in-the-page-as-webassembly --json`
  answers `state: all_done`, and all 23 tasks are ticked (1.1 to 1.6,
  2.1 to 2.7, 3.1, 3.2, 4.1 and 5.1 to 5.7).
- `openspec validate timbers-verify-runs-in-the-page-as-webassembly --strict`
  answers "Change 'timbers-verify-runs-in-the-page-as-webassembly' is
  valid" and exits 0.
- Tasks 5.1 to 5.6 are proposed in Boom (`boom show`), each caused by
  `the-page-checks-each-link-of-a-history-as-it-opens`:
  `the-scaffold-is-sluices-and-the-binary-names-its-revision`
  9b6dd28c89c0, which amends the accepted 35bd5d3ee02f;
  `the-check-of-a-drives-export-is-one-crate-that-the-binary-and-the-page-run`
  cc369e9fa298;
  `timbers-webassembly-verify-speaks-json-text-to-a-javascript-host`
  f3da738c5b10;
  `timbers-webassembly-verify-checks-signatures-with-rustcryptos-primitives`
  a39ca1cdf756;
  `timbers-webassembly-verify-is-built-by-one-script-and-held-to-the-example-exports`
  4e8452daf801; and
  `timbers-verify-crate-takes-no-git-sqlite-runtime-network-or-cloud-sdk`
  13d7e1a7979e. Accepting them is the person's act.

## The specs against the work

### the-gate

| requirement | scenario | where the work holds it |
|---|---|---|
| Every branch's gate requires check-static alone | timber's policy | `.config/sluice.toml`: `[branches."bolt/*"]` and `[branches.main]` each have `required = ["#check-static"]` |
| | The static checks | **does not hold.** `moon query tasks 'taskTag=check-static'` lists 19 tasks: the 18 that the scenario names, `verify:typecheck` and `verify:lint` among them, and also `cli:schema-generated`, tagged `check-fast` and `check-static`. The scenario's list is closed ("they are …"), so it does not hold. `cli:schema-generated` runs `cargo run --quiet --locked -p timber --example schema-generated`. That task also goes against the requirement's "no cargo, nix or site build, runs in any gate" |
| | The flake's evaluation builds nothing | `nix:typecheck` evaluates `default` and `timber-verify-wasm` for each system, and passed in `check-static` |

`cli:schema-generated` came before this change, in `61a79664` on
`main`, and `main`'s `openspec/specs/the-gate/spec.md` omits it too.
This change modifies this requirement and writes the scenario's list
again. Task 5.7 asked for the delta to say what was built, so the
delta's list must name every task tagged `check-static`. The
requirement's "no cargo … build" then still goes against
`cli:schema-generated`'s `cargo run`. Its wording is the design's
question, unless a claim in Boom already rules on it.
`boom search schema-generated gate` finds no claim.

### verify-module

| requirement | scenario | where the work holds it |
|---|---|---|
| The module answers as verify of an export does | An export that holds | `module::verify` reads `export` as a `BTreeMap` of file names and texts, `trust` by `trust::trust` and `at` by jiff. It builds the signers with `unreaching(&Root::public_good(), at)`, asks `verify_export`, and gives the pretty JSON of `answer_json` and a newline. `module::tests::answers_as_the_binary_prints` holds its text to `verify_export`'s answer, written as the binary writes it. `holds_where_every_check_holds` holds `answer: ok` and `holds: true`. The example `holds` is replayed by `verify:test` (the program `verify`), by `cli:test` (`verify_export_prints_each_examples_answer`, through `timber verify --export --trust --json`) and by `verify:module` in bun |
| | A head of another key | `names_a_head_of_another_key` holds `timber_d1`, the head at size 3, `fails` and its why. The example `head-of-another-key` is replayed in all three |
| | Boom's store | `tells_boom_steps_as_not_checked` holds the chain and the head as `holds` and `steps` as `not_checked_here`. The example `holds` carries `boom_d1.json` in all three |
| The answer names a document by its file name | A document that does not read | `names_an_unreadable_document_by_its_file_name` holds the source `{seam: host, profile: timber_d1.json}` and `the export's document timber_d1.json`. The binary hands the core the file name (`commands::command_line::verify_export_names_a_document_by_its_file_name`). The example `unreadable-document` is replayed in all three |
| The module tells expiry at the moment its host gives | A signer whose standing lapsed | `tells_valid_before_at_the_moment_given`, at `2027-06-01T00:00:00Z` against `valid-before="20270101Z"`, holds `made_by: ops` and `expired: true`. The example `lapsed-signer` (`valid-before="20260101Z"`, `at` `2026-12-03T12:34:56Z`) answers `expired: true` |
| | The same signer before its end | The same test, at `2026-12-03T12:34:56Z`, holds `made_by: ops` and no `expired` |
| | No moment | `at_that_is_no_moment_is_unreadable`: `yesterday` answers unreadable, naming `at`. `at` is read before the trusted root or the export |
| The module verifies under the public-good Sigstore instance alone | A workflow identity's promotion | The example `workflow-identity` holds the bundle of `crates/timber/tests/keyless/public_good_attestation.sigstore.json` under a root that names no `[sigstore]`. The module, natively and in bun, and the binary each give its `answer.json` |
| | A Sigstore instance in files | `sigstore_in_files_is_unreadable` and the example `sigstore-in-files` answer unreadable, naming `trust, [sigstore]`, and say "the module reads no file". The binary's replay leaves that case out, since the binary reads the files |
| An input of no form is an answer and never a throw | An array | `export_that_is_an_array_is_unreadable`: `[]`, an object with a number value, and text that is not JSON each answer unreadable, naming `export` |
| | No document | `export_with_no_document_is_absent`: `{}` answers absent, `document of the export` |
| | A short head key | `trust_with_a_short_key_names_trust`: a key of 31 bytes answers unreadable, naming `trust, [heads] keys`. Its why names the key and its 31 bytes |
| Both builds are held to the example exports | The examples in both builds | Eight cases are under `crates/timber-verify/tests/exports/`. `exports::each_example_answers_as_written` (`verify:test`) and `module/exports.test.mjs` (`verify:module`) each replay every case and compare the text. `verify:module` passed (12 pass). moon stopped `verify:test` in this run before it gave a result |
| | An answer that differs | Each test names the case and `line N: answered …, written …` |
| The flake gives the module as a package | The package | `packages.<system>.timber-verify-wasm` (`nix/packages/timber-verify-wasm.nix`) runs `crates/timber-verify/build-wasm.sh module` and copies the folder to `$out`. `nix:typecheck` evaluates it for each system. `nix:test` holds its version, its build phase, its wasm-bindgen and its binaryen, and passed |
| | No custom section | `build-wasm.sh` runs `wasm-opt -Oz --strip-debug --strip-producers --strip-target-features`. The bun test reads the module's sections and finds none. It also holds its section reader to a module that has a custom section |
| The crate of the check takes no git, SQLite, runtime, network or cloud SDK | The tree as it is | `check-dependencies.sh` runs last in `verify:lint` and printed the line quoted under `check-static` |
| | A runtime brought in | The script names each banned package and each target that takes it (`timber-verify takes <package> for <target>`), and exits 1 |

`site/src/content/docs/how-it-works.mdx` says that a page runs the
same check as the flake's `timber-verify-wasm`. It also says what the
module takes and answers, and that it reads no file and calls no
service (task 4.1). `site:build` passed.

## What the apply stage does again

1. Make `core:test` pass with `timber-verify` in the core's build. The
   module's answer must still be the binary's byte for byte, which the
   examples hold. Then run the whole checks, so that `verify:test`,
   `cli:test`, `conformance:test` and `fakes:test` give their results.
2. Make the `the-gate` delta's scenario "The static checks" name every
   task tagged `check-static`, `cli:schema-generated` among them. Bring
   the requirement's "no cargo … build" into line with that task, or
   send the question to the design.
