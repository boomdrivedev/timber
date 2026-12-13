# Design

## Context

See proposal.md for why. Today:

- timber's tree names no version, and its binary names its revision and
  its build. `crates/timber/build.rs` takes the revision from
  `TIMBER_REVISION`, else the checkout's HEAD.
- CI (`.github/workflows/ci.yml`) has the jobs `build`, `fast` and
  `conventional`. No job publishes, tags or releases.
  `root:versions` fails on a workflow line that tags or releases.
- timber's gate (`.config/sluice.toml`) requires `#check-static` alone
  of `bolt/*` and of `main`, on deneb, signed by `sessions`. It names
  no system, no pool and no other signer.
- timber has no `.config/timber.toml`, so its publish would read the
  givens: no component, `beta` on each publish, `stable` bound to
  `beta`.
- `rust-toolchain.toml` names the target `wasm32-unknown-unknown`
  alone, and `root:toolchain` (`check-toolchain.sh`) holds it.
  `devenv.nix` gives bindgen's libclang through nixpkgs'
  `bindgenHook`, since libsqlite3-sys runs bindgen at each build.
- The releases up to `v0.16.1` carry `timber-x86_64-linux.tar.gz`,
  `timber-aarch64-linux.tar.gz` and `timber-aarch64-darwin.tar.gz`,
  each holding `timber`, built by CI's old `binaries` job with cargo
  against musl. timber-action's open change and the site's
  self-hosting guide download `timber-<system>.tar.gz` for Linux.
- timber-action holds no action yet, and timber has no setup command.

sluice's change `sluice-is-versioned-by-timbers-publish` (archived on
`bolt/sluice-is-released-by-timbers-publish`) built the family's
pattern for a tool that releases binaries, in its design decisions 13
to 20. That design owns the pattern. This change takes it for timber,
and departs from it only where timber's claims differ.

The claims that bind this change:

- `timbers-own-github-release-follows-its-stable@2c147a9fe544`
- `timbers-binary-names-its-revision-and-its-build@0961172594e9`
- `a-timber-release-runs-on-a-runner-with-no-nix@333abd580bb6`
- `a-github-release-is-made-only-for-its-versions-tag@36f916baaf92`
- `a-github-release-target-runs-gh-with-a-token-read-at-use@d6398d4cd95e`
- `a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier@fe209f764601`
- `a-publish-with-verdicts-asks-the-build-seam-for-nothing@46d5e8f58815`
- `mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`
- `timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`
- `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`
- `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`
- `no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`
- `plugins-come-from-the-tools-flake@78305fd0bae0`
- `beta-takes-each-landing-and-stable-waits-where-others-take-it@aafdb71b8de2`
- `timber-runs-in-a-ci-job-by-its-own-action@0c68e560ce61`

This change proposes the decision
`timbers-main-gate-builds-its-linux-archives-and-ci-publishes-each-landing`,
which records decisions 1 to 9 below, and a version of
`timber-names-no-version-in-its-tree-and-takes-no-release-commit` that
it causes (decision 10). Both wait for the person's accept.

## Goals / Non-Goals

**Goals:**

- Each landing of `main` that changes what a version of timber is made
  from becomes a version, named and tagged by timber's publish, with
  the two Linux archives that main's gate built.
- `beta` takes each such version, and the GitHub release follows
  `stable`, with those archives as its assets.
- No step of the release builds again what the gate built.
- `root:release` holds the wiring, so a later change cannot break it
  without a check failing.

**Non-Goals:**

- `stable`'s policy. It stays as timber gives it (decision 8).
- The job that applies the installation `github`. timber's setup
  writes it, with `boomdrivedev/timber-action`
  (`timber-runs-in-a-ci-job-by-its-own-action`).
- What runs timber's pool under the open executor and equips its
  toolchain. sluice's pool brings that, and the Migration Plan names it.
- The jobs `build`, `fast` and `conventional`. They run as before, on
  each pull request and each push to `main`.
- A crate's code. One test of the policy file profile is new
  (decision 7).

## Decisions

### 1. timber takes sluice's release pattern

This is sluice's decision 13, the design agent's ruling of 2026-12-12:

- Main's gate builds each archive as the binary tier
  (`a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier`),
  on the tool's Actions pool, on GitHub's runners.
  `boomdrivedev/timber` is public, so the runners cost nothing.
- The pool's run job pushes each build's cache entry to timber's store.
- CI's `publish` job publishes each landing from those entries and
  follows it.

timber departs from sluice's form in three places, each from its own
claims:

- The GitHub release follows `stable`, not `beta`
  (`timbers-own-github-release-follows-its-stable`).
- timber releases the two Linux archives alone (decision 2), so its
  pool has no macOS runner.
- Each archive's task builds in a target folder of its own, since
  timber's `root:targets` fails two tasks that build one binary in one
  folder.

