# Tasks

Each new test's name begins with the last word of its filter, so the filter runs
it and nothing passes for want of a match. The test that shows a fault or a new
behaviour is written before its code. The builder writes the tests and runs
none; they run on another computer, by the commands below.

No test and no task signs in at 1Password or Cloudflare or makes anything there:
`op`, `npm` and `cf` are stand-ins in each.

`T` stands for `sluice exec main -- moon run command:test-files --`, and `V` for
`sluice exec main -- moon run verify:test-files --`.

## 1. The keys are read, and refused where they are not timber's

- [x] 1.1 `timber-verify`, `policy/keys.rs` and `policy/integrations.rs`: a policy's `[adapters.<name>.keys.<variable>]` reads `provider`, `rights` and an `https` `page`; `programs`, `place`, and each key there that makes or runs a thing are refused in words of their own, with a wrong file and its snapshot for each. Check: `V --lib policy::tests::each_wrong_policy_file_answers_as_its_snapshot`
- [x] 1.2 `timber-command`, `bindings`: the same in a host's file, read and refused alike, naming the file, the table and the key, with a wrong file and its snapshot. Check: `T --lib bindings::tests::making_`
- [x] 1.3 `timber-command`, a new `profiles/target/adapter/making.rs`: the reader of `programs`, `place` and `keys` in timber's own definitions, with each form that the spec refuses, and `apply` asked for only where there is neither `code` nor `place`. Check: `T --lib profiles::target::adapter::making::tests::reads_`
- [x] 1.4 The same: the placeholders of a making run, held to those of the spec, and a repository's setting named `account` still filled in its apply. Check: `T --lib profiles::target::adapter::making::tests::placeholder_`
- [x] 1.5 The same: a store's address matched to a definition's `stores`, giving the place and the account, percent-decoded, and no two shipped definitions of one scheme. Check: `T --lib profiles::target::adapter::making::tests::store_`
- [x] 1.6 An installation whose target names a definition of a place alone is unreadable, naming both. Check: `T --lib profiles::target::adapter::tests::a_place_is_no_target`

## 2. The runs that make a thing

- [x] 2.1 `timber-command`, a new `profiles/setup/making/`: the trait `Maker` and its fake beside the setup's other fakes, holding accounts, places with marks, keys, sessions and what each call was given. Check: `sluice exec main -- moon run command:lint`
- [x] 2.2 A program found on `PATH` outside the checkout, its links followed, at the version that the definition names, or fetched by npm at one version with install scripts off, in an empty folder. Check: `T --lib profiles::setup::making::tests::program_`
- [x] 2.3 The runs of one place in one pseudo-terminal of their own, their output on pipes, each ended at five minutes; a stand-in that prints its controlling terminal shows that it is not timber's, and the same for each run. Check: `T --lib profiles::setup::making::tests::terminal_`
- [x] 2.4 What a run sees: the host's variables less `drop`, then `env`, a variable that names `{{account}}` left out until the account is known, and the adapter's own `env` never. Check: `T --lib profiles::setup::making::tests::sees_`
- [x] 2.5 An answer read by its pointers, an empty one the whole output with its last newline cut, and a value kept in `Hidden` and hidden in a program's words, plain and in JSON's escapes. Check: `T --lib profiles::setup::making::tests::answer_`
- [x] 2.6 A session's record: written before `open`, locked while its run lives, dropped once closed, closed by the next run, and kept with its words where `close` fails. Check: `T --lib profiles::setup::making::tests::session_`

## 3. The two definitions

- [x] 3.1 `profiles/target/adapter/onepassword.toml` as `design.md` has it, bound as timber's own. Its test holds each run's arguments, the one right of the sign-in, and the variables that it drops and sets. Check: `T --lib profiles::target::adapter::onepassword::tests::`
- [x] 3.2 `cloudflare_workers.toml`: `programs` and `keys.CLOUDFLARE_API_TOKEN` as `design.md` has them. Its test holds the page's address, the one permission and the one account in the policy's JSON, the three scopes, and timber's profile in each run that uses the session. Check: `T --lib profiles::target::adapter::cloudflare_workers::tests::key_`
- [x] 3.3 With `CLOUDFLARE_API_TOKEN`, `CF_API_TOKEN` and `WRANGLER_AUTH_URL` set in the shell, over a stand-in that prints what it sees: one test each that the runs of `session`, of `accounts` and of `create` see none of them, and one that `try` sees the new key alone. Check: `T --lib profiles::target::adapter::cloudflare_workers::tests::shell_`
- [x] 3.4 A test and a moon task `setup-onepassword`, tagged `check-setup-onepassword`: a vault, its mark and a service account made, read back and the vault deleted, in the account that `TIMBER_TOOLS_SETUP_ONEPASSWORD` names. Written and left unrun: a person runs it. Check: `sluice exec main -- moon run command:setup-onepassword`, unset, fails naming the setting
- [x] 3.5 The same for Cloudflare, `setup-cloudflare` and `TIMBER_TOOLS_SETUP_CLOUDFLARE`: a session opened, the name of the permission's id asked and held against `rights`, a key made, tried and deleted, and the session closed. Written and left unrun. Check: `sluice exec main -- moon run command:setup-cloudflare`, unset, fails naming the setting

