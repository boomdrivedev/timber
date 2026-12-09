# Verify: each-published-event-carries-its-signed-link-to-its-landing

Verified on 2026-12-09 on
`change/each-published-event-carries-its-signed-link-to-its-landing` at
`67f0c399`, cut from `bolt/timber-keeps-each-drives-releases-in-its-store`.

**Verdict: the work holds, and the change is archived.** Each layer of
the whole checks passes, every task is done, the change validates
strictly, and the work meets each requirement and scenario of its six
deltas.

## The whole checks

Each layer ran once, as the repository's CLAUDE.md names them, each
through `devenv shell -- moon run ':#<layer>'`, on the branch as it
stood with a clean tree.

| layer | exit | outcome |
|---|---|---|
| `check-static` | 0 | passes: 17 tasks, 3 replayed from moon's cache (`nix:lint`, `root:lint-actionlint`, `root:lint-shellcheck`) |
| `check-fast` | 0 | passes: 46 tasks, the same 3 replayed; `seams:test` 122, `fakes:test` 8, `core:test` 24 and 605, `conformance:test` 37 and 38, `cli:test` 958 and 54, `root:specs` 55, each with none failed; `conformance:coverage`, `site:build`, `root:changes` and the plugins' tests pass |
| `check-tools` | 0 | passes: `cli:tools`, 185 passed, `one_host::a_publish_signs_its_link_and_the_store_holds_it` among them; the 14 `live::` tests are skipped by the task, as the binary tier does |

`conformance:coverage` reads the statement at `boomdrivedev/blueprints
fecf4d9`: 145 clauses, 125 cited and 20 pending. 144 is cited and in no
entry. 141 is pending on `every-claim-takes-the-catalogued-kind-that-carries-it`,
its reason naming "a publish's link ... the link in-toto's Link" among
the kinds that move. `root:changes` answers the change open and valid
under `--strict`, archiving to specs that are valid.

## OpenSpec

- `openspec instructions apply --change each-published-event-carries-its-signed-link-to-its-landing --json`
  answers `state: all_done`, 22 of 22 tasks complete.
- `openspec validate each-published-event-carries-its-signed-link-to-its-landing --strict`
  answers "Change 'each-published-event-carries-its-signed-link-to-its-landing'
  is valid" and exits 0.
- The claims of tasks 1.4, 3.7 and 4.3 are proposed in Boom
  (`boom show`), none accepted yet:
  `a-publishs-link-is-a-claim-of-timbers-own-kind-until-the-catalogued-kinds-move`
  (e482e40ef97b, entry 3757),
  `a-publishs-link-is-attached-beside-its-index-and-carried-whole-in-its-published-event`
  (82ec56a463a4, entry 3762) and
  `a-rebuild-records-the-first-link-the-store-holds-beside-each-index`
  (3d237df14808, entry 3768).
- Every test the tasks name exists under its name, and the names it
  replaces (`the_hello_names_protocol_2`,
  `the_clause_the_statement_added_at_144_waits_named`) are gone.

## The specs against the work

