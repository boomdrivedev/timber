# Verify: a-timber-release-runs-on-a-runner-with-no-nix

Verified on `change/a-timber-release-runs-on-a-runner-with-no-nix` at
`3af734f8`, cut from `bolt/a-timber-release-runs-without-nix`.

**Verdict: the whole checks fail, so the change is not archived.**
`check-fast` fails at `root:targets`: check-targets.sh reads the line that
task 1.1 added to `check-release.sh` as a build of `timber`. It then
finds `root:release` and `cli:test` building `timber` in one target
folder. Every task is done, the change validates strictly, and the
workflow meets each requirement and scenario of its delta. The change
goes back to its apply stage for the failing check.

## The whole checks

Each layer ran once, as the repository's CLAUDE.md names them, each
through `devenv shell -- moon run ':#<layer>'`, on the branch as it
stood with a clean tree.

| layer | exit | outcome |
|---|---|---|
| `check-static` | 0 | passes: 17 tasks (13 cached), the format, lints and typechecks of every project, `cli:schema-generated` among them |
| `check-fast` | 1 | **fails at `root:targets`**; moon then stopped `root:format` (rustfmt `signal: interrupt`) and `site:build` (`SIGTERM`), so neither has an outcome. Before it stopped, `seams:test` 122, `fakes:test` 8, `core:test` 24 and 605, `conformance:test` 37 and 38, `cli:test` 958 and 54 and `root:specs` 55 passed with none failed, and `root:release`, `root:changes` and `root:lint-actionlint` passed |
| `check-tools` | 0 | passes: `cli:tools`, 185 passed, none failed |

### What fails

`root:targets` (`sh check-targets.sh`) says:

```
check-targets: these tasks build timber in one target folder, target: cli:test root:release
```

check-targets.sh reads the text of each task's command and of each `.sh`
file that the command names. It then takes a line that matches
`cargo +(build|run|test|nextest +run)( [^&|;]*)? -p +<package>` as a
build of that package. `root:release` runs `sh check-release.sh`. Task
1.1 added this line to `check-release.sh`, at line 262:

```sh
names binaries 'cargo build --release --locked -p timber --target "$TARGET"' "builds no binary with cargo"
```

The line is the text that the check looks for in the workflow. It runs
no cargo. But it matches the pattern. `root:release` sets no
`CARGO_TARGET_DIR`, so check-targets puts it in the workspace's
`target`, where `cli:test` builds `timber`. Before this change,
`check-release.sh` named no `cargo build`, and `root:targets` passed.

Task 1.2's check ran `root:release` and `root:lint-actionlint`, not
`root:targets`, so the apply stage did not see this.

The apply stage chooses the fix. check-targets.sh is copied from
boomdrivedev/flume's (its opening comment). If the fix goes into the
scanner, so that quoted or matched text is not taken as a build, then
flume's copy reads the same way and needs the same fix. If the fix goes
into `check-release.sh`, the check must still hold the workflow to the
cargo build line.

## OpenSpec

- `openspec instructions apply --change a-timber-release-runs-on-a-runner-with-no-nix --json`
  answers `state: all_done`, with all 6 tasks ticked.
- `openspec validate a-timber-release-runs-on-a-runner-with-no-nix --strict`
  answers "Change 'a-timber-release-runs-on-a-runner-with-no-nix' is
  valid" and exits 0.
- Task 1.4's claim is proposed in Boom (`boom show`):
  `timbers-own-github-release-tags-a-release-commit` 079155dfb580,
  which amends the accepted 303422c2cc6a, cites
  `a-timber-release-runs-on-a-runner-with-no-nix` and
  `the-scaffold-is-sluices-and-the-binary-names-its-revision`, and says
  that the binaries job is cargo's with no Nix. Accepting it is the
  person's act.

## The container proof, run again

Task 1.3's proof ran again here, on `3af734f8`. The steps were the
binaries job's Linux steps, for `aarch64-unknown-linux-musl`, in an
`ubuntu:24.04` container on this host. The container had `curl`,
`ca-certificates`, `build-essential`, `cmake`, `clang`, `libclang-dev`
and `musl-tools` from apt. rustup was installed with
`--default-toolchain none`, then `rustup toolchain install` and
`rustup target add` ran. The build was
`cargo build --release --locked -p timber --target aarch64-unknown-linux-musl`.