- Not taken: the publish job builds the archives itself. The claim
  asks for the binaries that the gate built, and a publish with
  verdicts builds nothing
  (`a-publish-with-verdicts-asks-the-build-seam-for-nothing`).
- Not taken: the archives built on deneb. deneb's processor is the
  sessions', and deneb builds no Linux binary.

### 2. The archives

The outputs are `timber-x86_64-linux.tar.gz` and
`timber-aarch64-linux.tar.gz`, each holding `timber` alone. These are
the names and the form of the Linux assets of every earlier release.
timber-action and the site's self-hosting guide download them by these
names.

This departs, in its names alone, from the example in
`timbers-own-github-release-follows-its-stable@2c147a9fe544`, which
writes `assets = ["timber-x86_64-linux", "timber-aarch64-linux"]`. An
asset is an output's name, and the consumers download archives.

- Not taken: the bare binaries as outputs. Each consumer would change
  what it downloads, and a binary loses its mode in a GitHub asset.
- Not taken: `timber-aarch64-darwin.tar.gz`. The claims ask for the
  Linux binaries that need no Nix
  (`a-timber-release-runs-on-a-runner-with-no-nix`). A Mac takes timber
  through the flake or Boomdrive's set, and no reader downloads the
  macOS asset. The pool would need a macOS runner for it.

### 3. The dist tasks

`crates/timber/dist.sh <system>` is sluice's `crates/sluice/dist.sh` at
`024439c75`, for timber's one binary and the two Linux systems. It:

1. refuses, naming both systems, where the host's operating system and
   architecture are not the task's, and packs nothing;
2. needs `CARGO_TARGET_DIR`, and builds `cargo build --release --locked
   -p timber --target <target>`, with `x86_64-unknown-linux-musl` or
   `aarch64-unknown-linux-musl`;
3. fails unless the built `timber --version` begins `timber revision `;
4. fails where `readelf -l` finds a program interpreter;
5. packs `timber` alone into `crates/timber/dist/timber-<system>.tar.gz`.

`cli:dist-x86_64-linux` and `cli:dist-aarch64-linux` each run it:

- `CARGO_TARGET_DIR` is `$workspaceRoot/target/dist-<system>`, a
  folder of its own (`root:targets`).
- The output is `dist/timber-<system>.tar.gz`.
- The tag is `check-binary`, as the cloud's archive task is tagged
  (`mains-gate-builds-and-runs-the-control-planes-archive`).
  `.moon/workspace.yml` says what the tag holds. No layer that a person
  runs by hand takes it.
- The inputs are what a version of timber is made from, and the
  script: `/crates/**/*` but `/crates/timber/dist/**/*`, `/schema/**/*`,
  `/Cargo.toml`, `/Cargo.lock`, `/rust-toolchain.toml`, `/.prototools`,
  `/devenv.nix`, `/devenv.lock`, `/plugins/**/*`,
  `/.claude-plugin/**/*`, `/flake.nix`, `/flake.lock` and `/nix/**/*`.
  The plugins and the flake are among them, since the set takes both
  at a version's tag (`plugins-come-from-the-tools-flake`).

`.gitignore` names `/crates/timber/dist/`, and `root:format`'s inputs
leave it out, as they leave out each entry of `.gitignore`.

- Not taken: the component's paths of the crates alone. A change to a
  plugin or to the flake would make no version, and the set would never
  take it.

### 4. The musl toolchain

- `rust-toolchain.toml` lists `x86_64-unknown-linux-musl` and
  `aarch64-unknown-linux-musl` beside `wasm32-unknown-unknown`.
  `check-toolchain.sh` fails unless the pinned Rust has each of the
  three.
- `devenv.nix` gives, on Linux alone, the musl C compiler of the host's
  architecture from `pkgs.pkgsMusl`: `CC_<target>`, `AR_<target>` and
  `CARGO_TARGET_<TARGET>_LINKER`. This is sluice's `devenv.nix` at
  `811d8affb`, whose `check-toolchain.sh` holds the targets too. The cc crate compiles SQLite's C code with it, and cargo
  links the static binary with it. Nothing changes on macOS.
- `bindgenHook` stays. bindgen reads `sqlite3.h` for the target that
  cargo builds.

### 5. timber's gate builds the archives on its pool

`.config/sluice.toml` gains these entries, sluice's decision 15 for
timber's two systems:

- `[systems]`: `macos-arm64`, `linux-x64` and `linux-arm64`.
- `[signers.sessions]` claims `systems = ["macos-arm64"]` alone.
- `[signers.forge]`: `github = { workflow = ".github/workflows/sluice.yml",
  ref = "refs/heads/main" }`.
- `[pools.forge]`: the workflow `.github/workflows/sluice.yml`, the
  signer `forge`, and the runners `linux-x64 = "ubuntu-24.04"` and
  `linux-arm64 = "ubuntu-24.04-arm"`.

