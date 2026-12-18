# Tasks

Every command runs inside the devenv shell, as written. The change
proposes no claim. It follows the accepted
`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`
(points 4 and 5),
`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`,
`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`
and `mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`.

## 1. The check

- [x] 1.1 In `check-release.sh`, read the `publish` job's steps. Require one step, `boomdrivedev/timber-action@<ref>`, at `v<major>`, `v<major>.<minor>.<patch>` or a full 40-hex hash, with the inputs `registry` and `drive`. Name each other step by its uses, name or run, and fail where no step is timber's action. Fail on each `curl`, `sha256sum` or `tar` and each install of Nix that the job's lines hold, comments aside. Drop the reading of `-- publish "$GITHUB_SHA"` and `-- follow "$version"`. Check: `devenv shell -- moon run root:release`, against main's own `ci.yml`.
- [x] 1.2 In `check-release-cases.sh`, add a publish by a released action, which passes. Add a hand-written install, a short hash, no `drive`, and a publish that installs Nix, each failing in its words. Check: `devenv shell -- moon run root:release-cases`.

## 2. The change

- [x] 2.1 Validate the change. Check: `devenv shell -- openspec validate the-release-check-reads-a-publish-by-timbers-action --strict` and `devenv shell -- moon run root:changes`.
- [x] 2.2 Archive the change with `openspec archive the-release-check-reads-a-publish-by-timbers-action`. Check: `devenv shell -- moon run root:specs`.

## 3. The gate

- [ ] 3.1 Run the gate's layer over the change. Check: `sluice exec main`. On deneb, `cli:dist-x86_64-linux` and `cli:dist-aarch64-linux` pack nothing and fail, since each is built on its own Linux system on timber's pool by main's gate.
