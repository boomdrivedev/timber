# Verification

The repository's checks and OpenSpec's pass. One scenario of
`version-stores` is not met as written, so the change is not archived.
Verified at `ec05f9248` against `bolt/timber-says-what-caused-each-version`,
at `3e0dee42a`.

## Not met

**`version-stores`, "A name that moved".** The scenario says: "the version
is answered unreadable naming both digests". `Takers::read` in
`crates/timber-core/src/cause.rs` answers `SeamError::refused` with
`Why::NameAt`, and
`a_take_that_cannot_be_read_whole_gives_a_reason_and_no_cause` holds it to
`SeamError::Refused`. Both digests are in the answer. The kind is another
one: unreadable and refused are two answers in timber's specs and in
`publish --json`. The effect on the version is as `version-causes` says: it
counts as new, and no cause is taken. Either the code and its test answer
unreadable, or the delta spec says refused; the two must agree.

## The checks

`sluice exec bolt/timber-says-what-caused-each-version`, run once: exit 0,
"passed: 28 tasks", "recorded 28 results under their keys for ec05f92". It
left out the three `cli:dist-*` archives and `site:release`, which run only
in the forge.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 21 of 21 tasks.
- `openspec validate --strict`: "Change
  'each-version-holds-what-caused-it-and-the-way-it-came' is valid".
- Task 5.4's claim,
  `a-bumps-commit-names-each-version-it-took-and-the-tree-it-made@2817fa8bc002`,
  is proposed in Boom, for headwater and timber.

## Requirements read against the work

Read in the code and in the tests that name them.

| spec | what was read | |
|---|---|---|
| `version-causes`, the mark | `history.rs`: one ref for each component, pushed without force, read again where refused; `publish.rs`: made only where no index is held | met |
| `version-causes`, the index | `artifact.rs`, `store/oci.rs`: four annotations, left out when empty, sorted; an older index keeps its digest; a malformed one names its annotation | met |
| `version-causes`, which commits count | `History::changes_since`, `last_version`, `Bump::of_message`: the first-parent line, a commit's tree against `Timber-Tree`, a merge against its parents and git's own merge | met |
| `version-causes`, what a bump brings | `Takers`, `combine`: each version back to the pin, all or one reason, 100 versions, 32 causes, 256 marks | met |
| `version-causes`, private marks | `visibility.rs`, `combine`: asked with no credential, private marks dropped from a public version, no causes where it is unknown | met |
| `version-causes`, a repeat publish | `named_in`: the index's own causes, no version taken read | met |
| `version-stores` | `Recorded::open_for`, `Naming::Previous`: read for the named repository, nothing written, the previous index asked where the index was read | met but for the scenario above |
| `command-line` | `commands/publish.rs`: a change of its own, each version taken, why one was not read and what follows | met |

## Not run here

`end_to_end`, with `merges.rs` in it, is in `check-tools`, which is run by
hand and is no part of the checks above. That git's own merge answers as
the fake does, and that a landing with a rename changes nothing of its own,
was read in the tests and rests on the apply stage's runs.
