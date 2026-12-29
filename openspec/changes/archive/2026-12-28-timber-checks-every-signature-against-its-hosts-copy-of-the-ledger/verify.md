# Verify: timber-checks-every-signature-against-its-hosts-copy-of-the-ledger

At `eb2694f5c` the work holds the change, as read in the code, the tests
and the specs. No test ran to an end here. The whole tests are owed on the
Mac Studio, on the bolt's newest head.

## The checks

- `sluice exec bolt/timber-keeps-each-accounts-ledger-of-keys` was started
  once and ended before its verdict, on the word that a bolt's tests run on
  the Mac Studio: "stopped: the run was ended; nothing recorded". It showed
  no failure up to there.
- `sluice exec main -- moon run core:lint root:changes root:specs` passes.
  `core:lint` is Clippy, the type check too, of the one crate whose code
  this branch changes past the bolt.

Owed on the Mac Studio: the bolt's whole tests, `timber-core`'s among them
for `crates/timber-core/src/moves.rs`, and the lint of the other crates.

## OpenSpec

- `openspec instructions apply --change … --json`: state `all_done`, 48 of
  48 tasks complete, none remaining. A task whose check is a test is done as
  written; its test did not run here.
- `openspec validate … --strict`: the change is valid.
- `root:changes`: "1 open, each valid under openspec validate --strict and
  archiving to specs that are".
- Each delta requirement compared with its spec in `openspec/specs/`: 76 the
  same word for word, 15 removed and gone, none that differs or is missing.
  So the archive changes no requirement.

## Requirements and scenarios

`held-by-the-bolt.md` names a test for each requirement but the two that
the task `conformance:coverage` holds. Each test that it names as standing
is in `crates/`. The code, read against the specs:

| specs | where the code holds them |
|---|---|
| act-standing, domain-ledger | `timber_core::standing::stands`, `Domain::standing`, `timber_seams::keys::first_own`: the first head of the store's own tree that reaches the act orders it against the key's registration and revocation, and no time is read |
| account-ledger-copy | `profiles/keys/account.rs` and `profiles/keys/mod.rs`: a head taken at the first ask, one read for a command, a refused head and an untaken one unreadable, a CI job told so |
| passkey-signer, policy-file | `profiles/signer/person_key`, `timber_verify::trust::signer`: a person is told by the principal who holds the key, and `passkey` is refused saying how a person is listed |
| counted-policy | `timber_core::counted`: a signed policy that counts for nothing is passed over, one by a revoked key is not held, and a gate asks the signed policy that brought the signer |
| promotion, move-checks, installation-apply | `promotion::recording`, `promotion::mirror`, `Moves::for_good`, `MovedBy::told`: a move is appended where its key stands, and a name or an installation moves only once it counts for good |
| consumer-layouts | `timber_core::render`: a person's promotion counts for good or while it waits, and an unread ledger stops the sync |
| command-line | `commands/signed_file.rs`, `commands/promote.rs`, `commands/policy.rs`: one signature, its key taken from it, another `keyid` and a Sigstore bundle refused, and `signs` in each ask |
| drive-store, seam-contracts, seam-fakes, host-bindings | `live.rs` `place`, `timber_seams::keys`, the fakes, and `bindings/mod.rs`, which binds the person's key last |

channel-status, clause-coverage and conformance-suite were read by their
specs and their tests' names, not line by line.

## Noted

The scenario of `move-checks` "A move back to what a dropped person moved"
has a test of the line that the refusal gives,
`a_signer_to_list_again_is_written_in_the_form_the_policy_reads`, and none
that plays a dropped person's move through the core. This
branch's fix of that line (task 6.9) wrote the scenario into the spec, and no
delta of the change holds it. The path to that line is the one
that `a_move_back_to_what_a_dropped_promoter_moved_is_refused_naming_it_and_its_line`
plays for a computer.
