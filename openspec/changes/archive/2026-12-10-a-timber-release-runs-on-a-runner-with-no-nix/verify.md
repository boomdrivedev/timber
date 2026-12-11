# Verify: a-timber-release-runs-on-a-runner-with-no-nix

Verified on `change/a-timber-release-runs-on-a-runner-with-no-nix` at
`8be5029e`, cut from `bolt/a-timber-release-runs-without-nix`.

**Verdict: the whole checks pass and the work holds, so the change is
archived.** Every task is done, the change validates strictly, and the
workflow meets each requirement and scenario of its delta.

## The whole checks

Each layer ran once, as the repository's CLAUDE.md names them, each
through `devenv shell -- moon run ':#<layer>'`, on the branch as it
stood with a clean tree.

| layer | exit | outcome |
|---|---|---|
| `check-static` | 0 | passes: 17 tasks (13 cached), the format, lints and typechecks of every project, `cli:schema-generated` among them |
| `check-fast` | 0 | passes: 46 tasks (31 cached). `root:targets` says "check-targets: 16 tasks build a binary, each in a target folder of its own". `root:release`, `root:lint-actionlint`, `root:lint-shellcheck`, `root:format`, `root:changes`, `root:toolchain` and `site:build` ran and passed. `root:specs` 55 passed. Tests, none failed: `seams:test` 122, `fakes:test` 8, `core:test` 24 and 605, `conformance:test` 37 and 38, `cli:test` 958 and 54 |
| `check-tools` | 0 | passes: `cli:tools`, 185 passed, none failed |

Task 1.6 made `root:targets` pass. `check-release.sh` names the
package of the binaries job's cargo build line as `$package`, set to
`timber`, so check-targets.sh does not take that line as a build of
`timber` by `root:release`. The check still holds the workflow to
`cargo build --release --locked -p timber --target "$TARGET"`, and a
comment at the line says why. check-targets.sh, copied from
boomdrivedev/flume's, stays as it is, as the design's Risks / Trade-offs
says.

## OpenSpec

- `openspec instructions apply --change a-timber-release-runs-on-a-runner-with-no-nix --json`
  answers `state: all_done`, with all 7 tasks ticked (1.1 to 1.6 and
  2.1).
- `openspec validate a-timber-release-runs-on-a-runner-with-no-nix --strict`
  answers "Change 'a-timber-release-runs-on-a-runner-with-no-nix' is
  valid" and exits 0.
- Task 1.4's claim is proposed in Boom (`boom show`):
  `timbers-own-github-release-tags-a-release-commit` 079155dfb580,
  which amends the accepted 303422c2cc6a, has
  `a-timber-release-runs-on-a-runner-with-no-nix` as its cause and
  `the-scaffold-is-sluices-and-the-binary-names-its-revision` among its
  sources. Accepting it is the person's act.

## The container proof

Task 1.3's proof ran in the apply stage, and the earlier verify ran it
again on `3af734f8`: the binaries job's Linux steps, for
`aarch64-unknown-linux-musl`, in an `ubuntu:24.04` container. The build
exited 0, `readelf -lW` showed no `INTERP` (`grep -c 'program
interpreter'` printed `0`), and in a fresh `ubuntu:24.04` container the
binary printed `timber revision unknown, built by rustc 1.99.1
(58cf8f9c3 2026-10-13) for aarch64-unknown-linux-musl`. The revision is
`unknown` because `git archive` carries no `.git`. Since `3af734f8`
only `check-release.sh` and the change's own files changed, so the
workflow and the build are the ones that proof ran, and it was not run
a third time.

## The specs against the work

| requirement | scenario | where the work holds it |
|---|---|---|
| Each release carries Linux binaries that need no Nix | The Linux binaries' targets | `ci.yml` binaries matrix: `x86_64-unknown-linux-musl` on `ubuntu-latest` as `x86_64-linux`, and `aarch64-unknown-linux-musl` on `ubuntu-24.04-arm` as `aarch64-linux`. `musl-tools` is installed `if: runner.os == 'Linux'`. The pack is `tar -czf "timber-${{ matrix.system }}.tar.gz" -C "target/$TARGET/release" timber`. `check-release.sh` requires each `target:`, `system:` and `os: ubuntu-24.04-arm` line, `musl-tools`, and the pack |
| | No Nix in the binaries job | The binaries job has no `install-nix-action`, `nix build`, `nix eval`, `nix shell` or `result/bin`, and `check-release.sh` refuses each one |
| | A Linux binary that asks for an interpreter | `readelf -lW "target/$TARGET/release/timber" > headers`, then `grep -F 'program interpreter' headers` fails the step. Under the runner's `bash -e`, a `readelf` that fails fails the step. `check-release.sh` requires `readelf -lW` and `program interpreter` |
| | The release waits on every binary | The release job has `needs: [version, binaries]` and runs `gh release create ... timber-*.tar.gz` after `download-artifact` with `merge-multiple`. `check-release.sh` requires both lines |
| The release's binaries are built from the release commit with nothing given | The binaries job | The job runs `sh release-commit.sh "${TAG#v}"` and refuses unless `made` is `$COMMIT`. It runs `rustup toolchain install`, which reads `rust-toolchain.toml`, then `cargo build --release --locked -p timber --target "$TARGET"`. It names no `TIMBER_REVISION`, and the `--version` match is `"timber revision $COMMIT, built by "*)`. `check-release.sh` requires each of these and refuses `TIMBER_REVISION` |
| | The macOS binary | The matrix builds `aarch64-apple-darwin` on `macos-latest` as `aarch64-darwin` by the same steps, which packs `timber-aarch64-darwin.tar.gz` |
| A build takes its version from its tree alone | Nothing hands a build a version | `ci.yml` names no `TIMBER_VERSION` and no `--impure`. `flake.nix` has no `getEnv`. `check-release.sh` holds all three |
| | The flake's package names the tree's version | The build job holds `nix eval --raw .#default.version` to `0.0.0`. The version job, after `sh release-commit.sh "${tag#v}"`, holds it to `${tag#v}`. `check-release.sh` requires both version-job lines |

`site/src/content/docs/guides/self-hosting.mdx`, under "The run job's
push", says that the release's Linux binary is linked static against
musl, loads no library and needs no Nix (task 1.5). `site:build` passed
in `check-fast`.

Note, not a failure: `check-release.sh` holds each `target:`, `system:`
and `os:` line by itself, not each pair. It would not see
`x86_64-unknown-linux-musl` moved to another runner. The workflow pairs
them as the scenario says.

## What waits

- The person accepts `timbers-own-github-release-tags-a-release-commit`
  079155dfb580 in Boom.
- After the landing, the first release run's binaries job passes on all
  three runners, and the release carries `timber-x86_64-linux.tar.gz`
  and `timber-aarch64-linux.tar.gz`. timber-action's change
  `timber-runs-an-environments-apply-as-a-github-action` waits on that
  release.
