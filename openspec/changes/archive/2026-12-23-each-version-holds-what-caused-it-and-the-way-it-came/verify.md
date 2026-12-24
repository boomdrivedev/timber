# Verification

The repository's checks and OpenSpec's pass, and the work meets each
requirement and scenario. Verified at `05f7c1819` against
`bolt/timber-says-what-caused-each-version`, at `3e0dee42a`.

## The checks

`sluice exec bolt/timber-says-what-caused-each-version`, run once: exit 0,
"passed: 28 tasks (23 replayed)", "recorded 5 results under their keys for
05f7c18". The commit changes no code since `ec05f9248`, so each test's
result is the one recorded there. It left out the three `cli:dist-*`
archives and `site:release`, which run only in the forge.

## OpenSpec

- `openspec instructions apply --json`: 21 of 21 tasks done, none
  remaining.
- `openspec validate --strict`: "Change
  'each-version-holds-what-caused-it-and-the-way-it-came' is valid".
- Task 5.4's claim,
  `a-bumps-commit-names-each-version-it-took-and-the-tree-it-made@2817fa8bc002`,
  is proposed in Boom, for headwater and timber.

## Requirements read against the work

Read in the code and in the tests that name them.

| spec | what was read | |
|---|---|---|
| `version-causes`, the mark | `history.rs`: one ref for each component, pushed without force, read again where refused; `publish.rs`: made only where no index is held, and one that is refused stops its component alone | met |
| `version-causes`, the index | `artifact.rs`, `store/oci.rs`: four annotations, left out when empty, sorted; an older index keeps its digest; a malformed one names its annotation; the link names the index that holds them | met |
| `version-causes`, which commits count | `History::changes_since`, `last_version`, `Bump::of_message`: the first-parent line, a commit's tree against `Timber-Tree`, a merge against its parents and git's own merge | met |
| `version-causes`, what a bump brings | `Takers`, `combine`: each version back to the pin, all or one reason, 100 versions, 32 causes, 256 marks | met |
| `version-causes`, private marks | `visibility.rs`, `combine`: asked with no credential, private marks dropped from a public version, no causes where it is unknown | met |
| `version-causes`, a repeat publish | `named_in`: the index's own causes, no commit and no version taken read | met |
| `version-stores` | `Recorded::open_for`, `Naming::Previous`: read for the named repository, nothing written, a name at another digest refused with both digests, the previous index asked where the index was read | met |
| `command-line` | `commands/publish.rs`: a change of its own, each version taken, why one was not read and what follows | met |

"A name that moved" says refused, as `Takers::read` answers and
`a_take_that_cannot_be_read_whole_gives_a_reason_and_no_cause` holds it
to, and as `absent-refused-and-unreadable-are-three-answers@828b967a760f`
asks where the store answered.

"A bump taken back" has no test of its own. A revert carries no bump's
trailers, and the rule it falls under, a commit with none is another
change, is tested.

## Not run here

`end_to_end`'s tests, `merges.rs` among them, are in `check-tools`, which
is run by hand and is no part of the checks above. That git's own merge
answers as the fake does, and that a landing with a rename changes nothing
of its own, was read in the tests and rests on the apply stage's runs.
