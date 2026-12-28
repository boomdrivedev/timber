# Verify

The verify stage's report on
`change/timber-init-sets-up-each-place-from-its-settings` at `07183e1c8`,
against the bolt
`bolt/timber-sets-up-and-opens-each-place-by-the-repositorys-settings` at
`1b17818bd`, which the head holds.

## The checks

`sluice exec bolt/timber-sets-up-and-opens-each-place-by-the-repositorys-settings`,
with no command, outside the devenv shell: **passed**, 39 tasks
(1 replayed), in 4m 53s. A first call exited 3 before it ran a check, since
it was started in a subfolder, where sluice opens no repository. The run
reported here is the only one that ran checks.

- `cli`: `lint`, `typecheck`, `schema-generated`, `test` (1002 unit tests
  and 63 of its other test programs)
- `core`, `seams`, `fakes`, `conformance`, `verify`: `lint`, `typecheck`,
  `test`, with `conformance:coverage` and `verify:module`
- `site:build`, `site:test`, `plugin-claude-code:validate`, `nix:typecheck`,
  `nix:test`
- `root`: `changes`, `commits`, `format`, `lint-biome`, `lint-cargo-deny`,
  `marketplace`, `release`, `targets`, `versions`, and the cases of three

sluice left out `cli:dist-*` and `site:release`, which run in the forge
alone.

## OpenSpec

- `openspec instructions apply --change timber-init-sets-up-each-place-from-its-settings --json`:
  28 tasks of 28 done.
- `openspec validate timber-init-sets-up-each-place-from-its-settings --strict`:
  the change is valid.
- Each of the two MODIFIED requirements of `actions-workflow` keeps its
  scenario by name.

## The requirements and the work

Read in the code, with the tests that hold each. Those named ran and
passed above, but for the two under "What was not run here".

- **policy-file.** `Secrets::new` checks the form for Rust and JSON alike,
  the password before the braces, and its words hold no part of an address.
  `secrets_of` names `[secrets]` and the key; eleven wrong files have a
  snapshot each. `place::address_of` fills the store.
- **seam-contracts, seam-fakes.** `Policy::secrets` and `KeptAddresses`
  answer none, never absent. `FakePolicy` and `FakeKept` answer what a test
  sets, record calls and take a scripted fault.
- **installation-apply.** `place::checked` is called in `core::apply` after
  desired answered the head and before current. The eight tests of
  `apply::place` hold the same address, another, none, unreadable, no
  credential, a release in a job and one a kind runs, and no `[secrets]`,
  with current, apply and report unasked and nothing signed on a refusal.
  `Kept` reads the job's variable only where `GITHUB_ACTIONS` is `true`, and
  weir's store only elsewhere.
- **actions-workflow.** The job's name, its one `env` line and the refusal
  of two equal joined names are as the delta gives them, by
  `actions_the_jobs_secrets_set`, `actions_the_jobs_variable`,
  `actions_two_installations_of_one_name` and
  `actions_one_name_in_two_components`.
- **installation-setup.** `set_up` removes first, and `Setup::steps` then
  does names, `[secrets]`, where the deploy runs, the read of the place,
  keys and fingerprint key, GitHub's place, sign-ins and last the address.
  The tests of `commands::init::setup::order` and `repository` assert the
  calls in order for the scenarios. The rule kept beside a narrowed one,
  the sign-in on `gh`'s stdin, and the fingerprint key made once are held in
  `profiles::setup`.
- **command-line.** `init` alone is the setup, and a flag of it before
  `actions` exits 2. The text and the JSON of the three installations are
  snapshots, and each exit has a test.
- **claude-code-plugin.** `setting-up-places` gives the lines, the place and
  the sign-in for four providers, has the person run `timber init`, and
  says never to take a secret into the conversation.
  `plugin-claude-code:validate` passes.

## What was not run here

- `end_to_end init_setup`, the built binary over a stand-in `gh`: it is of
  `check-tools`, which runs by hand. Task 9.1 records its pass.
- `cli:setup-github` against GitHub, which needs a person's token and
  `TIMBER_TOOLS_SETUP_GITHUB`. The test and its refusal without the setting
  were read, and no run of it against GitHub is recorded in the tasks.

## Limits the design states

- SecretSpec hands `bws`, and `op` for an emptied item, a value in an
  argument. timber runs neither itself, and the skill says what to do.
- An apply of a policy with no `[secrets]` is not checked, and no apply
  opens its place by the sign-in yet. The next change on this bolt does
  both.

## Verdict

The checks pass and the work meets the requirements and scenarios, as far
as they can be held without the two runs above. The change is archived.
