# The gate requires check-static alone

## Why

The user's word on 2026-12-03, through afterthought-design and
boomdrive-design's ruling: no test runs in any gate of any boomdrive
kit ("We still want Crew, Flume, and Sluice running but we do not want
the slow tests running anywhere"). Each kit tags exactly its format,
lint and typecheck tasks with the moon tag `check-static`, the same name
in every kit, and every branch policy in its `.config/sluice.toml`
requires `"#check-static"` alone, for the projects a candidate affects.
No test task, no cargo, nix or site build, and no `check-fast`,
`check-tools`, `check-e2e` or `check-full` is in any gate. A flake
evaluation stays only where it builds nothing. The tasks themselves stay,
for agents and people to run by hand.

timber's policy requires `"#check-fast"` and `"#check-tools"` of `main`
and of every bolt, which runs every crate's tests, the profiles' tests
against real tools, and the site's build on every candidate.

## What Changes

- **Each format, lint and typecheck task carries the tag
  `check-static`** beside `check-fast`: `root:format`,
  `root:lint-shellcheck`, `root:lint-actionlint`, `root:lint-biome`,
  `nix:lint`, `nix:typecheck`, and `typecheck` and `lint` of `seams`,
  `core`, `fakes`, `conformance` and `cli`.
- **`bolt/*` and `main` each require `"#check-static"` alone** in
  `.config/sluice.toml`. Their signer, trust, parallelism, batching,
  `flaky`, timeout and remote stay as they are.
- **The layers stay.** Every task keeps its layer's tag, `check-fast`,
  `check-tools` or its own, for agents and people to run by hand.
- The comments of `.config/sluice.toml` and `.moon/workspace.yml`, and
  CLAUDE.md's table of layers, say that the gate requires `check-static`
  alone and runs no test.
- `openspec/config.yaml`'s rule for a task's verification no longer says
  that the gate runs it.
- The specs that say the gate runs a test, a layer or a check of the
  fast layer say instead that the layer runs it, by hand.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `the-gate`: every branch's gate requires `check-static` alone, and
  the tasks tagged `check-static` are the tree's format, lint and
  typecheck tasks.
- `tools-layer`: the tools layer is run by hand, and no gate requires
  it.
- `clause-coverage`: coverage is a check-fast task that the gate does
  not run.
- `registry-store`, `layout-store`, `key-service-signer`,
  `claude-code-plugin`: their store, signer and manifest checks run in
  their layers, by hand, and no longer in the gate.

## Impact

- `.config/sluice.toml`, `.moon/workspace.yml`, `moon.yml`,
  `nix/moon.yml` and each crate's `moon.yml`.
- `CLAUDE.md` and `openspec/config.yaml`: words only.
- No code changes, and no clause of the statement.
- The Purpose of `tools-layer` ("so a profile proven against the real
  thing is proven on every landing") and of `clause-coverage` ("checked
  in the gate on every run"), and the title of `herdr-plugin`'s scenario
  "The gate checks the plugin", whose own words run `check-fast`, no
  longer hold as written. A delta changes a requirement's text and keeps
  its scenarios' titles, and changes no Purpose, so they are left as
  they are.
- Departs from the claims
  `a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier`,
  which has a bolt's gate run the unit and seam tiers and main's add the
  binary tier, and `the-gate-validates-specs-strictly`, since
  `root:specs` and `root:changes` are neither format, lint nor
  typecheck. `tools-at-their-pinned-versions` is no longer checked in a
  gate, since `root:toolchain` and `site:toolchain` are not static
  checks. The user's word of 2026-12-03 is newer than each; the claims
  are boomdrive-design's to supersede.

## Out of scope

- `.github/workflows/ci.yml`'s fast job, which runs `check-fast` on
  GitHub's runners: it is no sluice gate, and the brief changes only
  what sluice requires.
- A test that pins timber's own policy: timber has none, and this change
  adds no check beyond the tags.
