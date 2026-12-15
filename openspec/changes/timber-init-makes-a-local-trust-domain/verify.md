# Verify

The verify stage of `timber-init-makes-a-local-trust-domain`, on
`change/timber-init-makes-a-local-trust-domain` at `ca1020ea`, cut from
`bolt/timber-keeps-each-accounts-ledger-of-keys` at `e932f667`.

Verdict: the checks fail and the work falls short. The change is not
archived, and goes back to its apply stage.

## The checks

`sluice exec bolt/timber-keeps-each-accounts-ledger-of-keys`, run once
with no command, exited 1. It ran the 21 checks that the worktree's own
changes affect since `e932f66` on the bolt. 20 passed, among them
`cli:ledger-generated`, `cli:schema-generated`, and `lint` and
`typecheck` of every crate. One failed:

```
failed: nix:typecheck
nix: Each git crate's hash is its tree's: weir-attach-0.0.0: Cargo.lock names d752920886d19b7952a84a8387d65e6eba489d3c, and nix/git-crates.nix's hash is of 7660469906bc7b549767a5588cadc6bc7f32cb34: the hash moves with the revision, in one commit
nix: Each git crate's hash is its tree's: weir-bounded-0.0.0: Cargo.lock names d752920886d19b7952a84a8387d65e6eba489d3c, and nix/git-crates.nix's hash is of 7660469906bc7b549767a5588cadc6bc7f32cb34: the hash moves with the revision, in one commit
nix: Each git crate's hash is its tree's: weir-branch-0.0.0: Cargo.lock names it at d752920886d19b7952a84a8387d65e6eba489d3c, and nix/git-crates.nix holds no hash for it
nix: Each git crate's hash is its tree's: weir-instance-0.0.0: Cargo.lock names d752920886d19b7952a84a8387d65e6eba489d3c, and nix/git-crates.nix's hash is of 7660469906bc7b549767a5588cadc6bc7f32cb34: the hash moves with the revision, in one commit
nix: Each git crate's hash is its tree's: weir-resident-0.0.0: Cargo.lock names d752920886d19b7952a84a8387d65e6eba489d3c, and nix/git-crates.nix's hash is of 7660469906bc7b549767a5588cadc6bc7f32cb34: the hash moves with the revision, in one commit
nix: Each git crate's hash is its tree's: weir-schema-0.0.0: Cargo.lock names d752920886d19b7952a84a8387d65e6eba489d3c, and nix/git-crates.nix's hash is of 7660469906bc7b549767a5588cadc6bc7f32cb34: the hash moves with the revision, in one commit
nix: Each git crate's hash is its tree's: weir-sign-0.0.0: Cargo.lock names it at d752920886d19b7952a84a8387d65e6eba489d3c, and nix/git-crates.nix holds no hash for it
Tasks: 20 completed, 1 failed
recorded 21 results under their keys for ca1020e
```

Task 1.1 moved weir's crates to `d7529208` in `Cargo.toml` and
`Cargo.lock`, and no commit of the change touches `nix/`: so
`nix/git-crates.nix` still holds the hashes of weir's tree at
`76604699` for five crates, and none for `weir-branch` or `weir-sign`.
The hash moves with the revision, in one commit.

## OpenSpec

- `openspec instructions apply --change timber-init-makes-a-local-trust-domain --json`
  gives the state `all_done`: each of the 18 tasks, 1.1 to 8.1, is
  ticked.
- `openspec validate timber-init-makes-a-local-trust-domain --strict`
  gives "Change 'timber-init-makes-a-local-trust-domain' is valid".
- Task 8.1 holds: `boom show` gives
  `timber-init-takes-the-owners-key-files-asks-for-the-second-and-prints-the-pin@41cf3f35d364`
  and `a-policy-root-names-a-trusted-roots-file-or-pins-a-trust-domain@a61dca3cc286`
  as proposed, each from `design.md` at `9f19d1e8`, and `design.md`
  names each in its decision.

## The specs against the tree

Each requirement of the eight delta specs is in the code. Of their 66
scenarios, 53 are met by the code and a test of every clause of their
outcome. 12 are met by the code alone: no test checks one or more
clauses of their outcome. In one, the scenario's words and the
document that the code prints differ. Tasks 3.3, 5.1, 6.1, 6.2 and 7.1
each ask a test of each scenario that they name.

| spec | scenarios | met with a test of each clause | a clause untested | words differ |
|---|---|---|---|---|
| `trust-domain` | 26 | 21 | 5 | 0 |
| `domain-ledger` | 8 | 3 | 5 | 0 |
| `seam-contracts` | 7 | 7 | 0 | 0 |
| `seam-fakes` | 6 | 4 | 2 | 0 |
| `conformance-suite` | 3 | 3 | 0 | 0 |
| `policy-file` | 9 | 9 | 0 | 0 |
| `command-line` | 4 | 3 | 0 | 1 |
| `the-gate` | 3 | 3, by the configuration | 0 | 0 |

Besides the scenarios, one requirement's own words and the code differ:
the last item under `trust-domain` below.

### The clauses no test checks

`trust-domain`:

- **The pin printed.** "the checkout it runs in is unchanged": no test
  runs an `init` that makes a domain in a checkout.
  `crates/timber/tests/end_to_end/init.rs:82` looks for `.git` and
  `.config` after a refused run alone.
