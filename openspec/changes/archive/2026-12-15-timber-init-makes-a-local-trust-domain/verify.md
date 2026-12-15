# Verify

The verify stage of `timber-init-makes-a-local-trust-domain`, on
`change/timber-init-makes-a-local-trust-domain` at `54aa7ad4`, cut from
`bolt/timber-keeps-each-accounts-ledger-of-keys` at `e932f667`.

Verdict: the checks pass and the work holds. The change is archived.

## The checks

`sluice exec bolt/timber-keeps-each-accounts-ledger-of-keys`, run once
with no command, exited 0. It ran the 21 checks that the worktree's own
changes affect since `e932f66` on the bolt, 10 of them replayed, and
recorded 11 results for `54aa7ad`:

```
cli:ledger-generated   cli:lint            cli:schema-generated   cli:typecheck
conformance:lint       conformance:typecheck
core:lint              core:typecheck
fakes:lint             fakes:typecheck
nix:lint               nix:typecheck
root:format            root:lint-actionlint   root:lint-biome
root:lint-cargo-deny   root:lint-shellcheck
seams:lint             seams:typecheck
verify:lint            verify:typecheck
passed: 21 tasks (10 replayed)
```

`nix:typecheck` passes: `nix/git-crates.nix` holds weir's tree at
`d7529208`, the revision `Cargo.lock` names, for `weir-attach`,
`weir-bounded`, `weir-branch`, `weir-instance`, `weir-resident`,
`weir-schema` and `weir-sign`. `cli:ledger-generated` holds
`crates/timber/src/profiles/domain/events` to what weir writes from the
pinned published `ledger` schema.

The gate runs no test, and this stage ran none: its brief is the one
`sluice exec` above. Each test named below is read against its
scenario, not run.

## OpenSpec

- `openspec instructions apply --change timber-init-makes-a-local-trust-domain --json`
  gives the state `all_done`, 31 of 31 tasks, 1.1 to 8.1.
- `openspec validate timber-init-makes-a-local-trust-domain --strict`
  gives "Change 'timber-init-makes-a-local-trust-domain' is valid".
- Tasks 6.4 and 8.1 hold in Boom: `boom show` gives
  `timber-init-takes-the-owners-key-files-asks-for-the-second-and-prints-the-pin@4759ae5511ee`
  as proposed, amending `41cf3f35d364`, from `design.md` at `62358160`,
  which says that timber asks for the second key only where `--key`
  names the key that signs it; and
  `a-policy-root-names-a-trusted-roots-file-or-pins-a-trust-domain@a61dca3cc286`
  as proposed. `design.md` names each in its decision.

## The specs against the tree

The eight delta specs hold 41 requirements and 67 scenarios. Each
requirement is in the code, and each scenario is met by the code and a
test of each clause of its outcome; `the-gate`'s three by the
configuration of the tasks tagged `check-static`.

| spec | requirements | scenarios |
|---|---|---|
| `trust-domain` | 16 | 27 |
| `domain-ledger` | 7 | 8 |
| `seam-contracts` | 5 | 7 |
| `seam-fakes` | 4 | 6 |
| `conformance-suite` | 1 | 3 |
| `policy-file` | 4 | 9 |
| `command-line` | 3 | 4 |
| `the-gate` | 1 | 3 |

The scenarios whose clauses need a test of their own each have one:

`trust-domain`:

- **The pin printed**, the checkout unchanged:
  `init_makes_a_domain_in_a_checkout_prints_its_pin_and_leaves_the_checkout_as_it_was`,
  `crates/timber/tests/end_to_end/init.rs`, makes a domain through a
  stand-in `ssh-keygen` in a git checkout, finds the `[roots.local]`
  table with the leaf of `ledger_local`'s first entry, and holds every
  file of the checkout and `git status --ignored` as they were.
- **The ask answered** and **No terminal**: `asked(terminal, input,
  error, home)` in `crates/timber/src/commands/init.rs` is the
  terminal's ask. `with_no_terminal_init_asks_nothing_and_warns` holds
  that it writes nothing to standard error, reads no byte and warns;
  `on_a_terminal_init_asks_on_standard_error_and_registers_the_answer`
  that it asks on standard error and registers the key the answer names.