**seam-contracts.** `ClaimKind::Link` is named `link`, in `ALL`, under
`https://agentplot.github.io/timber/claim/link/v1`. `Link::claim` makes
a claim about the index, for the revision, with no build, whose body is
`{ "landing": { "verdicts": [...] } }`; `Link::of` answers none for
another kind, another body or a build
(`crates/timber-seams/src/claim.rs`, tests
`a_link_reads_back_naming_its_revision_and_each_verdict_in_order`, which
also shows the order is signed, and
`a_link_of_a_landing_with_no_verdict_names_none`). The policy file
asks a `link` of every artifact (`policy/file/mod.rs`, `asked_of`), and
a signer may list it (`a_link_requirement_reads_back_asked_of_every_artifact`,
`a_signer_may_claim_a_link_and_a_require_names_one`). The keeper's
`Publish` carries `link: Option<Envelope>`, left unwritten where none;
the drive keeper reads it back byte for byte, holds a publish once by
its component and version whatever link a later record carries, and
answers a link under another digest unreadable naming the publish, the
digest held and the digest read (`keeper.rs`, `link_of`; four tests of
the task's names).

**publishing.** `Run::link` (`crates/timber-core/src/publish.rs`) is
called in both paths of `Run::component`, after `layout_policy` and
before `name_artifacts`. It names every verdict `verdicts()` answers for
the landing, in its order, and the claimed revision. A link the index
carries already, of the ask's signer alone and an equal `Link`, is
answered and recorded with nothing signed; otherwise the first bound
signer signs it and it is attached beside the index. An error stops the
version before any name. `Published::Version` answers `link: Attached`,
and the keeper's publish carries the envelope. The tests in
`crates/timber-core/tests/core/publish.rs` hold each scenario: two
verdicts of a landing, one failing on another build, both named in order
(three verdicts in the test); none; the store's order index put, layout
policy, link, names; a signer that answers `agent locked` leaving every
name unresolved and the keeper absent; a same-host repeat signing none;
`laptop` then `main` attaching two links in order; the keeper's link
byte for byte and verifying under the host. "Nothing attested
elsewhere" is held by
`every_envelope_signed_is_held_beside_its_subject_and_nowhere_else`,
now asserting the record's one envelope is the link beside the index.

**drive-store.** `schema/v1/Published.schema.json` holds `link`, left
out of `required`, closed, with `digest` and `envelope` both required;
the first example carries one and the second none. The generated
`v1::Published` holds `link: Option<PublishedLink>`, and
`cli:schema-generated` passes in `check-static`. `publishes` has the
nullable `link_digest` and `link`, written from the event
(`the_tables_write_a_row_for_each_event_by_its_sequence`), and a store
written with the table before its columns opens with them, its old
publish reading with no link
(`a_store_written_before_the_publishes_link_opens_with_it`).

**host-record.** `rebuild` (`crates/timber-core/src/record.rs`) takes
the first envelope beside the index that reads as a link about it for
the tag's revision, or none, and `recorded_publish` compares through
`unlinked`. `crates/timber-core/tests/core/record.rs` holds the rebuilt
link byte for byte with nothing signed, none before links, `laptop`'s of
two hosts' links, and a publish held with no link answered held and
unchanged. The entry holds no envelope but its link
(`a_publish_names_the_version_and_nothing_the_store_holds`, status).

**command-line.** `timber publish` prints `  link by <signer>, envelope
<digest>` beneath the version's line and before its artifacts, and
`--json` carries `link` value for value
(`the_text_names_each_versions_link_beneath_its_line`). The built binary
answers the link with the kind, the host's signer, an envelope digest
and the index, and the layout holds that envelope beside the index
(`one_host::a_publish_signs_its_link_and_the_store_holds_it`, which
also has `timber verify` tell the link).

**conformance-suite.** The publish group's three link scenarios cite 7,
11, 78 and 144 (`LINK_CITES`), the keeper's group's link scenarios cite
60, 61 and 63, and the record group's cite 63 and 144. 144's entry and
the `LINK` unit are out of `PENDING`, and
`the_publishs_link_cites_144_and_leaves_the_register` replaces the test
that 144 waits.

The protocol is version 3 (`protocol.rs`, `the_hello_names_protocol_3`,
which also refuses versions 1 and 2), and a publish recorded through
the serving process and in a store opened alone reads back with its
link (`client.rs`).

### Three scenarios held by the code with no test of their own

Each holds, read against the code, but no test fails were it to stop
holding. None stops the archive; each is a test a later change may add.

- seam-contracts, "A link on the index": no test requires a link in a
  policy and judges a version by it. `judge` and `found`
  (`crates/timber-core/src/check.rs`) count any claim on the index whose
  kind is the kind wanted, through a signer the requirement names, for
  every artifact a requirement asked of every artifact covers, as they
  do for a promotion or a layout policy, and `asked_of` answers
  `Every` for `link`.
- drive-store, "A link with no digest": no test commits a `Published`
  event whose `link` lacks its digest. The schema requires both, the
  generated `PublishedLink` cannot be written without one, and every
  commit is held to the schema and refused whole
  (`an_event_its_check_refuses_is_refused_whole`).
- publishing, "A version named before its artifacts were", now with no
  layout-policy claim and no link: two tests hold it in parts.
  `a_version_named_before_its_artifacts_were_gets_its_policy_then_its_names`
  holds the layout policy then the names on an index that carries its
  link, and `a_version_named_before_its_link_takes_one_on_a_repeat`
  holds the link on a version with its names. The repeat path runs
  `layout_policy`, `link` and `name_artifacts` in that order, which the
  first-publish order test also holds.

## Archive

`openspec archive each-published-event-carries-its-signed-link-to-its-landing --yes`
applies the deltas to `seam-contracts`, `publishing`, `drive-store`,
`host-record`, `command-line` and `conformance-suite`, and is committed
with this report.
