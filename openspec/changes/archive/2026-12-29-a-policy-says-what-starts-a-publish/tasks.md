# Tasks

Each new test's name begins with the last word of its filter, so the filter runs
it and nothing passes for want of a match. The tests run on the computer that
runs the bolt's tests. No test calls AWS or GitHub.

## 1. The policy names what starts a publish

- [x] 1.1 `timber-seams`: `StartedBy`, `CodeBuild` and `ReleaseBinding` in `policy.rs`, `Policy::release`, `WorkflowPolicy.publish`, and their machine-readable forms with a round trip, none written where none is named. Check: `sluice exec main -- moon run seams:test-files -- policy::tests::release_`
- [x] 1.2 `timber-verify`, `policy/keys.rs` and `policy/mod.rs`: `[publish]`, `[ci]` and `[ci.codebuild]` among the known keys; one reader of every `runs`, given the table and the keys that it allows; `codebuild` among the CI services, with the new words of the refusal; and a binding of `codebuild` with no table. `codebuild_of` alone holds the keys of `[ci.codebuild]` and their forms. Each scenario of `release-binding` on the two tables, and a file for each wrong one under `policy/wrong/` with its snapshot. Check: `sluice exec main -- moon run verify:test-files -- --lib policy::tests::release_`
- [x] 1.3 `timber-verify`, `policy/mod.rs`: `setup` refused on an installation that `codebuild` applies, and the changed words of the scenarios that stand. Check: `sluice exec main -- moon run verify:test-files -- --lib policy::tests::setup_`
- [x] 1.4 `timber-fakes`: the fake policy answers what a test sets at a revision and for the checkout, records the call and can fail. Check: `sluice exec main -- moon run fakes:test-files -- policy::tests::release_`
- [x] 1.5 `timber-conformance`: the policy's group holds what starts a publish, and the workflow's policy with it, at the group's marker; the rigs of the fake policy and of the policy file declare it. Check: `sluice exec main -- moon run conformance:test-files -- --test suite the_fake_policy_keeps_the_policys_contract` and `sluice exec main -- moon run command:test-files -- --features tools --test end_to_end policy_file::the_policy_group_over_the_policy_file`
- [x] 1.6 `timber-command`, `commands/policy.rs`: what starts a publish, as text and as `publish` in the JSON, with a snapshot of each and of a policy that names nothing. Check: `sluice exec main -- moon run command:test-files -- --lib commands::policy::tests::release_`
- [x] 1.7 `site/src/content/docs/guides/self-hosting.mdx`: a section "What starts a publish" with the four bindings, which of them starts by itself today and which waits for a person or a clock, that no timber starts `codebuild` yet, and what no table means. Check: `sluice exec main -- moon run site:build`

## 2. A publish of a branch

- [x] 2.1 `timber-core`, a new module `release`: the branch's newest landing, refused where it is as last fetched; the publish; a follow of each version made; and a follow with none; over the fakes, with each scenario of `release-binding` on a publish with no revision, a second start among them. Check: `sluice exec main -- moon run core:test-files -- --test core release::release_`
- [x] 2.2 `timber-command`, `commands/publish.rs`: the revision optional; the answer with `publish` and `follow`, its text, its exit as the worst of both, and the refusals of a verdict that no landing gives asked before each act; a publish of a revision with the bytes that it had. Check: `sluice exec main -- moon run command:test-files -- --lib commands::publish::tests::branch_`
- [x] 2.3 `timber-command`, `tests/end_to_end/laptop.rs`: a scheduler's one command, `timber publish`, in a scratch repository with two merges, run twice. Check: `sluice exec main -- moon run command:test-files -- --features tools --test end_to_end laptop::branch_`
- [x] 2.4 The guide's section of 1.7: the scheduler's one line, and that a second start does no harm. `plugins/claude-code/skills/setting-up-timber/SKILL.md`: `[publish]` among the policy's tables, and `timber publish` with no revision. Check: `sluice exec main -- moon run site:build plugin-claude-code:validate`

## 3. A build in AWS is named and not started

- [x] 3.1 `timber-command`, `commands/publish.rs`: the refusal where `[publish]` names `codebuild`, with a revision and with none, before a signer or the store is asked; a policy that can't be read answered as today; and a kind, a scheduler, `github-actions` and nothing published on the computer. Check: `sluice exec main -- moon run command:test-files -- --lib commands::publish::tests::codebuild_`
- [x] 3.2 `timber-command`, `commands/apply.rs`: the refusal for an installation, in the words of the same function, before the question at a terminal and before a target is asked. Check: `sluice exec main -- moon run command:test-files -- --lib commands::apply::tests::codebuild_`

- [x] 3.3 `timber-command`, `commands/in_aws.rs`: a publish judged at the branch's newest landing, and else at the checkout's landed head or at the revision named, with tests of a head that has not landed, of no local branch, of a checkout that is behind and of a newest landing that can't be read; and the sentence on what starts a publish in the module comment of `timber-fakes`, `policy.rs`. Check: `sluice exec main -- moon run command:test-files -- --lib commands::publish::tests::codebuild_`

## 4. The workflow and the check follow the policy

- [x] 4.1 `profiles/workflow/github/mod.rs`: the triggers and the header by what starts a publish, with today's bytes for `github-actions` and for none, and a snapshot for a publish elsewhere. Check: `sluice exec main -- moon run command:test-files -- --lib profiles::workflow::github::tests::publish_`
- [x] 4.2 `timber-core`, `actions.rs`: `installations_in_ci` keeps the installations of the service that its words name, and asks no target of another. Check: `sluice exec main -- moon run core:test-files -- --test core actions::service_`
- [x] 4.3 `commands/check/workflows.rs` and `commands/check.rs`: `timber.yml` held to the text of 4.1, and needed where `[publish]` names `github-actions`. Check: `sluice exec main -- moon run command:test-files -- --lib commands::check::tests::publish_`
- [x] 4.4 The guide's section of 1.7 and the skill `setting-up-timber`: that `timber init actions --force` writes the workflow anew after a change of `[publish]`, and that `timber check` asks for it. Check: `sluice exec main -- moon run site:build plugin-claude-code:validate`
