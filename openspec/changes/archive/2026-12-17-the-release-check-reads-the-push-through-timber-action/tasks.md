# Tasks

Every command runs inside the devenv shell, as written. The change
proposes no claim. The design's ruling of 2026-12-17 rests on the
accepted `a-version-with-one-refused-artifact-is-refused-whole@9f2e272be4b5`.
Refusing the inline push follows from the accepted
`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`.

## 1. The check

- [x] 1.1 In `check-release.sh`, read the run job's steps. Require among the repository's own steps a step of `boomdrivedev/timber-action/push` at any ref, whose `checkout` is the output `checkout` of the job's step of `boomdrivedev/sluice-action`. Fail where the sluice step is missing or has no id, where the push is missing, has no `checkout`, or takes another. Drop the comparison of the push's `TIMBER` with the publish's. Check: `devenv shell -- moon run root:release`, against main's own `sluice.yml`.
- [x] 1.2 In `check-release-cases.sh`, drop "Two timbers". Add a push at another ref, which passes. Add a push with no `checkout`, a `checkout` that is not the sluice step's, no push, and a push that runs timber by hand, each failing in its words. Check: `devenv shell -- moon run root:release-cases`.

## 2. The change

- [x] 2.1 Validate the change. Check: `devenv shell -- openspec validate the-release-check-reads-the-push-through-timber-action --strict` and `devenv shell -- moon run root:changes`.
- [x] 2.2 Archive the change with `openspec archive the-release-check-reads-the-push-through-timber-action`. Check: `devenv shell -- moon run root:specs`.

## 3. The gate

- [x] 3.1 Run the gate's layer over the change. Check: `sluice exec main`.
