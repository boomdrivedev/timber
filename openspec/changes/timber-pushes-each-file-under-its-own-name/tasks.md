# Tasks

Every command runs from the checkout's root as written, one at a time. A
check that names a test passes only when the test ran, never when its
filter matched none. "The set of before" is `Names::BEFORE`, and the new one
`Names::TIMBER` (design 1). `<bolt>` is
`bolt/what-timber-writes-and-signs-has-its-lasting-form`.

## 1. What was pushed before

- [x] 1.1 Check each fact under the design's "What a builder checks again", and correct the design where the code differs. Verify with `sluice exec <bolt> -- moon run root:changes`.
- [x] 1.2 Before the code changes, write what the timber of main puts for one version with a report on its index and one cache entry, in a layout and in the stub registry, to `crates/timber-command/tests/pushed_before/` (design 4), and test in `crates/timber-command/src/profiles/store/pushed_before.rs` that a store over those bytes answers the version, its artifact, its bytes, the report and the cache entry with its moment. Verify with `sluice exec <bolt> -- moon run command:test-files -- --lib profiles::store::pushed_before::`.

## 2. Each write uses the new names

- [ ] 2.1 In `crates/timber-verify/src/index.rs`, list the new set first in `Names::ALL` and say in the comments which set timber writes. Verify with `sluice exec <bolt> -- moon run verify:test-files -- --lib index::tests::`.
- [ ] 2.2 In `crates/timber-command/src/profiles/store/oci.rs`, have `write_at` try the new set first. Move the module's tests to the new set, keeping `PUT_BEFORE` asked of the set of before. Test that no write of an index with every fact, an attestation or a cache entry holds `vnd.agentplot.` or `io.github.agentplot.`. Verify with `sluice exec <bolt> -- moon run command:test-files -- --lib profiles::store::oci::`.
- [ ] 2.3 In `crates/timber-command/src/profiles/store/layout/`, write the new set in `put_artifact` and `attach`. Move `mod.rs`'s and `conformance.rs`'s tests to it, keeping the digest of before in `an_index_naming_neither_keeps_the_digest_it_had_before_indexes_named_them`, asked of the set of before. Test the layout-store spec's scenarios "The types of an artifact and an index", "No name of before is written" and "An attestation's entry". Verify with `sluice exec <bolt> -- moon run command:test-files -- --lib profiles::store::layout::`.
- [ ] 2.4 In `crates/timber-command/src/profiles/store/registry/mod.rs`, write the new set in `put_artifact`, `attach` and `cache`, and correct each test that spells a write of before. Test that a referrer and a cache manifest that the store puts hold no name of before, and the version-causes spec's scenario "Causes under the names of before". Verify with `sluice exec <bolt> -- moon run command:test-files -- --lib profiles::store::registry::`.

## 3. Real registries

- [ ] 3.1 In `crates/timber-command/tests/end_to_end/registry/mod.rs` and `registry_store.rs`, write the new names in `cache_manifest` and `ENVELOPE`, and hold the index, the artifact and the config that the store pushes to each registry to the new types. Verify with `sluice exec <bolt> -- moon run command:test-files -- --features tools --test end_to_end registry_store::`.

## 4. The cloud's reader

- [ ] 4.1 With this build, write an index with its artifacts and a cache entry into a layout in a temporary folder, and run boomdrive-cloud's reader over them (design 5), and hold each name to those of its `version-files.vector.ts`. Stop short where one differs. No task of moon can run it, since the reader is another repository's: verify with the reader's own `fileEntryOf` and `oneLayerOf`, copied to a temporary folder from that repository's main.

## 5. The site

- [ ] 5.1 In `site/src/content/docs/guides/integrations/stores.mdx`, write the new names in place of the three annotations of before, and add a short section with a table of every type and annotation of the proposal and what each is for. Say that timber still reads what an earlier version pushed under `application/vnd.agentplot.timber.` and `io.github.agentplot.timber.`, that a copy keeps its digest, and that a timber older than `v0.36.0` reads nothing pushed under the new names, so each computer is updated before the job that publishes. Verify with `sluice exec <bolt> -- moon run site:build`.
