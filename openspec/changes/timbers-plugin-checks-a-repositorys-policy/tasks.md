# Tasks

Every command runs from the place's root. The headings are for reading,
and each task's check is its own. The change proposes no claim to Boom:
the claims it rests on are accepted, and what is decided here is
design.md's. The family's release rules are left to
`timber-check-refuses-each-family-release-rule-it-owns`.

## 1. The reading

- [ ] 1.1 Add `crates/timber-core/src/reading.rs` with `Stated`, `Stated::at(policy, revision)` and the reading (design 1, 2, 3 and 5): the parts in the order design 1 gives, an absent audience passed over, each refusal once, an installation with `runs` and no target absent naming its target, one with neither passed, each target found by the repository's definition through the maker, else by name, and asked `credentials`; it takes the installation asked for, or none for every one, and passes over another installation's adapter that the binding lacks. It answers every refusal, or the declarations, the installations and their targets. Tests in `crates/timber-core/tests/core/reading.rs` over the fakes hold each of these. Check: `devenv shell -- moon run core:test-files -- --test core reading::`.
- [ ] 1.2 Give `PolicyFile` `stated_in(checkout)`, which makes `Stated` from the working tree's `.config/timber.toml` and the roots' files through `AtRevision`, running no git, reading a symbolic link by its link's text, answering absent naming `.config/timber.toml` where there is none, and unreadable naming the file with no revision. Tests hold that over one tree, committed and checked out, `stated_in` and `Stated::at` say the same words for a bad installation, a bad `[workflow]`, a claim of a signer not named and a root's file. Check: `devenv shell -- moon run cli:test-files -- --lib profiles::policy::file::tests::stated_in`.

## 2. Apply runs it first

- [ ] 2.1 In `crates/timber-core/src/apply.rs`, run the reading right after the head is found landed, answer its first refusal, and take the declarations, the installation and its target from what it answers, so that the policy and the maker are asked once; say so in the module's and the function's comments. In `crates/timber-core/tests/core/apply.rs`, leave `Credentials` out of the operations that count as asking a target, and add tests for each scenario of the `installation-apply` delta that the fakes can hold: another installation's settings, a bad `[workflow]` with no chain read, another host's adapter passed over. Check: `devenv shell -- moon run core:test-files -- --test core apply::`.
- [ ] 2.2 Bring the conformance suite's apply group (`crates/timber-conformance/src/core/apply.rs`) to the same count of what a target is asked, its `Watched` target among it. Check: `devenv shell -- moon run conformance:test-files -- apply`.
- [ ] 2.3 Hold that a host's definition of `nix_cache` with a setting `bucket` reads the settings of the installation asked for, in the tests of `crates/timber/src/commands/apply.rs`. Check: `devenv shell -- moon run cli:test-files -- --lib commands::apply::`.

## 3. The command

- [ ] 3.1 Add `timber check [--json]`: `Command::Check` in `crates/timber/src/lib.rs`, bound to nothing as `serve` is, and `crates/timber/src/commands/check.rs`, which finds the working tree's root, reads `PolicyFile::stated_in`, binds timber's own targets and the maker over `NoStores` with no credentials and no host's definitions (design 6), runs the reading for every installation and renders it as the `policy-check` delta states: a line `.config/timber.toml: <words>` for each refusal, each installation with its adapter where there is none, one document with `--json`, and the worst answer's exit. Tests in the same module hold each scenario of the delta that needs no process. Check: `devenv shell -- moon run cli:test-files -- --lib commands::check::`.
- [ ] 3.2 Hold the proof of the unit, a test `apply_refuses_the_same_policy_in_the_same_words` in `commands/check.rs`: a scratch repository whose landed policy names `[installations.web.live]` with `runs = { ci = "jenkins" }`, read by `timber check` in its checkout and by an apply of `live` over the real policy file, says the same words naming the installation, and the fake drive store, store, signer and target were asked nothing. Check: `devenv shell -- moon run cli:test-files -- --lib commands::check::tests::apply_refuses_the_same_policy_in_the_same_words`.
- [ ] 3.3 Add `crates/timber/tests/end_to_end/policy_check.rs`, the one run of the binary: in a scratch repository with an empty `PATH` and an empty home, `timber check` exits 0 on a policy that reads, exits 3 naming the installation once the working tree's file is broken, and leaves the home empty. Check: `devenv shell -- moon run cli:test-files -- --features tools --test end_to_end policy_check::`.
- [ ] 3.4 Say in `site/src/content/docs/guides/self-hosting.mdx`, in a section "The check of the policy" before "The timber workflow", what `timber check` reads and refuses, that `timber apply` refuses the same in the same words, that a definition only a host holds goes into the repository's `[adapters]`, and how a repository runs it: timber pinned with its other tools, a task of its own with the tag `check-timber` alone whose inputs name the policy, the roots' files and the file that holds the pin, `#check-timber` in each gate in the same change, and that `timber init` writes no task. Show a moon task as the example. Check: `devenv shell -- moon run site:build`.

