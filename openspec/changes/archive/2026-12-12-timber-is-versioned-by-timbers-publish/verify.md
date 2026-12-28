# Verify

The verify stage of `timber-is-versioned-by-timbers-publish`, on
`change/timber-is-versioned-by-timbers-publish` at `21f9317c`, cut from
`bolt/timber-is-released-by-its-own-publish` at `8fd95c4`.

**Outcome: the checks pass and the work holds.** The change is archived.

## The repository's checks

`sluice exec bolt/timber-is-released-by-its-own-publish` ran the checks
for what the head touched since `8fd95c4`: **passed, 19 tasks**, results
recorded under their keys for `21f9317`.

`nix:lint`, `nix:typecheck`, `root:format`, `root:lint-actionlint`,
`root:lint-biome`, `root:lint-shellcheck`, `cli:lint`, `cli:typecheck`,
`cli:schema-generated`, `core:lint`, `core:typecheck`,
`conformance:lint`, `conformance:typecheck`, `fakes:lint`,
`fakes:typecheck`, `seams:lint`, `seams:typecheck`, `verify:lint`,
`verify:typecheck`.

## OpenSpec

- `openspec instructions apply --change timber-is-versioned-by-timbers-publish --json`:
  `state: all_done`, each of the 13 tasks done.
- `openspec validate timber-is-versioned-by-timbers-publish --strict`:
  `Change 'timber-is-versioned-by-timbers-publish' is valid`.

## The specs against the work

The scenarios name `check-fast` tasks that the gate does not run, so each
was run as its scenario names it:
`devenv shell -- moon run root:versions root:versions-cases nix:test plugin-claude-code:validate root:marketplace plugin-herdr:manifest`
passed, 6 tasks.

### versioning

| Requirement | Scenario | Held by |
|---|---|---|
| No file of the tree carries timber's version | The tree as it lands | `root:versions` passes: "no file of the tree carries timber's version, and nothing of it makes a version, a tag or a release". `Cargo.lock` gives cargo's `0.0.0` for each crate and is unchanged from `8fd95c4`. |
| | A manifest that gives a version | `root:versions-cases` (15 cases hold) plants a version in `Cargo.toml`'s `[workspace.package]`, the `timber` crate, the plugin's manifest, the marketplace's entry and the herdr manifest; each fails naming the file and the version. |
| The flake's packages name no version | Each system's packages | `nix:test`'s "The packages name no version" in `nix/tests/version.nix`: `default` is named `timber`, gives no `version`, gives `TIMBER_REVISION` the flake's revision; `timber-verify-wasm` gives no `version`. `flake.nix` reads nothing of `Cargo.toml`. |
| CI holds main's binary to the commit it built | The build job | `ci.yml`'s `build` job runs `nix build .#default` and matches `timber --version` to `"timber revision $(git rev-parse HEAD), built by "*`, with no `nix eval`. |
| | A build job that holds the binary to nothing | The case removes that line; `root:versions` fails naming the build job. A planted `nix eval --raw .#default.version` fails too. |
| timber makes no version, tag or release of its own | The workflows and git-cliff's file as they land | The workflows (`ci.yml`, `keyless.yml`, `pages.yml`) run `git tag` only to list, and no `gh release`, `refs/tags/` push or `set-version`. `ci.yml` has no `version`, `binaries` or `release` job and no workflow-wide `concurrency`. `cliff.toml` has `[changelog]` with no `output`, `[git]` with `tag_pattern`, and no `[bump]`. |
| | A workflow that tags, and a changelog for git-cliff to write | The cases plant `git tag "$TAG"`, a tag push, `gh release create "$TAG"`, `set-version.sh`, `output = "CHANGELOG.md"` and `[bump]`; each fails naming the file and the line. |
| Each commit since the newest tag is conventional | The conventional job | `ci.yml`'s `conventional` job runs `convco check` over `$last..HEAD`, `last` the first of `git tag --list 'v*' --sort=-v:refname`, with no `git describe`. |
| | A range that starts elsewhere | The case puts `git describe --tags --abbrev=0` in its place; `root:versions` fails naming the conventional job. |

### claude-code-plugin

| Requirement | Scenario | Held by |
|---|---|---|
| The plugin is installed from the repository's marketplace | The manifests validate | `plugin-claude-code:validate` and `root:marketplace` each print "Validation passed" through `plugins/validate.sh`, which runs the pinned `plugins/claude.sh plugin validate --strict`. |
| | A listed plugin with no manifest | Read from the script, not run: `plugins/check-marketplace.sh` keeps its loop that fails naming each listed plugin whose source holds no `.claude-plugin/plugin.json`, after `validate.sh`. |
| | A manifest that names no version | `plugins/validate.sh` validates a scratch copy whose manifest and entry name `0.1.0`, and removes it; after both tasks, `jq -e 'has("version") \| not' plugins/claude-code/.claude-plugin/plugin.json` exits 0. |

### release-version

Each of its ten requirements is removed, with a reason and a migration.
The work removes what they described: `set-version.sh`,
`release-commit.sh`, `next-version.sh`, `check-next-version.sh` and
`check-release.sh` are gone from `git ls-files`, and `moon.yml` names no
`release:`, `next-version`, `set-version` or `release-commit`. The
archive retires `openspec/specs/release-version/spec.md`.

## The tasks' own checks

- 2.1: `cargo metadata --locked --format-version 1 --no-deps` exits 0;
  no crate's `Cargo.toml` names a version or `version.workspace`.
- 2.4: `plugins/herdr/herdr-plugin.toml` gives `version = "unversioned"`.
- 3.2: `release-preview` exits 0 and prints `## Unreleased` with no
  version heading.
- 4.1: the fixed-string `git grep` over `README.md`, `nix/check.sh`,
  `flake.nix`, `nix/packages`, `nix/tests`, `moon.yml`, `cliff.toml`,
  `devenv.nix` and `.github` finds nothing. No file outside the change
  cites `timbers-own-github-release-tags-a-release-commit` or
  `a-build-takes-its-version-from-its-tree`.
- 5.1: `boom show timber-names-no-version-in-its-tree-and-takes-no-release-commit`
  gives a newest version, `95b9a9957488`, proposed and amending
  `7fd93dc6e4ad`, whose decision names each part of groups 1 to 4: the
  manifests, the flake, CI, the notes, the checks and the pages. It
  waits on the person's acceptance in Boom.

## The archive

A trial of `openspec archive timber-is-versioned-by-timbers-publish --yes`
over a scratch copy of `openspec/` applied the specs: `claude-code-plugin`
1 modified, `versioning` created with 5 added, `release-version` retired
with all 10 removed. `openspec validate --type spec --strict` passes for
`versioning` and `claude-code-plugin` as written.
