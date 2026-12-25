# Verification

The work holds. Read at `c43872cf6`, against the bolt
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

## A remark that holds nothing back

The comment on `written` in `oci/published_reader.rs` says "as this timber
writes it: under the names of before". timber now writes those names only for
a copy. The test itself is right.
