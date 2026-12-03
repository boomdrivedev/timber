# Tasks

## 1. The gate requires check-static alone

- [x] 1.1 Tag `root:format`, `root:lint-shellcheck`, `root:lint-actionlint`, `root:lint-biome`, `nix:lint`, `nix:typecheck`, and `typecheck` and `lint` of each crate `check-static` beside `check-fast` (design 1 and 2). Check: `moon query tasks` lists those sixteen tasks under `#check-static` and no other.
- [x] 1.2 `.config/sluice.toml` requires `"#check-static"` alone of `bolt/*` and `main`, nothing else moving, with a comment that quotes the user's word (design 3). Check: `taplo get -f .config/sluice.toml -o json` gives `["#check-static"]` for both branches.
- [x] 1.3 `.moon/workspace.yml`'s comment, CLAUDE.md's table of layers and `openspec/config.yaml`'s rule for a task's verification say that the gate requires `check-static` alone and that the layers are run by hand. Check: `moon run ':#check-static'` passes.
- [x] 1.4 The specs that say the gate runs a test or a layer say that the layer runs it, by hand. Check: `sh check-changes.sh` passes, and `openspec validate the-gate-requires-check-static-alone --strict` passes.
