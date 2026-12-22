# Verify

**Verdict: falls short.** One test of `cli:test` fails, so the change is
not archived. Every other check passes, OpenSpec holds the change valid,
and reading the work against the specs found no requirement that it
misses.

## The checks

`sluice exec bolt/timber-checks-a-repositorys-policy-before-it-lands`, run
once at 233c8e54b against the bolt at 4362d663c: 43 tasks passed and 1
failed, exit 1. It left out `cli:dist-*` and `site:release`, which run only
in the pool `forge`, so no archive was built here.

`failed: cli:test`, 984 passed and 1 failed:

```text
---- profiles::policy::file::tests::stated_in_reads_a_symbolic_link_by_its_text stdout ----
panicked at crates/timber/src/profiles/policy/file/tests.rs:3681:18:
answered Ok(Stated { ..., acceptance: Err(Unreadable(Unreadable { ...,
what: ".config/timber.toml", said: Some("[roots.acme] names trusted_root =
\"roots/acme.json\", and the revision holds no file roots/acme.json") })),
channels: [], action: Ok(None) }), not unreadable
```

The cause: ba0547936 and the commits before it make `stated_in` the
`stated` of `read_in`, which keeps a signer or a root that cannot be read
apart from the other parts (design 4). So `stated_in` answers `Ok`, with
the refusal in `acceptance`. The second half of the test, a root's file
beneath a linked folder, still expects the whole answer to be unreadable.
The refusal's words are the ones the test looks for: the behaviour is the
design's, and the test was not brought to it. The filtered checks of tasks
1.4 and 3.2 do not run this test.

## OpenSpec

- `openspec instructions apply --json`: 16 of 16 tasks done.
- `openspec validate --strict`: the change is valid.
- `openspec archive`: not run, since a check fails.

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

## What the apply stage does

Bring `stated_in_reads_a_symbolic_link_by_its_text` to `read_in`'s answer:
the refusal of `roots/acme.json` in `signers` and in `stated.acceptance`.
Then run `moon run cli:test` whole, not by a filter.
