# Verification

The work holds, and the change is archived with this report. Read at
`30e18a927`, against the branch that it was cut from, at `89aaf1a`.

## The checks

`sluice exec` with that branch and no command, run once on `30e18a927`, ended
with exit 0: "passed: 20 tasks (11 replayed)", "recorded 9 results under their
keys for 30e18a9". The format, lint, type check and test tasks of the parts
touched are among them. It left out `cli:dist-x86_64-linux`,
`cli:dist-aarch64-linux`, `cli:dist-aarch64-darwin` and `site:release`, which
run only in the forge.

## OpenSpec

- `openspec instructions apply --change timber-pushes-each-file-under-its-own-name --json`:
  14 of 14 tasks done.
- `openspec validate timber-pushes-each-file-under-its-own-name --strict`:
  valid.

## The specs

The tests named are in `crates/timber-command/src/profiles/store/` unless
another place is given, and ran in the checks above or were replayed there.

### layout-store

- **What timber writes carries its own name and a version**: `put_artifact`
  and `attach` of the layout, and `put_artifact`, `attach` and `cache` of the
  registry, all give `Names::TIMBER`. `Names::BEFORE` is written only by
  `write_at`, for a copy that keeps its digest. The three scenarios are held
  by `a_layout_holds_no_name_of_before_in_what_it_writes`, and the first two
  over a registry by `named_as_timber_writes_with_no_name_of_before`.
- **An index holds its revision and repository in its bytes**: the tests of
  `oci.rs`, and
  `an_index_naming_neither_keeps_the_digest_it_had_before_indexes_named_them`.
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
  `dev.timber.store-name` and the moment, and
  `named_a_cache_entry_of_before_is_moved_to_the_names_timber_writes` a move
  from a manifest of before. This change alters only the annotation's name in
  this requirement; the other scenarios keep their behavior and their tests.

### version-causes

- **An index names its mark, the version before it and its causes**:
  `an_index_with_causes_reads_back_at_one_digest`,
  `an_index_put_before_causes_keeps_its_digest`,
  `a_malformed_cause_makes_the_index_unreadable_naming_its_annotation` in
  `crates/timber-verify/src/index.rs`, and, for the names of before,
  `a_version_pushed_before_reads_as_before_from_a_registry`, the same from a
  layout, and `a_version_after_one_pushed_before_names_it`.
- **A private repository's version says which marks are private**:
  `a_private_version_lists_each_private_mark` in
  `crates/timber-core/src/cause.rs`, and the annotation's name by
  `a_layout_holds_no_name_of_before_in_what_it_writes`.

## The two newest tests, with the code broken

Each was run once with the code changed by hand. The two breaks were in one
build, since neither test reaches the other's code. Both tests failed, and the
code was put back.

| The test | The break | How it failed |
|---|---|---|
| `named_a_cache_entry_of_before_is_moved_to_the_names_timber_writes` | the registry's `cache` writes `Names::BEFORE` | the new manifest holds `vnd.agentplot.timber.cache.v1` |
| `a_subject_with_a_claim_under_each_set_answers_both_once` | `of_envelope` knows the new set alone | one claim is answered, not two |

## The names in tests

`an_artifact_whose_config_is_of_the_other_set_is_none_in_words` in `oci.rs`
took its two sets by the order of `Names::ALL`, which this change turned
round. It names them by their constants since `30e18a927`. No other test takes
them by that order.

## The design

- **The step order, "Going back" and section 6 agree** with each other and
  with the code.
- **A stopped publish**: `name_artifacts` refuses an artifact's name at
  another index with both digests, and makes no name.
- **A re-run by the action's `v1`**: a publish of `v0.24.6` reads the index of
  its own version alone, so it does not meet a version under the new names.
- **The 16 names** are the same in `Names::TIMBER`, the proposal and the
  site's table.

## Read and not run

- The run over two real registries, and the run of the cloud's reader, are
  the builder's. Section 6 of the design gives their results, and neither
  was run again here. Only tests and words changed since `c43872cf6`, where
  the first was run.

## What is open

Nothing.
