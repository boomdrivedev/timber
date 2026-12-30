# Tasks

One agent works these in order, after reading the proposal, the design and the
specs. Every command runs from the checkout's root as written. A check that
names a test passes only when the test ran, never when its filter matched none.
Each comment in code says its point or names the claim that it rests on. Each
example names `acme/shop`, or timber itself.

## 1. What the build rests on

- [x] 1.1 Read the accepted versions of `a-github-release-is-made-only-for-its-versions-tag`, `a-github-release-target-runs-gh-with-a-token-read-at-use` and `what-a-proofs-reader-says-for-itself`, and see that the branch holds the proof's form with `manifests`. Verify that `boom show a-github-release-is-made-only-for-its-versions-tag | awk '/^other versions:/{exit} {print}' | grep timber-proof.json` prints a line and its first line says accepted, and that `grep -n 'manifests: BTreeMap' crates/timber-seams/src/proof.rs` prints one.

## 2. The channel's moves on the version

- [x] 2.1 In `crates/timber-seams/src/target.rs`, give `Verified` the moves of its channel, set by `with_moves` and read by `moves()`, none where none were given, and give `Target` `keeps_moves` and `keep_moves` with their defaults (design decisions 2 and 4). Test there, `moves_are_carried_as_given_and_none_without`. Verify with `sluice exec main -- moon run seams:test-files -- moves_are_carried_as_given_and_none_without`.
- [x] 2.2 In `crates/timber-core/src/apply.rs` and `proof.rs`, hand the target every move by `with_moves` beside the proof, and hand a version that runs already to a target that keeps its moves. Let the fake target keep them where a test says so. Tests in `crates/timber-core/tests/core/apply.rs`, each named `apply_moves_…`: every move handed over whatever runs; a version that runs handed to a target that keeps moves, with no apply and no tool told; one that cannot, its words in the report's place; and nothing gathered for any other target. Verify with `sluice exec main -- moon run core:test-files -- apply_moves_`.

## 3. The proof in the release

Paths named `mod.rs`, `gh.rs`, `scripted.rs` and `tests.rs` are under
`crates/timber-command/src/profiles/target/github_release/`.

- [x] 3.1 In `mod.rs` and timber's own definition `github_release.toml`, read `proof`, a boolean false where it isn't given, and refuse a `files` that names `timber-proof.json`. Follow it in the definition's tests, the wrong tables and their snapshots, and the wrong definitions that name the code. Test in `tests.rs`, `a_file_named_as_the_proof_is_unreadable_with_nothing_run`, for current, apply and report. Verify with `sluice exec main -- moon run command:test-files -- --lib profiles::target::github_release::tests::a_file_named_as_the_proof_is_unreadable_with_nothing_run`.
- [x] 3.2 In `mod.rs`, let `apply` write `timber-proof.json`, the carried proof with the version's `moves()` in `canonical` JSON, and attach it after the files where the table asks for it (design decisions 1 to 3). Let the code and the adapter bring the proof of a version that runs up to date (design decision 4). Read `isDraft` and `isImmutable` of the release in `gh.rs`; leave an immutable release's proof with one line said, which the adapter adds to the report (design decision 5); and write nothing but the proof on a draft table's release that a person published (design decision 6). Say each in the module's comment. Tests in a module `proofs` of `tests.rs`, one for each scenario of the spec's requirements on what a release holds of the proof; the scenario of a host's own run is `a_release_says_whether_it_is_immutable_and_is_not_where_it_does_not_say` in `gh.rs`. Verify with `sluice exec main -- moon run command:test-files -- --lib profiles::target::github_release::tests::proofs::` and `sluice exec main -- moon run command:test-files -- --lib profiles::target::github_release::gh::tests::a_release_says_whether_it_is_immutable_and_is_not_where_it_does_not_say`.
- [x] 3.3 In `proofs`, test a way back A, B, A twice, each read by `timber_verify::proof::check` with the move to B as the one last taken: `a_way_back_is_taken_from_a_release_that_takes_files` and `a_way_back_is_refused_from_a_release_that_takes_none`, the second with what the apply says. Verify with `sluice exec main -- moon run command:test-files -- --lib profiles::target::github_release::tests::proofs::a_way_back_`.
- [x] 3.4 In `tests.rs`, test `a_proof_that_cannot_be_read_makes_no_release`: the apply is unreadable naming the version's proof and the store's words, and the scripted GitHub was asked nothing. Verify with `sluice exec main -- moon run command:test-files -- --lib profiles::target::github_release::tests::a_proof_that_cannot_be_read_makes_no_release`.
- [x] 3.5 In `crates/timber-command/tests/end_to_end/live/github_release.rs`, let the run by hand set `proof = true`, hand each version its moves, and check that each release holds `timber-proof.json`, which reads as that version's proof. A person runs it, since its token is a file that a person makes (`no-gate-check-needs-a-persons-sign-in`). Verify that it compiles and is clean with `sluice exec main -- moon run command:lint`.