## 4. timber's own gate

- [ ] 4.1 In one commit, add the task `policy` to `crates/timber/moon.yml` as design 7 gives it, `CARGO_TARGET_DIR` `$workspaceRoot/target/policy`, the one tag `check-timber` and a comment that says why the tree is its pin; require `#check-timber` in `[branches."bolt/*"]` and `[branches.main]` of `.config/sluice.toml`, place it on `["hosts"]` in `[place]`, and say so in that file's comments. Check: `devenv shell -- moon run cli:policy root:targets`, the second of which holds that no other task builds the binary in that folder.
- [ ] 4.2 In `check-release.sh`, fail a branch, `main` or `bolt/*`, that requires no `#check-timber`, naming both, and say so in its header; add the case to `check-release-cases.sh`. Check: `devenv shell -- moon run root:release-cases`.
- [ ] 4.3 Name the tag `check-timber` in the comment of `.moon/workspace.yml` that lists the tags, and in `CLAUDE.md`'s paragraph on the gate and its table of layers. Check: `devenv shell -- moon run root:format`.

## 5. The plugins

- [ ] 5.1 Write `plugins/boomdrive/boom/policies/timber.toml` as design 8 gives it, `plugins/boomdrive/README.md`, which says what the policy adds and names no version, `plugins/boomdrive/tests/policies.sh`, which compares the policy whole with the nine gates and names the file and each gate that is missing or differs, taking the file to read as its argument, and `plugins/boomdrive/moon.yml`, language `bash`, with the task `policies` tagged `check-fast`, whose inputs are the policy, the script, `/devenv.nix` and `/devenv.lock`; list `plugin-boomdrive: 'plugins/boomdrive'` in `.moon/workspace.yml`. The script also holds that a copy with no `[tier.low.bolt]` fails naming it. Check: `devenv shell -- moon run plugin-boomdrive:policies`.
- [ ] 5.2 Lint the new script. Check: `devenv shell -- shellcheck plugins/boomdrive/tests/policies.sh`.
- [ ] 5.3 In `plugins/claude-code/skills/setting-up-timber/SKILL.md`, add a part "The check of the policy" after the policy's tables, which teaches what the `claude-code-plugin` delta states, each rule with its claim's name, and number the parts after it. Say the same in the page's section on the skill, `site/src/content/docs/guides/claude-code.mdx`. Check: `devenv shell -- moon run plugin-claude-code:validate site:build`.

## 6. The specs

- [ ] 6.1 Read each delta of this change against what was built, and amend a requirement or a scenario that the build showed wrong. Check: `devenv shell -- moon run root:changes`.

## Workflow follow-up

- The verify stage runs the gate's checks once, at the end.
- Archive the change with `openspec archive` once every task is done and verified.
- Each other repository turns the plugin on in a change of its own, once a version of timber holds `timber check`.
