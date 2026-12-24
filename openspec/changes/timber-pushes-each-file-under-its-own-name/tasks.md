# Tasks

Every command runs from the checkout's root as written, one at a time. A
check that names a test passes only when the test ran, never when its
filter matched none. Each new test begins its name with `named_`. "The set
of before" is `Names` of design 1 with the names of `agentplot`. First read
the design's "What a builder checks again".

## 1. The names

- [ ] 1.1 In `crates/timber/src/profiles/store/oci.rs`, replace the constants of timber's own names with the struct `Names` and its two sets (design 1, 2), give `write`, `referrer` and `cache` the set they write, the new one for each caller, and have `read`, `referred`, `cached`, `named`, `is_timbers` and `Referrers::envelopes` choose the set by the manifest's own type. Update the module's tests. Test that each type and annotation is the proposal's, that no write holds `vnd.agentplot.` or `io.github.agentplot.`, that the property tests of manifests, referrers and cache manifests hold for both sets, that `PUT_BEFORE` is still the digest in the set of before, and that an index of the new type with an annotation of before is unreadable, naming the one it lacks. Verify with `sluice exec main -- moon run cli:test-files -- --lib profiles::store::oci::tests::`.
- [ ] 1.2 In `crates/timber/src/profiles/store/oci/published_reader.rs`, have the test's `written` write in the set of before, and say in its comment that the reader of `v0.28.0` reads that set alone; the copied reader does not change (design 6). Verify with `sluice exec main -- moon run cli:test-files -- --lib profiles::store::oci::published_reader::`.

## 2. The layout and the registry find both

- [ ] 2.1 In `crates/timber/src/profiles/store/layout/`, read an attestation's entry by the set of its media type and write the new one. Update `mod.rs`'s and `conformance.rs`'s tests to the new names, keeping the digest of before in `an_index_naming_neither_keeps_the_digest_it_had_before_indexes_named_them`, asked of the set of before. Test the layout-store spec's scenarios "A layout of a published timber" and "An attestation attached again" over a layout written in the set of before. Verify with `sluice exec main -- moon run cli:test-files -- --lib profiles::store::layout::`.
- [ ] 2.2 In `crates/timber/src/profiles/store/registry/mod.rs`, ask for referrers with no type, answer each envelope once, and have `attach_in` ask for the referrer of before too (design 4, 5). Give `stub.rs` a behaviour that serves the referrers API and filters by the type a request names. Test each scenario of the registry-store spec's first two added requirements, with the referrers API and with the tag, and that a carry into a name's repository takes both. Verify with `sluice exec main -- moon run cli:test-files -- --lib profiles::store::registry::tests::named_`.
- [ ] 2.3 In the same module's tests, over a stub that holds what the set of before writes, test the scenarios of "A cache entry pushed before is a cache entry" and "A version pushed before is listed and read" (registry-store spec). Verify with `sluice exec main -- moon run cli:test-files -- --lib profiles::store::registry::tests::named_before_`.
- [ ] 2.4 Run the registry module's other tests, and correct each that spells a name of before. Verify with `sluice exec main -- moon run cli:test-files -- --lib profiles::store::registry::`.

## 3. A copy keeps its digest

- [ ] 3.1 In `crates/timber-seams/src/store.rs`, give `Store` the method `put_copy(&self, manifest, digest)`, with no default (design 3), and in `crates/timber-fakes/src/store.rs` give the fake it as an operation of its own, `StoreOp::PutCopy`, refusing another digest with `Why::OtherBytes` before it holds anything. Verify with `sluice exec main -- moon run fakes:lint`.
- [ ] 3.2 In `crates/timber-conformance`, give each store the method, count `StoreOp::PutCopy` as a write wherever `StoreOp::PutArtifact` is counted as one, and add the seam-contracts spec's two scenarios of put-copy to the store group in `src/seams/store.rs`, which every store runs. Verify with `sluice exec main -- moon run conformance:test-files -- --test suite the_fake_store_keeps_the_stores_contract`.
- [ ] 3.3 In `crates/timber-core/src/copy.rs`, put each artifact and the index with `put_copy`, and give the stores of the library's own tests the method. Verify with `sluice exec main -- moon run core:test-files -- --lib copy::`.
- [ ] 3.4 In `crates/timber-core/tests/core/`, give each store the method, and correct each test of a carry that expects `StoreOp::PutArtifact`. Verify with `sluice exec main -- moon run core:test-files -- --test core carry::`.
- [ ] 3.5 Give each store in `crates/timber/src` the method: the layout and the registry by design 3, `Unmade` in `profiles/store/mod.rs` passed on, `Unopened` in `bindings/mod.rs` answered as its `put_artifact` is, and the stores of the tests passed on. Test in the layout and in the registry that a manifest of either set is held at its digest, and that one of neither is refused naming both digests with nothing written. Verify with `sluice exec main -- moon run cli:test-files -- --lib named_copy_`.
- [ ] 3.6 Run the store group with its new scenarios over the layout and the stub registry. Verify with `sluice exec main -- moon run cli:test-files -- --lib keeps_the_stores_contract`.
- [ ] 3.7 In `crates/timber/src/profiles/store/`, test the store-copy spec's two scenarios with `timber_core`'s copy: a version in a layout written in the set of before, copied into the stub registry, and an index with an annotation that timber does not read. Verify with `sluice exec main -- moon run cli:test-files -- --lib named_version_of_before_`.

## 4. The built binary's tier

- [ ] 4.1 In `crates/timber/tests/end_to_end/registry/mod.rs` and `registry_store.rs`, write the new names in `cache_manifest` and `ENVELOPE`, and give the live tests' stores under `live/` the method `put_copy`. Verify with `sluice exec main -- moon run cli:test-files -- --features tools --test end_to_end another_tools_referrer_is_not_answered_and_is_left`.
- [ ] 4.2 In `registry_store.rs`, add `named_before_reads_from_a_real_registry`: an index, an artifact, a referrer and a cache manifest in the names of before, written out in the test apart from the profile's own form, pushed to zot and to the reference distribution by HTTP, then read, listed and resolved through the store. Verify with `sluice exec main -- moon run cli:test-files -- --features tools --test end_to_end named_before_reads_from_a_real_registry`.
- [ ] 4.3 Lint what the end-to-end program holds, which Clippy reads only with its feature. Verify with `sluice exec main -- cargo clippy -p timber --all-targets --features tools -- -D warnings`.

## 5. The site

- [ ] 5.1 In `site/src/content/docs/guides/integrations/stores.mdx`, write the new names in place of the three annotations of before, and add a short section with a table of every type and annotation of the proposal and what each is for. Say that timber still reads what an earlier version pushed under `application/vnd.agentplot.timber.` and `io.github.agentplot.timber.`, that a copy keeps its digest, and that a timber older than this change reads nothing pushed under the new names, so each computer is updated before the job that publishes. Verify with `sluice exec main -- moon run site:build`.
