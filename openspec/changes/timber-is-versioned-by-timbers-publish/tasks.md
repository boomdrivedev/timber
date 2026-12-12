# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Each command runs from the place's root as the
task writes it. A script that runs git does so in a scratch folder under
`${SLUICE_TMP:-${TMPDIR:-/tmp}}`, with no configuration of the host's
git. Each comment says its point or names the claims it rests on, by the
names design.md gives. A script copied from flume names flume's file and
commit, as `nix/check.sh` names sluice's.

## 1. The flake's packages name no version

- [x] 1.1 `flake.nix`'s `default` takes `name = "timber"` in place of
  `pname` and `version`, keeps `env.TIMBER_REVISION`, and the flake no
  longer reads `Cargo.toml`'s `[workspace.package]`.
  `nix/packages/timber-verify-wasm.nix` takes `name =
  "timber-verify-wasm"` and no `version` argument, and the flake passes
  it none (design decision 3). The opening comments of both files say
  that the packages name no version and the binary names its revision,
  citing `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`
  and `no-file-of-a-tree-carries-a-version`. True when
  `devenv shell -- moon run nix:typecheck` passes.
- [x] 1.2 `nix/tests/version.nix` holds the case "The packages name no
  version" as the spec `versioning` gives it: for each system the flake
  gives, `default`'s `name` is `timber`, it has no `version`, and its
  `env.TIMBER_REVISION` is the tested flake's `rev`, else `dirtyRev`,
  else `unknown`; and `timber-verify-wasm` has no `version`.
  `nix/tests/default.nix` lists the file under `test`.
  `nix/tests/verify-wasm.nix` drops its case "The WebAssembly module is
  at the tree's version" and its read of `Cargo.toml`, and its opening
  comment no longer names the tree's version. True when
  `devenv shell -- moon run nix:test` passes.

## 2. The tree carries no version

- [x] 2.1 `Cargo.toml`'s `[workspace.package]` holds `edition` and
  `license` and no `version`, and no crate under `crates/` holds
  `version.workspace = true`. Its comment says that no file of the tree
  carries timber's version and that timber's publish names it, citing
  `no-file-of-a-tree-carries-a-version`. `Cargo.lock` keeps cargo's
  `0.0.0` for each crate (design decision 1). True when
  `devenv shell -- cargo metadata --locked --format-version 1 --no-deps`
  exits 0 and `git diff --exit-code Cargo.lock` shows no change.
- [x] 2.2 `plugins/validate.sh <folder>` is boomdrivedev/flume's at
  `450ee442`, for timber's plugins (design decision 7): it validates a
  scratch copy of the plugin, or of the marketplace with each plugin
  folder it lists, whose manifests and entries that name no version
  name `0.1.0`, by `plugins/claude.sh plugin validate --strict`, and
  removes the copy as it ends. `plugins/claude-code/.claude-plugin/plugin.json`
  names no version. `plugin-claude-code:validate` runs `../validate.sh .`,
  with `/plugins/validate.sh` among its inputs. True when
  `devenv shell -- moon run plugin-claude-code:validate` passes and
  `jq -e 'has("version") | not' plugins/claude-code/.claude-plugin/plugin.json`
  exits 0.
- [x] 2.3 `plugins/check-marketplace.sh` validates the marketplace
  through `plugins/validate.sh`, and its comment says why.
  `root:marketplace` takes `/plugins/validate.sh` among its inputs. True
  when `devenv shell -- moon run root:marketplace` passes.
- [x] 2.4 `plugins/herdr/herdr-plugin.toml` gives `version =
  "unversioned"` (design decision 2). `plugins/herdr/tests/manifest.sh`
  keeps `version` among the keys herdr requires. True when
  `devenv shell -- moon run plugin-herdr:manifest` passes.

## 3. timber makes no version, tag or release

- [x] 3.1 `.github/workflows/ci.yml` holds the jobs `build`, `fast` and
  `conventional`, and no `version`, `binaries` or `release` job and no
  workflow-wide `concurrency` (design decision 4). The `build` job runs
  `nix build .#default` and its check that `timber --version` begins
  `timber revision $(git rev-parse HEAD), built by `, and no `nix eval`
  of the package's version. The opening comment and the `conventional`
  job's comment say that timber's publish names and tags each version,
  that timber's CI makes none, and that a tag of timber's publish names
  a commit of `main`. True when
  `devenv shell -- moon run root:lint-actionlint` passes.
