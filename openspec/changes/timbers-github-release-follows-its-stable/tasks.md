# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Each command runs from the place's root as the
task writes it. A script that runs git does so in a scratch folder under
`${SLUICE_TMP:-${TMPDIR:-/tmp}}`, with no configuration of the host's
git. Each comment says its point or names the claims it rests on, by the
names design.md gives. A file copied from sluice names sluice's file and
commit, as `check-targets.sh` names flume's. deneb builds no Linux
binary, so no task here runs a dist task to its end: the pool's live
trial does (design.md, Migration Plan).

## 1. The Linux archives

- [x] 1.1 `rust-toolchain.toml` lists `x86_64-unknown-linux-musl` and
  `aarch64-unknown-linux-musl` beside `wasm32-unknown-unknown`, and its
  comment says that the two are the Linux archives' static targets,
  which main's gate builds on timber's pool (`crates/timber/dist.sh`).
  `check-toolchain.sh` fails unless the pinned Rust has each of the
  three targets, naming the target it lacks, as sluice's does at
  `811d8affb` (design decision 4). True when
  `devenv shell -- moon run root:toolchain` passes and prints each of
  the three targets.
- [x] 1.2 `devenv.nix` gives, on Linux alone, the musl C compiler of the
  host's architecture from `pkgs.pkgsMusl`, as `CC_<target>`,
  `AR_<target>` and `CARGO_TARGET_<TARGET>_LINKER`, in a module of its
  own, as sluice's `devenv.nix` does at `811d8affb`. Its comment says
  that the cc crate compiles SQLite's C code with it and cargo links the
  archive's static binary with it, and that nothing of it is on macOS.
  `bindgenHook` stays (design decision 4). True when
  `devenv shell -- moon run root:format` passes.
- [x] 1.3 `crates/timber/dist.sh <system>` is sluice's
  `crates/sluice/dist.sh` at `024439c75`, for timber: the systems
  `x86_64-linux` and `aarch64-linux` alone, `cargo build --release
  --locked -p timber --target <musl target>` in `$CARGO_TARGET_DIR`, a
  check that `timber --version` begins `timber revision `, a check that
  `readelf -l` finds no program interpreter, and `timber` alone packed
  into `crates/timber/dist/timber-<system>.tar.gz`. Its opening comment
  cites `a-timber-release-runs-on-a-runner-with-no-nix` and
  `a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier`
  (design decision 3). True when
  `devenv shell -- sh crates/timber/dist.sh x86_64-linux` exits non-zero
  on deneb naming `x86_64-linux` and `aarch64-darwin`, with no
  `crates/timber/dist/` made, and
  `devenv shell -- moon run root:lint-shellcheck` passes.
- [x] 1.4 `crates/timber/moon.yml` holds `dist-x86_64-linux` and
  `dist-aarch64-linux`, each `sh crates/timber/dist.sh <system>` from the
  workspace root, with `CARGO_TARGET_DIR` set to
  `$workspaceRoot/target/dist-<system>`, the output
  `dist/timber-<system>.tar.gz`, the tag `check-binary`, and the inputs
  that design decision 3 lists. Their comment says that main's gate
  builds each on its own system on the pool, and that timber's policy
  names the same paths. `.gitignore` names `/crates/timber/dist/`, and
  `root:format`'s inputs leave out `/crates/timber/dist/**`.
  `.moon/workspace.yml`'s comment says that `check-binary` holds the
  archives that main's gate builds on the pool, and that no layer run by
  hand takes it. True when `devenv shell -- moon run root:targets`
  passes, with `cli:dist-x86_64-linux` and `cli:dist-aarch64-linux` each
  in a folder of its own.

## 2. timber's gate builds the archives on its pool

- [x] 2.1 `sluice init actions`, run from the host's sluice, writes
  `.github/workflows/sluice.yml` and `.github/workflows/sluice-pr.yml`,
  kept as it writes them, and `.config/sluice.toml` holds what design
  decision 5 gives: `[systems]`, `[signers.sessions]` claiming
  `macos-arm64` alone, `[signers.forge]`, `[pools.forge]` with its two
  Linux runners, and `main` requiring `#check-static`,
  `cli:dist-x86_64-linux` and `cli:dist-aarch64-linux`, with `systems`,
  `trust` and `systems_for`. `bolt/*` does not change. The file's
  comments say that a bolt's gate requires `check-static` alone and that
  main's gate adds the binary tier, the archives, citing
  `a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier@fe209f764601`.
  Where `sluice init actions` refuses or writes names other than these,
  stop short and say what it wrote. True when
  `devenv shell -- moon run root:lint-actionlint` passes and
  `devenv shell -- taplo check .config/sluice.toml` exits 0.
