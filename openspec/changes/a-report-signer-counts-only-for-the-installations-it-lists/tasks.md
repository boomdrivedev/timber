# Tasks

Every command runs from the repository's top as written, and each test
that a task names is written by that task. The change proposes no claim
(design, decision 8).

## 1. The listing and its one reader

- [x] 1.1 In `crates/timber-seams/src/claim.rs`, add `installations: Option<Vec<String>>` to `NamedSigner`, skipped in JSON where none, and `NamedSigner::may_report` (design, decision 1). Make values of it in `arbitrary.rs`. Test that a listing with a list reads back, that one with none writes no member, and what `may_report` answers for no list, a named installation, another component's of the same name, and a signer without `report`. Check: `devenv shell -- cargo test -p timber-seams a_report_signers_installations`.
- [x] 1.2 Add `installations: None` to every other literal of `NamedSigner`, in each crate and its test programs, as the compiler names them. Check: `devenv shell -- cargo check -p timber --all-targets --all-features`, which builds the library of each crate that holds one; the test programs of the other crates compile at the tasks below that run them.
- [ ] 1.3 In `crates/timber-verify/src/trust.rs`, read `installations` in `signer` as a key of reach, never as the verifier, unreadable naming the table and the key where it is no list of text (design, decision 2). Say so in the module's words and in the words for no verifier and for two. Test a trusted root that names a list, an empty one, one on a signer without `report`, and one of another form. Check: `devenv shell -- cargo test -p timber-verify trust_reads_a_signers_installations`.
- [ ] 1.4 In `crates/timber-verify/src/export.rs`, test that a report's step is judged alike with and without a list on its signer. Check: `devenv shell -- cargo test -p timber-verify a_signers_installations_narrow_no_step`.

## 2. The policy file

- [ ] 2.1 In `crates/timber/src/profiles/policy/file/mod.rs`, check each signer's list in `AtRevision::new` against the kinds and the declared installations, in the order and with the words of design, decision 3, the installation's keys one constant that `resolve` uses too. Test each refusal through acceptance, the channels and the installations; an entry with and without its component; the file with the table of before; and a list on a signer of each of the four forms. Check: `devenv shell -- cargo test -p timber --lib a_signers_installations`.
- [ ] 2.2 In `channel_policy`, list for each report or soak an `after` requires the signers that count for its installation, in the channel's component (design, decision 4). Test two installations with a reporter each, one that nobody may report, and a signer with no list. Check: `devenv shell -- cargo test -p timber --lib an_after_requires_each_report_by_its_installations_signers`.
- [ ] 2.3 In `claims_of`, answer unreadable a soak that names a signer whose list lacks its installation, naming the table, the signer and the installation. Test it, and a soak by a signer that names the installation. Check: `devenv shell -- cargo test -p timber --lib a_soak_by_another_installations_signer`.
- [ ] 2.4 Say the key, its forms, its refusals and what it narrows in the module's words and in its example policy. Check: `devenv shell -- cargo clippy -p timber --lib -- -D warnings`.

## 3. The count

- [ ] 3.1 In `tell_run` of `crates/timber-core/src/verify.rs`, count a report only where its maker's `may_report` holds for the installation and component of its body (design, decision 5). Test in `crates/timber-core/tests/core/verify.rs` that verify lists a report of an installation its signer does not name as made and not counted. Check: `devenv shell -- cargo test -p timber-core --test core a_report_of_an_installation_its_signer_does_not_name`.
- [ ] 3.2 In `newest_of` of `crates/timber-core/src/after.rs`, tell the reports through the reporters that count for the installation alone, with the absent words of design, decision 5. Test in `tests/core/after.rs` the newest report under a list, the same name in another component, the two absent answers, and a listing no profile reads that names another installation. Check: `devenv shell -- cargo test -p timber-core --test core newest_through_the_installations_signers`.
- [ ] 3.3 Test status in `tests/core/status.rs`: staging by `job` and production by `mac`, each having signed a later report of the other's. Check: `devenv shell -- cargo test -p timber-core --test core status_reads_each_installation_through_its_signers`.
- [ ] 3.4 Test `timber follow` in `tests/core/follow.rs`: a channel after an installation that no signer may report is held with those words, and one whose installation's signer reported moves. Check: `devenv shell -- cargo test -p timber-core --test core an_after_counts_its_installations_signers`.
- [ ] 3.5 Test a soak in `tests/core/soak.rs`: a report by a signer that names another installation starts none, and the first by one that names it does. Check: `devenv shell -- cargo test -p timber-core --test core a_soak_starts_at_its_installations_signers_report`.

## 4. Apply's answer

- [ ] 4.1 In `crates/timber-core/src/apply.rs`, add `uncounted` to `Applied`, set where this apply signed a report that does not count, or where the policy cannot say (design, decision 6), and `uncounted: None` to each literal the compiler names. Test in `tests/core/apply.rs` a signer that names another installation, one that names this one, one without `report`, a second apply that signs again, and a second apply that finds a counted report. Check: `devenv shell -- cargo test -p timber-core --test core apply_says_where_its_report_does_not_count`.
- [ ] 4.2 In `crates/timber/src/commands/apply.rs`, print it beneath the report's digest, with the exit unchanged. Test the text and the JSON, and bring the tests of this module whose host may not report to the new line. Check: `devenv shell -- cargo test -p timber --lib commands::apply`.

## 5. The fake and the suite

- [ ] 5.1 In `crates/timber-fakes/src/policy.rs`, narrow the signers of each report an `after` requires by `may_report`. In `crates/timber-conformance/src/seams/policy.rs`, add the scenario `a canary's soak by the signers that count`, over a rig's `soaking` with `any`, `job` and `mac`. Check: `devenv shell -- cargo test -p timber-conformance --test suite the_fake_policy_keeps_the_policys_contract`.
- [ ] 5.2 In `crates/timber/tests/end_to_end/policy_file.rs`, write each reporter's list in its table in the rig's `soaking`. Check: `devenv shell -- cargo test -p timber --features tools --test end_to_end the_policy_group_over_the_policy_file`.

## 6. The site

- [ ] 6.1 In `site/src/content/docs/guides/integrations/signers.mdx`, under what a signer may claim, say what `installations` does, with the staging job and the person's Mac as its example, how an entry is written, what timber refuses, that a signer with no list counts for every installation, and that each host and job takes a timber that knows the key before the policy does. Check: `devenv shell -- moon run site:build`.
