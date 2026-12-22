# Tasks

Every command runs from the place's top, as written. `verify` is
timber-verify's project, `core` timber-core's, `seams` timber-seams' and
`cli` the binary's. A task that moves code moves its unit tests with it,
updates each caller in the workspace, and changes no answer.

## 1. The record's claim and the refusals

- [x] 1.1 Add `ClaimKind::PolicyLanding`, named `policy_landing`, to `ClaimKind::ALL` with its predicate type, and `PolicyLanding { roots, predecessor }` with `claim` and `of`, `predecessor` left out of the body where there is none (seam-contracts delta; design 4). Give every `match` on `ClaimKind` in the workspace its arm: `claim_written` in `drive_store/drive/live.rs` refuses it in words, as it refuses a fetch. Test the round trip, the first record, and that neither it nor `policy_change` reads as the other. Check: `devenv shell -- moon run seams:test-files -- policy_landing` and `devenv shell -- cargo check --workspace --all-targets`.
- [x] 1.2 Add the seven reasons of design 7 to `Why`, each with its words and its round trip among the crate's tests of `Why`. Check: `devenv shell -- moon run seams:test-files -- error::`.
- [x] 1.3 Make `policy_landing` among a signer's `kinds` (`timber-verify/src/trust.rs`) and in any `require` unreadable in the words of the policy-file delta, with a wrong case and snapshot for each, and say in `site/src/content/docs/guides/integrations/signers.mdx`, beside `policy_change`, that the timber workflow alone signs this kind. Check: `devenv shell -- moon run cli:test-files -- --lib profiles::policy::file::tests::each_wrong_policy_file_answers_as_its_snapshot` and `devenv shell -- moon run site:build`.

## 2. The readers move into timber-verify

- [x] 2.1 Move `crates/timber/src/wrong.rs` to `timber-fakes` as a public module, and point each table of wrong cases at it (design 2). Check: `devenv shell -- moon run cli:test-files -- --lib wrong`.
- [x] 2.2 Move the git-free half of the policy file profile to `crates/timber-verify/src/policy/`: `AtRevision` made public, `File`, `declarations.rs`, `givens.toml`, and the tests, `wrong/` and `snapshots/` that need no git; add `semver` to the crate. Leave `PolicyFile`, `first_of`, the tests that stand in for git and `timbers_own.rs` in the binary, over the moved reader, and point `tests/end_to_end/policy_file.rs` at the moved fragment (design 2). Check: `devenv shell -- moon run verify:test-files -- --lib policy::`, `devenv shell -- moon run cli:test-files -- --lib profiles::policy::` and `devenv shell -- cargo check -p timber --all-targets --features tools`.
- [x] 2.3 Move the passkey signer to `crates/timber-verify/src/profiles/signer/passkey.rs`, adding `coset`, `passkey-types` and `x509-cert` to the crate, and re-export it where the binary names it (design 3). Check: `devenv shell -- moon run cli:test-files -- --test profiles passkey_signer::` and `devenv shell -- moon run verify:typecheck`.
- [x] 2.4 Move the reading of an index manifest from `store/oci.rs` to `crates/timber-verify/src/index.rs`, with the annotation keys that the writer shares, and call it from `oci::read` (design 3). Test that an index the store writes reads back, and that bytes of another form are none in words. Check: `devenv shell -- moon run verify:test-files -- --lib index::` and `devenv shell -- moon run cli:test-files -- --lib profiles::store::oci::`.
- [x] 2.5 Run the crate's lint, which reads its dependencies for both targets, and fix what it finds. Check: `devenv shell -- moon run verify:lint`.

## 3. One check of a move

- [x] 3.1 Add `Versions`, `Chains` and `Checking` to timber-verify, and move into it `Landed`, `Provenance`, `Reported`, `Told`, `tell`, `tell_run`, `merged`, `by_version`, `promotion_of`, `kept_reports` and `acted_reports`, re-exported from timber-core where its callers name them. Implement the two traits in timber-core over a version's store and the drive store (design 1). Check: `devenv shell -- moon run core:test-files -- --test core -- verify:: after:: status::`.
- [x] 3.2 Move `soak.rs` and the judgment of `check.rs` into timber-verify over `Checking`, leaving `locate`, `served` and the reading of a version's store in timber-core. The seams are asked the same calls in the same order (design 1). Check: `devenv shell -- moon run core:test-files -- --test core -- check:: soak:: follow:: promotion:: render:: record::`.
- [x] 3.3 Add `check::head` as design 1 gives it, and call it from `apply.rs` for the head's move, whoever signed it. Check: `devenv shell -- moon run core:test-files -- --test core apply::`.
- [x] 3.4 Refuse in `check::head`, and in the record of a signed move, a move whose claim names another revision than its version's, `Why::MoveRevision`, with a test in `tests/core/check.rs` for each scenario of the move-checks delta's "A move names its version's revision". Check: `devenv shell -- moon run core:test-files -- --test core check::`.

