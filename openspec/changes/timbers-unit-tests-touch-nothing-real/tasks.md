# Tasks

## 1. The kit

- [x] 1.1 Build each run of a program as one call in the profiles' runner, and answer it in the library's unit tests by a stand-in the test made, which keeps it; propose `timbers-unit-tests-answer-each-program-with-a-stand-in` to Boom. Check: `cargo test -p timber --lib profiles::run`.
- [x] 1.2 Name insta the workspace's root at build time, so a snapshot test runs no cargo. Check: the tables of wrong cases pass with `PATH` empty.
- [x] 1.3 Make a program with no stand-in fail the unit test that runs it, naming it. Check: `profiles::run::tests::a_program_with_no_stand_in_is_never_started`.

## 2. The profiles and the commands

- [x] 2.1 Play dash0, `gh`, attic, cachix and `nix-store`, and the clan push target's clan, Nix and git, with stand-ins; prove the marker's scripts in `end_to_end`'s `clan_push`. Check: the targets' tests pass with `PATH` empty; `cargo test -p timber --features tools --test end_to_end clan_push`.
- [x] 2.2 Make the bindings', the ledgers' and the signer's checkouts with libgit2, and answer the binding's and the profiles' git with a stand-in that reads the checkout. Check: their tests pass with `PATH` empty.
- [x] 2.3 Answer the registry store's requests in the process, with no socket, and pace its read back on a clock a test pauses; fix the layout's and the host key's clocks in their tests. Check: the store's and the host key's tests pass with `PATH` empty, and none binds a port.
- [x] 2.4 Play moon, npm and git for the moon build, the npm projection and the commands, make the commands' fixtures with libgit2, and hand the serving process's asker its connection and its clock; prove what git writes in a checkout and how the system answers a socket not yet listening in `end_to_end`. Check: the commands' and the build's tests pass with `PATH` empty.
- [x] 2.5 Read the system's moment through one function of the library, fixed in its unit tests. Check: `git grep SystemTime::now crates/timber/src` finds it there alone.

## 3. The fakes and the suite

- [x] 3.1 Remove the fakes' own tests; the fake shared history answers the suite's walk, and the git command answers it in `end_to_end`. Check: `cargo test -p timber-conformance`; `cargo test -p timber --features tools --test end_to_end shared_history`.
- [x] 3.2 Make the conformance fixture's histories with libgit2. Check: `conformance:test` passes with `PATH` empty.
- [x] 3.3 Give the fakes one fixed moment, each rig its profile's moment, and the store group's waits to its rig; remove the core's tests' sleeps; propose `timbers-fakes-read-a-fixed-moment-and-the-suite-paces-its-waits` to Boom. Check: `core:test` and `conformance:test` pass with `PATH` empty, and `git grep sleep crates/timber-core/tests crates/timber-conformance/tests` finds nothing.

## 4. The specs and the gate

- [ ] 4.1 Modify `seam-fakes` as the delta spec says. Check: `openspec validate timbers-unit-tests-touch-nothing-real --strict` and `moon run root:changes`.
- [ ] 4.2 Every unit and seam test passes with `PATH` empty. Check: each test program of `seams:test`, `fakes:test`, `core:test`, `conformance:test` and `cli:test`, run from its crate with `PATH=/nonexistent`.
- [ ] 4.3 The gate's tasks for the touched projects pass. Check: `moon run seams:test fakes:test core:test conformance:test cli:test cli:lint cli:typecheck conformance:lint core:lint fakes:lint`, and `cli:tools`.
