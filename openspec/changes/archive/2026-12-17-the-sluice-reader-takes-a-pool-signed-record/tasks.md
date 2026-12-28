# Tasks

Every command runs inside the devenv shell, as written. The change
proposes no claim. It rests on the accepted claims that the design
names, and on boomdrive-design's ruling of 2026-12-17 under
`timber-reads-sluice-and-moon-and-neither-knows-timber@2fee66bb54b3`,
`a-run-record-is-an-in-toto-statement-in-a-dsse-envelope@bdfb16bfbf00`
and `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`.

## 1. The reader

- [x] 1.1 In `dsse.rs`, read a record with a `mediaType` as a Sigstore bundle, and any other record as a bare envelope, as before. From a bundle of `application/vnd.dev.sigstore.bundle.v0.3+json`, read its `dsseEnvelope`, and carry the bundle whole as its one signature's material. `write`, and so `as_written`, gives back a carried bundle's bytes. Check: `devenv shell -- moon run cli:test`, its tests `a_bundle_is_kept_whole` and `both_forms_read_to_the_same_statement`.
- [x] 1.2 Refuse a bundle of another media type, one with no DSSE envelope, and one whose envelope holds other than one signature, each unreadable, naming the record. Check: `devenv shell -- moon run cli:test`, its test `a_malformed_record_is_unreadable_naming_its_ref_and_path`.
- [x] 1.3 Keep the pool's record from `refs/sluice/runs/forge` at bf3c5deb7e76, byte for byte, and the host's envelope that `dsse.rs` held inline, under `crates/timber/src/profiles/landing/sluice/fixtures/`. Exclude the folder from treefmt and biome. Check: `devenv shell -- moon run root:format root:lint-biome cli:lint cli:typecheck`.
- [x] 1.4 Read a real landing that sluice signs with an SSH key as before. Check: `devenv shell -- moon run cli:test-files -- --features tools --test end_to_end landing_sluice`.

## 2. The site

- [x] 2.1 In the landings guide, say that a record is bare from a host or in a Sigstore bundle from a pool, and that a pool's bundle is carried whole. Check: `devenv shell -- moon run site:build site:test`.

## 3. The change

- [x] 3.1 Validate the change. Check: `devenv shell -- openspec validate the-sluice-reader-takes-a-pool-signed-record --strict` and `devenv shell -- moon run root:changes`.
- [x] 3.2 Archive the change with `openspec archive the-sluice-reader-takes-a-pool-signed-record`. Check: `devenv shell -- moon run root:specs`.

## 4. The gate

- [x] 4.1 Run the gate's layer over the change. Check: `sluice exec main`. On deneb, `cli:dist-x86_64-linux` and `cli:dist-aarch64-linux` pack nothing and fail, since each is built on its own Linux system on timber's pool by main's gate.