## 4. The check of a downloaded file

- [x] 4.1 In `crates/timber-verify/src/proof.rs`, let the anchors take the reader's files, each a name and a SHA-256, and answer each in `Checked::given` as `matches` or `refused` with its reason; `holds` is true only where each matches (design decision 7). Test in `crates/timber-verify/src/proof/tests.rs`, each named `given_file_…`: right bytes; right bytes under a last move that is refused; other bytes, naming both digests; another file's bytes, naming that file; a name that the version lacks, naming those that it has; one wrong of two; and none given. Verify with `sluice exec main -- moon run verify:test-files -- given_file_`.
- [x] 4.2 There, make a reader's policy of one signer, and tell who signed a proof by what its records name (design decision 8). Test there, each named `one_signer_…`: a workflow's identity; a P-256 key's file; an SSH key's file; a file that holds no key; and the names told of a proof. Verify with `sluice exec main -- moon run verify:test-files -- one_signer_`.
- [x] 4.3 In `crates/timber-command/src/commands/verify.rs` and `verify/proof.rs`, add `--file <FILE>`, any number of times, and `--signer <IDENTITY OR FILE>`, each only with `--proof`. Read each file, absent or unreadable naming it by the path given, and print one line for each in the text and `given` in the JSON. Say in the help that the proof is a release's `timber-proof.json` too. Test in `verify.rs`, each named `proof_file_…` or `proof_signer_…`: exit 0 for the right file, exit 1 for a changed one with the whole text compared, exit 4 for a file and for a proof that are not there; and a signer of each form, both ways given, and neither. Verify with `sluice exec main -- moon run command:test-files -- --lib commands::verify::tests::proof_`.
- [x] 4.4 In `crates/timber-verify/tests/verify/proofs/made.rs`, add the cases of design decision 9, each with `signer` beside `policy`, and write them with `sluice exec main -- cargo run -p timber-verify --example version_proof`. Let the separate reader in `mod.rs` read each, and `crates/timber-command/tests/profiles/proof_cases.rs` give `--signer` and `--file`. In `tests.rs` of the target, hold the asset of a release after a way back to the kept case's bytes, in `the_released_proof_is_the_published_cases`. Verify with `sluice exec main -- moon run verify:test-files -- --test verify proof_cases_`, `sluice exec main -- moon run command:test-files -- --test profiles proof_cases_` and `sluice exec main -- moon run command:test-files -- --lib profiles::target::github_release::tests::the_released_proof_is_the_published_cases`.
- [x] 4.5 In `crates/timber-verify/src/proof/tests.rs`, test a person's move under one signer (design decision 8): `one_signer_takes_no_persons_move_by_another_key`, refused, and `one_signer_leaves_a_persons_move_of_its_own_unchecked`, with `person` among the kinds. Verify with `sluice exec main -- moon run verify:test-files -- one_signer_`.

## 5. What people read

- [x] 5.1 In `site/src/content/docs/guides/integrations/targets.mdx`, under "A GitHub release", add "Checking a download": what to download, the command and where a project gives it, the answer of a right file and of a changed one, which projects get a yes and which `not checked`, what `proof = true` makes public, and an immutable release after a way back. Follow it in the settings, in "What apply checks and runs", in "An Action's release", in the targets' table, in "Checking it with timber" and in the table of the published cases. Follow it in `site/src/content/docs/how-it-works.mdx`, "Verifying a version's proof". Verify with `sluice exec main -- moon run site:build`.
- [x] 5.2 In `README.md`, show the check of a download of `acme/shop`'s, and say that a release carries `timber-proof.json` where its table says `proof = true`; in `plugins/claude-code/skills/setting-up-timber/SKILL.md`, name `proof` among the release's settings, with what it makes public. Verify that `grep -n 'timber-proof.json' README.md plugins/claude-code/skills/setting-up-timber/SKILL.md` prints lines of both; no task may read Markdown (`no-task-reads-markdown`).
- [x] 5.3 In `targets.mdx`, under "Checking a download", say that `--signer` refuses a person's move by another key than the one given, and leaves `person` not checked where the signer given made it. Verify with `sluice exec main -- moon run site:build`.

## 6. The specs and the static checks

- [x] 6.1 Read the delta specs against what was built, and amend each requirement that the build showed wrong. Verify with `sluice exec main -- moon run root:changes`.
- [x] 6.2 Format the files that the change touched with `devenv shell -- treefmt`. Verify with `devenv shell -- treefmt --fail-on-change $(git diff --name-only --diff-filter=d bolt/timber-next...HEAD)`.

## Workflow follow-up

- The whole tests run on the Mac Studio at the branch's head, and the submission is held until they are green there.
- Archive the change once every task is done and the verify stage has passed.
- A person runs `moon run command:github-release` with `TIMBER_TOOLS_GITHUB_RELEASE` set, which proves the asset against github.com.
- Once a release of timber has this change, a person decides on `proof = true` in timber's own policy, and then checks a download of timber on another computer.
