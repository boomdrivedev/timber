# Verify

**Verdict: holds.** Every check that ran passes, OpenSpec holds the change
valid with every task done, and reading the work against the specs found no
requirement that it misses. The change can be archived.

## The checks

`sluice exec bolt/timber-checks-a-repositorys-policy-before-it-lands`, run
once at da8a0b325 against the bolt at 4362d663c: 43 tasks passed, 33 of
them replayed from the cache, and none failed, exit 0. `cli:test` ran, 985
library tests and 62 others passed. `cli:policy` ran over timber's own
files and passed.

It left out `cli:dist-*` and `site:release`, which run only in the pool
`forge`, so no archive was built here.

## OpenSpec

- `openspec instructions apply --json`: 17 of 17 tasks done.
- `openspec validate --strict`: the change is valid.

## The requirements

Each was read against the code and its tests. The tests named are in
`crates/timber/src/commands/check.rs` and `check/`, and passed in the run
above unless it says otherwise.

| Requirement | Finding |
|---|---|
| timber check reads the checkout alone | Met. The binary's run with an empty `PATH` and home is `end_to_end/policy_check.rs`, of `check-tools`, which this stage did not run |
| Each refusal is one the reader can act on | Met |
| timber check refuses each rule that a checkout breaks | Met: the break's line, three refusals beside a bad installation, and the document |
| timber.yml is the workflow that timber init actions writes | Met: `workflows::timber_yml`, and `cli:policy` over timber's own file |
| A checkout that needs timber.yml holds it | Met |
| No other workflow publishes, deploys or builds a site | Met: each scenario, and each row of the table once |
| No step of a workflow installs Nix | Met |
| Each output is packed as a file and names its task | Met |
| sluice's policy is read as sluice reads it | Met: `gates.rs`, its revision held to `Cargo.lock` |
| Main's gate and each bolt's gate require each output's task | Met |
| The acceptance asks each output its own task's verdict | Met |
| Each workflow signer is the workflow that signs its kind | Met |
| A repository's own choices are not checked again | Met |
| The rules of a release stop no apply | Met: `a_broken_rule_of_a_release_stops_no_apply` |
| `the-gate`: `cli:policy` in a task of its own | Met: `cli:policy` passed, with the two new inputs |
| `releases`: timber's own policy | Met: `timbers_own_policy_reads` holds the action's commit |
| `claude-code-plugin`: both requirements | Met by the skill's text. No fresh session was run for their scenarios |
