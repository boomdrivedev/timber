# Tasks

Every command runs inside the devenv shell, as written. The commit hook
runs clippy over the whole workspace, so each group's code is one commit.

## 1. The test that fails only on GitHub's runners

- [x] 1.1 Bind `the_given_layout_and_key_are_under_the_data_directory_or_the_home` through the host's own place, `Host::bind_under`, passing the `XDG_DATA_HOME` under test (design 5). Check: `GITHUB_ACTIONS=true devenv shell -- cargo test -p timber --lib bindings::tests::the_given_layout_and_key`.

## 2. A gate's approvers are teams

- [x] 2.1 Add `Team` to the seams, hold teams in `Approvers::Named` with `signers()` answering no member for them and `same()` comparing two answers, record `PolicyChannel::approvers` and `DeclaredInstallation::approvers` as teams, and add `Why::NoTeamMember` (design 4; seam-contracts, drive-store deltas). Check: `devenv shell -- cargo test -p timber-seams`.
- [x] 2.2 Refuse a person's move of a channel that names teams `NoTeamMember` in `check`, and compare approvers and name a waiting change's approvers by name in `counted` (design 4; move-checks, promotion, counted-policy deltas). Check: `devenv shell -- cargo test -p timber-core`.
- [x] 2.3 Read `approvers` as teams in the policy file profile, refusing a name that is no team, and bring its wrong-input cases and snapshots to teams (design 4; policy-file, channel-movement deltas). Check: `devenv shell -- cargo test -p timber --lib profiles::policy`.
- [x] 2.4 Show a channel's teams in `timber policy`, an installation's in `timber status` and the page, and bring the herdr plugin's documents and frames to `@ops` (design 4; command-line, installation-status deltas). Check: `devenv shell -- cargo test -p timber --lib` and `devenv shell -- moon run plugin-herdr:test-sh`.
- [x] 2.5 Bring the conformance suite to teams: approver-gated moves sign through a channel naming no approvers, and the promotion group's "a person's move of a channel that names a team" refuses naming the team (conformance-suite delta). Check: `devenv shell -- cargo test -p timber-conformance -p timber-fakes`.
- [x] 2.6 Bring the binary tier's policy-file rig, `policy_signed` and `herdr_documents` to teams (design 4). Check: `devenv shell -- moon run cli:test-files -- --features tools --test end_to_end policy_signed:: herdr_documents::`.

## 3. The pinned schema set and version 3

- [x] 3.1 Pin `boomdrivedev/schemas` at `a18422ed4` in `devenv.yaml` with `flake: false`, lock it, and set `TIMBER_PUBLISHED_SCHEMAS` in `devenv.nix` (design 1). Check: `devenv shell -- sh -c 'ls "$TIMBER_PUBLISHED_SCHEMAS/stores/timber"'` lists `v1`, `v2`, `v3` and `marks.json`.
- [x] 3.2 Read the store's schema from `stores/timber` of the pinned set in the `schema-generated` example's check, write the drive store's events from it, remove `schema/`, speak `events::VERSIONS`, and name `$TIMBER_PUBLISHED_SCHEMAS` among the inputs of `cli:schema-generated` and `cli:test` (design 1, 2; drive-store delta). Check: `devenv shell -- moon run cli:schema-generated`.
- [x] 3.3 Write a policy, a signed policy and a refusal at version 3, read a policy or a refusal of version 1 or 3 into one row, materialize `v2.ApplyStarted` to no row, and read every example from the pinned set in the drive store's tests (design 3; drive-store delta). Check: `devenv shell -- cargo test -p timber --lib profiles::drive_store`.

## 4. The site

- [x] 4.1 Write teams where the site's pages name a gate's approvers, and version 3 where they name the store's policy, signed policy and refusal records (design 3, 4). Check: `devenv shell -- moon run site:build`.

## 5. Boom

- [x] 5.1 Propose through the proposing-claims skill, with this change's design as its provenance, the decision `timber-pins-the-published-schemas-as-an-input-of-its-shell`: timber builds its store's events from `stores/timber` of a commit of `boomdrivedev/schemas` its shell pins, speaks each version that set holds, and keeps no schema or list of its own, with the paths not taken of design 1 (design 1, 2). Check: `boom show timber-pins-the-published-schemas-as-an-input-of-its-shell` answers it proposed.

## 6. The gate

- [x] 6.1 Run the gate's layer and the fast layer over the change. Check: `devenv shell -- moon run ':#check-static'` and `devenv shell -- moon run ':#check-fast'`.
