# Tasks

Every command runs inside the devenv shell, as written. A filter such as
`domain::` in `--test core` runs that module of
`crates/timber-core/tests/core`. The commit hook runs clippy over the
whole workspace on what is staged, so a task that changes a type brings
every use of it to compile in its own commit.

No task changes a seam, a profile, a published event or a key event's
message (design, Goals).

## 1. The replay records each change of a key

- [x] 1.1 In `crates/timber-core/src/domain.rs`, add `KeyChange`, with `change`, `registered` or `revoked` serialized in snake case, `entry`, `at` and `signed_by`, and give `HeldKey` `changes`, in entry order, beside `registered` and `revoked`, which stay as they are (design 1, 4). Make `by_an_owner` answer the fingerprint of the standing owner key whose signature verified, its refusal's words unchanged; make `counts` answer that fingerprint with the `Change` it makes; and make `apply` write each change with the entry's number and the `at` its event writes, a registration where a key is registered and a revocation where it is revoked. `read` writes the first entry's registration signed by its own key (design 2, 3). In `crates/timber-core/tests/core/domain.rs`, over the fake ledger and software keys, each entry written at its own `at`, test: the first entry's key names its own fingerprint and the first entry's `at`; a person's later key names the owner key that signed it and not the new key; a key that signs its own revocation names itself; a machine's key registered by the owner's second key names that key, and its revocation by the first names the first; an entry signed by a key that is not the owner's leaves no key with a change at its number; and each change's `at` is its entry's, byte for byte (principal-keys: A change's signer is the standing key its signature counted by). Check: `devenv shell -- cargo test -p timber-core --test core domain::`.

## 2. timber keys shows each change

- [x] 2.1 In `crates/timber/src/commands/keys.rs`, print each key's line with its type, its fingerprint and a KMS key's `aws kms` and ARN, with no entry and no trailing space, and beneath it one line for each change as design 5 gives it: four spaces, the change padded to the width of `registered`, `entry` and its number padded to the width of the ledger's head's number, the entry's `at`, and `signed by` and the fingerprint, each two spaces apart; write the module's example as design 5 prints it. Let the module's test helpers take the `at` of each entry and the key that signs it, and rewrite `timber_keys_lists_the_owner_and_each_machine_with_every_key`, `a_revoked_key_is_listed_with_the_entry_that_revoked_it` and `timber_keys_answers_one_document_naming_every_principal_and_key` for the new lines and `changes`. Add a unit test for each scenario of the requirements named here, in text and in JSON, the JSON's `registered` and `revoked` read as numbers still (principal-keys: timber keys lists each change of a key with its time and its signer; timber keys --json names each change of a key; A change's signer is the standing key its signature counted by; design 4, 5). Check: `devenv shell -- cargo test -p timber --lib commands::keys`.
- [ ] 2.2 In `site/src/content/docs/guides/integrations/signers.mdx`, section "The domain's keys", say that `timber keys` lists beneath each key its registration and any revocation, each with its entry, the time its entry writes and the fingerprint of the standing key that signed it, which a member finds under its principal in the same listing; make the page's `timber keys` example print in design 5's lines what the page's commands wrote by then: the owner's keys at entries 1 and 2, `deneb`'s at entry 3 and `deploy`'s at entry 4, each registration signed by `SHA256:Ab1…` and none revoked. In `README.md`'s bullet **keys.**, say that each change of a key shows its entry, its time and the key that signed it. Check: `devenv shell -- moon run site:build` and `devenv shell -- treefmt --fail-on-change README.md site/src/content/docs/guides/integrations/signers.mdx`.

## 3. The change's decision in Boom

- [ ] 3.1 Load the skill `boom:proposing-claims` and propose design 6's decision to Boom with `boom propose`, with its provenance (this change's design, decisions 2 and 3, and the brief's source `every-member-sees-every-public-key-and-each-change@dc58b156d026`) and its sources `every-member-sees-every-public-key-and-each-change@dc58b156d026`, `who-signed-is-read-from-the-key@8f5b7f6df2db` and `a-key-event-counts-only-with-its-domains-proof@6f92d06faf1e`; write its version id beside its name in design.md's decision 6. Check: `devenv shell -- boom show a-key-changes-signer-is-the-standing-key-its-signature-counted-by` answers the claim as proposed.

## Workflow follow-up

- The verify stage runs `sluice exec bolt/timber-keeps-each-accounts-ledger-of-keys` once, after every task is done.
- Archive the change with `openspec archive` once it is verified, and check the archived specs with `moon run root:changes`.
