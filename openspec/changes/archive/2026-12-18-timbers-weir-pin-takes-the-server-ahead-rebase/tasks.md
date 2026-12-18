# Tasks

## 1. The pin

- [x] 1.1 In `Cargo.toml`, move `weir-resident`, `weir-schema`, `weir-instance`, `weir-attach` and `weir-bounded` from `966eb7f14525c12def9af3320b90912ef1aa7659` to `c85d94c1c5c51663934381b78efae65daa237460`, and make their comment name `c85d94c1` as the landing of `fix/a-push-that-meets-server-ahead-rebases-and-pushes-again`. Update `Cargo.lock` with `cargo update -p` for each. Check: `git grep -n 966eb7f14525c12def9af3320b90912ef1aa7659 -- ':!openspec/changes/archive'` finds nothing, and weir's workspace names `fc59ceea` of livestore-contrib at `c85d94c1`.
- [x] 1.2 In `nix/git-crates.nix`, give each weir package of `Cargo.lock`, `weir-branch`, `weir-drive-id` and `weir-sign` among them, the revision `c85d94c1` and the hash `nix hash path` takes of weir's tree there. Check: `devenv shell -- moon run nix:typecheck`.

## 2. The code weir's API asks for

- [x] 2.1 In `crates/timber/src/profiles/drive_store/drive/open.rs`, add `LOCAL` as `"local"` and `is_local`, `folders` and `build` as design 1 to 4 give them, give `Opening::new` the schema's builder, and find a drive's `host.toml` by `Attachment::syncs` as design 5 gives it. In `crates/timber/src/bindings/mod.rs` and `conformance.rs`, call `open::is_local`. Check: `devenv shell -- moon run cli:typecheck`.
- [x] 2.2 Give each test's `host.toml` drive the store `timber`, and each test's `CloudSync` `last_answer: None`. Add `a_drive_whose_host_toml_lists_no_store_timber_has_no_backend` to `open.rs`'s tests for the scenario "A host.toml that names the drive and not the store". Check: `devenv shell -- cargo test -p timber --lib -- drive_store bindings`.

## 3. The versions

- [x] 3.1 Compare the versions timber writes at both pins, as design's table gives them. Check: `devenv shell -- moon run cli:schema-generated` finds the committed events are what weir writes.

## 4. The specs

- [x] 4.1 Read the delta spec against what was built. Check: `devenv shell -- openspec validate timbers-weir-pin-takes-the-server-ahead-rebase --strict` and `devenv shell -- moon run root:changes`.