- **No terminal.** "it asks nothing": nothing tests the terminal check
  at `crates/timber/src/commands/init.rs:170-174`. The core's test
  scripts an ask that answers nothing, which shows the warning alone.
- **A second key with no signature of its own.** "`timber init` answers
  one owner key and warns": `crates/timber-core/tests/core/domain.rs:141-146`
  asks `read` alone, and no test runs `init` over such a ledger.
- **A first entry signed over other fields.** "`timber init` answers
  unreadable naming entry 1 and its signature, exits 3":
  `tests/core/domain.rs:240-258` asks `read`, not `init`. The exit-3 test,
  `commands/init.rs:362-368`, is of an unmapped first entry, and checks
  neither the signature named nor the ledger unchanged.
- **The entries of a new domain.** "no byte of either key's file but its
  public half": `tests/core/domain.rs:703-729` looks for the words
  `PRIVATE KEY` in the fake's events. It reads no entry back from
  `ledger_local`, and holds no key file whose private half it could
  compare. The code meets it: weir-sign reads `<file>.pub` alone.
- **timber init asks for the second key on a terminal**, the
  requirement's own words: "Where the owner holds one standing key,
  `--second-key` is not given and standard input is a terminal, `timber
  init` SHALL ask". On a domain that exists, with no `--key`,
  `crates/timber-core/src/domain.rs:592-594` answers before it asks,
  and `tests/core/domain.rs:404-407` holds that it does not ask. With
  no `--key`, no standing key could sign the second, so the code is
  sound and the requirement's words are not: either the requirement
  adds "and `--key` names a standing owner key", or the code asks and
  refuses naming `--key`.

`domain-ledger`:

- **The pin moved and the Rust not.** "the task fails naming the
  generated file that differs": no test feeds
  `crates/timber/examples/ledger-generated/check.rs` a folder that
  differs. `profiles/domain/tests.rs:254` holds only that the committed
  folder has no difference. The drive store's check has such a test,
  `crates/timber/src/profiles/ledger/drive/mod.rs:70-91`.
- **No pinned set.** "the task fails naming `TIMBER_PUBLISHED_SCHEMAS`":
  no test runs the check with the variable unset.
- **The ledger opened again.** "`timber init --key <file>` makes a domain
  with `TIMBER_DRIVE=d1`, and `timber init` runs again … the second run
  reads the first entry, and no store `ledger_d1` is made":
  `profiles/domain/tests.rs:113` opens `LocalLedger` again with no
  `init` and no `TIMBER_DRIVE`; `tests/end_to_end/init.rs:62` sets
  `TIMBER_DRIVE=d1` for a refused run that writes nothing. No test makes
  a domain through `init` and runs `init` again.
- **The ledger held past the wait.** "`timber init` answers unreadable
  naming `ledger_local`, exits 3, and writes nothing":
  `profiles/domain/tests.rs:131` holds `LocalLedger` with a wait of
  100 ms. No test runs `init` against a held ledger, or holds the wait
  to 30 seconds (`profiles/domain/local.rs:25`).
- **An event its check refuses.** "refused naming the event and the
  reason": `profiles/domain/tests.rs:191-194` matches
  `CommitError::Unfit { at, event, .. }` and leaves its reason out, and
  `tests.rs:225` looks for `v2.LocalDomainMade` alone.

`seam-fakes`:

- **Two entries appended**, "and each call is recorded", and **The
  ledger made to fail**, "and the call is recorded": no test reads
  `FakeDomainLedger::calls()`. `DomainOp` is used outside the fake only
  in the rig's list of faults, `crates/timber-conformance/src/fakes.rs:904`.

`command-line`, where the words differ:

- **No domain pinned.** "the document's `domains` is an empty list":
  the document carries `domains` as `{"answer":"ok","value":[]}`, by
  `crates/timber-core/src/in_force.rs:52-55`, and
  `tests/end_to_end/policy_file.rs:650` holds that form. It is the form
  of `cache` and `channels` beside it, and the requirement's "value for
  value with the core's answer". The scenario's words and the document
  differ: one of them is to change.

## A test that fails on a second's turn

`the_printed_json_is_the_cores_answer_value_for_value`,
`crates/timber/src/commands/init.rs:318`, makes a domain through the
command at `utc(now())` (`init.rs:99`), and another through the core at
a second `utc(now())` (`init.rs:330`). `utc` counts whole seconds, and
the first entry signs its `at` (`domain_made`,
`crates/timber-core/src/domain.rs:60`): where the two runs fall on
either side of a second, the digests differ and the test fails. Both
runs need one `at`.

## Outside the specs

The console example of `crates/timber/src/commands/init.rs:15-27` and
design 7 show the touch for the first entry before the ask for the
second key. The core asks first (`crates/timber-core/src/domain.rs:527-537`)
and signs after (`:539-542`), as design 6 orders it, so a terminal
shows the ask before the touch. The example and design 7 are to show
the order the code has.

## What the apply stage does

1. Move `nix/git-crates.nix` to weir's tree at `d7529208`, with a hash
   for `weir-branch` and `weir-sign`, so `nix:typecheck` passes.
2. Give the two runs of `init.rs:318` one `at`.
3. Add a test of each clause listed under "The clauses no test checks",
   and settle the two whose words and code differ: the ask with no
   `--key` on a domain that exists, and the form of `domains` in
   `timber policy --json`. A change to a requirement's words goes into
   this change's delta spec.
4. Make the console example and design 7 show the ask before the touch.
