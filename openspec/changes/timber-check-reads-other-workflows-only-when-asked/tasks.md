# Tasks

Every command runs from the place's root. The headings are for reading,
and each task's check is its own. The change proposes no claim to Boom: the
claims it rests on are accepted, and what is decided here is design.md's.

## 1. The reading of a script

- [x] 1.1 Move the reader into `crates/timber/src/commands/check/scripts.rs`, and write no second one: it is sluice's `crates/sluice/src/profiles/github/steps.rs` at 77af8fe46, which design.md's Context says how to read. Bring the cases of its tests that are the reader's. Let it end a command at a backtick and at a lone `&` too, with a case for each and one for `2>&1` (design D2). Check: `sluice exec main -- moon run cli:test-files -- --lib commands::check::scripts::`.
- [x] 1.2 Match the publish, deploy and site list and Nix's scripts in `check/workflows.rs` through that reader, and remove `script`, `runs` and `JOINTS`. Keep every case that the module `steps` tests, and add `echo npm publish`, which passes, and `sh -c "npm publish"`, which is refused (design D2). Check: `sluice exec main -- moon run cli:test-files -- --lib commands::check::workflows::steps::`.

## 2. The rule on checks

- [x] 2.1 Give `Gates` in `check/gates.rs` the repository's one command, from `[tests]` where `runner` is `"command"` (design D3). Test a policy of each runner and one with no `[tests]`. Check: `sluice exec main -- moon run cli:test-files -- --lib commands::check::gates::`.
- [x] 2.2 Move the list of design D3 into `check/workflows.rs` from `COMMANDS` and `ACTIONS` of the same `steps.rs` and `Moon::starts` of sluice's `crates/sluice/src/profiles/moon.rs`, both at 77af8fe46, and refuse each step outside `timber.yml` that it or the one command names, in the words of D4, between the publishes and Nix. Test each scenario of "No other workflow runs a check by steps of its own" and every row of the list once. Bring to the new rule any case of the module `steps` that it now refuses. Check: `sluice exec main -- moon run cli:test-files -- --lib commands::check::workflows::steps::`.

## 3. The flag

- [x] 3.1 Add `workflows::read_named` to `check/workflows.rs`: `timber.yml`, `sluice.yml` and each signer's workflow that is one file name in the folder, each once, with no listing of the folder (design D1). Test them in a module `read_named`: a signer's file, a signer that names `timber.yml`, a signer's path with `..` or a folder in it, a file that is not there, and another file that is no YAML and is not read. Check: `sluice exec main -- moon run cli:test-files -- --lib commands::check::workflows::read_named::`.
- [x] 3.2 Add `--strict-workflows` to `CheckArgs`, and have `rules` in `commands/check.rs` read the whole folder and run `workflows::steps` only with it, and `read_named` without it, the order of refusals as today (design D1 and D4). Say what each form reads in the flag's help, in the help of `Check` in `crates/timber/src/lib.rs` and in the comments of both modules. Give the flag to the tests whose `pages.yml` is refused, and add each scenario of "timber check reads other workflows only when asked". Check: `sluice exec main -- moon run cli:test-files -- --lib commands::check::tests::`.
- [x] 3.3 In "The check of the policy" of `site/src/content/docs/guides/self-hosting.mdx`, say which workflows are read with and without the flag, what the flag is for, who would want it and which rules wait for it, in words for any repository that uses timber, naming none of the family's own, and add the rule on checks and its list, design D3's, to the table of steps. In `site/src/content/docs/guides/claude-code.mdx`, name the flag among what `setting-up-timber` teaches. Check: `sluice exec main -- moon run site:build`.
- [x] 3.4 In "The check of the policy" of `plugins/claude-code/skills/setting-up-timber/SKILL.md`, teach what the `claude-code-plugin` delta states, mark the rules that hold only with the flag, and add the rule on checks with its claim. The example task keeps `timber check` with no flag, and the words after it say what the flag is for and who would want it, for any repository that uses timber, naming none of the family's own. Check: `sluice exec main -- moon run plugin-claude-code:validate`.

## 4. timber's own check

- [ ] 4.1 Run `cli:policy` with `--strict-workflows` in `crates/timber/moon.yml`, and say so in its comment and in the `check-timber` row of `CLAUDE.md` (design D5). Check: `sluice exec main -- moon run cli:policy`, which must fail, as it does today, with one refusal alone, `.github/workflows/timber.yml: jobs.timber.env`.

## Workflow follow-up

- The verify stage runs the gate's checks once, at the end.
- Archive the change with `openspec archive` once every task is done and verified.
- sluice's copy of the code leaves in its piece `sluices-release-rules-refuse-only-what-a-change-breaks`.