## 4. The setup makes what is missing

- [x] 4.1 `commands/init/setup.rs` and a module of its own for the list and the question: all that is missing and can be made, by installation, with provider, account and rights, asked once; a no makes nothing and leads to the asks. Check: `T --lib commands::init::setup::making::list_`
- [x] 4.2 The account: the address's, the one there is, or the one that the person picks once in a run; none makes nothing. Check: `T --lib commands::init::setup::making::account_`
- [x] 4.3 A place made with its mark only where none of its name stands, two of one name refused, and one that stands left as it is; then read through SecretSpec by `person_store`. Check: `T --lib commands::init::setup::making::place_`
- [x] 4.4 A key made in one session for each provider, tried for at most 30 seconds, stored, and asked for where the provider refuses; the session closed on every way out. Check: `T --lib commands::init::setup::making::key_`
- [x] 4.5 A pasted key tried before it is stored, on the one account that it reaches or the one whose id the person gives, and asked for again where it is refused. Check: `T --lib commands::init::setup::making::pasted_`
- [x] 4.6 A sign-in made only for a place with this repository's mark, one for each computer and one for GitHub, and asked for with the reason elsewhere. Check: `T --lib commands::init::setup::making::sign_in_`
- [x] 4.7 What was made and could not be kept is named with its account, and not made again in the run. Check: `T --lib commands::init::setup::making::not_kept_`
- [x] 4.8 A run cut off after each step in turn is finished by the next, which makes only what is missing; a run that finds all there starts no making program; and with no terminal or with `--json` nothing is made. Check: `T --lib commands::init::setup::making::again_`
- [x] 4.9 The ask for a key says its provider, its rights and its page, whole and with its host, whose definition names it, or its target where none says them; no browser is started, and `--json` holds the same beside the missing key. Check: `T --lib commands::init::setup::answer::ask_`
- [x] 4.10 A line for each thing made, and `made` in the JSON, with the two snapshots of the answer. Check: `T --lib commands::init::setup::answer::three_installations`
- [x] 4.11 A sign-in that installations share keeps the name that it was made under, and is said to be deleted only where no installation of the run kept it: one test for each order of a put that fails, and one where each fails. Check: `T --lib commands::init::setup::making::not_kept_shared_`

## 5. The whole of it, as the built program

- [x] 5.1 `tests/end_to_end/init_makes.rs`, with stand-ins for `op`, `npm` and `cf`: from nothing to a whole place in one run at a terminal, nothing asked and no making program started in the second, and no value in any output, file or argument. Check: `T --features tools --test end_to_end init_makes::whole_place_`
- [x] 5.2 The fault first: a policy whose one installation a kind runs, a remote on GitHub, and a stand-in `gh` with no sign-in end whole, with one line and exit 0; then `set_up` counts an unread GitHub only where an installation runs there. Check: `T --features tools --test end_to_end init_setup::no_sign_in_to_github_` and `T --lib commands::init::setup::repository::github_unread_`

## 6. A sign-in from standard input, and the computer's own key

- [x] 6.1 `timber init --sign-in-stdin <component>/<installation>`, with each refusal of the spec, over the setup's own put of a sign-in. Check: `T --lib commands::init::setup::stdin_`
- [x] 6.2 The same as the built program, with a sign-in piped and in no output. Check: `T --features tools --test end_to_end init_setup::stdin_`
- [x] 6.3 `timber init --key` on an attached host says in one line that the computer's key is left out and why, in the text and the JSON. Check: `T --lib commands::init::domain::attached_`

## 7. What a person and an agent read

