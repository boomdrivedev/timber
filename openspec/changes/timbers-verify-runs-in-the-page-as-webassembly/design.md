# Design

## Context

See proposal.md for why. The spec `verify-module` gives what must hold,
and the `the-gate` delta the one scenario that changes. This design says
how.

This change builds on `timbers-verify-checks-a-drives-store-chains-and-signed-heads`,
in the same bolt. That change's apply writes, and this change's apply
finds:

- `crates/timber-core/src/export.rs`: the export's form, the leaf, the
  tree, the heads and proofs, the steps, and
  `verify_export(signers, given, export, heads) -> ExportVerified`, with
  its tests in the module (`export::tests::*`). It uses `timber-seams`,
  `tlog_tiles`, `signed_note` and `serde_json_canonicalizer`, and no
  `git2`, file or clock. The signer tests use `timber-fakes`' signer.
- `crates/timber/src/commands/verify.rs`: the reader of the trusted
  root (`[heads]`, each `[signers.<id>]` by
  `profiles::policy::file`'s `signer`, `[sigstore]` by
  `profiles::signer::read_sigstore`), with its tests
  `commands::verify::tests::trust_*`, and the signer profiles built
  verify-only, reaching no service, as the bindings build them for
  `status`. It reads each `.json` document of the folder in file-name
  order, asks `verify_export`, and prints `--json` through
  `render::json`.

What stands in the way of a build for `wasm32-unknown-unknown`:

- `timber-core` takes `git2` and `git-cliff-core` (its `history`,
  `version` and `notes`), which build for no WebAssembly target, and
  every other module of the core reads through them.
