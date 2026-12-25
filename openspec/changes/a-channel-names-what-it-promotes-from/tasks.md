# Tasks

Every command runs from the checkout's root as written, one at a time. A
check that names a test passes only when the test ran, never when its filter
matched none. Begin the name of each new test with `renamed_key_` or
`length_of_time_`, as its task says. No test reaches the network or the
host's own settings. A formatter runs by itself: `devenv shell -- treefmt
<files>` after each task. Read design.md's "To check again before building"
first, and correct the design where the code has moved.

## 1. A channel promotes from another

- [ ] 1.1 In `crates/timber-verify/src/policy/keys.rs`, add the renamed keys of a table and give `CHANNEL` its one, `bound_to` to `promotes_from`: known, never offered, never listed, found in force with the words of design 2, and written under the new name for an older revision (design 1, 2, 3). Test in its tests module: `bound_to` alone marks a channel's own table; the words with a value, with a value that is no text, and with both names; the walked table with one name and with both, where the old one wins; and that no key left out is answered. Verify with `sluice exec main -- moon run verify:test-files -- --lib policy::keys::tests::renamed_key_`.
- [ ] 1.2 In `crates/timber-verify/src/policy/mod.rs`, let `ChannelTable`, `GIVEN_KEYS`, `laid` and the module's docs know `promotes_from` alone, and let `[acceptance]` and `[layout]` refuse either key in the words of design 2. Write `promotes_from` in `givens.toml`, in `policy/tests.rs` and in the texts of `wrong/` that name `bound_to`, but `acceptance-bound-to-a-channel.toml`, which stays. Add tests of the policy-file spec's scenarios of a renamed key: `bound_to` in force; two channels and an unknown key in one answer; both names; an older revision's binding, and one laid over a given. Verify with `sluice exec main -- moon run verify:test-files -- --lib policy::tests::renamed_key_`.
- [ ] 1.3 Add to `crates/timber-verify/src/policy/wrong/` the cases `a-channel-naming-bound-to.toml`, `bound-to-beside-promotes-from.toml` and `acceptance-promoting-from-a-channel.toml`, and write the snapshots whose words change. Read each changed snapshot. Verify with `sluice exec main -- moon run verify:test-files -- --lib policy::tests::each_wrong_policy_file_answers_as_its_snapshot`.
- [ ] 1.4 Write `promotes_from` in the policy texts of `crates/timber-verify/src/followed/judged/tests.rs`. Verify with `sluice exec main -- moon run verify:test-files -- --lib followed::judged::`.
- [ ] 1.5 In `crates/timber-command/src/profiles/policy/file/tests.rs`, test that the repository's first policy is the first revision that lists a member where that revision names `bound_to` and the head `promotes_from`. Verify with `sluice exec main -- moon run command:test-files -- --lib profiles::policy::file::tests::renamed_key_`.
- [ ] 1.6 In the tests of `crates/timber-command/src/commands/check.rs`, test the policy-check spec's file of two renamed keys, in text and in JSON: one refusal for each key, and none hidden by another. The soak time of that spec's scenario comes with task 2.7. Verify with `sluice exec main -- moon run command:test-files -- --lib commands::check::tests::renamed_key_`.
- [ ] 1.7 Write `promotes_from` in the policy that `crates/timber-command/src/commands/serve/serving_process.rs` writes. Verify with `sluice exec main -- moon run command:test-files -- --lib commands::serve::serving_process::`.
- [ ] 1.8 Write `promotes_from` in the policy of `crates/timber-command/tests/profiles/followed_channels.rs`. Verify with `sluice exec main -- moon run command:test-files -- --test profiles followed_channels::`.
- [ ] 1.9 In `crates/timber-command/tests/end_to_end/policy_file.rs`, write and read `promotes_from` in the rig's policy text. Verify with `sluice exec main -- moon run command:test-files -- --features tools --test end_to_end policy_file::`.
- [ ] 1.10 Write `promotes_from` in the policies of `crates/timber-command/tests/end_to_end/serve.rs`. Verify with `sluice exec main -- moon run command:test-files -- --features tools --test end_to_end serve::`.
- [ ] 1.11 Write `promotes_from` in the policies of `crates/timber-command/tests/end_to_end/herdr_documents.rs`; the documents under `plugins/herdr/tests/docs/` stay as they are, since the JSON does. Verify with `sluice exec main -- moon run command:test-files -- --features tools --test end_to_end herdr_documents::`.
- [ ] 1.12 Write `promotes_from` in the policy that `plugins/herdr/tests/host.sh` writes at line 98. Its own run binds the host's port, so no agent runs it. Verify with `devenv shell -- sh -n plugins/herdr/tests/host.sh` and that `git grep -n 'bound_to = ' -- plugins` finds nothing.
- [ ] 1.13 In `site/src/content/docs/guides/self-hosting.mdx`, write `promotes_from` for each `bound_to`, and say beside `timber check` that a key by the name it had is refused with the new one named, and that an older revision still reads. Verify with `sluice exec main -- moon run site:build`.
- [ ] 1.14 In `plugins/claude-code/skills/setting-up-timber/SKILL.md`, write `promotes_from` among a channel's keys. Verify with `sluice exec main -- moon run plugin-claude-code:validate`.

## 2. A soak time and an access are lengths of time

- [ ] 2.1 Add `weir-duration` to the workspace's dependencies at the revision of design 5, to `crates/timber-seams/Cargo.toml` and to `Cargo.lock`, and its entry with its hash to `nix/git-crates.nix`. Verify with `sluice exec main -- moon run nix:typecheck`.
- [ ] 2.2 In `crates/timber-seams/src/policy.rs`, let `SoakTime` read through it from `1s`, with `BadSoakTime` carrying its words, and let `soak_time` of `arbitrary.rs` draw the five units (design 4, 5). Name its tests `length_of_time_soak_`: a property over the five units, their seconds and their written form, in Rust and in JSON; the property that no other text makes one; and `1h30m`, `0m`, `1.5h`, `048h` and `48`, each with what to write. Verify with `sluice exec main -- moon run seams:test-files -- --lib policy::tests::length_of_time_soak_`.
- [ ] 2.3 In the same file, let `AccessTime` read through it from `1m` to `1h` in whole minutes, with `AccessRefusal` carrying the words (design 5). Name its tests `length_of_time_access_`: `30m`, `60m`, `1h`, `120s` and `3600s` with their minutes; `90s`, with `1m` and `2m` to write; `2h`, `61m`, `1d`, `0m`, `59s` and `01m`. Verify with `sluice exec main -- moon run seams:test-files -- --lib policy::tests::length_of_time_access_`.
- [ ] 2.4 In `crates/timber-verify/src/policy/mod.rs`, put the table and the key before those words for both `soak_time` keys and for `access`, a TOML number handing over its digits, and drop `ACCESS_FORM`. Test each scenario of the policy-file spec's soak time and access, and the older forms at an older revision, with names that begin `length_of_time_`. Verify with `sluice exec main -- moon run verify:test-files -- --lib policy::tests::length_of_time_`.
- [ ] 2.5 Add the cases `a-soak-time-of-two-parts.toml`, `a-soak-time-that-is-a-number.toml` and `agents-access-of-ninety-seconds.toml` to `crates/timber-verify/src/policy/wrong/`, and write the snapshots whose words change, reading each. Verify with `sluice exec main -- moon run verify:test-files -- --lib policy::tests::each_wrong_policy_file_answers_as_its_snapshot`.
- [ ] 2.6 Test in `crates/timber-core/tests/core/soak.rs` that a soak of `90s` holds from its ninetieth second and one of `1w` from its seventh day. Verify with `sluice exec main -- moon run core:test-files -- --test core soak::length_of_time_`.
- [ ] 2.7 Give the file of task 1.6's test its soak time of `1h30m`, a third refusal that names `90m`. Verify with `sluice exec main -- moon run command:test-files -- --lib commands::check::tests::renamed_key_`.
- [ ] 2.8 In `self-hosting.mdx` at "A soak time is" and in the `access` row of `site/src/content/docs/guides/integrations/targets.mdx`, give the five units, each key's least and greatest, and `90m` in place of an hour and a half. Verify with `sluice exec main -- moon run site:build`.

## 3. Lint of the first two groups

- [ ] 3.1 Mend what the lint names in the seams' types. Verify with `sluice exec main -- moon run seams:lint`.
- [ ] 3.2 Mend what the lint names in the parser, for the machine and for WebAssembly. Verify with `sluice exec main -- moon run verify:lint`.
- [ ] 3.3 Mend what the lint names in the binary's crate. Verify with `sluice exec main -- moon run command:lint`.

## 4. The cache expires after a time

This group starts only once boomdrive-design says that the person accepted
the name `expire_after`. Without that word, stop short here with
`flume needs --to design`, saying that groups 1 to 3 are done.

- [ ] 4.1 With the unknown-key change's requirements in `openspec/specs/policy-file/spec.md`, add to this change's delta, as MODIFIED and whole, "A key that timber does not know makes the policy in force unreadable" and "The refusal of an unknown key says what to write": their `[cache]` holds `expire_after`, and the misspelled key is `expire_aftr` (design 7). Verify with `sluice exec main -- moon run root:changes`.
- [ ] 4.2 In `crates/timber-seams/src/policy.rs`, let `Keeping` hold `seconds: u64`, with its JSON (design 6), and follow the compiler's errors in the seams alone. Test the form of thirty days, given, in `length_of_time_keeping_`. Verify with `sluice exec main -- moon run seams:test-files -- --lib policy::tests::length_of_time_keeping_`.
- [ ] 4.3 In `crates/timber-verify`, take `weir-duration`, let `[cache]` hold `expire_after` from `0s`, and give `CACHE` its renamed key `keep_days`, a whole number of days, with the words of design 2. The givens write `expire_after = "30d"`. Test each scenario of the policy-file spec's keeping time, `keep_days = 14` in force and at an older revision, and `keep_days = -1` in both, with names that begin `length_of_time_keeping_`. Verify with `sluice exec main -- moon run verify:test-files -- --lib policy::tests::length_of_time_keeping_`.
- [ ] 4.4 In `crates/timber-verify/src/policy/wrong/`, let `another-key-under-cache.toml` and `keep-days-of-another-form.toml` keep what they show, add `an-expiry-of-two-parts.toml` and `an-expiry-that-is-a-number.toml`, write `expire_after` in `a-fragment-naming-followers-see.givens`, and write the snapshots whose words change, reading each. Verify with `sluice exec main -- moon run verify:test-files -- --lib policy::tests::each_wrong_policy_file_answers_as_its_snapshot`.
- [ ] 4.5 Let the fake policy in `crates/timber-fakes/src/policy.rs` answer thirty days given in seconds. Verify with `sluice exec main -- moon run fakes:lint`.
- [ ] 4.6 In `crates/timber-core/src/prune.rs`, add the keeping time's seconds, and let `tests/core/in_force.rs` hold the new JSON. Test in `tests/core/prune.rs` a keeping time of `36h`, one entry on each side of it, and one of no time at all, with names that begin `length_of_time_`. Verify with `sluice exec main -- moon run core:test-files -- --test core prune::length_of_time_`.
- [ ] 4.7 Verify the answer of the policy in force with its new JSON: `sluice exec main -- moon run core:test-files -- --test core in_force::`.
- [ ] 4.8 In `crates/timber-conformance/src/core/cache.rs`, read the keeping time in seconds. Verify with `sluice exec main -- moon run conformance:lint`.
- [ ] 4.9 In `crates/timber-command/src/render.rs`, add the one text of a keeping time (design 6), and call it from `commands/policy.rs` and `commands/prune.rs`. Test `30d`, `36h`, `90m`, `1s`, `0s` and a week, which is `7d`, in tests that begin `length_of_time_keeping_`. Verify with `sluice exec main -- moon run command:test-files -- --lib length_of_time_keeping_`.
- [ ] 4.10 In `crates/timber-command/tests/end_to_end/prune.rs`, write `expire_after = "7d"` and read `seconds`. Verify with `sluice exec main -- moon run command:test-files -- --features tools --test end_to_end prune::`.
- [ ] 4.11 In `self-hosting.mdx` at "Removing old cache entries" and in `site/src/content/docs/guides/integrations/stores.mdx` at "Keeping cache entries", write `expire_after` and its form. Verify with `sluice exec main -- moon run site:build`.
- [ ] 4.12 In `plugins/claude-code/skills/setting-up-timber/SKILL.md`, write `expire_after`, given `"30d"`. Verify with `sluice exec main -- moon run plugin-claude-code:validate`.
- [ ] 4.13 Mend what the lint names in the parser after this group. Verify with `sluice exec main -- moon run verify:lint`.
- [ ] 4.14 Mend what the lint names in the core after this group. Verify with `sluice exec main -- moon run core:lint`.
- [ ] 4.15 Mend what the lint names in the binary's crate after this group. Verify with `sluice exec main -- moon run command:lint`.

## Workflow follow-up

- The planner places the landing of `boomdrivedev/staging-lib` that changes
  `.config/timber.toml:21` with the timber that its job runs.
- The planner holds what a recorded soak waits for: the cloud's next version
  of timber's `Declared`, with `soak_time_seconds`.