- **No key to sign the second**: the requirement timber init asks for
  the second key on a terminal asks only where `--key` names the
  owner's one standing key or the key whose first entry the run writes.
  `no_ask_is_made_with_no_key_to_sign_the_second`,
  `crates/timber-core/tests/core/domain.rs`, holds that `init` with no
  `--key` over a domain of one owner key asks nothing, writes nothing
  and warns.
- **A second key with no signature of its own**:
  `init_over_a_second_key_with_no_signature_of_its_own_answers_one_owner_key_and_warns`
  runs `init` with no `--key` and with `--key` naming the standing key:
  one owner key, entry 2 uncounted, the warning, nothing written.
- **A first entry signed over other fields**:
  `a_first_entry_signed_over_other_fields_is_unreadable_naming_entry_1_and_its_signature`,
  as text and as JSON, exits 3 naming entry 1 and its signature, asks no
  key to sign, and leaves the ledger as it held.
- **The entries of a new domain**:
  `the_entries_init_writes_into_ledger_local_hold_no_byte_of_a_keys_file_but_its_public_half`
  runs the command over `ledger_local` in the resident kit's state
  folder with key files that hold a private half, reads both entries
  back with their public halves and signatures, finds each public half
  in the store's files, and no byte of either private half in any file
  or entry.

`domain-ledger`:

- **The pin moved and the Rust not**:
  `the_check_names_the_generated_file_that_a_moved_pin_differs_from`
  adds an event to a copy of the pinned `stores/ledger/` and holds that
  the check names `mod.rs` and `v2.rs` alone.
- **No pinned set**: `the_check_with_no_pinned_set_names_timber_published_schemas`
  holds `schema_in` with no value and an empty one to an error naming
  `TIMBER_PUBLISHED_SCHEMAS`; `examples/ledger-generated.rs` prints that
  error and fails.
- **The ledger opened again**:
  `init_run_again_reads_the_first_entry_of_ledger_local_and_makes_no_store_of_timber_drive`
  makes a domain with `TIMBER_DRIVE=d1`, runs `timber init` again, which
  answers the same digest and writes nothing, and finds `ledger_local`
  the state folder's one store.
- **The ledger held past the wait**:
  `init_against_a_ledger_held_past_the_wait_is_unreadable_naming_ledger_local`
  holds `WAIT` to 30 seconds, holds `ledger_local` while the binary
  runs, and holds the run to exit 3 naming `ledger_local` after the wait,
  with no entry written.
- **An event its check refuses**: the commit's refusal is
  `CommitError::Unfit` with a schema reason, `/key fails \`pattern\``,
  and the append's refusal names the event and that reason.

`seam-fakes`:

- **Two entries appended** and **The ledger made to fail**: the module
  `domain_ledger` of `crates/timber-conformance/tests/suite/fakes.rs`
  reads `FakeDomainLedger::calls()`: two appends and two reads, each
  with what it was given and what it answered, and a read scripted
  unreadable, recorded with the test's words.

`command-line`:

- **No domain pinned**: the scenario's `domains` answers `ok` with an
  empty list as its value, in the form of `cache` and `channels`, as
  `policy_through_the_binary_answers_no_domain_where_its_file_pins_none`
  holds.

`the_printed_json_is_the_cores_answer_value_for_value`,
`crates/timber/src/commands/init.rs`, signs the core's run at
`utc(MOMENT)` and holds it equal to the command's `utc(now())`, which
the library's clock reads as `MOMENT` in a unit test, so both runs sign
one `at`.

## Outside the specs

The console example of `crates/timber/src/commands/init.rs` and
design 7 show the ask for the second key before the touch for the first
entry, the order of the core's `init`. The examples of
`site/src/content/docs/guides/integrations/signers.mdx` and
`site/src/components/landing/NoCloud.astro` name `--second-key`, so
they show no ask.
