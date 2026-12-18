## Why

timber's gate required `#check-static` alone, and the fast layer, each
crate's unit and seam tests and the tree's fast checks, ran in
`ci.yml`'s `fast` job after a merge, or by hand. That job is gone
(`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`).
The person, 2026-12-17, through boomdrive-planner: "Agents shouldn't be
running by hand. They need to be part of the merge sluice gate and then
they could run by hand using sluice exec." The person's ruling of
2026-12-03 keeps the slow tests out of every gate: "We still want Crew,
Flume, and Sluice running but we do not want the slow tests running
anywhere."

## What Changes

- **Every gate requires the fast layer.** `.config/sluice.toml`'s
  `bolt/*` and `main` each require `#check-fast` beside
  `#check-static`. `main` keeps the archives. No gate requires
  `#check-tools` or a live check's tag.
- **The words.** `.config/sluice.toml`'s comment quotes both rulings.
  `CLAUDE.md` names `check-fast` a layer of the gate and `sluice exec`
  the way to run the gate's layers before a submit. The comments of
  `ci.yml` and of `cli:tools` say the same.
- `root:release-cases` plants its bolt case in the new required list.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `the-gate`: every branch's gate requires `#check-static` and
  `#check-fast`, and `root:commits` is among the static checks.
- `tools-layer`: a bolt's gate runs the static and fast tasks that a
  unit affects.
- `scaffold`: the gate requires the tags `#check-static` and
  `#check-fast`.

## Impact

- `.config/sluice.toml`, `check-release-cases.sh`, `CLAUDE.md`,
  `.github/workflows/ci.yml`, `crates/timber/moon.yml`.
- Each landing runs the fast layer on deneb for the projects it affects:
  the whole layer takes about two minutes.
- Claims kept: `each-gate-requires-the-layers-that-the-changes-risk-tier-asks-for@635eacb32908`.
