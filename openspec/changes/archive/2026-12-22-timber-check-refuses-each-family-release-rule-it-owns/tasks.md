# Tasks

Every command runs from the place's root. The headings are for reading,
and each task's check is its own. The change proposes no claim to Boom: the
claims it rests on are accepted, and what is decided here is design.md's.
Three rules are left out, and design.md's Non-Goals name them: build none
of them here.

## 1. What the rules read

- [x] 1.1 Take `sluice-core` and `sluice-seams` at 9804b334d12d52f03af71b92ecd9860b799c2f42, `yaml-rust2` 0.11 and `shlex` in the workspace's `Cargo.toml`, each with a comment that says why, and in `crates/timber/Cargo.toml` (design 2, 4 and 5). Add `crates/timber/src/commands/check/gates.rs`: the text of `.config/sluice.toml` read by `Policy::parse` into a struct of timber's own, with main's gate, each `bolt/` table, and the workflow and ref of each pool's `github` signer; a refusal unreadable naming the file, sluice's words and the revision, a constant. Tests hold a file with two gates and a pool, one with no main, an unknown key, and the constant to `Cargo.lock`. Check: `devenv shell -- moon run cli:test-files -- --lib commands::check::gates::`.
- [x] 1.2 Give `nix/git-crates.nix` an entry for each new git crate of `Cargo.lock`, sluice's three and weir's four at sluice's revision of weir, each hash the one that the check's failure names. Check: `devenv shell -- moon run nix:typecheck`.
- [x] 1.3 Hold the new crates' licenses to `deny.toml`. Check: `devenv shell -- moon run root:lint-cargo-deny`.
- [x] 1.4 Give `PolicyFile` `read_in(checkout)`, which answers `Stated`, the channel patterns and the signers, each a `SeamResult`, from one reading of the working tree's file, and make `stated_in` its `stated`; give one function that reads any file of the working tree as `in_checkout` does, for the two files beside the policy (design 4). Tests hold the patterns and signers of a file, and that a signer that cannot be read hides no other part. Check: `devenv shell -- moon run cli:test-files -- --lib profiles::policy::file::tests::read_in`.
- [x] 1.5 Split `crates/timber-core/src/actions.rs`: a public function makes the workflow from the branch, the patterns, the declared installations, the targets and the action, and `actions()` calls it after the landing, the policy's answers unchanged in their order. A test holds that the function gives the bytes that `actions()` gives of the same policy. Check: `devenv shell -- moon run core:test-files -- --test core actions::`.
- [x] 1.6 Bring `stated_in_reads_a_symbolic_link_by_its_text` to what `read_in` answers: a root's file beneath a linked folder leaves the signers and the acceptance unreadable, naming the file, and hides no other part (design 4). Check, whole and not by a filter: `devenv shell -- moon run cli:test`.

## 2. The workflows

- [x] 2.1 Add `crates/timber/src/commands/check/workflows.rs`: each `.yml` and `.yaml` file of `.github/workflows/` parsed by `yaml-rust2`, one that cannot be read unreadable naming it, and `timber.yml` compared by its meaning with the core's text, naming the first path that differs, `registry` let through at its one value, and the file missing where the spec asks for it (design 4). Tests hold each scenario of "timber.yml is the workflow that timber init actions writes" and of "A checkout that needs timber.yml holds it", a `registry` of another value, and a file that is no YAML. Check: `devenv shell -- moon run cli:test-files -- --lib commands::check::workflows::timber_yml`.
- [x] 2.2 Add to it the table of design 5 and the reading of a step's `uses` and `run`, and refuse each step that it names, with its workflow, job, and the step's name or number. Tests hold each scenario of "No other workflow publishes, deploys or builds a site by steps of its own" and of "No step of a workflow installs Nix", a continued line, an option between a command's words, an action in another case, and every row of the table once. Check: `devenv shell -- moon run cli:test-files -- --lib commands::check::workflows::steps`.

## 3. The rules

- [x] 3.1 Add `crates/timber/src/commands/check/release.rs` with `Broken` (design 6) and the rules of the outputs, the gates, the acceptance and the signers over plain values, in the spec's order, a rule passed over where a part it rests on was refused or the checkout holds no `.config/sluice.toml`. Tests hold each scenario of those four requirements, of "timber check reads sluice's policy as sluice reads it" and of "A repository's own choices are not checked again". Check: `devenv shell -- moon run cli:test-files -- --lib commands::check::release::`.
- [x] 3.2 In one commit: run the rules in `commands/check.rs` after the reading, print each refusal under its own file and give `file`, `entry` and `claim` in the document; bring the command's tests to policies that the rules pass, and add the scenarios of "timber check refuses each rule of a release that a checkout breaks"; say in the module's comment what is read and which three rules are not held; name `[workflow] action` in `.config/timber.toml` with its reason, write `.github/workflows/timber.yml` as timber writes it with the one line `registry`, and add `/.config/sluice.toml` and `/.github/workflows/**/*` to the inputs of `policy` in `crates/timber/moon.yml` (design 8). Check: `devenv shell -- moon run cli:test-files -- --lib commands::check::tests::` and `devenv shell -- moon run cli:policy`, the second of which reads timber's own files.
- [x] 3.3 Hold that no rule stops an apply: a test `a_broken_rule_of_a_release_stops_no_apply` in `commands/check.rs`, over a landed tree that packs an output as `npm` and whose `bolt/*` gate lacks its task, where `timber check` refuses both and an apply answers as over the tree that breaks neither. Check: `devenv shell -- moon run cli:test-files -- --lib commands::check::tests::a_broken_rule_of_a_release_stops_no_apply`.
- [x] 3.4 Bring `crates/timber/tests/end_to_end/policy_check.rs` to a checkout that the rules pass, with its `.config/sluice.toml` and its `timber.yml`, and add a run in which the binary, with an empty `PATH` and an empty home, refuses a gate that lacks an output's task, naming `.config/sluice.toml`, and exits 1. Check: `devenv shell -- moon run cli:test-files -- --features tools --test end_to_end policy_check::`.
- [x] 3.5 Hold that timber's own files still pass `check-release.sh`, which this change leaves as it is. Check: `devenv shell -- moon run root:release`.
- [x] 3.6 Lint `timber.yml` as it is written. Check: `devenv shell -- moon run root:lint-actionlint`.

## 4. The words

- [x] 4.1 In `site/src/content/docs/guides/self-hosting.mdx`, "The check of the policy", say which files the check reads, give each rule with what a refusal asks for, the list of design 5, that a gate names a task beside its tag, that `timber apply` judges no rule of a release, and the three rules that a pass says nothing of; add the two inputs to the moon example. Check: `devenv shell -- moon run site:build`.
- [x] 4.2 In `plugins/claude-code/skills/setting-up-timber/SKILL.md`, "The check of the policy", teach what the `claude-code-plugin` delta states, each rule with its claim's name, and add the two inputs to the example. Check: `devenv shell -- moon run plugin-claude-code:validate`.

## 5. The specs

- [x] 5.1 Write the Purpose of `openspec/specs/policy-check/spec.md` to say that the check also refuses each rule of a release that timber owns, and read each delta of this change against what was built, amending what the build showed wrong. Check: `devenv shell -- moon run root:changes`.

## Workflow follow-up

- Building waits for the person's yes to the unit's new words, which the planner asks for.
- The verify stage runs the gate's checks once, at the end.
- Archive the change with `openspec archive` once every task is done and verified.
- Each other repository takes the check in a change of its own, once a version of timber holds these rules.
