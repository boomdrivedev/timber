# Verify: timbers-verify-checks-a-drives-store-chains-and-signed-heads

Verified on `change/timbers-verify-checks-a-drives-store-chains-and-signed-heads`
at `0206d9d0`, cut from `bolt/timbers-verify-checks-a-drive-anywhere`.

**Verdict: the whole checks pass and the code meets each requirement
and scenario of the deltas. The site's example of the trusted root does
not read, so the change goes back to its apply stage and is not
archived.** `timber verify` refuses the trusted root that
`how-it-works.mdx` prints, with exit 3, because of its empty
`[sigstore]` table (see "What fails").

## The whole checks

Each layer ran once, as the repository's CLAUDE.md names them, each
through `devenv shell -- moon run ':#<layer>'`, on the branch as it
stood with a clean tree.

| layer | exit | outcome |
|---|---|---|
| `check-static` | 0 | passes: 17 tasks (1 cached), the format, lints and typechecks of every project |
| `check-fast` | 0 | passes: 46 tasks (6 cached). `root:changes`, `root:specs` (55 passed), `root:format`, `root:release`, `root:targets`, `root:toolchain`, `site:build` and `site:test` ran and passed. Tests, none failed: `seams:test` 122, `fakes:test` 8, `core:test` 65 and 605, `conformance:test` 37 and 38, `cli:test` 968 and 54 |
| `check-tools` | 0 | passes: `cli:tools`, 185 passed, none failed |

`core:test` has 41 `export::tests` among its 65 unit tests, and
`cli:test` has the five `trust_` tests and the five `verify_export_`
tests among its 968.

## OpenSpec

- `openspec instructions apply --change timbers-verify-checks-a-drives-store-chains-and-signed-heads --json`
  answers `state: all_done`, with all 15 tasks ticked (1.1 to 6.1).
- `openspec validate timbers-verify-checks-a-drives-store-chains-and-signed-heads --strict`
  answers "Change 'timbers-verify-checks-a-drives-store-chains-and-signed-heads'
  is valid" and exits 0.
- `openspec/specs/command-line/spec.md` holds neither requirement that
  the delta adds, and `openspec/specs/export-verification` does not
  exist yet, so the archive would add both without a clash.
- Tasks 5.1 to 5.3's decisions are proposed in Boom (`boom show`), none
  accepted. Accepting them is the person's act:
  - `a-drives-export-is-a-folder-of-one-json-document-for-each-store`
    f3aba4325f6b
  - `an-exports-trusted-root-names-each-stages-head-key-and-the-signers`
    a364bb561b73
  - `timbers-verify-checks-its-own-steps-and-tells-another-tools-as-not-checked`
    3d2bad7947aa

## What fails

`site/src/content/docs/how-it-works.mdx`, under "Verifying a drive's
export", prints design 6's trusted root, as task 4.3 asks. That example
ends with an empty `[sigstore]` table that holds only a comment:

```toml
[sigstore]
# as the bindings file's [sigstore], or left out for Sigstore's public-good instance
```

`trust` reads any `[sigstore]` table with `read_sigstore`, which needs
both `root` and `signing`. So the example, as printed, is unreadable.
Run against an empty folder, with the built `target/debug/timber`, the
page's example gives:

```text
… could not read …/site.toml, [sigstore] root
[sigstore] root is not a string
exit=3
```

The same file without the `[sigstore]` table reads, and goes on to
answer that the folder holds no document (exit 4). A customer who
copies the page's trusted root and leaves `[sigstore]` empty, as its
comment seems to allow, gets exit 3. The page's job is to tell how to
verify an export, so its example must read. Design 6 holds the same
example, and the site copied it from there.

The fix is the apply stage's: an example that reads. One way is to
leave the `[sigstore]` table out of the example and keep the words
under it, which say that it takes the bindings file's form and that
leaving it out gives Sigstore's public-good instance. Another is to give
the table its `root` and `signing`. Design 6's example changes with it,
so the site and the design agree. Then `site:build` must still pass.

## The specs against the work

### export-verification

