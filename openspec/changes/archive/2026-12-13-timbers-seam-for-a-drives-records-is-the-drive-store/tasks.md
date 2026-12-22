# Tasks

Every command runs inside the devenv shell, as written. The commit hook
runs clippy over the whole workspace on what is staged, so the crates'
rename is one commit. Each task keeps every hyphenated name that holds
the word, a claim's name, as it is: `git grep -ohE
'[a-z0-9-]*-keeper[a-z0-9-]*' -- crates plugins site` prints
`timbers-keeper-appends-a-promotion-in-one-commit-of-its-stores-leader`
after it as before.

## 1. The drive store's names and words

- [x] 1.1 Move with `git mv` `crates/timber-seams/src/keeper.rs` to `drive_store.rs`, `crates/timber-fakes/src/keeper.rs` to `drive_store.rs`, `crates/timber-conformance/src/seams/keeper.rs` to `drive_store.rs`, `crates/timber/src/profiles/keeper/` to `profiles/drive_store/`, its `drive/keeper.rs` to `drive/live.rs`, and `crates/timber/src/commands/serve/keeper.rs` to `drive_store.rs`. Rename every name of design 2 and every other identifier, message, test name and comment of the five crates that holds the word, a claim's name kept; show `Seam::DriveStore` as `drive store` (design 3); set `SOCKET` to `drive-store.sock` and `PROTOCOL` to 7, its comment saying that version 7 names the seam `drive_store` (design 4); keep the drive store's profile's mapping of `Seam::DriveStore` to `SourceSeam::Ledger` and back (design 5); and bring the hello's test to 7 (spec deltas: every requirement of the drive store; design 2, 3, 4, 5). Check: `devenv shell -- cargo check --workspace --all-targets --all-features`, `devenv shell -- cargo test -p <crate>` for each of `timber-seams`, `timber-fakes`, `timber-core` and `timber-conformance`, one crate at a time as moon's layers run them and `devenv shell -- cargo test -p timber --lib`.
- [x] 1.2 Bring the path of the generated events to `profiles/drive_store/drive/events/` in `crates/timber/moon.yml`'s `schema-generated` task and comment, `treefmt.nix`'s exclude, and the `schema-generated` example's message and check, so weir alone writes them and nothing formats them (design 2). Check: `devenv shell -- moon run cli:schema-generated` and `devenv shell -- treefmt --fail-on-change crates/timber/src/profiles/drive_store treefmt.nix`.
- [x] 1.3 Bring the herdr plugin to the drive store's words: the status documents to the seam `drive_store`, the frames and `tests/run.sh` to `the drive store (drive, timber_local)` and the drive store's words, and `README.md` and `lib/words.jq`'s comments (herdr-plugin delta; design 3). Check: `devenv shell -- moon run cli:test-files -- --features tools --test end_to_end herdr_documents::`, `devenv shell -- moon run plugin-herdr:test-sh` and `devenv shell -- moon run plugin-herdr:test-dash`.
- [x] 1.4 Write the drive store where the site's pages call the seam the keeper: `guides/integrations/index.mdx`, `guides/integrations/ledgers.mdx`, `guides/integrations/surfaces.mdx`, `guides/self-hosting.mdx` and `roadmap.mdx`, with `drive-store.sock` for the socket (design 2, 4). Check: `devenv shell -- moon run site:build`.
- [x] 1.5 Read every line of the tree that still holds the word. Check: `git grep -n -i keeper -- . ':!openspec/changes'` prints only the Purpose line of `openspec/specs/seam-contracts/spec.md` and the claim names that the hyphenated names' check prints.

## 2. Boom

- [x] 2.1 Withdraw the proposed `timbers-store-names-the-keepers-seam-ledger-in-version-1@380e8d8d747f`, and propose through the proposing-claims skill, with this change's design as its provenance, the decision `timbers-store-names-the-drive-stores-seam-ledger-in-version-1`: a `Refused` event of version 1 names the drive store's seam `ledger`, which the drive store's profile writes and reads as the drive store, with the paths not taken of design 5 (design 5). Check: `boom show timbers-store-names-the-drive-stores-seam-ledger-in-version-1` answers it proposed.

## 3. The gate

- [x] 3.1 Run the gate's layer and the fast layer over the change. Check: `devenv shell -- moon run ':#check-static'` and `devenv shell -- moon run ':#check-fast'`.
