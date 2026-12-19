# Tasks

Every command runs inside the devenv shell, as written. The change
proposes no claim, and departs from
`timbers-own-github-release-follows-its-stable@839a27c286cc`, as design
decision 1 says.

## 1. The policy

- [x] 1.1 In `.config/timber.toml`, give `[installations.timber.github]` `channel = "beta"`, and say in its comment, and in the file's first comment, that timber's GitHub release follows beta since the person wants each beta version to have its GitHub release; change nothing else of the file (design 1 and 2). In `check-release.sh`, require `channel = "beta"` on `github`, naming `beta` where it finds another channel, and in `check-release-cases.sh` turn the case "A release that follows beta" into "A release that follows stable" (design 3). Check: `devenv shell -- moon run root:release root:release-cases`.
- [x] 1.2 Hold `github` on `beta` in the policy file's test `timbers_own_policy_reads`, and say so in its comment. Check: `devenv shell -- moon run cli:test-files -- --lib profiles::policy::file::tests::timbers_own_policy_reads`.

## 2. The documents

- [x] 2.1 Say in `README.md` that timber's GitHub release follows `beta`, so each beta version has its GitHub release. Check: `devenv shell -- moon run root:format`.

## 3. The change

- [x] 3.1 Validate the change. Check: `devenv shell -- openspec validate timbers-github-release-follows-beta --strict` and `devenv shell -- moon run root:changes`.
- [x] 3.2 Say `beta` in the last clause of the Purpose of `openspec/specs/releases/spec.md`, the one part of a spec that no delta carries (design 4); change nothing below `## Requirements`. Check: `devenv shell -- moon run root:changes`, and `git status --short openspec/specs` lists that file alone.
- [x] 3.3 Archive the change with `openspec archive timbers-github-release-follows-beta`. Check: `devenv shell -- moon run root:specs`.

## 4. The gate

- [x] 4.1 Run the gate's layers over the change. Check: `sluice exec main`, outside the devenv shell, which runs the `check-static` and `check-fast` tasks the change affects. It ran at 9d03f73 with sluice 0.133.0: every `check-static` and `check-fast` task passed, `cli:test` among them. The two archives refuse this host, as each is built on its own Linux system on timber's pool.
