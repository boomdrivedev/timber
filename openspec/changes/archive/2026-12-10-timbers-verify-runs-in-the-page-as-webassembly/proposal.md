# Proposal

## Why

The page checks each link and each signature of a history itself as the
history opens, with the open checker that checks a drive's export
(`the-page-checks-each-link-of-a-history-as-it-opens`). That checker is
timber's `verify` (`a-drives-export-is-verified-by-timbers-verify`), and
the page runs it built as WebAssembly, as it runs Boom's judge
(`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`). The
change `timbers-verify-checks-a-drives-store-chains-and-signed-heads`
gives `verify` its check of an export, in `timber-core`, and checks
each step's signature through the signer profiles of the `timber` crate.
Neither crate builds for `wasm32-unknown-unknown`: `timber-core` takes
git through `git2` and `git-cliff-core`, and the signer profiles take
AWS's SDK, tokio and sigstore-rust's aws-lc backend. So the page has no
build of the checker, and a second checker in the page's own language
would be a copy that drifts.

Source: `the-page-checks-each-link-of-a-history-as-it-opens@2629b3853068`.

## What Changes

- **The check of an export is a crate of its own, `timber-verify`.** It
  holds the export's form and its checks, from `timber-core`, and the
  verify half of each signer that a trusted root gives: the host key's,
  the key service's and the workflow identity's, from the `timber`
  crate. `timber-core` and the `timber` binary call it, so
  `timber verify --export` answers as it did. The crate takes no git,
  SQLite, async runtime, network client or cloud SDK, for the machine
  or for WebAssembly, and its lint fails where it finds one.
- **The crate builds as a WebAssembly module for a JavaScript host, as
  Boom's judge does.** The module takes an export's documents, the
  trusted root and the moment of the check as text, and gives the JSON
  text that `timber verify --export --json` prints for the same three.
  It reads no file and opens no network connection. It tells a signer's
  expiry at the moment its host gives, which the page says at the top
  of the history. A trusted root whose `[sigstore]` names files is
  unreadable in the module, which verifies under Sigstore's public-good
  instance alone.
- **The module verifies each signature by pure-Rust primitives.** The
  machine's build keeps sigstore-rust's aws-lc backend, which builds for
  no WebAssembly target. The module gives sigstore-rust the SHA-2,
  ECDSA P-256 and P-384, and Ed25519 of the RustCrypto crates.
- **One script builds the module, for its test and for the flake.** The
  module is built for size, as Boom's is, with the wasm-bindgen CLI and
  the binaryen that the shell pins. Timber's flake gives it as the
  package `timber-verify-wasm`, built by that script, for the cloud to
  build at the revision at which it pins timber.
- **bun holds the module to the binary's answers.** The crate keeps
  example exports, each with its trusted root, its moment and its
  answer. Its native tests and bun's test of the module replay each one
  and give that answer, so the two builds of one source answer alike.
- The decisions go to Boom as proposed claims, each naming Boom's
  claim that it follows.

Out of scope, each waiting on a later change:

- The page's use of the module: building it from timber's flake at the
  cloud's timber pin, gathering a history's documents from the stores
  that the page syncs, the top line and the amber row. These belong to
  boomdrive-cloud, and wait on this change's package.
- The checks that `timbers-verify-checks-a-drives-store-chains-and-signed-heads`
  leaves out (Boom's acts, passkey assertions, the control plane's
  transparency log): each enters the module with the change in `verify`
  that adds it, as the module runs the crate's one check.

This change builds on `timbers-verify-checks-a-drives-store-chains-and-signed-heads`,
in the same bolt, and applies once that change has landed on the bolt.

## Capabilities

### New Capabilities

- `verify-module`: timber's check of a drive's export as a WebAssembly
  module for a JavaScript host: what it takes, that it answers as
  `timber verify --export --json` does, that it reads no clock, file or
  network, how the flake gives it, and the crate's dependencies.

### Modified Capabilities

- `the-gate`: the static checks hold the new project `verify`'s
  typecheck and lint.

## Impact

- Code: a new crate, `crates/timber-verify`, and its moon project
  `verify`. The export's module moves there from `timber-core`, which
  calls it. The reader of the trusted root moves there from
  `crates/timber/src/commands/verify.rs`, with the policy file's reader
  of a `[signers.<id>]` table and the bindings file's reader of
  `[sigstore]`. The verify half of the host key, key service and
  workflow identity signer profiles moves there from
  `crates/timber/src/profiles/signer`, whose signing profiles call it.
  `answer_json`, the one JSON form of an answer, moves from
  `timber-core` to `timber-seams`.
- Decisions: the sixth crate departs from
  `the-scaffold-is-sluices-and-the-binary-names-its-revision`, and a new
  version of it is proposed with this change.
- Dependencies: `wasm-bindgen` and `js-sys` for the module alone, at
  the release that Boom's judge pins; getrandom's JavaScript backends for
  ssh-key's and sigstore-rust's randomness, which a check never draws on;
  `p384` and `ed25519-dalek` beside the `p256` and `sha2` timber takes.
- Toolchain: `rust-toolchain.toml` adds the target
  `wasm32-unknown-unknown`; `devenv.nix` adds the wasm-bindgen CLI and
  binaryen; `check-toolchain.sh` holds each to its pin; `Cargo.toml`
  adds the profile `wasm`.
- Flake: the package `timber-verify-wasm` for each system.
- Specs: the new `verify-module`, and `the-gate`.
- Site: `site/src/content/docs/how-it-works.mdx` says that the page
  runs the same check, built as the flake's `timber-verify-wasm`.