- [x] 3.2 `cliff.toml` keeps `[changelog]`, with no `output`, and `[git]`
  with its `tag_pattern`, and holds no `[bump]`. Its opening comment says
  that timber's publish renders timber's notes under it, that it names
  no output so timber takes no release commit, and that timber's version
  rule gives the bump, citing
  `a-versions-notes-are-rendered-by-the-version-rules-tool` and
  `a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`.
  `devenv.nix`'s `release-preview` runs `git cliff --unreleased --strip
  all`, and its description and comment say that it shows the notes
  since the newest tag and that timber's publish names the version; the
  comment that says git-cliff releases from the conventional commits
  says that timber's publish names versions from them (design decision
  5). True when `devenv shell -- release-preview` exits 0 and prints no
  version heading.
- [x] 3.3 `check-versions.sh [<root>]` is boomdrivedev/flume's at
  `af6fa276`, for timber's files, with the two checks of `ci.yml`'s
  `build` and `conventional` jobs that design decision 6 gives. It fails
  with one line for each finding, naming the file, and passes over the
  tree. `root:versions` runs it, tagged `check-fast`, with its inputs:
  `Cargo.toml`, each crate's `Cargo.toml`, the plugin's manifest, the
  marketplace, the herdr manifest, `cliff.toml`,
  `.github/workflows/**/*`, the script, `devenv.nix` and `devenv.lock`.
  Its comment in `moon.yml` names `no-file-of-a-tree-carries-a-version`
  and `a-versions-tag-names-the-commit-that-main-landed`. True when
  `devenv shell -- moon run root:versions` passes.
- [x] 3.4 `check-versions-cases.sh` is flume's at `65ea091a`, for
  timber's files: it plants each break of the spec `versioning`'s
  scenarios in a scratch copy of the files `root:versions` reads, runs
  `check-versions.sh` over the copy, and fails naming each case that
  passed or whose words do not name the file. `root:versions-cases`
  runs it, tagged `check-fast`, with its inputs and the script. True
  when `devenv shell -- moon run root:versions-cases` passes.
- [x] 3.5 `set-version.sh`, `release-commit.sh`, `next-version.sh`,
  `check-next-version.sh` and `check-release.sh` are gone, with the
  tasks `root:release` and `root:next-version` and their comments in
  `moon.yml` (design decision 6). True when
  `git ls-files -- set-version.sh release-commit.sh next-version.sh check-next-version.sh check-release.sh`
  prints nothing and
  `git grep -n -e 'release:' -e 'next-version' -e 'set-version' -e 'release-commit' -- moon.yml`
  finds nothing.

## 4. The pages name the rules that hold

- [x] 4.1 `README.md` loses the rows of `set-version.sh` and
  `release-commit.sh`, and its paragraph on releases says that timber's
  publish names and tags each version from the Conventional Commits,
  that timber's tree names none, and that `release-preview` shows the
  notes since the newest tag. `nix/check.sh`'s comment says that the
  tree names no version. No file of the tree but the archive cites
  `timbers-own-github-release-tags-a-release-commit` or
  `a-build-takes-its-version-from-its-tree` (design decision 8). True
  when
  `git grep -n -F -e timbers-own-github-release-tags-a-release-commit -e a-build-takes-its-version-from-its-tree -e set-version -e release-commit.sh -e 0.0.0 -- README.md nix/check.sh flake.nix nix/packages nix/tests moon.yml cliff.toml devenv.nix .github`
  finds nothing: fixed strings, since as a pattern `0.0.0` matches
  hashes and store paths, and `release-commit.sh`, since `cliff.toml`
  cites `a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`.

## 5. The claim says what was built

- [ ] 5.1 The claim
  `timber-names-no-version-in-its-tree-and-takes-no-release-commit`,
  which the propose stage proposed from design.md, says what the tasks
  built. Where a task departed from design.md, a new version of the
  claim, proposed with `boom propose --amends`, says how and why. True
  when `boom show timber-names-no-version-in-its-tree-and-takes-no-release-commit`
  gives a newest version whose decision names each part that groups 1
  to 4 built.