- The build exits 0.
- `readelf -lW` shows two `LOAD` segments and no `INTERP`.
  `grep -c 'program interpreter'` prints `0`.
- In a fresh `ubuntu:24.04` container, the binary prints
  `timber revision unknown, built by rustc 1.99.1 (58cf8f9c3 2026-10-13) for aarch64-unknown-linux-musl`.
  The revision is `unknown` because `git archive` carries no `.git`. On
  the runner, the checkout's HEAD is the release commit.

## The specs against the work

| requirement | scenario | where the work holds it |
|---|---|---|
| Each release carries Linux binaries that need no Nix | The Linux binaries' targets | `ci.yml` binaries matrix: `x86_64-unknown-linux-musl` on `ubuntu-latest` as `x86_64-linux`, and `aarch64-unknown-linux-musl` on `ubuntu-24.04-arm` as `aarch64-linux`. `musl-tools` is installed `if: runner.os == 'Linux'`. The pack is `tar -czf "timber-${{ matrix.system }}.tar.gz" -C "target/$TARGET/release" timber`. `check-release.sh` requires each `target:`, `system:` and `os: ubuntu-24.04-arm` line, `musl-tools`, and the pack |
| | No Nix in the binaries job | The binaries job has no `install-nix-action`, `nix build`, `nix eval`, `nix shell` or `result/bin`, and `check-release.sh` refuses each one (`lacks`) |
| | A Linux binary that asks for an interpreter | `readelf -lW "target/$TARGET/release/timber" > headers`, then `grep -F 'program interpreter' headers` fails the step. Under the runner's `bash -e`, a `readelf` that fails fails the step. `check-release.sh` requires `readelf -lW` and `program interpreter` |
| | The release waits on every binary | The release job has `needs: [version, binaries]` and runs `gh release create ... timber-*.tar.gz` after `download-artifact` with `merge-multiple`. `check-release.sh` requires both lines |
| The release's binaries are built from the release commit with nothing given | The binaries job | The job runs `sh release-commit.sh "${TAG#v}"` and refuses unless `made` is `$COMMIT`. It runs `rustup toolchain install`, which reads `rust-toolchain.toml` (1.99.1), then `cargo build --release --locked -p timber --target "$TARGET"`. It names no `TIMBER_REVISION`, and the `--version` match is `"timber revision $COMMIT, built by "*)`. `check-release.sh` requires each of these and refuses `TIMBER_REVISION` and `timber ${TAG#v}, revision` |
| | The macOS binary | The matrix builds `aarch64-apple-darwin` on `macos-latest` as `aarch64-darwin` by the same steps, which packs `timber-aarch64-darwin.tar.gz` |
| A build takes its version from its tree alone | Nothing hands a build a version | `ci.yml` names no `TIMBER_VERSION` and no `--impure`. `flake.nix` has no `getEnv`. `check-release.sh` holds all three |
| | The flake's package names the tree's version | The build job holds `nix eval --raw .#default.version` to `0.0.0`. The version job, after `sh release-commit.sh "${tag#v}"`, holds it to `${tag#v}`. `check-release.sh` requires both version-job lines |

`site/src/content/docs/guides/self-hosting.mdx`, under "The run job's
push", says that the release's Linux binary is static against musl and
needs no Nix (task 1.5). `site:build` was stopped in this run, so the
page has no outcome from it here.

Note, not a failure: `check-release.sh` holds each `target:`, `system:`
and `os:` line by itself, not each pair. It would not see
`x86_64-unknown-linux-musl` moved to another runner. The workflow pairs
them as the scenario says.

## What waits

- The apply stage makes `root:targets` pass with `root:release` still
  holding the binaries job to its cargo build line. Then `check-fast`
  runs whole, `root:format` and `site:build` among it.
- After that, a verify stage runs the checks again and archives the
  change.
- The person accepts `timbers-own-github-release-tags-a-release-commit`
  079155dfb580 in Boom.
