# Tasks

One agent works these in order, after reading the proposal, the design and the
specs. Every command runs from the checkout's root as written. A check that
names a test passes only when the test ran, never when its filter matched none.
Each comment in code says its point or names the claim that it rests on. Each
example names `acme/shop`, or timber itself.

## 1. What the build rests on

- [ ] 1.1 Read the accepted versions of `a-github-release-is-made-only-for-its-versions-tag` and `a-github-release-target-runs-gh-with-a-token-read-at-use`, and see that the bolt holds the proof's form with `manifests`. Where one is not so, stop with `flume needs`, naming it. Verify that `boom show a-github-release-is-made-only-for-its-versions-tag | awk '/^other versions:/{exit} {print}' | grep timber-proof.json` prints a line and its first line says accepted, and that `grep -n 'manifests: BTreeMap' crates/timber-seams/src/proof.rs` prints one.

## 2. The channel's moves on the version

- [ ] 2.1 In `crates/timber-seams/src/target.rs`, give `Verified` the moves of its channel from the first to the judged one, set by `with_moves` and read by `moves()`, none where none were given (design decision 2). Test there, `moves_are_carried_as_given_and_none_without`. Verify with `sluice exec main -- moon run seams:test-files -- moves_are_carried_as_given_and_none_without`.
- [ ] 2.2 In `crates/timber-core/src/apply.rs`, hand the target the judged chain by `with_moves` beside the proof. Test in `crates/timber-core/tests/core/apply.rs`, `apply_hands_every_move_of_the_channel_whatever_runs`: a channel with three moves whose installation runs the second hands over three, while the proof's own moves begin as `version-proof` says. Mend the test there that compares the whole version handed over. Verify with `sluice exec main -- moon run core:test-files -- apply_hands_every_move_of_the_channel_whatever_runs`.

## 3. The proof in the release

Paths named `mod.rs` and `tests.rs` are under
`crates/timber-command/src/profiles/target/github_release/`.

- [ ] 3.1 In `mod.rs`, let `apply` write `timber-proof.json` into the folder of its checksum files, the carried proof with the version's `moves()`, in `canonical` JSON, and attach it after the files where `files` names an output (design decisions 1 to 3). Unreadable naming the proof where the version carries none or its moves are none. Say so in the module's comment, steps 2 and 6. Let `tests.rs`'s `World` publish each version with a proof and its moves, and update the tests whose release or upload now holds the file, among them `a_first_apply_makes_a_draft_uploads_its_assets_and_publishes_it_latest`, the helper `holding` and the proptest over `Before`. Verify with `sluice exec main -- moon run command:test-files -- --lib profiles::target::github_release::tests::a_first_apply_makes_a_draft_uploads_its_assets_and_publishes_it_latest`.
- [ ] 3.2 In `tests.rs`, add a module `proofs` with one test for each scenario of the spec's "A release that carries files carries the version's proof", "A release that lacks its proof takes it at the next apply" and "A release's proof holds every move of its channel": the file reads as a proof with the version's index and each manifest; a draft table's release holds it; a table with no `files` holds none; a release made before takes it alone; an upload that stopped goes on; three moves are held where the second version runs; and a second apply uploads nothing. Verify with `sluice exec main -- moon run command:test-files -- --lib profiles::target::github_release::tests::proofs::`.
- [ ] 3.3 In `tests.rs`, test `a_proof_that_cannot_be_read_makes_no_release`: the apply is unreadable naming the version's proof and the store's words, and the scripted GitHub was asked nothing. Verify with `sluice exec main -- moon run command:test-files -- --lib profiles::target::github_release::tests::a_proof_that_cannot_be_read_makes_no_release`.
- [ ] 3.4 In `GithubRelease::settings` of `mod.rs`, refuse a `files` that names `timber-proof.json`. Test in `tests.rs`, `a_file_named_as_the_proof_is_unreadable_with_nothing_run`, for current, apply and report. Verify with `sluice exec main -- moon run command:test-files -- --lib profiles::target::github_release::tests::a_file_named_as_the_proof_is_unreadable_with_nothing_run`.
- [ ] 3.5 In `crates/timber-command/tests/end_to_end/live/github_release.rs`, let the run by hand hand each version its moves, and check that each release holds `timber-proof.json` and that it reads as that version's proof. A person runs it, since its token is a file that a person makes (`no-gate-check-needs-a-persons-sign-in`). Verify that it compiles and is clean with `sluice exec main -- moon run command:lint`.

