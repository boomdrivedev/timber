# Tasks

Every command runs inside the devenv shell, as written. The change
proposes no claim. It follows the accepted
`a-breaking-change-bumps-the-minor-version-while-the-major-is-0@994d8597522f`,
and departs from `a-version-belongs-to-a-declared-component@599ce9146994`
and `the-version-is-derived-from-history-after-the-landing@a48a73614f48`
at 0.x alone, as design decision 1 says.

## 1. The rule

- [x] 1.1 Drop `features_always_bump_minor` and `breaking_always_bump_major` from `VersionRule`. In `bump`, while the last release's major version is 0, give the next minor version for a feature or a breaking change that git-cliff reads, and the next patch otherwise; from 1.0.0, git-cliff's bump with no bump setting. Check: `devenv shell -- moon run seams:typecheck core:typecheck core:lint`.
- [x] 1.2 Add `a_breaking_change_bumps_the_minor_version_while_the_major_is_0` (0.137.0 to 0.138.0, 0.0.4 to 0.1.0, 0.9.3 to 0.10.0, 1.0.1 to 2.0.0) and `a_feature_bumps_the_minor_version_and_a_fix_the_patch_while_the_major_is_0`, and bump a breaking change at 0.x by the minor version in the property test's model. Check: `devenv shell -- moon run core:test`.

## 2. The policy file

- [x] 2.1 Refuse declarations whose `[version]` gives `breaking_always_bump_major = true` or `features_always_bump_minor = false`, naming the key and the claim; read the other values. Add the cases `a-breaking-change-bumping-the-major-version.toml` and `a-feature-bumping-the-patch-version.toml` to `wrong/`, with their snapshots, and drop the rule's bump fields from the tests and from the tools layer's `declarations_file`. Check: `devenv shell -- moon run cli:typecheck cli:lint cli:test`.
- [x] 2.2 Say in `.config/timber.toml` why its `[version]` names the family's bump, and drop "true as given" from `root:release`'s words for a table that leaves `breaking_always_bump_major` out. Check: `devenv shell -- moon run root:release root:release-cases`.

## 3. The change

- [x] 3.1 Validate the change. Check: `devenv shell -- openspec validate a-major-0-component-never-reaches-1-by-itself --strict` and `devenv shell -- moon run root:changes`.
- [x] 3.2 Archive the change with `openspec archive a-major-0-component-never-reaches-1-by-itself`. Check: `devenv shell -- moon run root:specs`.

## 4. The gate

- [x] 4.1 Run the gate's layer over the change. Check: `sluice exec main`, which runs the `check-static` tasks the change affects. It ran at f324693 under main dea8677's gate, `check-fast` with it: every `check-static` task passed, and the `check-fast` tasks but `cli:test`. `cli:test` failed on the bindings snapshot `an-adapter-holding-a-key-it-does-not-hold.toml` alone, a test of #178 that main fixed at 7c8111575, and the branch merges with dea8677 with no conflict. The two archives refuse this host, as each is built on its own Linux system on timber's pool.