- [x] 7.1 `site/src/content/docs/guides/self-hosting.mdx`: a new place by one `timber init`, the vault and the sign-in that it makes, what `op` needs, what it asks for a key, `keys` in a repository's own definition, and `--sign-in-stdin`. It does not say that timber makes a key of Cloudflare's. Check: `sluice exec main -- moon run site:build`
- [x] 7.2 `plugins/claude-code/skills/setting-up-places/SKILL.md` and `setting-up-timber/SKILL.md`: for 1Password the person runs `timber init` at a terminal of their own, and the steps by hand stay for each other provider. Neither says that timber makes a key of Cloudflare's. Check: `sluice exec main -- moon run plugin-claude-code:skills`
- [x] 7.3 `structure/timber.c4`: `timber init` reaches 1Password and Cloudflare through a definition's programs. Check: `sluice exec main -- moon run root:lint-structure`

## 8. What a second reading found

Each is a commit of its own, with the test that shows it.

- [x] 8.1 A session bears a name of its run's own, kept in its record and closed by it, so no profile of the person's is signed in over or ended. The stand-ins for `cf` sign in over a profile that is there, as the real one does. Check: `T --lib profiles::setup::making::tests::session_has_a_name_of_its_run_`
- [x] 8.2 A definition's `session` has a `list`, and a session that is there no more is dropped with its record, so one that a cut-off run or a person ended blocks nothing. Check: `T --lib profiles::setup::making::tests::session_that_is_gone_already_`
- [x] 8.3 The record of a session whose opening never ended stays until the session is known to be gone, and one that may stand is named by the run that left it. Check: `T --lib profiles::setup::making::tests::session_that_may_be_open_` and `T --lib profiles::setup::making::tests::session_whose_opening_is_refused_`
- [x] 8.4 No run that makes a thing, npm's among them, sees a variable that any definition of timber's drops. The whole-place test sets the shell's tokens, and its stand-ins refuse them. Check: `T --lib profiles::setup::making::tests::sees_nothing_that_any_` and `T --features tools --test end_to_end init_makes::whole_place_`
- [x] 8.5 A definition's key has `pass`, and each run of `cf` sees `CLOUDFLARE_AUTH_USE_KEYRING` as the shell has it. Check: `T --lib profiles::setup::making::tests::sees_what_the_definition_passes_`, `T --lib profiles::target::adapter::making::tests::reads_` and `T --lib profiles::target::adapter::cloudflare_workers::tests::shell_`
- [x] 8.6 Each key and each sign-in is recorded before it is made, and the run after a cut one names what may stand at its provider. The test of a run cut off at each step also cuts after the provider did its part, and counts what no place holds. Check: `T --lib init::setup::making::again_` and `T --lib profiles::setup::making::tests::begun_`
- [x] 8.7 The ask and the answer begin with whose definition says what a key is, with a page or without, and `--json` gives it as `named_by`; `provider`, `rights` and `noun` hold no `://`, and none of a definition's words a character that shows nothing or turns the text. Check: `T --lib init::setup::answer::ask_`, `T --lib profiles::target::adapter::making::tests::reads_no_word_` and `sluice exec main -- cargo test -p timber-verify --lib policy::making`
- [x] 8.8 A key is made only for a place whose address a definition of timber's takes, and its line names that place and whose it is. Every ask for a key names its address first, says where a file will hold it in plain text, and is refused, as the fingerprint key is, where git could take that file into a commit. Check: `T --lib init::setup::making::list_`, `T --lib init::setup::making::ask_` and `T --lib profiles::setup::plain_file`
- [x] 8.9 A place's definition has `items`, read as SecretSpec reads them, and no key and no fingerprint key is made, asked for or stored where an item of its name stands or cannot be looked for. Check: `T --lib init::setup::making::key_whose_item`, `T --lib profiles::setup::making::tests::sees_the_persons_own_` and `T --lib profiles::target::adapter::onepassword`
- [x] 8.10 A GitHub place with timber's mark that no installation needs is in the list, and is removed only after the yes and before anything is made. A no, or a run with nobody there, removes none and names each as standing. Check: `T --lib init::setup::repository`, `T --lib init::setup::making::list_names_what_is_removed` and `T --features tools --test end_to_end init_setup`

## Workflow follow-up

- One card to the person, at the end, for the two tests that need their own
  sign-in: `command:setup-onepassword`, which makes a vault and a service account
  and deletes the vault, and names the service account for the person to delete,
  since `op` has no command that does; and `command:setup-cloudflare`, which makes
  one key and one session and removes both.
- Once `command:setup-cloudflare` passes, the guide and the skill say that timber
  makes a key of Cloudflare's. Until then nothing does.
