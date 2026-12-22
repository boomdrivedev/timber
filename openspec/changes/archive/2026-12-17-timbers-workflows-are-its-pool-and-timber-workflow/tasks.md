# Tasks

One agent works these in order, after reading this change's proposal,
design and specs. Every command runs from the place's root inside
`devenv shell`. Each comment names the claims it rests on, by the names
design.md gives.

## 1. The tasks

- [x] 1.1 In the root `moon.yml`, add the file group `tree`, the tree's
  files that git does not ignore, and read it in `root:format`. Add
  `root:commits`, tagged `check-fast` and `check-static`, with `tree` as
  its inputs and its cache off: convco with `--config .versionrc` over
  the range from the newest `v*` tag by version (design decision 1).
  Check: `moon run root:commits root:format`.
- [x] 1.2 Add `nix:build` to `nix/moon.yml`, tagged `check-flake`
  alone, its cache off: `nix build .#default --print-build-logs`, then
  `timber --version` held to `timber revision $(git rev-parse HEAD),
  built by ` (design decision 2). Check: `moon task nix:build`.

## 2. The workflows

- [x] 2.1 In `ci.yml`, delete the jobs `fast` and `conventional`. The
  job `build` runs `devenv shell -- moon run nix:build`, and each action
  of `build` and `publish` is named by its full commit hash. The header
  says each job's owner. Check: `moon run root:lint-actionlint`.
- [x] 2.2 In `keyless.yml`, replace the Nix and devenv steps with
  `rustup toolchain install` and `moonrepo/setup-toolchain` by its full
  hash with `auto-install: true`, then `moon run cli:keyless` (design
  decision 3). Check: `moon run root:lint-actionlint`.

## 3. The checks

- [x] 3.1 In `check-release.sh`, find the publish job's
  `timber publish` and `timber follow`. In `check-release-cases.sh`,
  give the identity to `build` (design decision 4). Check:
  `moon run root:release root:release-cases`.
- [x] 3.2 In `check-versions.sh`, read the root `moon.yml`'s `commits`,
  `nix/moon.yml`'s `build` and `ci.yml`'s build job's
  `moon run nix:build`. In `check-versions-cases.sh`, copy the two moon
  files and plant the build, the build job and the range cases in them.
  Add both moon files to the inputs of `root:versions` and
  `root:versions-cases`. Check:
  `moon run root:versions root:versions-cases`.

## 4. The words

- [x] 4.1 `CLAUDE.md`'s layers: `check-static` holds the commit check,
  and a row for `check-flake`.

## 5. The gate

- [x] 5.1 `openspec validate timbers-workflows-are-its-pool-and-timber-workflow --strict`.
- [x] 5.2 `moon run ':#check-static'` and the fast layer's tasks that
  this change touches: `root:release`, `root:release-cases`,
  `root:versions`, `root:versions-cases`, `root:specs`,
  `root:changes`.