- [x] 2.2 The run job of `sluice.yml` holds, between its two `# sluice:`
  lines, sluice's own step at `2cdd1e225`, for timber: where the checks
  left a checkout, it writes timber's bindings with `[store] registry`
  from the repository's variable `TIMBER_REGISTRY`, a Docker
  configuration of its own with the job's `GITHUB_TOKEN`, and runs
  `nix run github:boomdrivedev/timber/v0.16.1 -- push --left --json` in
  `$SLUICE_CHECKOUT`. Its comment cites
  `a-publish-with-verdicts-asks-the-build-seam-for-nothing` (design
  decision 5). True when `devenv shell -- moon run root:lint-actionlint`
  passes.

## 3. timber's policy and its publish

- [x] 3.1 `.config/timber.toml` holds what design decisions 7 and 8 give:
  the component `timber`, `[version]`, `[build.outputs]`, the signers
  `forge` and `main`, `[acceptance]`, and the installation `github` on
  `stable`. Each table's comment names the claims it rests on. The test
  `timbers_own_policy_reads`, in
  `crates/timber/src/profiles/policy/file/tests.rs`, reads the file with
  `include_str!` and holds what the spec `releases` gives in "timber
  reads its own policy". `cli:test`'s inputs add `/.config/timber.toml`.
  True when
  `devenv shell -- moon run cli:test-files -- --lib timbers_own_policy_reads`
  passes and runs that test.
- [ ] 3.2 `.github/workflows/ci.yml` holds the jobs `landing` and
  `publish` of design decision 6, as sluice's `ci.yml` holds them at
  `9180d672b`, for timber: the group `timber-publish`, the variables
  `TIMBER_DRIVE` and `TIMBER_REGISTRY`, and `nix run
  github:boomdrivedev/timber/v0.16.1`. `publish` is the one job with
  `id-token: write`. The jobs `build`, `fast` and `conventional` do not
  change. The opening comment says that the `publish` job publishes and
  follows each landing, that timber's publish tags each version, and
  that no workflow line tags or releases, citing
  `mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406` and
  the departure that design decision 6 names. True when
  `devenv shell -- moon run root:lint-actionlint root:versions` passes.

## 4. root:release holds the wiring

- [ ] 4.1 `check-release.sh [<root>]` is sluice's at `1c30b4b7f`, for
  timber's files, with the checks that design decision 9 adds. It fails
  one line `release: <what>` per finding, and passes over the tree.
  `root:release` runs it, tagged `check-fast`, with its inputs:
  `.config/timber.toml`, `.config/sluice.toml`, `ci.yml`, `sluice.yml`,
  `crates/timber/moon.yml`, `.moon/*.yml`, the script, `devenv.nix` and
  `devenv.lock`. Its comment in `moon.yml` names the spec `releases` and
  `a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier@fe209f764601`.
  True when `devenv shell -- moon run root:release` passes.
- [ ] 4.2 `check-release-cases.sh` is sluice's at `a6a4f1d77`, for
  timber's files: it plants each break of the spec `releases`'s
  scenarios in a scratch copy of the files `root:release` reads, runs
  `check-release.sh` over the copy, and fails naming each case that
  passed or whose words do not name what the scenario names.
  `root:release-cases` runs it, tagged `check-fast`, with
  `root:release`'s inputs and the script. True when
  `devenv shell -- moon run root:release-cases` passes.

## 5. The pages

- [ ] 5.1 `README.md`'s paragraph on releases says that main's gate
  builds the two Linux archives on timber's pool, that CI's `publish`
  job publishes and follows each landing of `main`, and that timber's
  GitHub release follows `stable`. `CLAUDE.md`'s sentence on the gate
  says that a bolt's gate requires `check-static` alone and that main's
  adds the archives on the pool, and its layers table gains
  `check-binary` (design decision 11). True when
  `git grep -n -F -e 'on every branch requires' -- CLAUDE.md` finds
  nothing, and `git grep -n -F -e check-binary -- CLAUDE.md` and
  `git grep -n -F -e 'follows `stable`' -- README.md` each find a line.

## 6. The claims say what was built

- [ ] 6.1 The claim
  `timbers-main-gate-builds-its-linux-archives-and-ci-publishes-each-landing`,
  which the propose stage proposed from design.md, says what the tasks
  built. Where a task departed from design.md, a new version of the
  claim, proposed with `boom propose --amends`, says how and why. True
  when
  `boom show timbers-main-gate-builds-its-linux-archives-and-ci-publishes-each-landing`
  gives a newest version whose decision names each part that groups 1
  to 5 built.