## 4. The check of a channel from its records

- [x] 4.1 Add `followed.rs` with `Records`, its JSON form and `Followed` (design 5), and the policy records' half: each told through the timber workflow's listing and held to a run on the branch, the chain by predecessor, the newest record, and the policy file and its roots by digest, read through `AtRevision`. Write a unit test, with the fake signers, for each scenario of the followed-moves delta's requirements on policy records, their chain and their files. Check: `devenv shell -- moon run verify:test-files -- --lib followed::policy`.
- [x] 4.2 Add the moves' order, by predecessor: a missing predecessor, a fork, a move of another channel and an envelope of no promotion, with a unit test for each scenario of the delta's requirements on order and on moves that are none of the channel's (design 5). Check: `devenv shell -- moon run verify:test-files -- --lib followed::order`.
- [x] 4.3 Implement `Versions` and `Chains` over the records and judge each move as design 6 says: a person's move and a soak refused `NoSignedHead`, the bound channel's move judged by the same function, the key service asked last (design 3), the index held to its digest, and each claim filed under its signed subject. Write a unit test for each scenario of the delta's other requirements but the last; the review's and the key service's use the real signers. Check: `devenv shell -- moon run verify:test-files -- --lib followed::`.
- [x] 4.4 Hold the two gatherings to one answer in `crates/timber-core/tests/core/followed.rs`, added to `main.rs`: one world whose policy both sides read through `AtRevision`, its `ci` move checked by an apply and by `followed` from its records, with every claim, and then failing in turn its signer, cause, run, predecessor's index, revision, build record and each required claim. Both count, or both refuse for the same reason (the followed-moves delta's last requirement; the move-checks delta's first). Check: `devenv shell -- moon run core:test-files -- --test core followed::`.

## 5. The module and its examples

- [x] 5.1 Add `module::moves(records, sigstore, at)` and its export in `wasm.rs`, no input of which throws, with unit tests for the verify-module delta's inputs that do not read and for an empty `sigstore`. Its documentation says that the anchors are the caller's own (design 5). Check: `devenv shell -- moon run verify:test-files -- --lib module::`.
- [x] 5.2 Let the keyless stand-in sign as `timber.yml`, and add `tests/profiles/followed_channels.rs`, which writes the example channels under `crates/timber-verify/tests/channels/` with `TIMBER_VERIFY_CHANNELS=write` (design 8). The cases: moves that count, a bound channel's, a person's, a review by a member, a policy record missing, one signed on another branch, a policy file missing and one of other bytes, a claim missing, and an index missing. Keep no private key. Without the variable it checks that each case the folder holds is one it writes. Check: `devenv shell -- moon run cli:test-files -- --test profiles followed_channels::`.
- [x] 5.3 Replay every example channel natively in `crates/timber-verify/tests/verify/channels.rs`, naming the case and the first line that differs, and add `tests/channels/**/*` to the project's `sources` beside the exports. Check: `devenv shell -- moon run verify:test-files -- --test verify channels::`.
- [x] 5.4 Replay them in bun in `crates/timber-verify/module/channels.test.mjs`, which `test-wasm.sh` runs beside the exports' test. Check: `devenv shell -- moon run verify:module`.
- [x] 5.5 Say what the module's `moves` takes and answers, whose anchors it needs and what it refuses for want of a signed head, in `site/src/content/docs/how-it-works.mdx` beside `verify`. Say in `crates/timber-verify/src/lib.rs`, in its `Cargo.toml` description and in `CLAUDE.md` that the crate also holds the check of a move and the policy file's reading. Check: `devenv shell -- moon run site:build`.

## 6. The change

- [ ] 6.1 Validate the change as it would archive. Check: `devenv shell -- moon run root:changes`.
