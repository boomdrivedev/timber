# Design

## Context

See proposal.md for why. The design meets the accepted claim
`a-timber-release-runs-on-a-runner-with-no-nix@333abd580bb6`.

What stands on the branch:

- `.github/workflows/ci.yml` releases each push to main in which
  git-cliff finds a new version. The version job reckons the tag and
  makes the release commit (`release-commit.sh`), the binaries job makes
  it again, holds it to the version job's id, evaluates
  `.#default.version` and runs `nix build .#default` on `ubuntu-latest`,
  `ubuntu-24.04-arm` and `macos-latest`, and the release job tags the
  commit and publishes `timber-<system>.tar.gz`
  (`timbers-own-github-release-tags-a-release-commit`).
- A Nix build links the binary to Nix's glibc, or on macOS to Nix's
  libraries, under `/nix/store`. The assets of v0.11.3 do not run on a
  GitHub-hosted runner, which has no Nix.
- `crates/timber/build.rs` stamps the revision: `TIMBER_REVISION` where
  the flake gives it, else git's HEAD in the checkout. It stamps the
  build as `rustc -V` and the target
  (`timbers-binary-names-its-revision-and-its-build`).
- `check-release.sh`, the `root:release` task, reads each job of the
  workflow for its steps, and holds `flake.nix` to the tree's version.
- Native code that the build compiles: aws-lc-sys, libsqlite3-sys with
  `buildtime_bindgen` (LiveStore's crates turn on rusqlite's `session`),
  libgit2-sys (git2 with no default features, so no TLS and no SSH),
  libz-sys and zstd-sys.

The family already releases binaries that run with no Nix. sluice's
`ci.yml` binaries job builds with cargo on a runner with no Nix: Linux's
static against musl through `musl-tools`, macOS's with the system's
libraries. boom's `release.yml` copies that job, under its claim
`boom-release-binaries-need-no-nix`. sluice builds aws-lc-sys and
libsqlite3-sys with bindgen there, for both musl targets: v0.122.0
carries `sluice-x86_64-linux.tar.gz` and `sluice-aarch64-linux.tar.gz`.

## Goals / Non-Goals

**Goals:**

- Each release's Linux binaries run on any GitHub-hosted Linux runner,
  with nothing installed, and the job that builds them proves it.
- timber's binaries job takes sluice's form, so one design builds the
  family's release binaries.
- A build of the release commit still takes its version from its tree,
  and its binary still names the commit as its revision.

**Non-Goals:**

- The flake's package. Nix hosts and Boomdrive's set still build timber
  from its tag with Nix.
- Building the static binaries on each pull request.
- Signing or attesting timber's own release assets.

## Decisions

### 1. The binaries are cargo's, by sluice's binaries job

The binaries job takes sluice's binaries job whole: its matrix
(`x86_64-unknown-linux-musl` on `ubuntu-latest`,
`aarch64-unknown-linux-musl` on `ubuntu-24.04-arm`,
`aarch64-apple-darwin` on `macos-latest`), `musl-tools` from apt on
Linux, rustup where the runner lacks it, `rustup toolchain install`,
which reads `rust-toolchain.toml`, and `rustup target add "$TARGET"`.
It then runs `cargo build --release --locked -p timber --target
"$TARGET"`, and packs `target/$TARGET/release/timber` as
`timber-${{ matrix.system }}.tar.gz`. sluice's job is the owner of the
form, and timber's workflow comment cites it, as boom's does. This
fulfils `the-scaffold-is-sluices-and-the-binary-names-its-revision`,
whose release workflow is sluice's.

With no Nix on the runner, bindgen finds the runner image's clang and
libclang, which load with the runner's own libstdc++. bindgen asks the
`clang` program where clang's own headers are, such as `stdarg.h`, so a
host with libclang and no `clang` fails to build libsqlite3-sys. The loader failure that
620fd30b fixed was in the devenv shell, not on a bare runner. Each C
dependency builds its bundled source with the `cc` crate, which takes
`musl-gcc` for a musl target. pkg-config refuses a cross target by
default, so libgit2-sys and libz-sys build their bundled copies and do
not link the runner's.

Not taken:

- **A static build by Nix** (`pkgsStatic` or `pkgsCross.musl64`). Its
  job would still run on a runner with Nix, so its run of the binary
  would not show that the binary runs where no Nix is. It would also be
  a second way to build the family's static binaries, with a C
  toolchain for aws-lc-sys and bindgen that only timber uses.
