# Tasks

One agent works these in order, after reading this change's proposal and
its spec. Each command runs from the place's root as the task writes it.
Each comment says its point or names the claims it rests on.

## 1. The flake

- [x] 1.1 `flake.nix`'s package `default` gives `passthru.withVersion`,
  in the form of flume's `nix/packages/flume.nix` at main: it refuses a
  text that is not three release numbers, naming it, and otherwise
  gives a `stdenvNoCC` derivation, `pname = "timber"` and the version,
  that copies the package's files, makes them writable and writes the
  version to `bin/timber.version`. It compiles nothing. The flake's
  opening comment says so, citing
  `a-tool-reads-its-version-from-the-package-that-installed-it` (spec
  versioning: "withVersion writes the version beside the binary"). True
  when `devenv shell -- moon run nix:lint nix:typecheck nix:test root:format`
  passes.
- [x] 1.2 `nix/tests/version.nix` holds the case "withVersion writes the
  version beside the binary": for each system, `withVersion "98.76.54"`
  gives `pname` `timber` and `version` `98.76.54`, its build copies the
  package and writes `98.76.54` to `bin/timber.version` and runs no
  cargo, and `withVersion "0.88"` fails its evaluation. True when
  `devenv shell -- moon run nix:test` passes, and fails over a
  `withVersion` that writes no `bin/timber.version`.

## 2. The pages

- [x] 2.1 `site/src/content/docs/guides/self-hosting.mdx`: each of the
  three steps that installs timber from a release reads the latest
  release's tag with `gh release view`, downloads that tag's archive,
  and writes the tag's version, with no `v`, to
  `$RUNNER_TEMP/timber.version`. The guide says why: a release's archive
  holds no version, and the install that takes it writes the version
  beside `timber`. The module section says that the flake's package
  names no version, and shows `withVersion` with the version of the tag
  taken. True when `devenv shell -- moon run site:build site:test`
  passes.
- [x] 2.2 `README.md` says that an install from a release's archive
  writes `timber.version` beside `timber`, as the flake's `withVersion`
  does. True when `devenv shell -- moon run root:format` passes.

## 3. The spec and the claim

- [x] 3.1 The change's delta spec passes the repository's check of open
  changes, and `openspec validate an-installed-timber-carries-its-version --strict`
  passes. True when `devenv shell -- moon run root:changes` passes.
- [x] 3.2 The decision that timber's installers write `timber.version`
  beside timber's binary, and that the flake's `withVersion` is one of
  them, is proposed to Boom as a claim binding timber, citing
  `a-tool-reads-its-version-from-the-package-that-installed-it` and
  `no-file-of-a-tree-carries-a-version`. True when `boom show` names it
  proposed.
