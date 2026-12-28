# Tasks

The rules this change relies on are `a-published-version-stays-where-it-was-published`
and `every-act-resolves-a-name-to-a-digest-first`. It writes no rule of
its own.

## 1. The checks' group

- [x] 1.1 In `crates/timber-conformance/src/core/check.rs`, `judged_by_the_claims_the_landing_and_the_policy_alone` asserts that every drive store call after the publish is `DriveStoreOp::Published`, as design 1 gives it. `each_artifact_by_its_making` hides the notes' claims in a `Hiding` store, made `Clone`, bound as the store and opened for every record through `OneStore`, as design 2 gives it. Check: `devenv shell -- cargo test -p timber-conformance --test suite the_core_checks_each_move_over_the_fakes`.

## 2. The verify group

- [x] 2.1 In `crates/timber-conformance/src/core/verify.rs`, S5 asserts that the first store call reads the index by digest and no call resolves a name, as design 3 gives it. Check: `devenv shell -- cargo test -p timber-conformance --test suite the_core_verifies_over_the_fakes`.

## 3. The specs

- [x] 3.1 Read the delta spec against what was built, each requirement 500 characters or fewer. Check: `devenv shell -- openspec validate the-checks-group-finds-each-version-by-its-record --strict` and `devenv shell -- moon run root:changes`.