- The signer profiles are in the `timber` crate, beside AWS's SDK,
  tokio, LiveStore's SQLite and the rest of the binary. Each profile's
  verify half is small and pure: the host key's SSH signature and its
  `valid-before` (`host_key/listed.rs`, `pae`), the key service's ARN
  and its answer where it reaches no service (`kms/arn.rs`), and the
  workflow identity's Sigstore bundle under a trusted root
  (`workflow/listing.rs`, `Instance`'s root).
- sigstore-rust's default backend is aws-lc, which builds for no
  WebAssembly target. With its defaults off, sigstore-verify 0.18 builds
  for `wasm32-unknown-unknown` and asks a `CryptoProvider` that its
  caller installs. A trial build of sigstore-verify, sigstore-crypto,
  `tlog_tiles`, `signed_note`, `ssh-key`, `p256`, `p384` and
  `ed25519-dalek` for `wasm32-unknown-unknown` passed, with getrandom's
  JavaScript backends.
- sigstore-verify reads `jiff::Timestamp::now()` in its own checks of
  the present (an entry's time not in the future, the log's key in force
  now), and jiff reads no clock on `wasm32-unknown-unknown` without its
  `js` feature.
- The one JSON form of an answer, `answer_json`, is in
  `crates/timber-core/src/publish.rs`.

Boom built its judge for the page in the same way
(`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`,
`booms-webassembly-judge-speaks-json-text-to-a-javascript-host`,
`booms-webassembly-judge-is-built-for-size`,
`booms-flake-gives-booms-webassembly-judge-as-a-package`,
`booms-webassembly-judge-is-held-to-the-examples-by-bun`,
`booms-judge-crate-takes-no-sqlite-runtime-or-network`). timber takes
Boom's design whole, and this design says only where timber's differs.
`the-page-checks-each-link-of-a-history-as-it-opens` asks for that: the
page "runs timber's `verify` the same way".

## Goals / Non-Goals

**Goals:**

- One source for the check of an export, built natively for
  `timber verify --export` and as WebAssembly for the page, with no
  copy of any part of it.
- The module's answer is the binary's, byte for byte, for the same
  documents, trusted root and moment, and the example exports prove it
  in both builds.
- The module and its recipe are Boom's in form, so the cloud loads two
  modules of one shape.

**Non-Goals:**

- The page's use of the module: the cloud's shell, the gathering of a
  history's documents from the page's stores, the top line and the
  amber row (boomdrive-cloud).
- A release asset of the module. The cloud builds the flake's package
  at its pin, as it builds Boom's.
- Any check that the sibling change leaves out.

## Decisions

### 1. The check of an export is a crate of its own, `timber-verify`

`crates/timber-verify` (the package `timber-verify`, the moon project
`verify`) holds:

- `src/export.rs`, moved whole from `timber-core`, with its tests;
- `src/trust.rs`, the reader of the trusted root, moved from
  `crates/timber/src/commands/verify.rs` with its `trust_*` tests, and
  with it the policy file's reader of one `[signers.<id>]` table and the
  bindings file's reader of `[sigstore]`, which those readers now call
  here;
- `src/profiles/signer/`, the verify half of the host key, key service
  and workflow identity profiles (decision 2);
- `src/module.rs`, the module's one function as plain Rust, and
  `src/wasm.rs`, its export for a JavaScript host (decision 3);
- `src/crypto.rs`, the provider of decision 4.

It depends on `timber-seams` alone of timber's crates. `timber-core`
depends on it and re-exports `verify_export` and its answer, so the
binary asks the core as it did, and `every-surface-renders-the-one-cores-answer`
holds: the crate is the part of the core that checks what it is given
and nothing else. `answer_json` moves from `publish.rs` to
`timber-seams`, beside `SeamResult`, and `timber-core` re-exports it, so
the binary and the module write the one form. The crate's `lib` is an
`rlib` for the binary and a `cdylib` for wasm-bindgen, as Boom's judge's
is.

The crate takes, as a normal dependency for the machine or for
`wasm32-unknown-unknown`, no git binding, SQLite binding, async runtime,
network client or cloud SDK. `crates/timber-verify/check-dependencies.sh`,
Boom's `check-dependencies.sh` with timber's crates, reads `cargo tree`
for both targets in the crate's lint, and fails naming the package and
the target. It also reads the `timber` crate and fails where it finds
neither `git2` nor `tokio` there, so a read that finds nothing never
passes.

This departs from `the-scaffold-is-sluices-and-the-binary-names-its-revision`,
whose five crates are sluice's. sluice has no page and no WebAssembly
build, and Boom, the family's tool that has both, keeps the part the
page runs as a crate of its own. A new version of that claim names six
crates: sluice's five and this one (task 5.1).

- Not taken: the check stays in `timber-core`, with `git2` behind a
  feature. All but the export's module read through `history`, so the
  feature would gate nearly every module of the core, and the core would
  still hold no signer profile and no module's export.
- Not taken: the `timber` crate built for WebAssembly with all else
  gated. It takes AWS's SDK, tokio, LiveStore and SQLite, and the gates
  would cut through every command.
- Not taken: a copy of the check in TypeScript for the page.
  `booms-judge-is-one-crate-that-the-page-runs-as-webassembly` names why:
  two copies drift.

### 2. Each signer profile's verify half moves, and the profile calls it

The check of an export asks the signer profiles built verify-only and
reaching no service. Those halves move to
`crates/timber-verify/src/profiles/signer/`, a profile directory, so
the key service's name stays in a profile
(`the-core-names-no-outside-system`):

- `host_key.rs`: the listing's reader (`listed.rs`), DSSE's `pae`, and
  `verify` and `reads` of an SSH signature. It tells `valid-before`
  against a moment it is given, in seconds since the epoch, and reads no
  clock. The binary gives its clock's moment, and the module gives `at`.
- `kms.rs`: the key ARN's reader (`arn.rs`), `reads`, and the answer of
  a profile that reaches no service: the first key listed unreadable,
  saying that the check reaches no key service, as the binary answers
  for `status` now. `verify-reads-a-key-service-signers-public-half-from-the-policy`
  will move the public half into the policy, and its verify then lands
  here.
- `workflow.rs`: the listing's reader (`listing.rs`), and `verify` and
  `reads` of a Sigstore bundle under a trusted root, with sigstore-rust's
  `TrustedRoot` alone. The signing configuration stays with signing in
  the `timber` crate, whose `Instance` holds this half's root.

The `timber` crate's profiles keep signing, KMS's reach and the reading
of files. Each calls its half for `verify` and `reads`, and the key
service's half where it reaches no service. Each test of a verify or a
reads moves with the code it tests. The seam suite's runs over the
signing profiles stay where they are, so each profile still passes the
one suite (`every-profile-passes-the-one-conformance-suite`).

### 3. The module speaks JSON text, as Boom's judge does

The module is built by wasm-bindgen with `--target web`, from
`src/wasm.rs` under `cfg(target_arch = "wasm32")`, and exports one
function:

```js
import { initSync, verify } from "./timber_verify.js";
initSync({ module: bytes });
const answer = JSON.parse(verify(
  JSON.stringify({ "timber_d1.json": timberText, "boom_d1.json": boomText }),
  trustToml,
  "2026-12-10T14:00:00Z",
));
```

- `export`: the JSON text of an object that maps each document's file
  name to its text. The module reads them in file-name order, as the
  binary reads a folder, so a document that is not JSON is that store's
  unreadable answer, named by its file name.
- `trust`: the trusted root's text, as the file holds it.
- `at`: the moment of the check, in RFC 3339. The host key's half tells
  `valid-before` against it, and the page says it at the top of the
  history.

It gives the text that `timber verify --export --json` prints: the
pretty JSON of `answer_json` of the core's answer, and a newline. It
throws no error. An `export` that is not an object of strings is
unreadable naming `export`, an `at` that is not a moment is unreadable
naming `at`, and an `export` with no document is absent as a folder with
none is. A trusted root that does not read is unreadable as the binary
answers it, naming `trust` where the binary names its file. The core's
answer names each document by its file name in the export, never by a
path on the host, so the two builds name it alike; where the sibling's
binary names a path, this change makes it give the file name.

`src/module.rs` holds the function as plain Rust,
`verify(export: &str, trust: &str, at: &str) -> String`, so the
crate's native tests run it. `src/wasm.rs` holds only the wasm-bindgen
export, which installs the provider of decision 4 once and calls it.

The answer is the binary's byte for byte, the order of each object's
members too. The core builds the answer as a `serde_json::Value`, and
the binary's build takes serde_json's `preserve_order` through its
dependencies, so the binary prints each object's members in the order
written. timber-verify takes `preserve_order` itself, so the module
writes that order with none of them in its build. cargo unifies the feature into each
crate that depends on timber-verify, the core and the conformance
suite among them, so their tests hold the order that the binary prints.

The module reads no file. A trusted root whose `[sigstore]` names the
files of a Sigstore instance is unreadable in the module, naming
`[sigstore]` and saying that the module reads no file; with no
`[sigstore]`, the workflow identity's half verifies under Sigstore's
public-good instance, which sigstore-rust carries, as the binary does.

The module opens no network connection. sigstore-rust's own checks of
the present read `jiff::Timestamp::now()`, which reads the JavaScript
host's `Date.now()` through jiff's `js` feature, as the binary's read
the system's clock. timber's own check of a moment, `valid-before`,
reads `at` alone.

- Not taken: a fourth argument with the text of each file that the
  trusted root names. The page's root names none: the page verifies
  CI's signatures under the public-good instance. A later change that
  adds the control plane's own Sigstore root can add its text then.
- Not taken: JavaScript values through serde-wasm-bindgen. Boom's
  judge speaks JSON text, and the answer is JSON text already.
- Not taken: an answer written member by member, with no
  `serde_json::Value`, in the module's build alone, so that no crate
  but timber-verify takes `preserve_order`. The binary's order would
  then rest on its dependencies' features, and the core's tests would hold
  an order that the binary does not print.
- Not taken: the module reads the clock for `valid-before`. The page
  says the moment it checked at, and a test fixes the moment
  (`timbers-fakes-read-a-fixed-moment-and-the-suite-paces-its-waits`).

### 4. The module verifies with RustCrypto's primitives

`src/crypto.rs` is a `sigstore_crypto::CryptoProvider` of RustCrypto's
crates: SHA-256, SHA-384 and SHA-512 by `sha2`, ECDSA P-256 by `p256`,
P-384 by `p384`, and Ed25519 by `ed25519-dalek`. These are the schemes
of Sigstore's public-good instance and of timber's signers. Every other
scheme is `UnsupportedAlgorithm`, and each failure is the same
`sigstore_crypto::Error` variant that aws-lc's provider answers, so the
words of a refusal are the same in both builds. The module installs it
with `install_default_provider` before its first check.

The binary keeps aws-lc, which also signs. The crate takes
sigstore-crypto's `aws-lc-rs` feature for the machine alone
(`[target.'cfg(not(target_arch = "wasm32"))'.dependencies]`), and the
workspace declares sigstore-rust's crates with no default features, each
crate naming the features it takes, so the build for WebAssembly takes
no aws-lc. The provider is compiled for both targets, and its native
tests hold each verdict and each error to aws-lc's provider's.

- Not taken: RustCrypto's provider in the binary too. It would need
  key generation and signing for sigstore-sign, and the binary's
  signing is no part of this change.
- Not taken: `ring`. It needs a C compiler for WebAssembly, and the
  RustCrypto crates build with none.

### 5. One script builds the module, for size

`crates/timber-verify/build-wasm.sh <folder>` is Boom's `build-wasm.sh`
for this crate. It builds with the profile `wasm` of `Cargo.toml`
(`opt-level = "z"`, link-time optimisation in one codegen unit, debug
data stripped and symbols kept), runs `wasm-bindgen --target web`, and
runs `wasm-opt -Oz --strip-debug --strip-producers --strip-target-features`
over `timber_verify_bg.wasm`, so the module holds no custom section.

The wasm-bindgen crate is pinned with `=0.2.127`, Boom's release, so the
family's two modules take one wasm-bindgen. `devenv.nix` gives
`wasm-bindgen-cli_0_2_127`, and binaryen of the flake's nixpkgs, as
`flake.lock` locks it, asserted to its release (132 at this revision).
`rust-toolchain.toml` adds the target `wasm32-unknown-unknown`.
`check-toolchain.sh` fails where the toolchain lacks the target, where
`wasm-bindgen --version` is not the release `Cargo.lock` locks, or where
`wasm-opt --version` is not the asserted release.

### 6. bun holds the module to the example exports

`crates/timber-verify/tests/exports/<case>/` holds one example export:
`export/`, its documents; `trust.toml`; `at`, its moment; and
`answer.json`, the answer. The cases are those the spec names: an
export that holds, with a timber store and a boom store; a head that no
given key signed; an event changed after its head; an unproved head; a
document that does not read; a signer whose `valid-before` is before
`at`; a promotion of the workflow identity, the public-good bundle that
`crates/timber/tests/keyless/public_good_attestation.sigstore.json`
holds; and a trusted root whose `[sigstore]` names files.

The test program `verify` (`crates/timber-verify/tests/verify/main.rs`)
replays each case through `module::verify` and compares its text with
`answer.json`, and a test of the `timber` crate runs
`timber verify --export --json` over each case and compares its output
with the same file. Each case's moment is the one the `timber` crate's
unit tests read its clock at, so the binary's answer is the example's
too. With `TIMBER_VERIFY_EXPORTS=write` it writes the cases
again: it makes each key in memory, writes the documents, the root and
the answer, and keeps no private key (`no-credential-in-the-repository`).
The test `crates/timber-verify/module/exports.test.mjs` loads the module
that `test-wasm.sh` builds, replays each case through `verify`, and
compares its text with `answer.json`, naming the case and the first
line that differs. It also fails where the module holds a custom
section.

The bun test is the task `verify:module`, tagged `check-fast`, apart
from the inherited `test`. The inherited task's key may change only with
Cargo's files and the crates' sources and tests
(`a-test-tasks-key-changes-only-with-what-its-tests-read`), and the
module's test also runs wasm-bindgen, wasm-opt and bun. The project's
group `sources` holds `tests/exports` beside the crate's sources, as
`nix`'s holds the bindings files that `cli`'s tests read, so each
dependent's test key names the examples. `verify:module`'s key names
that group, its `module/` and scripts, the sources of each project it
depends on, Cargo's files, and the store path of each of the three
programs by the variables that `devenv.nix` sets:
`TIMBER_VERIFY_WASM_BINDGEN`, `TIMBER_VERIFY_WASM_OPT` and
`TIMBER_VERIFY_BUN`. The bun test lives outside `tests/`, so a change to
it leaves `verify:test` as it was. treefmt and Biome leave
`tests/exports` as written, which the tests compare byte for byte.

### 7. The flake gives the module as a package

`nix/packages/timber-verify-wasm.nix` is Boom's `boom-judge-wasm.nix`
for this crate: the flake's tree and `Cargo.lock`, the Rust that
`.prototools` pins with the target `wasm32-unknown-unknown`, the
wasm-bindgen CLI and binaryen of decision 5, and `build-wasm.sh` run
into `$out`. `flake.nix` gives it as `packages.<system>.timber-verify-wasm`
for each system it gives, with the git sources' hashes the default
package takes. `nix:typecheck` evaluates it, and `nix:test` holds its
wasm-bindgen CLI to `Cargo.lock`'s release and its binaryen to the
release `devenv.nix` asserts.

### 8. The moon project `verify`

`.moon/workspace.yml` lists `verify: 'crates/timber-verify'`. Its tasks:

- `typecheck`: `cargo check -p timber-verify --all-targets --all-features`,
  then `cargo check -p timber-verify --target wasm32-unknown-unknown`;
  `check-fast`, `check-static`.
- `lint`: clippy for both targets with `-D warnings`, then
  `check-dependencies.sh`; `check-fast`, `check-static`.
- `test`: inherited from `.moon/tasks/rust.yml`.
- `module`: decision 6; `check-fast`.
- `test-files`: inherited.

Its Rust and its JavaScript are laid out by `root:format`, and its
JavaScript linted by `root:lint-biome`, as every crate's and file's are.

The `the-gate` delta names every task that the tree tags
`check-static`: `verify`'s two among the format, lint and typecheck
tasks, and `cli:schema-generated`. That task builds and runs the
example that holds the drive profile's events to weir's generator, and
runs no test. It is flume's `events:schema-generated` in timber, as
`flumes-gate-checks-flume-events-generated-rust-with-events-schema-generated`
gives it, so the requirement says that the gate runs no test and no nix
or site build, and that this program is the one build in it.

## Risks / Trade-offs

- [The sibling's code may differ from its design] → Each move names
  what it moves by the sibling's own names, and the moved tests come
  with it. Where a name differs, the move takes what the sibling built,
  and task 5.7 brings the delta to what was built.
- [Two primitives' backends could answer one signature differently] →
  Each is a published implementation of one standard, the provider's
  native tests hold its verdicts and errors to aws-lc's, and every
  example is replayed in both builds.
- [sigstore-rust reads the JavaScript host's clock] → Only for its own
  checks of the present, as on the machine. The examples hold signatures
  whose entries lie in the past and whose log keys have no end, so their
  answers hold at any moment after they were written.
- [A sixth crate departs from an accepted decision] → The design names
  it and why, and task 5.1 proposes the new version. The person may
  answer otherwise in Boom, and the crate can fold back into the core
  once git leaves it.
- [The module's size] → It holds sigstore-rust and the RustCrypto
  crates. The recipe is Boom's, built for size, and the module is
  loaded once with the history.

## Migration Plan

Nothing migrates. `timber verify --export` answers as it did. The flake
gains a package, and no host installs it.

## Open Questions

None.