`main` requires `#check-static` and the two dist tasks by name, with
`systems = ["macos-arm64"]`, `trust = ["sessions", "forge"]`, and
`systems_for` naming each dist task's system. `bolt/*` does not change.
The comment that cites the ruling of 2026-12-03 for "no cargo build in
any gate" is written again: the slow tests stay out of every gate, and
main's gate runs the binary tier, the archives.

The workflows `sluice.yml` and `sluice-pr.yml` are the ones that
`sluice init actions` writes, run from the host's released sluice
(0.126.0). The run job's own step, between its two `# sluice:` lines,
is sluice's at `2cdd1e225`: it writes timber's bindings, `[store] registry` from
the repository's variable `TIMBER_REGISTRY`, gives the registry the
job's `GITHUB_TOKEN` through a Docker configuration of its own, and runs
`timber push --left --json` in `$SLUICE_CHECKOUT`.

### 6. Main's publish job

`ci.yml` gains sluice's jobs `landing` and `publish`, as sluice's
decision 17 gives them and its `ci.yml` at `9180d672b` holds them:

- `landing` reads the `Sluice-Tested` trailer of the pushed head.
- `publish` needs `landing`, and runs only on a push to `main` whose
  head carries the trailer.
- It is granted `contents: write`, for timber's tag, `id-token:
  write` and `packages: write`. No other job has `id-token`.
- It belongs to `concurrency: { group: timber-publish,
  cancel-in-progress: false }`.
- It checks out the whole history and its tags, installs Nix, and
  writes timber's bindings: the registry from `TIMBER_REGISTRY`,
  `[signing] signer = "main"` and `workflow = "github-actions"`
  (`timber-signs-in-a-ci-job-by-its-workflow-identity`). The drive is
  the variable `TIMBER_DRIVE`.
- It runs `timber publish "$GITHUB_SHA" --json`, reads the version it
  named, and runs `timber follow <version>`. It runs no step of the
  build or of its tests.

Both workflows run timber with `nix run
github:boomdrivedev/timber/v0.16.1`, the newest release, so the push
and the publish are one timber. `root:release` fails where they differ.

This departs, in one case, from
`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`'s
"and cancels none", as sluice's decision 17 does. GitHub keeps one
pending job in a group, and a later push replaces it. The next publish
names a version from every commit since the newest tag, so the replaced
landing's work is in that version. No publish or follow that has
started is cancelled.

- Not taken: timber built from the landed commit runs the publish of
  that commit. A landing that breaks the publish would then refuse its
  own version, and only another landing could mend it.
- Not taken: `boomdrivedev/timber-action`. It applies an installation,
  and is not built.

### 7. timber's policy

`.config/timber.toml` holds:

- `[[component]]` `timber`: its two outputs, its paths (the inputs of
  decision 3), `prefix = "v"`, and `projections` naming `file` for each
  output.
- `[version]`: `features_always_bump_minor = true` and
  `breaking_always_bump_major = false`, the bump that `cliff.toml`'s
  `[bump]` gave. timber's given rule would make timber `1.0.0` at its
  next breaking change.
- `[build.outputs."<output>"] task` for each output.
- `[signers.forge]`: `workflow =
  "https://github.com/boomdrivedev/timber/.github/workflows/sluice.yml@refs/heads/main"`,
  `kinds = ["verdict"]`, and `checks` naming the two tasks.
- `[signers.main]`: `ci.yml`'s identity on `main`, with `kinds =
  ["provenance", "promotion"]`.
- `[acceptance] require`: a verdict of each dist task, by `forge`.
- The installation of decision 8.

The prefix `v` carries on from timber's releases. Their tags, up to
`v0.16.1`, name release commits off `main`. timber orders tags by
version, so the first publish bumps from the newest of them.

The test `timbers_own_policy_reads`, in the policy file profile's
tests, reads the tree's `.config/timber.toml` with `include_str!`. It
holds that timber reads it whole: the component, its two outputs and
their tasks, the installation `github` on `stable`, and `beta` and
`stable` as given. `cli:test` takes `/.config/timber.toml` among its
inputs. The publish runs a released timber, and this test holds the
tree's timber to the same file, so a key that timber refuses fails
before it lands.

### 8. The GitHub release follows stable

`.config/timber.toml` holds `[installations.timber.github]`:

- `channel = "stable"`;
- `runs = { ci = "github-actions" }`;
- `target.github_release`, with `credential = "timber-releases"` and
  `assets` naming both archives.

`stable` stays as timber gives it: bound to `beta`, and moved by a
person's promotion. timber's policy lists no member, so no person's
promotion counts yet, and `stable` does not move. Its policy, `auto` on
the verdict of timber's slower suite
(`beta-takes-each-landing-and-stable-waits-where-others-take-it`, item
2), needs the policy's spelling of a gate
(`every-tools-policy-spells-a-gate-with-require-policy-and-approvers`).
timber's bolt `timber-gates-a-channel-by-require-policy-and-approvers`
brings that spelling, and a later change gives `stable` its policy.

The job that applies the installation is timber's setup's, with
`boomdrivedev/timber-action`. So no new GitHub release of timber is
made until that job exists and `stable` moves. The releases up to
`v0.16.1` stay, and their Linux assets need no Nix.

- Not taken: the GitHub release follows `beta`, as sluice's does. The
  claim names `stable`.
- Not taken: `stable`'s policy written in this change. timber's policy
  language does not yet spell an `auto` move of a bound channel.

### 9. root:release checks the release's wiring

`check-release.sh [<root>]` is sluice's at `1c30b4b7f`, for timber's
files and these requirements. It reads `.config/timber.toml`,
`.config/sluice.toml`, `cli`'s tasks as `moon query tasks` gives them,
`ci.yml` and `sluice.yml`, and holds the spec `releases` to them. It
fails one line `release: <what>` per finding. To sluice's checks it
adds:

- `[version]` gives `breaking_always_bump_major = false`;
- `bolt/*` requires none of the dist tasks;
- the run job's step and the `publish` job run one timber tag;
- the installation `github` follows `stable`, with the credential
  `timber-releases` and each output as an asset.

`check-release-cases.sh` is sluice's at `a6a4f1d77`. It plants each
break of the spec's scenarios in a scratch copy and checks the exit and
the words. The tasks are `root:release` and `root:release-cases`, both
`check-fast`, with the files each reads as inputs.

### 10. versioning

`check-versions.sh` does not change. No line of the `publish` job, of
`sluice.yml` or of `sluice-pr.yml` tags or releases: timber's publish
tags inside the job. The spec `versioning` says so, and its scenario
"The publish job tags through timber alone" holds through
`root:versions` over the tree.

The claim `timber-names-no-version-in-its-tree-and-takes-no-release-commit`
says "timber's CI makes no version, tag or release". This change
proposes its next version, caused by the new decision: no workflow line
of timber's makes a version, a tag or a release, and timber's publish,
in main's CI job, tags each version.

### 11. The pages

- `README.md`'s paragraph on releases says that main's gate builds the
  two Linux archives on timber's pool, that CI's `publish` job publishes
  and follows each landing, and that the GitHub release follows
  `stable`.
- `CLAUDE.md`'s layers table gains `check-binary`, and its sentence on
  the gate says that a bolt's gate requires `check-static` alone and
  main's adds the archives.
- The comments of `ci.yml`, both policies and `moon.yml` cite the claims
  that they rest on.

## Risks / Trade-offs

- [Every landing on `main` waits for the pool's two Linux builds] →
  The builds run at once, each on its own runner. A bolt's gate does
  not wait for them.
- [A musl build that deneb cannot try] → deneb builds no Linux binary.
  The first build is the pool's, in its live trial before the bolt
  lands. The old `binaries` job built the same targets with cargo.
- [bindgen reads the musl target's headers with the flags of
  `bindgenHook`] → `sqlite3.h` needs only the compiler's own headers.
  Where the build fails, the apply stage stops short and names it.
- [No GitHub release until `stable` moves and timber-action exists] →
  The releases up to `v0.16.1` stay, and the family pins tags, which
  timber's publish makes at each version.
- [The first publish reads tags off `main`'s history] → timber orders
  tags by version, and the commits after the newest tag's parent are
  the ones on `main` since that release.
- [The run job holds a registry credential while the combination's
  code runs] → A publish takes an entry only where the pool's signed
  verdict names its build identity. sluice's design takes the same
  trade.
- [A reader downloads `timber-aarch64-darwin.tar.gz` from GitHub's
  latest release] → No reader in the family does. A Mac takes timber
  through the flake.

## Migration Plan

Before the bolt lands on `main`, these must stand. Without them, no
landing on `main` passes its gate, since only the pool runs the dist
tasks. The planner orders them:

1. ops registers `boomdrivedev/timber` with its drive
   (`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity`),
   and sets the repository's variables `TIMBER_DRIVE` and
   `TIMBER_REGISTRY`.
2. ops sets what `sluice init actions` says to set on GitHub: the
   GitHub App's id and key for the sign job.
3. sluice's Actions pool runs live, under the open executor, and equips
   the policy's toolchain
   (`a-pools-runner-holds-the-sandbox-as-the-runs-own-machine@54ff29c383d8`,
   proposed).
4. For the GitHub release only: timber's setup and
   `boomdrivedev/timber-action` exist, the applying host's bindings
   name the credential `timber-releases`, and `stable` moves.

The rollback is a revert of the change. The tags that timber's publish
made stay, and each names a commit of `main`.
