# Tasks

The new tests of each part share the prefix `names_`. A run of tests is on
the computer that runs the bolt's tests, and none is on the one that builds.

Each commit is to apply on a timber without the account's ledger too: touch no
file and call no function that only the ledger brings (design, "The commits
stand on both bases"). New tests stand in new files where they can.

## 1. A claim holds the names

- [x] 1.1 Add `Address` to `timber-seams`, with one parser of a git remote: `https://<host>/<path>`, the host in lowercase, with no user, password, query, port of SSH, end `/` or end `.git`; none for a local path or a helper's remote; equal without case. Move the parsing out of `visibility.rs`, which calls it. Test each remote that the spec writes, and that no answer holds a token. Check: `sluice exec main -- moon run seams:test-files -- names_address`
- [x] 1.2 Add `Claim::naming` and `Claim::names` (not said, none, or an address), with no new field of `Claim`; sign each kind of timber's own that has them under `https://timber.dev/claim/<kind>/v2`, with `repository` in the body; read `/v2` beside both `/v1` types, and a `/v2` statement with no such member as no claim. The layout policy's body gains `component`. Keep each file of `tests/signed_before` reading as it does. Check: `sluice exec main -- moon run seams:test-files -- names_own_`
- [x] 1.3 Write and read the names of a build record, the notes' record and a link at the catalogue's paths, in the form of before and in the constructors and readers of the catalogue's layout, with `annotations.repository` null for none. Test that a body of before with them still reads in the form of before. Check: `sluice exec main -- moon run seams:test-files -- names_catalogued_`
- [x] 1.4 The same for `Provenance` in `timber-verify`: its component, its address and branch, and that an output's and the notes' records read alike in both layouts. Check: `sluice exec main -- moon run verify:test-files -- --lib provenance::tests::names_`
- [x] 1.5 Add `Misnamed` (another repository, another component, no address, not named) and the refusal that carries it with the claim's digest and kind, its words saying what is named and what it was read for, and what to do for the last two. Check: `sluice exec main -- moon run seams:test-files -- names_refusal_`

## 2. The store and the binding answer what a check needs

- [x] 2.1 Add `DriveStore::taken(repository)`, whose own answer is unreadable, and the pure function that makes `Taken` from the records in their order. Test both sorts of claim, each kind, a claim that says none, and an address that does not end in its root. Check: `sluice exec main -- moon run seams:test-files -- names_taken_`
- [x] 2.2 Answer it in the fake, with the scenarios of `seam-contracts` in the conformance suite's drive store, another repository of the drive among them. Check: `sluice exec main -- moon run conformance:test-files -- --test suite the_fake_drive_store_keeps_the_drive_stores_contract`
- [x] 2.3 Answer it in the drive's profile, across the bound repository's roots, through its client and the serving process's store, and unreadable where no drive store is bound. Check: `sluice exec main -- moon run command:test-files -- --lib profiles::drive_store::drive::live::tests::names_`
- [x] 2.4 Add `Roots::address`, whose own answer is unreadable, and answer it in the host's binding from the landing's remote: a detached checkout, `[landing] remote`, no remote, and a git configuration that can't be read. Check: `sluice exec main -- moon run command:test-files -- --lib bindings::tests::names_`
- [x] 2.5 Answer an address that a test can change in the fakes' roots, and have the fakes' signer name a claim that a test leaves unnamed, unless the test asks for one without the names. Check: `sluice exec main -- moon run fakes:test-files -- names_`

## 3. Each claim is held to its names

- [x] 3.1 Add `names.rs` with `ReadFor` and `tell_for`, which tells a claim by its signer and then by what it is read for, and leave `tell_run` as it is; answer a claim for something else as not counted, with `Misnamed`. Ask the store only for a claim that names none or another address, and answer unreadable with its words where it can't be read. Test each value, an earlier address, and that a build record of another builder's and a merge queue's result are held to no name. Check: `sluice exec main -- moon run verify:test-files -- --lib names::tests::`
- [x] 3.2 Give `Checking` the repository read for, and hold the check of a chain's head to it in `check.rs` and `soak.rs`: the move, each build record against the move's component, each required claim, soaks and reports; and refuse a version whose build records say that there is no address, for the policy's move and a person's alike. Check: `sluice exec main -- moon run core:test-files -- --test core check::names_head_`
- [x] 3.3 Give `timber-core`'s checks the binding's address and the store's answer, read once for a command: a move, an apply, an installation's newest report, who built a version, and an attached chain brought before the first append. Test a move of another project signed by one shared key, a chain that goes on, an old claim shown late, and a move back to an old version. Check: `sluice exec main -- moon run core:test-files -- --test core check::names_`
- [x] 3.4 Hold a signed policy to its repository in `is_over`, when a channel's policy is counted. Check: `sluice exec main -- moon run core:test-files -- --test core counted::names_`
- [x] 3.5 Say in `timber verify`'s answer, as JSON and as text, why a claim's names count for nothing. Check: `sluice exec main -- moon run core:test-files -- --test core verify::names_`
- [x] 3.6 Hold a layout's claims to the repository that the index names, to one address and to one component, and count old claims by the drive's records of that repository. Check: `sluice exec main -- moon run core:test-files -- --test core render::names_`
- [x] 3.7 Hold a follower's moves, policy records and version claims to the reader's repository and component, and order those without the names by the chain; refuse an earlier address, and an old version that no old move reached, for want of a signed head. Test that the publisher's check counts each move that the follower counts. Check: `sluice exec main -- moon run verify:test-files -- --lib followed::judged::tests::names_`
- [x] 3.8 Add a followed channel under `crates/timber-verify/tests/channels` whose moves go from claims without the names to claims with them, and one with a move of another repository. Check: `sluice exec main -- moon run verify:test-files -- --test verify channels::names_`
- [x] 3.9 Hold each step of an export to the repository of its event, and a step without the names to come before one that has them, with an example under `crates/timber-verify/tests/exports`. Check: `sluice exec main -- moon run verify:test-files -- --test verify exports::names_`

## 4. timber signs the names

- [x] 4.1 Add the one function by which the core signs a claim, which names it first. Sign the address, the branch and the component in each build record, the notes' record, the link and the layout policy that a publish makes; a repository with no address says so and is published. Test two components of one landing. Check: `sluice exec main -- moon run core:test-files -- --test core publish::names_signed_`
- [x] 4.2 Take as made, on a repeat publish, only a link, a layout policy and a build record that count for the repository and the component; sign the rest again. Test a version published before the names, and one published with no address and then with a remote. Check: `sluice exec main -- moon run core:test-files -- --test core publish::names_repeat_`
- [x] 4.3 Sign the address in the policy's move, and put it in the statement that a person's move is signed as; refuse a signed move without it at its record, saying to ask for the statement again. Check: `sluice exec main -- moon run core:test-files -- --test core promotion::names_`
- [x] 4.4 The same for the statement of a change of the policy and its record. Check: `sluice exec main -- moon run core:test-files -- --test core counted::names_statement_`
- [x] 4.5 Sign the address in an apply's report. Check: `sluice exec main -- moon run core:test-files -- --test core apply::names_`
- [x] 4.6 Say none in a fetch's claim, and hold a kept package's fetch to no repository. Check: `sluice exec main -- moon run core:test-files -- --test core render::names_fetch_`
- [x] 4.7 Test a renamed repository: its channel keeps its version, an apply of it counts, its next move names the new address, and an address that the store never took counts for nothing. Check: `sluice exec main -- moon run core:test-files -- --test core moves::names_renamed_`
- [x] 4.8 Test the binary: a publish, a move and an apply in `acme/shop`, their claims read back with the address, and that move given to `acme/site`, which lists the same key, refused with both names. Check: `sluice exec main -- moon run command:test-files -- --features tools --test end_to_end names_`
- [x] 4.9 In the group of the conformance suite that checks each move, give each reader a claim of another project by a listed key: a move, an apply, a report, a layout and verify each count it for nothing. Check: `sluice exec main -- moon run conformance:test-files -- --test suite the_core_checks_each_move_over_the_fakes`
- [x] 4.10 Say in the signers guide what each claim names, with a build record's and a signed policy's statement as they now are; and in the self-hosting guide that the remote names the forge's own host, that every host takes the release before a channel moves under it, what a renamed repository keeps, that a version with no address moves no channel, and what to do for each new refusal. Check: `sluice exec main -- moon run site:build`

## 5. Each part is linted

- [x] 5.1 Lint `timber-seams` and `timber-fakes`. Check: `sluice exec main -- moon run seams:lint fakes:lint`
- [x] 5.2 Lint `timber-verify`, for its WebAssembly target too. Check: `sluice exec main -- moon run verify:lint`
- [x] 5.3 Lint `timber-core` and `timber-conformance`. Check: `sluice exec main -- moon run core:lint conformance:lint`
- [x] 5.4 Lint `timber-command`. Check: `sluice exec main -- moon run command:lint`

## 6. The same commits stand without the ledger

- [x] 6.1 Pick this change's own commits, alone and in order, onto `main` in a scratch branch and worktree of its own, and name each conflict with its file, or say that there is none. Check there that the crates build: `sluice exec main -- cargo check --workspace --all-targets --all-features`; then remove both.

## 7. The names are read a release before they are signed

- [x] 7.1 Add `Roots::names_claims`, false in the host's binding: the core then signs each claim and writes each statement as before, and counts a claim without the names as before, with nothing asked of the store, while it holds one that has them to them. Test a publish and its repeat, a person's statement and its record, and a layout. The binary's test and the guides' words of what is signed stand with 8.6 and 8.7. Check: `sluice exec main -- moon run core:test-files -- --test core names_read_first_`

## 8. timber signs the lasting form

- [x] 8.1 Make the catalogue's whole predicate in `Link::claim` and `TestResult::claim`, and sign a claim under the type that its body's layout has, a link's subject named `index`. Keep a claim of before what it was, and each file of `tests/signed_before` reading as it does. Check: `sluice exec main -- moon run seams:test-files -- names_lasting_`
- [x] 8.2 Sign the moment of a move, a report and a fetch as RFC 3339 text in UTC, and keep it a number in memory and in an answer. Check: `sluice exec main -- moon run seams:test-files -- moment::`
- [x] 8.3 Make an output's and the notes' build record in SLSA's layout, with the entry `policy`, what made the file, the executor and each carried verdict. Check: `sluice exec main -- moon run verify:test-files -- --lib provenance::tests::`
- [x] 8.4 Have the fakes sign what timber signs, and either form where a test asks for it. Check: `sluice exec main -- moon run fakes:test-files -- claim_form_`
- [x] 8.5 Name in each build record of a publish the policy file that judged the version, read once before a name is claimed. Turn a report's time of convergence to UTC, and sign no report where the target's text is no time, saying so. Check: `sluice exec main -- moon run core:test-files -- --test core names_lasting_`
- [x] 8.6 Take `Roots::names_claims` away, so that timber signs the names and holds a claim without them to the store's answer. Bring back the binary's test of 4.8, and read there the types that a publish, a move and an apply sign. Check: `sluice exec main -- moon run command:test-files -- --features tools --test end_to_end names_`
- [x] 8.7 Say in the guides what each claim names, in the lasting form, and that a drive's hosts take the release that reads it first, then the one that signs it, with the order of a repository's timber-action, computers and first record. Check: `sluice exec main -- moon run site:build`
- [x] 8.8 Add the site's page of the claims, each address that a claim gives leading to its place there. Check: `sluice exec main -- moon run site:build`
- [x] 8.9 Lint each crate that changed. Check: `sluice exec main -- moon run seams:lint fakes:lint verify:lint core:lint conformance:lint command:lint`
- [x] 8.10 Pick the change's commits onto `main` in a scratch worktree as 6.1 says, name each conflict, check that the crates build there, and remove it.

## 9. An envelope of either form is read, a release before DSSE's is written

- [x] 9.1 Have `Envelope` hold its own bytes, read both forms, and answer its digest from those bytes, with nothing that writes one again. Test each form, base64 with and without its end marks and in the alphabet of addresses, a member that timber does not know, and a file of neither form. Check: `sluice exec main -- moon run seams:test-files -- envelope`
- [x] 9.2 Hold, copy and answer either form byte for byte in a layout and a registry. Check: `sluice exec main -- moon run command:test-files -- --lib envelope_`, and for a real registry `sluice exec main -- moon run command:test-files -- --features tools --test end_to_end registry_store::`
- [x] 9.3 Carry an envelope to the serving process as its bytes, under protocol 13. Check: `sluice exec main -- moon run command:test-files -- --lib protocol::`
- [x] 9.4 Read either form in an export and in the page's module. Check: `sluice exec main -- moon run verify:test-files -- --lib envelope_`

## 10. timber writes DSSE's own form

- [x] 10.1 Write each envelope in DSSE's form, with `signer` and `material` beside `keyid` and `sig`, and keep an envelope of before out of the lasting media type. Check: `sluice exec main -- moon run command:test-files -- --lib envelope_`
- [x] 10.2 Give a computer's key's fingerprint as `keyid`, and open a claim that it signed, as a store holds it, with a public DSSE library. Check: `sluice exec main -- moon run command:test-files -- --lib host_key::`
- [x] 10.3 Count whole a chain that goes from moves of before to new ones, the first new one naming the last old one by its bytes' digest. Check: `sluice exec main -- moon run core:test-files -- --test core promotion::envelope_`
- [x] 10.4 Show the envelope on the site's page of the claims. Check: `sluice exec main -- moon run site:build`
- [x] 10.5 Lint each crate that changed. Check: `sluice exec main -- moon run seams:lint fakes:lint verify:lint core:lint conformance:lint command:lint`
- [x] 10.6 Pick the change's commits onto `main` in a scratch worktree as 6.1 says, name each conflict, check that the crates build there, and remove it.

## Workflow follow-up

- Run `sluice refresh` last, and never `git fetch`.
- The landing is held.
