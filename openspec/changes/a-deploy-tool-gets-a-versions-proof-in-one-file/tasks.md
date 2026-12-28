# Tasks

Each new test's name begins with the last word of its filter, so the filter
runs it and nothing passes for want of a match. The tests run on the computer
that runs the bolt's tests, and none on the one that builds.

Groups 1 to 5 are one commit, which needs nothing else. Groups 6 and 7 are a
second, which stands on `each-signed-record-names-its-repository-and-component`.
Neither touches a file or calls a function that only the account's ledger brings.

## 1. A store answers the bytes that it holds

- [ ] 1.1 `timber-seams`, `timber-fakes`: `Store::bytes_of`, with no default, and the fake store's answer: the bytes put, or the canonical JSON of a manifest; absent for a digest not held, and refused naming both digests for corrupted bytes. The operation has its own name among the fake's operations, so a test can make it fail alone. Its tests are a new `tests` module of `store.rs`. Check: `sluice exec main -- moon run fakes:test-files -- store::tests::bytes_of_`
- [ ] 1.2 `timber-command`: the layout, the registry and the unmade layout answer `bytes_of`; an index with an annotation that timber does not know is answered in its own bytes by the layout and by the registry over its stub. Check: `sluice exec main -- moon run command:test-files -- --lib bytes_of_`
- [ ] 1.3 Each other `Store` of the workspace passes `bytes_of` on or answers it as it answers `read`: those in the tests of `timber-core`, `timber-conformance` and `timber-command`, and `Unopened` in its bindings. Check: `sluice exec main -- moon run core:lint conformance:lint command:lint`, which compiles them
- [ ] 1.4 `timber-conformance`: the store's group holds a store to the bytes under the digest of an index, of an artifact and of bytes, and to absent for a digest never put, added below the line that the group's list marks. Check: `sluice exec main -- moon run conformance:test-files -- --test suite the_fake_store_keeps_the_stores_contract`, `sluice exec main -- moon run command:test-files -- --lib the_layout_keeps_the_stores_contract` and `sluice exec main -- moon run command:test-files -- --lib the_stub_keeps_the_stores_contract`

## 2. The proof has the form of the records

- [ ] 2.1 `timber-seams`, a new module `proof`: `Bytes` and the reading and writing of envelopes, moved from `timber-verify`'s `followed`, which uses them from there; and `Proof` with `format`, `indexes`, `claims` and `moves`, which refuses another format before it reads the rest, and another member, each by its name, with its round trip through JSON and a snapshot of its text. Check: `sluice exec main -- moon run seams:test-files -- proof::tests::`
- [ ] 2.2 `timber-verify`: `followed::Records` reads and writes the JSON that it did, and reads the `indexes`, `claims` and `moves` of a `Proof` as its own. Check: `sluice exec main -- moon run verify:test-files -- --lib followed::tests::proof_`, in a new `followed/tests.rs`, and `sluice exec main -- moon run command:test-files -- --test profiles followed_channels::each_example_channel_is_one_written_here`
- [ ] 2.3 `timber-seams`: `Verified::with_proof` and `Verified::proof`, absent where none was given, the unread answer where one was, and left out of the JSON where there is none. Check: `sluice exec main -- moon run seams:test-files -- target::tests::verified_proof_`

## 3. An apply gathers the proof and hands it over

- [ ] 3.1 `timber-core`, a new module `proof`: the moves cut from a chain, beginning with the last one to the index that runs, for each scenario of `version-proof`: two moves since, a version that the channel came back to, nothing that runs, a state that cannot be read, and an index of another channel. Check: `sluice exec main -- moon run core:test-files -- --lib proof::tests::moves_`
- [ ] 3.2 `timber-core`, the module `proof`: the index's bytes, and every claim beside the index and beside each artifact, in the index's order, each once, whoever signed it, whatever its kind, and unaltered; any part that cannot be read is the whole answer. Check: `sluice exec main -- moon run core:test-files -- --lib proof::tests::records_`
- [ ] 3.3 `timber-core`: `apply` keeps the chain that its head was read from, gathers the proof after `current` and before it asks a person or tells a tool, and hands it over with the version to the target and to each tool; an unread proof stops no apply, a version that runs already gathers none, and a channel moved while a person decides is gathered anew. Each test that compares what a target or a tool was handed takes the proof. Check: `sluice exec main -- moon run core:test-files -- --test core apply::proof_`
- [ ] 3.4 `timber-conformance`: the core's group for apply holds the proof handed to the target and to one tool, and the unread answer in its place. Check: `sluice exec main -- moon run conformance:test-files -- --test suite the_core_applies_over_the_fakes`

## 4. An apply's runs see the proof