## 4. The check of a downloaded file

- [ ] 4.1 In `crates/timber-verify/src/proof.rs`, let the anchors take the reader's files, each a name and a SHA-256, and answer each in `Checked::given` as `matches` or `refused` with its reason; `holds` is true only where each matches (design decision 4). Test in `crates/timber-verify/src/proof/tests.rs`, each named `given_file_…`: right bytes; right bytes under a last move that is refused; other bytes, naming both digests; another file's bytes, naming that file; a name that the version lacks, naming those that it has; one wrong of two; and none given. Verify with `sluice exec main -- moon run verify:test-files -- given_file_`.
- [ ] 4.2 In `crates/timber-command/src/commands/verify.rs` and `verify/proof.rs`, add `--file <FILE>`, any number of times and only with `--proof`. Read each file, absent or unreadable naming it by the path given, and print one line for each in the text and `given` in the JSON. Say in the help that the proof is a release's `timber-proof.json` too. Test in `verify.rs`, each named `proof_file_…`, over the case `signed-by-a-workflow` and its own root: exit 0 for the right file, exit 1 for a changed one with the whole text compared, exit 4 for a file and for a proof that are not there. The bytes of `web.tar.gz` are those that the maker of the cases gives it. Verify with `sluice exec main -- moon run command:test-files -- --lib commands::verify::tests::proof_file_`.
- [ ] 4.3 Make one case from the release's side to the reader's: in `tests.rs` of the target, take the asset `timber-proof.json` that an apply uploaded to the scripted GitHub and the file beside it, and check them with `timber_verify::proof::check` under a policy that lists the signer of the test's records, in a test `the_released_files_check_with_nothing_else`. Assert each file's answer, and that the same file with one byte changed is refused by its name. Verify with `sluice exec main -- moon run command:test-files -- --lib profiles::target::github_release::tests::the_released_files_check_with_nothing_else`.

## 5. What people read

- [ ] 5.1 In `site/src/content/docs/guides/integrations/targets.mdx`, under "A GitHub release", add "Checking a download": what to download, the policy file of design decision 5 and where a project gives it, the command, the answer of a right file and of a changed one, which projects get a yes and which `not checked`, and that a public release makes the signed records and their signers' names public. Follow it in the `files` row of the settings, in step 7 of "What apply checks and runs", in the targets' table, in the arguments' table of "Checking it with timber" and in the steps that it leaves to the deploy tool, the second of which `--file` now does. Follow it in `site/src/content/docs/how-it-works.mdx`, "Verifying a version's proof". Verify with `sluice exec main -- moon run site:build`.
- [ ] 5.2 In `README.md`, show the check of a download of timber's own, with the policy that names `https://github.com/boomdrivedev/timber/.github/workflows/timber.yml@refs/heads/main`, the component `timber` and the channel `beta`, and say that the release carries `timber-proof.json`. Verify that `grep -n 'timber-proof.json' README.md` prints the lines, and read them against `.config/timber.toml`; no task may read Markdown (`no-task-reads-markdown`).

## 6. The specs and the static checks

- [ ] 6.1 Read the delta specs against what was built, and amend each requirement that the build showed wrong, each of 500 characters or fewer. Verify with `sluice exec main -- moon run root:changes`.
- [ ] 6.2 Format the files that the change touched with `devenv shell -- treefmt`. Verify that the crates are clean, each by its own lint: `sluice exec main -- moon run seams:lint`, `sluice exec main -- moon run core:lint`, `sluice exec main -- moon run verify:lint` and `sluice exec main -- moon run command:lint`.

## Workflow follow-up

- The whole tests run on the Mac Studio at the branch's head, and the submission is held until they are green there.
- Archive the change once every task is done and the verify stage has passed.
- A person runs `moon run command:github-release` with `TIMBER_TOOLS_GITHUB_RELEASE` set, which proves the asset against github.com.
- Once a version of timber with this change has a release, a person downloads it on another computer and follows the README's check.
