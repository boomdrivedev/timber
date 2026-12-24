# Verify

Read at `8031cbc59`, against the bolt at `b037dae9b`. The work falls short of
two requirements at one place, so the change is not archived.

## Outcome

| check | outcome |
|---|---|
| `sluice exec bolt/timber-reads-both-forms-before-it-writes-the-new-one`, run once | passed: 44 tasks, 41 of them replayed; no test failed |
| `openspec validate … --strict` | valid |
| `openspec instructions apply … --json` | 36 of 36 tasks done |
| requirements and scenarios | all met but the two below |

sluice left out `cli:dist-*` and `site:release`, which run only in the forge.
The named checks do not run the `tools` feature, so the tests of tasks 5.1 and
5.2 were read here and not run.

## Found: a member added to an SLSA provenance changes how it reads

`in_slsas_layout`, `crates/timber-verify/src/provenance.rs:105`, tells SLSA's
layout from the body. It answers no where the predicate holds a member `output`
of any value, or a member `notes` that is an object. The claim then reads as
one of before, though its type is `https://slsa.dev/provenance/v1`.

A program outside this checkout read such claims through
`Claim::from_envelope`, `is_of_notes` and `Provenance::of`. Another builder's
has the build type `https://example.com/build/v1`, one `gitCommit` and no
invocation's id. timber's own has the build type of an output.

| member added at the predicate's top | another builder's: `is_of_notes` | timber's output: `Provenance::of` |
|---|---|---|
| none | false | reads |
| `added_later: {}` | false | reads |
| `output: "dist/app"` | **true** | **none** |
| `notes: { "text": "hi" }` | **true** | **none** |

What it breaks:

- move-checks, "Another builder's provenance makes no artifact rendered": it
  SHALL leave its artifact judged as built, whether or not it names an
  invocation's id. `check.rs:1713` takes `is_of_notes` as rendered, so an
  artifact with that provenance alone, by a signer the policy names for a
  provenance, is not asked for a verdict that is asked of built artifacts. The
  check lets through what it has to refuse.
- seam-contracts, "A reader passes over a member it does not know": a body
  SHALL read as though the member were not there, for every kind.

The exclusion is there for a provenance of before that names its policy under
`buildDefinition.resolvedDependencies`
(`claim_form_tells_the_notes_from_another_builders_provenance`). That case has
to go on reading as before. Such a body holds no `buildType`, which every SLSA
provenance has, so `buildType` can tell the two apart where `output` and
`notes` cannot.

A test is missing too: an SLSA provenance, another builder's and an output's of
timber's, each with `output` and with `notes` added at the predicate's top.

## What was read and holds

- **Claims**: the types that each kind reads under, the revision's entry, the
  link, the test, the rebuild, the times, and one envelope of each kind signed
  before.
- **Counting**: verify, a follow, a move back, an apply, a soak, an export, a
  followed channel, a repeat publish and the layout policies, over both forms.
- **Names**: an index, an artifact, an attestation and a cache entry under each
  set, in a layout and in a registry with and without the referrers API; an
  attestation answered and pushed once.
- **Copies**: `put_copy` in the layout, the registry and the fake, and a copy
  refused with both digests named and no index written.
- **Writing**: every caller but `put_copy` writes `Names::BEFORE`, and no act
  signs a type that stays.
