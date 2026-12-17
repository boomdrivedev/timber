# Tasks

Every command runs inside the devenv shell, as written. The change
drafts a new version of
`the-policy-names-the-artifacts-each-claim-is-asked-of`, on
boomdrive-design's ruling of 2026-12-17, and proposes no other claim.

## 1. The verdict's signature

- [x] 1.1 In the workflow half, tell a signature whose material carries a bundle under `bundle` by that bundle, every byte as sluice wrote it, where its envelope is the one the signature signs, and refuse it otherwise. Define the key once there, and write the sluice reader's bundle under it. Check: `devenv shell -- moon run verify:test cli:test`, the tests `each_pool_record_of_sluices_landing_is_forges_run_on_main` and `a_bundle_carried_beside_another_payload_is_refused`.
- [x] 1.2 Keep sluice 0.135.0's two pool records of the combination 5307e627, byte for byte from `refs/sluice/runs/forge`, under the sluice landing's fixtures. Check: `devenv shell -- moon run root:format cli:lint cli:typecheck`.

## 2. The check

- [x] 2.1 Tell each artifact's output beside its making, from the counted provenance that tells it built. Check: `devenv shell -- moon run core:test`.
- [x] 2.2 Ask a required verdict whose check is the task the declarations at the landed head name for an output of that output's artifacts alone, and of each built artifact where none is told as that output. Check: `devenv shell -- moon run core:test`, the tests `each_artifact_is_asked_the_verdict_of_its_own_task_alone`, `with_no_provenance_asked_a_tasks_verdict_is_asked_of_each_built_artifact` and `a_tasks_verdict_whose_output_no_artifact_is_told_as_is_asked_of_each`.
- [x] 2.3 Publish sluice 0.135.0's landing over the fakes and follow it to `beta`. Check: `devenv shell -- moon run cli:test`, the tests `a_publish_carries_each_verdict_whole_and_its_link_names_each`, `beta_counts_each_archives_own_verdict_and_takes_sluices_version`, `with_no_provenance_asked_each_archive_is_asked_every_verdict` and `a_version_whose_archives_carry_no_verdict_is_refused_naming_the_archive_and_the_check`.
- [ ] 2.4 Draft the new version of `the-policy-names-the-artifacts-each-claim-is-asked-of` with `--amends 16dcb406d0ae`. Check: `boom show the-policy-names-the-artifacts-each-claim-is-asked-of`.

## 3. timber's policy

- [x] 3.1 Require main's provenance of every artifact in `.config/timber.toml`'s `[acceptance]`, and hold it in `check-release.sh` with a case. Check: `devenv shell -- moon run root:release-cases`, the case "An acceptance that asks no provenance".

## 4. The site

- [ ] 4.1 Say in the signers guide that verify tells a pool's bundle a verdict carries whole, and in the policy guide that a verdict of an output's task is asked of that output's artifact alone. Check: `devenv shell -- moon run site:build site:test`.

## 5. The change

- [ ] 5.1 Validate the change. Check: `devenv shell -- openspec validate a-move-counts-the-verdicts-its-publish-counted --strict` and `devenv shell -- moon run root:changes`.
- [ ] 5.2 Archive the change with `openspec archive a-move-counts-the-verdicts-its-publish-counted`. Check: `devenv shell -- moon run root:specs`.

## 6. The gate

- [ ] 6.1 Run the gate's layer over the change. Check: `sluice exec main`. On deneb, `cli:dist-x86_64-linux` and `cli:dist-aarch64-linux` pack nothing and fail, since each is built on its own Linux system on timber's pool by main's gate.
