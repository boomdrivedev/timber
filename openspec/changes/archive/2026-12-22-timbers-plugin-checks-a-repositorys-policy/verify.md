# Verify

The verify stage's report on
`change/timbers-plugin-checks-a-repositorys-policy` at `5f9bcf098`,
against the bolt
`bolt/timber-checks-a-repositorys-policy-before-it-lands` at `ef550b4`,
which the head holds. The work holds, and nothing is left for the apply
stage.

## The checks

`sluice exec bolt/timber-checks-a-repositorys-policy-before-it-lands`, run
once, with no command, outside the devenv shell: **passed**, 55 tasks,
exit 0, in 4m 1s. Among them are the format, lint, typecheck and test
tasks of the crates, `conformance:coverage`, `root:targets`,
`root:changes`, `root:specs`, `plugin-boomdrive:policies`,
`plugin-claude-code:validate`, `site:build` and `site:test`.

What that run left out:

- `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`,
  `cli:dist-aarch64-darwin` and `site:release`, which run on the pool
  alone.
- `cli:policy`. The run took the bolt's policy at `ef550b4`, which does
  not require `#check-timber` yet. It was run alone, as
  `moon run cli:policy`: **passed**, naming `live` of `site` through
  `cloudflare_workers` and `github` of `timber` through `github_release`.

The end-to-end test of task 3.3, `policy_check::`, is of the by-hand layer
and was not run here. The built binary was run by hand in its place, as
`policy-check` below says.

## OpenSpec

- `openspec instructions apply --change timbers-plugin-checks-a-repositorys-policy --json`:
  state `all_done`, 15 of 15 tasks done.
- `openspec validate timbers-plugin-checks-a-repositorys-policy --strict`:
  the change is valid.
- Each MODIFIED requirement names one that `openspec/specs/` holds.

## The requirements and the work

### policy-check

The built binary was run in a scratch repository with an empty `PATH` and
an empty home, which stayed empty. The tests named are of
`commands::check::tests`, and passed.

- **Reads the checkout's policy alone.** `Command::binding` answers absent
  for `check`, and the targets are bound over `NoStores`. By hand, a policy
  that reads exits 0. An edit not committed is refused
  (`an_edit_not_yet_committed_is_what_is_read_from_any_folder_of_the_tree`),
  and a checkout with no policy exits 4 naming the file.
- **Refuses each part.** A bad installation, the table of the older form, a
  bad `[workflow]`, two parts at once and a claim by a signer not named
  each have a test. `reading::every_part_refused_is_answered_in_order_and_hides_no_other`
  holds the order.
- **Each target's settings by its adapter.** `floder` is refused naming
  `live` and `web`; a repository's definition with no `apply` is refused;
  `fly`, which nothing defines, exits 4.
- **Runs with no target.** Absent with `runs`, and exit 0 with neither.
- **A refusal the reader can act on.** Each line begins
  `.config/timber.toml: `, the exit is the worst refusal's, and `--json`
  is one document of two refusals for two parts refused.
- **The task is the repository's own.** The change leaves `timber init` as
  it was, which writes the workflow alone.

### installation-apply

- **The whole policy first.** `applying` runs the reading right after the
  head is found landed. `apply_refuses_the_same_policy_in_the_same_words`
  compares the two answers' words, with the drive store, the store, the
  signer and the target asked nothing. Another installation's settings and
  a bad `[workflow]` each stop the apply in `core`'s `apply::` tests, with
  no chain read. For a part that is absent, apply adds the revision to the
  same words, as design 4 states.
- **Another host's adapter passed over.**
  `another_installation_on_an_adapter_this_host_lacks_is_passed_over`, and
  the host's `nix_cache` with `bucket` reads its settings in
  `commands::apply`.
- **Settings ask nothing of what a target runs.** The tests of the core,
  the command and the conformance suite leave out `Credentials` alone from
  what a target is asked.
- **Apply reaches the target the installation names.** Its four scenarios
  stand, and `Targets::of` is the one place that finds a target, for
  apply, `timber init actions` and the reading.

### landed-policy and policy-file

`stated_in` is no operation of the seam, and only `timber check` calls it.
The `stated_in` tests hold one tree, committed and checked out, to the same
words for a bad installation, a bad `[workflow]`, a claim by a signer not
named and a root's file, the checkout's naming no revision.

### the-gate

- moon lists `cli:policy` alone under `check-timber`, its one tag. Its
  inputs hold `.config/timber.toml`, the crates' sources, the manifests,
  `Cargo.lock` and `rust-toolchain.toml`, and no file of `site/`.
- `.config/sluice.toml` requires `#check-timber` of `bolt/*` and `main`,
  beside what each required, and places it on the hosts.
- `root:targets` passes with `cli:policy` in `target/policy`.
- The tasks that moon lists under `check-static` are the scenario's, each
  tagged `check-fast` too.

### boomdrive-plugin

- `plugin-boomdrive:policies` found the nine gates, each requiring
  `#check-timber` alone, and its own copy with no `[tier.low.bolt]`
  refused by name.
- The folder holds its policy, README, moon project and check, which
  `plugins/**` of timber's component holds. None names a version of timber,
  a command or a runner's task.

### claude-code-plugin

`setting-up-timber`, part 4, teaches the pin, the task, its one tag, its
inputs and the one change that holds the task and the gates' entries, and
says to write no other check of the policy. The scenario of a fresh session
was judged by reading the skill; no session was run.
