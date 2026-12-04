# timber's unit tests touch nothing real

## Why

A unit test proves a tool's logic through the seams and their fakes. It
starts no process, no git and no network, and it reads no real clock;
where a wait matters, it runs on a paused clock. A test that starts a
process is in a test program named `end_to_end`
(`logic-is-tested-as-units-and-few-tests-run-the-binary`). A fake runs
its seam's suite, as the real profiles do, and has no tests of its own
(`a-fake-is-proved-by-its-seams-suite-alone`).

`timber-sorts-its-tests-into-tiers` left the library's own unit tests
that start git, a shell or a listener in `cli:test`. With `PATH` emptied,
160 of the unit and seam tests failed, since each started a program:
git, `sh`, moon, the profiles' CLIs played by shell scripts, the test
binary run again, and cargo, which insta asked for the workspace's root.
The registry store's tests spoke to a registry served on a loopback
port. The fakes, and the tests through them, read the host's clock, and
some tests slept. The fakes held 106 tests of their own.

## What Changes

- **A stand-in for each program.** The profiles' runner builds one call:
  the program, its arguments, its folder, the whole environment it starts
  with, and its stdin. In the library's unit tests, a stand-in that the
  test made answers the call in the process and keeps it; a program with
  no stand-in fails the test, naming it
  (`timbers-unit-tests-answer-each-program-with-a-stand-in`). The
  profiles' and the commands' tests play dash0, `gh`, attic, cachix,
  `nix-store`, clan, Nix, moon, npm and git's narrow reads of a checkout
  with stand-ins. The npm projection's pack runs npm through the runner,
  as every profile runs its programs.
- **libgit2 for every history a test makes.** The conformance fixture,
  the bindings', the ledgers', the signer's and the commands' tests make
  and read their repositories in the process.
- **No socket.** In the library's unit tests the registry client reaches
  only hosts served in the test's process, and the registry stub answers
  there. The serving process's asker is handed its connection and its
  clock, and its unit tests answer in the process on a paused clock.
- **One clock.** The library reads the system's clock in `crate::clock`
  alone, which its unit tests fix at one moment; the commands, the
  landing's copy, the ledgers, the host key, the layout and the registry
  read it. The registry's read back of a tag is paced by a pace that its
  tests pause.
- **One fixed moment for the fakes.** The fake landing, ledger and store
  read `timber_fakes::NOW`, the store's still set by a test. Each rig of
  the suite answers its profile's moment, and the store group lets each
  wait pass through its rig, counting only those waits
  (`timbers-fakes-read-a-fixed-moment-and-the-suite-paces-its-waits`).
  No test sleeps.
- **The fakes' tests go.** The fake shared history answers the suite's
  walk over a shared history in `conformance:test`, and the git command
  answers it in `end_to_end`.
- **What only a real program proves moves to `end_to_end`.** The clan
  push marker's scripts, which only a shell runs (`clan_push`); what git
  writes in a moon checkout
  (`build_moon::a_checkout_holds_the_revisions_tree_alone`); how the
  system answers a socket bound and not yet listening
  (`serve::a_socket_bound_and_not_yet_listening_is_none_answering_and_start_runs_once`);
  and the git command's walk over a shared history (`shared_history`).

## Capabilities

### Modified Capabilities

- `seam-fakes`: the fake landing, keeper and store read the fakes' fixed
  moment, never the host's clock.

No clause changes.

## Out of scope

- The tests' count and shape: `timbers-tests-prove-behaviours-not-sentences`.
- The seam program's key service signer test that no service at a
  loopback endpoint answers within ten seconds, as the
  `key-service-signer` spec states it, connects to a loopback port and
  bounds real time; a change of that requirement is its own.
