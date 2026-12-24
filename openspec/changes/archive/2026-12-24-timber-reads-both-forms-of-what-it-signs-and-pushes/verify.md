# Verify

Read at `24f95b517`, against the bolt at `b037dae9b`. The checks pass and the
work meets each requirement, so the change is archived.

## Outcome

| check | outcome |
|---|---|
| `sluice exec bolt/timber-reads-both-forms-before-it-writes-the-new-one`, run once | passed: 44 tasks, 41 of them replayed; no test failed |
| `openspec validate … --strict` | valid |
| `openspec instructions apply … --json` | `all_done`, 39 of 39 tasks |
| requirements and scenarios | all met |

## Not run here

- `cli:dist-*` and `site:release`, which sluice left out: they run only in the
  forge.
- The tests of tasks 5.1 and 5.2, over zot and the reference distribution. The
  named checks do not run the `tools` feature.

## What tells the two forms apart

`in_slsas_layout` in `crates/timber-verify/src/provenance.rs` asks for
`buildDefinition.buildType` alone, and `made_for` in
`crates/timber-seams/src/catalogue.rs` reads no revision from a provenance under
SLSA's type that names none.

| scenario | test, passed in the run |
|---|---|
| A member of the form of before added | `claim_form_added_member_makes_no_notes_of_another_builders`, `claim_form_added_member_leaves_an_outputs_provenance_as_it_was` |
| A policy named in the form of before | `claim_form_tells_the_notes_from_another_builders_provenance` |
| No build type | `claim_form_told_by_a_member_that_no_catalogued_claim_leaves_out`, `claim_form_provenance_of_no_build_type_makes_no_artifact_rendered` |
| A member added by the other builder | `claim_form_added_member_leaves_another_builders_artifact_built` |

A link, a test and a rebuild read the same with a member of before added
(`claim_form_told_the_same_with_a_member_of_before_added`).

## What else holds

| spec | read in the code, with its tests passed in the run |
|---|---|
| seam-contracts | the type each kind reads under, the revision's entry, the link, the test, the rebuild, a time in both forms, a member passed over, one envelope of each kind signed before, and put-copy in the stores' contract |
| attestation-verification | verify, a move back, an apply and an export over both forms |
| move-checks | notes told from a built artifact, and a rebuild that matched, in each form |
| publishing | a repeat publish signs neither the link nor the layout policy again |
| followed-moves | a channel that changes form, and an index that lacks an annotation |
| layout-store, registry-store | each set of names read by the manifest's own type, and an attestation answered and pushed once |
| version-causes | the mark, the previous index, the causes and the private marks under each set |
| store-copy | each digest kept, and a manifest of neither set refused with no index written |

The profiles' `put_artifact`, `attach` and cache manifest write
`Names::BEFORE`; `put_copy` alone can write the names that stay. No act signs a
type that stays.
