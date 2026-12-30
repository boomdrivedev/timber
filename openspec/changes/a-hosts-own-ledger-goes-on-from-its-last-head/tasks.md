# Tasks

Each test below is written with its task. Its command runs that test alone.

## 1. The fix this builds on

- [x] 1.1 Take in `bolt/timber-next` where the branch lacks the fix `a-ledger-that-lost-its-end-is-refused`, whose `LastHead` and weir pin every later task uses. Where the bolt lacks it too, stop short and say so; never copy its code here. Check: `git merge-base --is-ancestor 9a100edbc6 HEAD`.

## 2. A ledger that is gone is refused

- [x] 2.1 In `crates/timber-command/src/profiles/domain/last_head.rs`, add `LastHead::gone`, which reads the kept head and answers the refusal through `goes_on` with no events, and give `goes_on` the words for a folder that is not there, with the way on of design 3. In `local.rs`, call it by one private function from `entries`, `once` and `open` where `exists` is false, before a folder is made, and bring the head comments of both files to it (domain-ledger: A ledger whose folder is gone is refused; A refusal of a ledger that is gone says what to do; design 1 to 3). In `profiles/domain/tests.rs`, over `apart` folders, add `a_ledger_whose_folder_is_gone_is_refused_naming_what_is_missing`: `entries`, `entries_once`, `events_once` and an append, with `ledger/host/` deleted and with the store alone deleted, each naming what the spec asks and making no folder, and the ledger read again once it is put back. Check: `sluice exec main -- cargo test -p timber-command --lib profiles::domain::tests::a_ledger_whose_folder_is_gone_is_refused_naming_what_is_missing`.
- [x] 2.2 In the same tests, add `a_gone_ledger_whose_last_head_does_not_read_is_refused_naming_the_file` (domain-ledger: A last head that does not read). Check: `sluice exec main -- cargo test -p timber-command --lib profiles::domain::tests::a_gone_ledger_whose_last_head_does_not_read_is_refused_naming_the_file`.
- [x] 2.3 In `crates/timber-command/src/profiles/keys/tests.rs`, add `a_revoked_key_is_unreadable_and_never_unheld_once_the_ledger_is_gone`: the host's key is revoked in its own ledger, the store's folder is deleted, and `unheld`, `holder` and `standing` of new `HostKeys` are each unreadable, with no serving process started (domain-ledger: A removed key stays removed where the ledger is gone). Check: `sluice exec main -- cargo test -p timber-command --lib profiles::keys::tests::a_revoked_key_is_unreadable_and_never_unheld_once_the_ledger_is_gone`.
- [x] 2.4 In the tests of `crates/timber-command/src/commands/of_host.rs`, add `a_ledger_that_is_gone_is_unreadable_and_never_absent`, for both questions and for a given head (domain-ledger: A host with no ledger is told from an error). Check: `sluice exec main -- cargo test -p timber-command --lib commands::of_host::tests::a_ledger_that_is_gone_is_unreadable_and_never_absent`.
- [x] 2.5 In `site/src/content/docs/guides/integrations/signers.mdx`, where the guide tells of a ledger that lost its end, say that a ledger whose folder is gone is refused too, that a revoked key does not come back by it, and what to do with a backup and with none. In `surfaces.mdx`, say beside the answer `absent` that a ledger which is gone, and whose last head timber kept, is `unreadable`. Check: `sluice exec main -- moon run site:build`.

## 3. A new ledger is begun by timber init alone

- [ ] 3.1 Add `LocalLedger::beginning`, which takes an absent store as a new ledger only where `ledger/host/` of the data folder is not there either, and have the first append say once what design 6 lists (design 4 to 6). In `profiles/domain/tests.rs`, have `an_emptied_ledger_is_refused_and_a_new_one_begins_once_its_folder_is_away` begin its new ledger with it, and hold it to the words said once and to the refusal while `ledger/host/` is there. Check: `sluice exec main -- cargo test -p timber-command --lib profiles::domain::tests::an_emptied_ledger_is_refused_and_a_new_one_begins_once_its_folder_is_away`.
- [ ] 3.2 In `run` of `crates/timber-command/src/commands/init/domain.rs`, ask for `beginning` where `--key` is named and never for `--second-key` alone. In `crates/timber-command/tests/end_to_end/init.rs`, add `init_begins_a_new_ledger_once_the_old_ones_folder_is_away_and_says_so_once`: `--second-key` alone exits 3 and makes nothing, `--key` makes a new domain and says that the old one is gone, and a second run says nothing of it (trust-domain: timber init begins a new ledger once the old one's folder is away; timber init says that the old ledger is gone). Check: `sluice exec main -- moon run command:test-files -- --features tools --test end_to_end init::init_begins_a_new_ledger_once_the_old_ones_folder_is_away_and_says_so_once`.
- [ ] 3.3 In `signers.mdx`, where the guide says how to begin anew, say what `timber init --key` then tells and how to go back to the old ledger. Check: `sluice exec main -- moon run site:build`.

## Workflow follow-up

- The verify stage runs the repository's whole checks once, after every task
  is done.
- Archive the change with `openspec archive` once it is verified.
