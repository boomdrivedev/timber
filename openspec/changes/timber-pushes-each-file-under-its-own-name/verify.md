# Verification

The code holds. Two tests and three comments are open, under "What is open", so
the change is not archived. Read at `c43872cf6`, against the bolt
`bolt/what-timber-writes-and-signs-has-its-lasting-form` at `89aaf1a`.

## The checks

`sluice exec bolt/what-timber-writes-and-signs-has-its-lasting-form`, run
once, ended with exit 0: "passed: 20 tasks (18 replayed)", "recorded already
under their keys for c43872c". It left out `cli:dist-x86_64-linux`,
`cli:dist-aarch64-linux`, `cli:dist-aarch64-darwin` and `site:release`, which
run only in the forge.

## OpenSpec

- `openspec instructions apply --change timber-pushes-each-file-under-its-own-name --json`:
  9 of 9 tasks done.
- `openspec validate timber-pushes-each-file-under-its-own-name --strict`:
  valid.

## The specs

The tests named are in `crates/timber-command/src/profiles/store/` unless
another place is given, and ran in the checks above.

### layout-store

- **What timber writes carries its own name and a version**: `put_artifact`
  and `attach` of the layout, and `put_artifact`, `attach` and `cache` of the
  registry, all give `Names::TIMBER`. `Names::BEFORE` is written only by
  `write_at`, for a copy that keeps its digest. The three scenarios are held
  by `a_layout_holds_no_name_of_before_in_what_it_writes`, and the first two
  over a registry by `named_as_timber_writes_with_no_name_of_before`.
- **An index holds its revision and repository in its bytes**: the first
  scenario by the tests of `oci.rs`, the second by
  `an_index_naming_neither_keeps_the_digest_it_had_before_indexes_named_them`,
  which copies the index of before at its digest.
- **An index holds whether its version breaks something in its bytes**:
  `breaking_yes_and_no_read_back_at_two_digests` and
  `breaking_left_unsaid_keeps_the_digest`.
- **An annotation that timber does not know refuses no index**:
  `breaking_said_or_not_is_read_alike_by_a_published_timber`, and
  `breaking_of_another_value_says_nothing_and_the_index_is_read` over both
  sets.

### registry-store

- **A cache entry's bytes are named through a cache manifest**:
  `a_cache_manifest_names_its_entry_and_the_moment_it_was_put` holds the type,
  `dev.timber.store-name` and the moment. This change alters only that
  annotation's name; the other scenarios keep their behavior and their tests.

### version-causes

- **An index names its mark, the version before it and its causes**:
  `an_index_with_causes_reads_back_at_one_digest`,
  `an_index_put_before_causes_keeps_its_digest`,
  `a_malformed_cause_makes_the_index_unreadable_naming_its_annotation` in
  `crates/timber-verify/src/index.rs`, and, for the names of before,
  `a_version_pushed_before_reads_as_before_from_a_registry`, the same from a
  layout, and `a_version_after_one_pushed_before_names_it`.
- **A private repository's version says which marks are private**: which marks
  are listed is held by `a_private_version_lists_each_private_mark` in
  `crates/timber-core/src/cause.rs`, and the annotation's name by
  `a_layout_holds_no_name_of_before_in_what_it_writes`.

## Read and not run

- Task 3.1's test over real registries,
  `named_as_timber_writes_in_a_real_registry`, is in the tools layer, which
  the checks do not run. Its code was read and holds what the task asks.
- Task 4.1's run of the cloud's reader leaves nothing in this tree. The types
  and annotations in `version-files.vector.ts` of boomdrive-cloud's
  `origin/main`, as this computer holds it, were compared with
  `Names::TIMBER`, and each is the same.

## The second reading

### Each write uses the new names

- In a registry, `put_artifact`, `attach` and `cache` write
  `Names::TIMBER`. `timber push` and the mark of a moved root reach `cache`
  through `name`. A publish and a kept public package use
  `put_artifact` and `attach`. A report, a move and a layout-policy claim use
  `attach`.
- In a layout, `put_artifact` and `attach` write `Names::TIMBER`. A cache
  entry's line in `index.json` has no name of timber's own.
- `put_copy` alone writes the set that gives the digest asked for. Holding a
  version in a name's repository copies the manifest's own bytes. A
  referrers tag lists each referrer by the type that it has.

### Each read finds both sets

| What | The test |
|---|---|
| A listing | `named_either_version_is_listed_read_and_claimed`, `named_either_cache_entry_resolves_and_is_listed_with_its_moment` |
| A prune | the listing above and `named_either_cache_entry_is_removed_alone`; the prune itself reads no name |
| One subject with a claim of each set | in a registry, `named_a_subject_with_a_claim_under_each_name_answers_both`; in a layout, none |
| A repeat publish of a version of before | in parts: `the_same_revision_again` holds that a repeat puts nothing, `a_version_pushed_before_reads_as_before_from_a_registry` that the version is read, and `a_report_pushed_before_is_attached_once` that a claim is not pushed again |
| A cache entry's name moved from one set to the other | none |

The last was tried with a test in a temporary copy, which passed: the name
moves from the bytes it is at, under either set, and the new manifest has the
new names.

### A publish that stopped, under the other names

`name_artifacts` refuses it and makes no name
(`a_name_another_index_holds_refuses_the_version_and_names_nothing`). A test
in a temporary copy went on from there:

- The same version is refused each time, by a timber that writes the other
  names. A timber that writes the names of before finishes it.
- The component's next change is published, as `lib-v0.2.1` after the stopped
  `lib-v0.2.0`. The other components publish all the while. So no
  repository's publishes stay stopped.
- The refusal's words do not say so. They give the artifact's name and both
  digests, and no way on. A publish asked of the unchanged component says
  "publish <revision> again to finish it", which the other names refuse.

### The bytes in `tests/pushed_before`

The code of `84d49ec5f`, in a temporary copy, wrote both files again from the
same facts. Each file of the layout, and each blob, manifest and tag of the
registry, is the same.

### The site and the specs

The site's table has the 16 names of `Names::TIMBER` and no other. The three
specs say what the code does.

## What is open

1. No test moves a cache entry's name from a manifest of before to the new
   one in a registry.
2. No test holds one subject with a claim of each set in a layout.
3. Three comments or labels name the wrong set. `an_artifacts_type_is_of_one_set`
   and `an_index_is_read_by_the_names_of_its_own_type_alone`, in
   `crates/timber-verify/src/index.rs`, take `Names::ALL` as
   `[before, stays]`, and its order is now the other way. The comment on
   `written` in `oci/published_reader.rs` says "as this timber writes it:
   under the names of before", and timber writes those only for a copy.

The builder's own results of the real registries and of the cloud's reader
are in no file of this tree, so this report does not give them.
