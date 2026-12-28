# Verify: timber-checks-every-signature-against-its-hosts-copy-of-the-ledger

At `021675135` the work holds the change, as read in the code, the tests
and the specs. The change is not archived: `openspec archive` refuses its
delta specs. The runs of the checks are owed.

## The checks

No check ran to an end. `sluice exec bolt/timber-keeps-each-accounts-ledger-of-keys`
was started once and ended while it still waited for room on the host, on
the word that tests of a bolt run on the Mac Studio. It gave no verdict.

Owed there, on the bolt's newest head: lint and type check of what the
branch changes, and the whole tests, `timber-core`'s among them for the
one change of code here, `crates/timber-core/src/moves.rs`.

## OpenSpec

- `openspec instructions apply --change … --json`: state `all_done`, 46 of
  46 tasks complete, none remaining.
- `openspec validate … --strict`: the change is valid. It adds that the
  archive would refuse seven of the deltas.
- `openspec archive … --yes`: exit 1, no file changed:

  > account-ledger-copy ADDED failed for header "### Requirement: The
  > serving process keeps a copy of each attached account's ledger" -
  > already exists
  >
  > Aborted. No files were changed.

## What stops the archive

The specs under `openspec/specs/` hold this change already, some of it in
a later form. A comparison of each delta requirement with its spec gives
65 the same word for word, 15 removed and gone, 11 that differ and none
missing.

Of the 11, nine are `ADDED` under a header that the spec holds with other
words, and the archive refuses them:

| spec | requirement |
|---|---|
| account-ledger-copy | The serving process keeps a copy of each attached account's ledger |
| act-standing | An act counts for good once its head is in the ledger before a revocation |
| domain-ledger | The local ledger's heads of a store are read |
| move-checks | A gate counts a person's move only once it counts for good |
| passkey-signer | The signer group passes over software keys |
| seam-contracts | The keys of the host's ledgers are a seam of their own |
| seam-contracts | holder answers who holds a key |
| seam-contracts | standing answers how an act stands |
| seam-fakes | The fake keys answer what a test sets |

Two are `MODIFIED`, and an archive would write their older words over the
spec's: `clause-coverage`, "Clause 143 is cited by the member's
scenarios", and `conformance-suite`, "The register after the workflow
identity". Each spec says "the coverage check runs" where the delta names
a command.

The archive passes, and changes no spec, once each of the 11 delta
requirements has the text that its spec holds today.

## Requirements and scenarios

`held-by-the-bolt.md` lists each requirement with a test that holds it.
Read against the tree:

- Its counts are right: 65, 11 and 15.
- Each test that it names as standing is in `crates/`. The six names not
  found there are the six that it lists as not standing.
- The 11 differ as it says. The rule of the code is the specs' later one:
  a head holds an act only where it is of the store's own tree
  (`timber_seams::keys::first_own`, `Domain::standing`,
  `profiles/keys/account.rs`), the seam holds `unheld`, `holder` and
  `standing`, and `holder` tells the principal's kind.
- The part that it says the bolt lacked is mended: where a move back stops
  since the landed head dropped a person, the refusal lists them by
  `key = "<principal id>@<root>"`, the form that `timber_verify::trust`
  reads.

## Noted

The scenario of `move-checks` "A move back to what a dropped person moved"
has a test of the line that the refusal gives,
`a_signer_to_list_again_is_written_in_the_form_the_policy_reads`, and none
that plays a dropped person's move through the core. The path to that line
is the one that `a_move_back_to_what_a_dropped_promoter_moved_is_refused_naming_it_and_its_line`
plays for a computer.