- [ ] 4.1 `timber-command`, `profiles/target/adapter/`: `proof.json` in a folder of the apply's own, written before the first run; `TIMBER_PROOF` for each run of an apply, those by role too, and for no read and no install; the folder gone after an apply that ends well and after one that fails; and an unread proof, or a version with none, answered unreadable with no program run. The stand-ins that make a `Verified` give it a proof, and the module's words name the variable. Check: `sluice exec main -- moon run command:test-files -- --lib profiles::target::adapter::tests::proof_` and `sluice exec main -- moon run command:test-files -- --lib profiles::target::adapter::runs::tests::proof_`
- [ ] 4.2 `timber-command`, `profiles/target/adapter/alchemy.rs`: the deploy sees `TIMBER_PROOF` with the version's other variables, in the test that holds them. Check: `sluice exec main -- moon run command:test-files -- --lib profiles::target::adapter::alchemy::tests::a_stage_alone_is_deployed_and_read_in_the_checkouts_root`
- [ ] 4.3 `site/src/content/docs/guides/integrations/targets.mdx`: `TIMBER_PROOF` in the table under "What a run sees" and in Alchemy's "What the program sees", and a section on the proof that says first that the file never says whom to trust; then its four members with an example, which claims and moves it holds, where the moves begin, and what its reader has to have beside it. Check: `sluice exec main -- moon run site:build`

## 5. A tool's program sees the proof

- [ ] 5.1 `timber-command`, `profiles/tools/program.rs`: the proof written once and named in `TIMBER_PROOF` at `started`, `succeeded` and `failed`, with nothing asked of the store for it, and gone after the telling; unset at `inactive`, and unset with the program run where the apply ended before the proof or could not read it, which the run says once with the reason. Check: `sluice exec main -- moon run command:test-files -- --lib profiles::tools::tests::program_proof_` and `sluice exec main -- moon run command:test-files -- --lib profiles::tools::tests::program_inactive_`
- [ ] 5.2 `site/src/content/docs/guides/integrations/targets.mdx`, the section on a program that tells a tool of a deploy: `TIMBER_PROOF` at each state but `inactive`, and when it is not set. Check: `sluice exec main -- moon run site:build`
- [ ] 5.3 `plugins/claude-code/skills/setting-up-timber/SKILL.md`: `TIMBER_PROOF` among the variables of a tell's program, unset at `inactive`, with the word that the file never says whom to trust. Check: `sluice exec main -- moon run plugin-claude-code:validate`

## 6. `timber verify` checks a proof

- [ ] 6.1 `timber-verify`, a new module `proof`: the moves in the order of their predecessors, with a first one whose predecessor lacks, the start compared with the index given, and a gap, a fork, another channel, repository or component refused. Check: `sluice exec main -- moon run verify:test-files -- --lib proof::tests::moves_`
- [ ] 6.2 `timber-verify`, the module `proof`: the last move judged by `check::head` under the policy given, as counted or refused, for each scenario of `proof-verification` on the last move: a version that counts, a result that lacks, a move to another version and a policy that lists none of the signers. Check: `sluice exec main -- moon run verify:test-files -- --lib proof::tests::last_`
- [ ] 6.3 `timber-verify`, the module `proof`: each claim told as counted, refused or not checked, held to the repository and the component given; a stranger's claim refused with the move counted, an altered one refused, one for another project refused with both addresses, one without the names not checked, and one of an unknown kind passed over. Check: `sluice exec main -- moon run verify:test-files -- --lib proof::tests::claims_`
- [ ] 6.4 `timber-verify`, the module `proof`: a soak, a required check, a bound channel, a landing's results, a key service's key and a person's key that the file does not hold are each named as not checked; the move then does not count, and a refusal beside one is still said. Check: `sluice exec main -- moon run verify:test-files -- --lib proof::tests::unshown_`
- [ ] 6.5 `timber-verify`, the module `proof`: the earlier moves told with their signer or none, with no part in the exit; the time of the last move; and a person's signature named, or plainly none. Check: `sluice exec main -- moon run verify:test-files -- --lib proof::tests::told_`

## 7. The command, and its reference

- [ ] 7.1 `timber-command`, `commands/verify.rs` and `lib.rs`: `--proof` with `--policy-file`, `--repository`, `--component` and `--from`, each refusal of the arguments that `command-line` names, the address in each way that it is written, and no binding made. Check: `sluice exec main -- moon run command:test-files -- --lib commands::verify::tests::proof_asked_`
- [ ] 7.2 `timber-command`, `commands/verify.rs`: the policy file read with each root file from its own folder; the text and the JSON with the three answers apart, a snapshot of each; and the exits 0, 1, 3 and 4, over proofs signed with made-up keys. Check: `sluice exec main -- moon run command:test-files -- --lib commands::verify::tests::proof_answer_`
- [ ] 7.3 `site/src/content/docs/how-it-works.mdx`, beside the check of an export, and the section on the proof in `targets.mdx`: the command with its example, what its reader has to have, what each answer and each exit means, what no file can show and that a copied policy leaves it out, that it says `as of` and never "the newest", and the deploy tool's own steps left: `TIMBER_INDEX` against the index told, and each file's SHA-256 against the one that its build record names. Check: `sluice exec main -- moon run site:build`
- [ ] 7.4 Pick the first commit alone onto `main` with `git merge-tree --write-tree --merge-base=<its parent>`, and then the second onto the result with the commits of `each-signed-record-names-its-repository-and-component`; name each conflict with its file in the last words, or say that there is none. Check: the command's own exit and list of files, since it builds nothing and no moon task has it