- **The Nix binary, patched** with `patchelf` to the runner's loader.
  It is still built against Nix's glibc, so it fails wherever the
  runner's glibc is older.
- **A cargo build against the runner's glibc.** It runs on the image
  that built it, but not on an older image (`ubuntu-22.04`'s glibc is
  older than `ubuntu-24.04`'s). A static binary runs on each Linux
  runner.

### 2. The release commit stays, and git's HEAD names the revision

The binaries job keeps its first step: `sh release-commit.sh
"${TAG#v}"`, and refuses unless the id is the version job's. cargo
builds in that checkout, so the workspace's version is the release's
(`a-build-takes-its-version-from-its-tree`), and `build.rs` reads the
revision from git's HEAD, the release commit. The job gives no
`TIMBER_REVISION` and no version. The step that runs `timber --version`
keeps its match, `"timber revision $COMMIT, built by "*)`.

This departs from one step of
`timbers-own-github-release-tags-a-release-commit`, whose body says
that the binaries job builds the commit with `nix build .#default`. The
claim's statement still holds. A task proposes a new version of that
claim, whose binaries step is cargo's, with no Nix, and which cites
`a-timber-release-runs-on-a-runner-with-no-nix`.

### 3. The version job holds the flake's package to the release's version

The binaries job held `nix eval --raw .#default.version` to `${TAG#v}`.
With no Nix it cannot. The version job has Nix, and makes the release
commit, so it evaluates the version on that commit and fails unless it
is `${tag#v}`. The flake's package still names the release's version on
its tag.

Not taken: dropping the check. Then a flake that read its version
elsewhere would go unseen until a host built the tag.

### 4. The job proves the binary needs no Nix and no library

The job installs no Nix. So when it runs `timber --version`, it runs on
a runner that has nothing in `/nix/store`. On Linux, it also reads the
binary's program headers with `readelf -lW` into a file, and fails
where they name a program interpreter. A binary with no interpreter
loads no shared library, so it runs on every Linux runner, not only on
the image that built it. The headers are written to a file first, so a
`readelf` that fails fails the step, and is not taken as a binary with
no interpreter.

Not taken: `file` or `ldd`. Their wording for a static-pie binary
differs from one version to the next.

### 5. The assets keep their names

The assets are `timber-x86_64-linux.tar.gz`,
`timber-aarch64-linux.tar.gz` and `timber-aarch64-darwin.tar.gz`, each
holding `timber`, which timber's action reads. The release job does not
change. It needs the binaries job, so no release is made without all
three.

### 6. The proof before landing

No moon task builds the release. The build needs a Linux host with no
Nix, a container runtime and the network, and the gate runs none of
these. So the apply stage runs the job's Linux steps by hand, for
`aarch64-unknown-linux-musl`, in an `ubuntu:24.04` container on this
host. It then runs the binary in a fresh `ubuntu:24.04` container. The
x86_64 target runs the same steps. sluice's releases show that those
steps build the same native crates for that target. The first release
after this change lands proves both targets on GitHub.

## Risks / Trade-offs

- [A C dependency that sluice does not have (libgit2-sys, libz-sys or
  zstd-sys) fails under `musl-gcc`] → The container proof (decision 6)
  builds them before landing. If the release's binaries job fails, it
  releases nothing, and the next landing tries again.
- [The runner image's clang and `musl-tools` are not pinned] → The
  release job is no gate task (`tools-at-their-pinned-versions` binds
  the gate's), and sluice and boom take the same. The Rust is pinned by
  `rust-toolchain.toml`.
- [musl's allocator is slower than glibc's under many threads] →
  timber's commands in a CI job are short and wait on the network and
  the store. sluice takes the same trade.
- [`timber --version` changes its build text to `rustc <version> (...)
  for <target>`] → Nothing parses it. The revision is unchanged.
- [check-targets.sh reads `check-release.sh`'s text of the cargo build
  line, `cargo build ... -p timber`, as a build of timber by
  `root:release`, in the workspace's `target` where `cli:test` builds
  timber] → `check-release.sh` names the package as `$package`, so no
  line of it reads as that build, and it still holds the workflow to the
  whole line. The scanner, copied from boomdrivedev/flume's, stays as it
  is: in shell text it cannot tell a string from a command that
  `sh -c` runs, and it errs toward reading a build, which fails the gate
  rather than passing two tasks in one folder.

## Migration Plan

Nothing on a host changes. The first release after this change lands
carries the new assets. To roll back, revert the workflow and the
check. A release made between the landing and the revert keeps its
assets, since no run deletes an asset.
