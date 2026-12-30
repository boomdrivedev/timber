# verify-module Specification

## Purpose
timber's check of a drive's export, built from the source that
`timber verify --export` runs as a WebAssembly module for a JavaScript
host, so that a page checks each link of a history with the open checker
itself (142).

## Requirements

### Requirement: The module answers as verify of an export does

The module SHALL export `verify(export, trust, at)` for a JavaScript
host. `export` is the JSON text of an object that maps each document's
file name to its text, `trust` the trusted root's text, and `at` the
moment of the check in RFC 3339. Where the trusted root reads and its
`[sigstore]` names no files, it SHALL give the text that
`timber verify --export --json` prints for the same documents, trusted
root and moment (142).

#### Scenario: An export that holds

- **WHEN** the module is given the documents of an export whose every check holds, its trusted root and a moment
- **THEN** it gives the text that `timber verify --export --json` prints for them, whose answer is ok and whose export holds

#### Scenario: A head of another key

- **WHEN** one head of the store `timber_d1` is signed by a key that the trusted root does not give
- **THEN** the module's answer names `timber_d1` and that head's size, as the binary's does

#### Scenario: Boom's store

- **WHEN** the export holds the document of a boom store
- **THEN** the module answers its chain and its heads, and says that its steps are not checked here, as the binary does

#### Scenario: A document of a later format

- **WHEN** the document `timber_d1.json` of an export names the format `boomdrive-export/2`
- **THEN** the module's answer names that file and that format and says that a newer timber is needed, as the binary's does

### Requirement: The answer names a document by its file name

The answer of the check of an export SHALL name each document by its
file name in the export, and never by a path on the host that read it,
so that the module and the binary name a document alike.

#### Scenario: A document that does not read

- **WHEN** the document `timber_d1.json` of an export is not JSON
- **THEN** the module and `timber verify --export --json` each answer that store unreadable, naming `timber_d1.json`

### Requirement: The module tells expiry at the moment its host gives

The module SHALL tell each host key signer's `valid-before` against
`at`, and SHALL read no file and open no network connection. An `at`
that is not an RFC 3339 moment SHALL be answered unreadable, naming
`at`, and no document SHALL be checked.

#### Scenario: A signer whose standing lapsed

- **WHEN** a promotion is signed by a host key whose listing's `valid-before` is before `at`
- **THEN** the module tells the step as made by that signer and expired

#### Scenario: The same signer before its end

- **WHEN** the same export is checked with an `at` before that `valid-before`
- **THEN** the module tells the step as made by that signer and not expired

#### Scenario: No moment

- **WHEN** `at` is `yesterday`
- **THEN** the module answers unreadable, naming `at`, and checks nothing

### Requirement: The module verifies under the Sigstore roots that the binary carries

Where the trusted root's `[sigstore]` names the files of a Sigstore
instance, the module SHALL answer unreadable, naming `[sigstore]` and
saying that it reads no file. A trusted root with no `[sigstore]` SHALL
verify a workflow identity's bundle under the Sigstore roots that the
binary carries, as the binary does: the public-good instance's, and
GitHub's own for a signature with no log entry
(`timbers-webassembly-verify-speaks-json-text-to-a-javascript-host@96fcb7253e9b`).

#### Scenario: A workflow identity's promotion

- **WHEN** a step's envelope is a bundle that a GitHub Actions job signed under Sigstore's public-good instance, and the trusted root gives that job's workflow as a signer and names no `[sigstore]`
- **THEN** the module tells the step as the binary does

#### Scenario: A Sigstore instance in files

- **WHEN** the trusted root's `[sigstore]` names `root` and `signing`
- **THEN** the module answers unreadable, naming `[sigstore]`, and checks nothing

### Requirement: An input of no form is an answer and never a throw

The module SHALL throw no error for any input. An `export` that is not
the JSON text of an object whose values are strings SHALL be answered
unreadable, naming `export`. An `export` with no document SHALL be
answered absent, as the binary answers a folder with none. A `trust`
that does not read SHALL be answered unreadable, naming `trust`.

#### Scenario: An array

- **WHEN** `export` is `[]`
- **THEN** the module answers unreadable, naming `export`