| requirement | scenario | where the work holds it |
|---|---|---|
| An export holds one document for each store | Two stores | `verify_export` answers one part for each document, sorted by file name. `check_export` reads each `.json` file of the folder and nothing else. `answer_two_stores_in_file_order` |
| | A folder with no document | `check_export` answers absent, naming the folder, where `read_dir` finds no folder or no `.json` file. `verify_export_empty_folder_exits_4` |
| | A document that does not read | `Document::read` fails with serde's words. Its part is unreadable, naming its file, and the rest are answered. `answer_unreadable_document_leaves_the_rest`, `verify_export_unreadable_document_exits_3_naming_it` |
| A document's members are named | A whole log | `before`, `consistency` and `included` are `#[serde(default)]`. `document_with_only_a_whole_log` |
| | A member of no form | `Document` is `deny_unknown_fields`, and serde's words name the member. `document_with_a_member_of_no_form` |
| An event is held in the form of its store's log | A field more | `Event` is not `deny_unknown_fields`, and `leaf` reads only its six fields. `leaf_drops_a_field_more` |
| Each store's chain holds without a gap | Five events in order | `chain_of`. `chain_of_five_events_holds` |
| | A missing event | "event 4 follows event 2", `at` 4. `chain_with_a_missing_event_fails_at_it` |
| | A wrong parent | "event 3 names 1 as its parent, not 2". `chain_with_a_wrong_parent_fails_at_it` |
| An event's leaf is the family's one form | The claim's example, No arguments, Arguments in another order | `leaf` hashes the RFC 8785 JSON of the six members with `tlog_tiles::record_hash`, `args` the hex SHA-256 of their RFC 8785 JSON. `leaf_of_the_claims_example`, `leaf_of_no_arguments`, `leaf_of_arguments_in_another_order`. The tree is RFC 9162's: `chain_root_at_each_size_is_rfc_9162s` |
| A head is a checkpoint of its own store | Another store's head | `read_head` fails "its origin is …, not its store's …". `head_of_another_store_fails` |
| | No checkpoint | "it is no checkpoint: …". `head_with_no_checkpoint_fails` |
| A head is signed by a key that the trusted root gives | A head of a given key, A head of another key | `signed_by` verifies the note under each given key's verifier key for the origin. Otherwise "no head key that the trusted root gives signed it", beside the head's size. `head_of_a_given_key_is_signed`, `head_of_another_key_fails` |
| | The cloud's verifier key | `HeadKey::verifier_key`. `head_verifier_key_is_the_clouds_vector` |
| | The signed note's reference | `head_signed_note_reference_verifies` |
| A head's root is the tree's root at its size | A head over the held events, An altered event | `proved` holds each signed head whose size the run gives to `roots`, failing "its root is …, and the events give … at size …". `proof_head_over_the_held_events_holds`, `proof_head_after_an_altered_event_fails` |
| The events before the first are given by their subtrees | Events from a snapshot | `Edge::of` takes `before` where its number fits the size. `chain_from_a_snapshot_holds_from_its_subtrees` |
| | Subtrees that no head gives | The chain fails at its first event where no head that holds at that size has the root. `proof_subtrees_that_no_head_gives_fail_the_chain` |
| A head beyond the events is held by a consistency proof | An earlier head, No proof, A proof that does not check | `proved` ties each other head, either way round, to a held head with `tlog_tiles::check_tree` until none more ties. It is unproved where none does, and fails naming the proof's sizes. `proof_earlier_head_holds_by_consistency`, `proof_head_with_no_proof_is_unproved`, `proof_changed_consistency_hash_fails` |
| An event held alone is held by an inclusion proof | A step from before the snapshot, A proof at a size with no head | `included` with `tlog_tiles::check_record`, or "no head that holds is at size 6" beside the event's number. `proof_event_held_alone_holds`, `proof_event_at_a_size_with_no_head_fails` |
| A step's digests are those of what it names | A promotion as signed, A changed envelope, A claim of another kind | `digests` holds the SHA-256 of the decoded envelope to `digest` (naming both), the claim's kind (naming both kinds) and its subject to `index`. `step_promotion_as_signed_holds`, `step_changed_envelope_fails`, and `step_subject_beside_another_index_fails`, which also holds a report's envelope of a promotion to "its claim is of the kind promotion, not report" |
| A promotion's predecessor is held before it | A move after a move, A predecessor the log does not hold, A predecessor before a snapshot | `read_steps` finds an earlier `v1.Promoted` of the same repository, component and channel. Otherwise it tells `before_the_held_events` where the run begins after event 1, and fails naming the digest. `step_move_after_a_move_holds`, `step_predecessor_the_log_does_not_hold_fails`, `step_predecessor_before_a_snapshot_is_told` |
| A step's signature is told by the signer that made it | A promotion by a given signer, A signer that is not given, A kind beyond the signer's | `steps_of` asks each profile `verify(envelope, given)`, telling `made_by` and `expired`. It fails "no signer that the trusted root gives made it; checked: …", or "its signer … may not make a claim of the kind …". `signer_promotion_by_a_given_signer_is_made`, `signer_expired_is_made_and_expired`, `signer_not_given_fails`, `signer_beyond_its_kinds_fails` |
| The steps of another tool's store are told as not checked | Boom's store | `Steps::NotCheckedHere` for each class but `TimberStore`, serialized `not_checked_here`, and rendered "its steps are not checked here". `signer_boom_store_steps_are_not_checked` |
| The trusted root names the head keys and the signers | A short key, No head key, A table of no form | `trust` reads `[heads] keys` with `HeadKey::parse`, `[signers.<id>]` with the policy file's `signer`, now `pub(crate)`, and `[sigstore]` with `read_sigstore`. It refuses any other table, naming it, before the folder is read. `trust_short_key_is_unreadable`, `trust_with_no_head_key_reads`, `trust_unknown_table_is_unreadable`, `trust_file_that_does_not_read_is_unreadable` |
| | A signer that no profile reads | `verify_export` refuses, before any check, the first listing that no profile reads, naming it and its signer. `answer_every_check_holds` |
| The check of an export calls no service | A host with nothing bound | `Command::binding` answers absent for an export and reads no bindings file. The profiles are `unreaching`. `export.rs` uses no `git2`, file or clock. `verify_export_with_no_bindings_file_answers_the_export` |
| The export holds only where each check holds | Every check holds, One head fails | `store` holds only where the chain, each head, each event held alone and the steps hold. `verify_export` holds only where every part reads and holds. `answer_every_check_holds`, `answer_one_failed_head_names_it`, `answer_unproved_head_does_not_hold` |

