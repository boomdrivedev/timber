# Tasks

Every command runs inside the devenv shell, as written. The change
amends `the-policy-names-the-artifacts-each-claim-is-asked-of@14d1242893d5`
on boomdrive-design's review of 2026-12-17, and proposes no other claim.

## 1. The check

- [x] 1.1 Tell an artifact's output only where each of its counted provenances that names a build names that one output, with the digest of each. Check: `devenv shell -- moon run core:test`, the test `provenances_that_name_different_outputs_tell_none`.
- [x] 1.2 Ask a verdict of an output's task of each built artifact told as no output the component declares. Check: `devenv shell -- moon run core:test`, the test `an_artifact_told_as_an_undeclared_output_is_asked_every_tasks_verdict`.
- [x] 1.3 Ask it of each built artifact where one of the task's outputs has no artifact told as it. Check: `devenv shell -- moon run core:test`, the test `a_tasks_verdict_is_asked_of_each_where_one_of_its_outputs_is_lacking`.
- [x] 1.4 Count it for a told artifact only carried in the provenances that told it. Check: `devenv shell -- moon run core:test`, the test `a_told_outputs_verdict_counts_only_in_the_provenances_that_told_it`; and `devenv shell -- moon run cli:test` for sluice 0.135.0's move to `beta`.

## 2. The site

- [x] 2.1 Say the three in the self-hosting guide's paragraph on a verdict of an output's task. Check: `devenv shell -- moon run site:build site:test`.

## 3. The claim

- [x] 3.1 Amend `the-policy-names-the-artifacts-each-claim-is-asked-of` with `--amends 14d1242893d5`. Check: `boom show the-policy-names-the-artifacts-each-claim-is-asked-of`.

## 4. The change

- [x] 4.1 Validate the change. Check: `devenv shell -- openspec validate a-verdict-of-an-outputs-task-fails-closed --strict` and `devenv shell -- moon run root:changes`.
- [x] 4.2 Archive the change with `openspec archive a-verdict-of-an-outputs-task-fails-closed`. Check: `devenv shell -- moon run root:specs`.

## 5. The gate

- [x] 5.1 Run the gate's layer over the change. Check: `sluice exec main`. On deneb, `cli:dist-x86_64-linux` and `cli:dist-aarch64-linux` pack nothing and fail, since each is built on its own Linux system on timber's pool by main's gate.
