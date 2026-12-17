# Tasks

The rule this change writes is `every-merge-and-each-deploy-runs-one-timber-workflow@7f26827cd36a`,
which design proposed to Boom. The proof's form is a construction
choice, and stays in this change's design.

## 1. The group ends with the component

- [x] 1.1 In `crates/timber-core/src/actions.rs`, end the job's group with `-${{ inputs.component }}`, as design 1 gives it. The comment above it cites `every-merge-and-each-deploy-runs-one-timber-workflow@7f26827cd36a`, proposed, and says the group departs from the accepted `@cd1675e7209f` until the person accepts it. In `crates/timber-core/tests/core/actions.rs`, `actions_the_jobs_concurrency` holds the new group, and the two snapshot tests hold their snapshots under a description that cites the same version. Write each changed snapshot by running the check once with `INSTA_UPDATE=always`, and read each before keeping it. Check: `devenv shell -- moon run core:test-files -- --test core actions::`.
- [x] 1.2 In `site/src/content/docs/guides/self-hosting.mdx`, the section "The timber workflow" shows the new group, and "One run at a time" says that each component's follow of a channel runs one at a time, and that a follow of one component never takes the place of another's. A comment in the source beside each cites `@7f26827cd36a`, proposed, and says the group departs from the accepted `@cd1675e7209f` until the person accepts it. Check: `devenv shell -- moon run site:build`.

## 2. The proof by hand

- [ ] 2.1 Add `crates/timber/tests/end_to_end/live/actions_workflow.rs`, named under `live` in `main.rs`, as design 2 gives it: one test, `the_written_workflow_on_a_push_and_a_dispatch`, which refuses to run without `TIMBER_TOOLS_ACTIONS_WORKFLOW` or with a repository of another owner than boomdrivedev, naming the setting; pushes the policy and the written workflow to the repository's default branch, and dispatches it there; prints each run and, for the push, whether GitHub took the blank name; and pushes a commit that removes both files, whatever the run answered. Its doc comment says what it runs and what it leaves. Nothing in it asserts which answer GitHub gives. Check: `devenv shell -- moon run cli:lint cli:typecheck`, and `devenv shell -- moon run cli:actions-workflow` with the setting unset fails naming it.
- [ ] 2.2 In `crates/timber/moon.yml`, add the task `actions-workflow` beside the other proofs by hand: it extends `end-to-end`, runs `cargo test -p timber --features tools --test end_to_end live::actions_workflow:: -- --nocapture`, takes `$TIMBER_TOOLS_ACTIONS_WORKFLOW`, `$TIMBER_TOOLS_GH_CLI` and `$TIMBER_TOOLS_GIT` as inputs, builds in `target/actions-workflow`, and is tagged `check-actions-workflow`. Its comment says what it proves, what the setting names, and that no gate runs it (`no-gate-check-needs-a-persons-sign-in`). Check: `devenv shell -- moon run cli:actions-workflow` with the setting unset fails naming it.

## 3. The specs

- [ ] 3.1 Read the delta spec against what was built, each requirement 500 characters or fewer. Check: `devenv shell -- openspec validate timber-workflow-group-ends-with-its-component --strict` and `devenv shell -- moon run root:changes`.