#### Scenario: No document

- **WHEN** `export` is `{}`
- **THEN** the module answers absent, and checks nothing

#### Scenario: A short head key

- **WHEN** the trusted root's `[heads]` gives a key of 31 bytes
- **THEN** the module answers unreadable, naming `trust` and the key

### Requirement: Both builds are held to the example exports

The crate SHALL keep example exports, each with its documents, its
trusted root, its moment and its answer. The crate's native tests and
bun's test of the module SHALL each replay every example, and SHALL
fail, naming the example and the first line that differs, where an
answer is not the example's.

#### Scenario: The examples in both builds

- **WHEN** `verify:test` and `verify:module` run
- **THEN** each replays every example export, and each answer is the example's text

#### Scenario: An answer that differs

- **WHEN** an example's `answer.json` is changed by one character
- **THEN** both tasks fail, naming that example and the line

### Requirement: The flake gives the module as a package

timber's flake SHALL give the package `timber-verify-wasm` for each
system it gives, holding `timber_verify_bg.wasm` and its bindings
`timber_verify.js`, built from the flake's tree by the script that
`verify:module` builds the module with. The module SHALL hold no custom
section.

#### Scenario: The package

- **WHEN** `nix build .#timber-verify-wasm` runs
- **THEN** its output holds `timber_verify_bg.wasm` and `timber_verify.js`

#### Scenario: No custom section

- **WHEN** `verify:module` reads the sections of the module it built
- **THEN** it finds no custom section

### Requirement: The crate of the check takes no git, SQLite, runtime, network or cloud SDK

The crate that holds the check of an export SHALL take, as a normal
dependency for the machine or for `wasm32-unknown-unknown`, no git
binding, SQLite binding, async runtime, network client or cloud SDK.
Its lint SHALL fail, naming the package and the target, where it finds
one.

#### Scenario: The tree as it is

- **WHEN** `verify:lint` runs
- **THEN** it finds none of these for either target, and finds `git2` and `tokio` taken by the `timber` crate

#### Scenario: A runtime brought in

- **WHEN** the crate takes `tokio` as a normal dependency
- **THEN** `verify:lint` fails, naming `tokio` and each target that takes it

### Requirement: The module checks a channel's moves

The module SHALL export `moves(records, sigstore, at)`. `records` is the
JSON text of the anchors and the records of the check of one channel's
moves (`followed-moves`), `sigstore` the text of the Sigstore trusted root
that the caller trusts, empty for the public-good instance, and `at` the
moment in RFC 3339. It SHALL give that check's answer as JSON text, in the
form of timber's other answers.

#### Scenario: A channel whose moves count

- **WHEN** the module is given a channel's records whose every move counts
- **THEN** its answer is ok and names each move counted

#### Scenario: The public-good instance

- **WHEN** `sigstore` is empty, and a policy record was signed under another Sigstore instance
- **THEN** the answer is refused naming that record's digest

### Requirement: An input of the moves' check that does not read is named

The module SHALL throw no error for any input of `moves`. An input that
does not read SHALL be answered unreadable, naming `records`, `sigstore`
or `at`, with the reason, and no move SHALL be checked.

#### Scenario: Records that are an array

- **WHEN** `records` is `[]`
- **THEN** the module answers unreadable, naming `records`

#### Scenario: A trusted root of no form

- **WHEN** `sigstore` is `{`
- **THEN** the module answers unreadable, naming `sigstore`

#### Scenario: No moment

- **WHEN** `at` is `yesterday`
- **THEN** the module answers unreadable, naming `at`

### Requirement: Both builds are held to the example channels

The crate SHALL keep example channels, each with its records, its trusted
root, its moment and its answer, and no private key. The crate's native
tests and bun's test of the module SHALL each replay every example, and
SHALL fail, naming the example and the first line that differs, where an
answer is not the example's.

#### Scenario: The examples in both builds

- **WHEN** `verify:test` and `verify:module` run
- **THEN** each replays every example channel, and each answer is the example's text

#### Scenario: An answer that differs

- **WHEN** an example channel's `answer.json` is changed by one character
- **THEN** both tasks fail, naming that example and the line
