# starts-module Specification

## Purpose
timber's rule of when an installation's apply starts as a WebAssembly module for a
JavaScript host, so that the cloud and the page judge by timber's one rule and by
no second one of their own
(`timbers-rule-of-when-is-one-crate-that-the-binary-the-cloud-and-the-page-run@b630e1926f0a`):
its one call, its cases as files, its build and its archive. What the rule
answers is in the spec `apply-starts`.

## Requirements

### Requirement: The module judges by JSON text

The module SHALL export `judge(given)`. `given` is the JSON text of `subject`, the
installation, its channel and the branch whose policy governs it; `events`, the
store's in its order; `taken`, when the store took each run's begin; and `now`. It
SHALL answer JSON text: a start or nothing with why, the newest start that counts,
and which events count, as the crate answers them. The policy is the `v1.Declared`
among the events.

#### Scenario: A start

- **WHEN** the module is given staging on `beta`, a policy that declares it, `beta`'s move to A, and 10:00 as `now`
- **THEN** its `start` gives A, try 1, a wait that ends at 10:15, and null for `replaces` and `asked`, and its `nothing` is null

#### Scenario: Nothing, with why

- **WHEN** B's run ended unreadable, and `now` is before the end of its wait
- **THEN** `start` is null, `nothing` gives `waits` and the wait's end, and `newest` gives B's start with its end

### Requirement: The module takes everything from its caller

The module SHALL read no clock, no file and no network: the time, the branch, the
policy and each event come in `given`. It SHALL import nothing from its host but
wasm-bindgen's own table.

#### Scenario: The imports

- **WHEN** `starts:module` reads the imports of the module that it built
- **THEN** it finds `__wbindgen_init_externref_table` alone

### Requirement: The module stops just before an event that it cannot read

At an event that it does not know, or that lacks a field of its form, the module
SHALL stop. It SHALL name the event and its place in `stopped`, answer no start
and no reason, and give `newest` and `counts` of the events before it. It SHALL
leave out an unknown event that its caller marks `skippable`, and name it in
`left_out`
(`each-event-is-critical-unless-its-schema-marks-it-skippable@1784b1d74f9f`).

#### Scenario: An unknown event

- **WHEN** an event `v2.ApplyHeld` with no mark, or marked not skippable, stands after a move of the channel
- **THEN** `stopped` names it and its place, and `start` and `nothing` are null, whatever follows it

#### Scenario: An unknown event marked skippable

- **WHEN** the same event is marked skippable
- **THEN** `left_out` names it, and the module answers as without it

#### Scenario: A known event that lacks a field

- **WHEN** a `v1.Promoted` lacks its component, marked skippable or not
- **THEN** `stopped` names it

### Requirement: A text that does not read is an answer

The module SHALL throw no error for any text. Where `given` is not JSON of its
form, lacks a field, holds one that the form does not have, or gives a time that is
no RFC 3339 moment, it SHALL answer `unreadable` with words that name what does not
read.

#### Scenario: No moment

- **WHEN** `now`, or a run's time in `taken`, is `yesterday`
- **THEN** the module answers `unreadable`, naming `now`, or `taken` and the run

#### Scenario: A field that the form does not have

- **WHEN** `given` holds `clock`
- **THEN** the module answers `unreadable`, naming `clock`

### Requirement: Each case stands as a file that both builds are held to

`crates/timber-starts/tests/cases` SHALL hold a file for each case of the crate's
table and no other, with all that each ask of the case gives and its whole answer.
`starts:test` SHALL hold the machine's build to every file, and `starts:module` the
WebAssembly module, in bun. Each SHALL fail naming the case that differs. The files
SHALL hold each kind of answer.

#### Scenario: An answer that changed

- **WHEN** a change of the rule makes it answer a case otherwise
- **THEN** both tasks fail, naming the case, until the program `write_cases` writes its file again

#### Scenario: A file of no case

- **WHEN** the folder holds a file that no case of the table names, or lacks one
- **THEN** `starts:test` fails, naming the files and the cases

### Requirement: One recipe builds each module of timber

`crates/timber-verify/build-wasm.sh <crate> <folder>` SHALL build the modules of
`timber-verify` and `timber-starts` for size, with no custom section, and say the
module's size. It SHALL fail before it builds where wasm-bindgen is not the release
that `Cargo.lock` locks, or wasm-opt not that of `wasm-opt/bun.lock`. Where the host
has no wasm-opt, it SHALL install that lockfile
(`a-tools-webassembly-module-has-one-recipe-built-for-size@194fc902d1e9`).

#### Scenario: No custom section

- **WHEN** `starts:module` reads the sections of the module that it built
- **THEN** it finds no custom section

#### Scenario: A tool at another release

- **WHEN** `verify:module` runs the recipe over a wasm-bindgen, and over a wasm-opt, of another release than its pin
- **THEN** it exits 1 naming the tool and both releases, and no build ran

### Requirement: A version of timber carries the module's archive

`starts:dist-wasm` SHALL build the module once, hold it to every case file, and
pack the files that passed alone into `timber-starts-wasm.tar.gz`: the module, its
bindings and the types of each. Where the build or a case fails, or a file is
missing, it SHALL leave no archive, an earlier one neither. The archive is an output
of timber's component, built on the pool.

#### Scenario: The files of the archive

- **WHEN** the module's test passes
- **THEN** the archive holds `timber_starts_bg.wasm`, `timber_starts_bg.wasm.d.ts`, `timber_starts.js` and `timber_starts.d.ts`, and nothing else

#### Scenario: A case that fails

- **WHEN** the module's test fails in a tree that holds an earlier archive
- **THEN** `dist-wasm.sh` fails, and the tree holds no archive