### command-line

| requirement | scenario | where the work holds it |
|---|---|---|
| Verify checks an export with what it is given alone | No bindings file | `run` calls `run_export` before the binding is read. `verify_export_with_no_bindings_file_answers_the_export` |
| | A version beside the export | `--export` conflicts with the version, which clap refuses with exit 2, naming `[VERSION]`. Snapshot `a-version-beside-an-export.args` |
| | No trusted root | `--export` requires `--trust`, and clap exits 2 naming `--trust <FILE>`. Snapshot `an-export-with-no-trust.args` |
| Verify of an export exits by the worst of its stores | A failed head | `run_export` exits by `render::worst` of its parts. The text prints "head 2 at size 2: fails: …" under its store. `verify_export_failed_head_exits_1_naming_it`, which also exits 1 for an unproved head |
| | An unreadable document | Exit 3, naming the file. `verify_export_unreadable_document_exits_3_naming_it`, which also exits 3 for an unreadable trusted root |
| | An export that holds | Exit 0, and `--json` prints the core's answer whole. `verify_export_that_holds_exits_0_and_prints_its_json` |

`--component`, `--branch` and `--policy` each conflict with `--export`,
and `verify` takes no `--drive`.

## What waits

- The apply stage makes the site's trusted root example read, and
  design 6's with it ("What fails"). The verify stage then runs again.
- The person accepts the three decisions of tasks 5.1 to 5.3 in Boom.
- The workflow follow-ups of `tasks.md` stand as written.
