# Verify: an-installation-holds-its-rules-for-agents-acts

Verified on `change/an-installation-holds-its-rules-for-agents-acts` at
`e403110d`, against `bolt/timber-holds-each-installations-rules-for-agents`.

## Outcome

The work holds. The checks pass, every task is done, the change
validates strictly, and every requirement and scenario of its three
delta specs is met by the code. The notes below leave no requirement
unmet, so the change is archived.

## The checks

`sluice exec bolt/timber-holds-each-installations-rules-for-agents`, run
once with no command, ran the checks the head touches since `fe637b8`:
`root:format`, `nix:typecheck`, `cli:schema-generated`, and lint and
typecheck of `seams`, `fakes`, `core`, `verify`, `conformance` and `cli`.
**Passed: 15 tasks, exit 0.** The results are recorded under their keys
for `e403110`.

## OpenSpec

- `openspec instructions apply --change an-installation-holds-its-rules-for-agents-acts --json`:
  state `all_done`, 8 of 8 tasks done.
- `openspec validate an-installation-holds-its-rules-for-agents-acts --strict`:
  `Change 'an-installation-holds-its-rules-for-agents-acts' is valid`.
- The two MODIFIED requirements of `policy-file`, "The installations'
  words are read" and "An installation's words outside C.10 are
  unreadable", keep every scenario of `openspec/specs/policy-file/spec.md`
  and add one each, so the archive drops none.
- Task 3.1: `boom show timber-reads-each-installations-rules-for-agents-acts-from-its-agents-table`
  answers the decision proposed (`5c2d67d6c1bb`, in entry 5356), citing
  `an-agents-act-passes-its-installations-rules`,
  `every-gate-names-its-approvers-as-members`,
  `a-yes-grants-temporary-access-for-one-task`,
  `a-soak-names-an-installation-and-a-duration-in-timber-and-weir` and
  `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`.

## Requirements and scenarios

Each scenario was traced to the code that does it and the test that
asserts its THEN. Each scenario below is met.

| Spec | What holds it |
|---|---|
| policy-file, the installations' words | `policy/file/mod.rs`: `InstallationTable` takes `agents`, and step 4 hands `agents` to `tables()` after `address`, so `[installations.<name>.agents]` is no nested installation. The refusal of any other key names `agents` among the words. Tests: `agents_written_inline_read_as_a_table` for the table form, the `a-targets-key-on-an-installation.toml` snapshot with its new words, and `access-on-the-installation.toml` for `access` on the installation's own table. |
| policy-file, `agents` holds the rules | `agents_of` reads `policy`, `approvers` and `access` in the design's order, and changes nothing of the channel. Tests: `agents_auto_for_staging_of_a_component` (with `listed` showing that staging makes no channel), `agents_waiting_on_a_team_of_their_own`, `agents_written_inline_read_as_a_table` and `agents_waiting_on_an_installation_that_moves_on_its_own` (with `listed`). |
| policy-file, no rules wait as manual | `agents_of` answers `manual` on the installation's own approvers where `agents` or its `policy` is unwritten, and takes the installation's approvers where `approvers` is unwritten. Tests: `agents_unwritten_on_a_manual_installation_wait_on_its_approvers`, `agents_unwritten_on_an_installation_that_moves_on_its_own_name_no_approver`, `agents_with_no_policy_are_manual` and `agents_with_no_approver_take_the_installations`. |
| policy-file, an `access` | `AccessTime::parse` takes `^[1-9][0-9]*[mh]$` and refuses one past sixty minutes, with `AccessRefusal` telling the form from the hour. The profile carries the text as written. Tests: `agents_access_is_carried_as_written` (`30m`, and `60m` never `1h`), `agents_access_unwritten_is_none`, and the snapshots of `agents-access-of-two-hours`, `-sixty-one-minutes`, `-a-day`, `agents-access-that-is-a-number` and `agents-access-of-no-time`. Each names `[installations.prod.agents]` and `access` with the scenario's words. |
| policy-file, rules outside their form | The snapshots of `agents-that-are-no-table`, `agents-policy-word-there-is-not`, `agents-approvers-of-acts-that-go-at-once`, `agents-access-of-acts-that-go-at-once`, `agents-approver-that-is-a-person`, `agents-empty-approvers`, `agents-requiring-a-claim` and `agents-another-key`. Each names the installation's `agents` table and the key or word, with the scenario's words. |
| seam-contracts | `timber-seams/src/policy.rs`: `AgentRules` with its `Default`, `manual` with no approver and no access. `access` is written only where there is one, and `DeclaredInstallation.agents` is under `#[serde(default)]`. Tests: `agents_rules_are_written_and_read_back` (production's exact JSON, staging with no `access` key, and an answer from before read as `manual` and written back as `{"policy": "manual", "approvers": []}`) and `agents_access_reads_its_form`. No apply, publish, check or move reads `agents`: outside tests, the one reader is the policy file profile that makes it. |
| conformance-suite | `timber-conformance/src/seams/policy.rs`: the scenario "each installation's rules for agents' acts", which cites 136, declares `cache`, `stage` and `prod` as the scenario writes them. Its failure words name each installation's rules. `Declares::answered()` gives `manual` on `waits_on`'s teams where it writes no rules. The fake's rig declares `answered()`. The policy file's rig, in `end_to_end/policy_file.rs`, writes `[installations.<name>.agents]` with `policy`, `approvers` where there are any and `access` where there is one. |

The site's section "An installation's rules for agents' acts" in
`site/src/content/docs/guides/integrations/targets.mdx` says each point
that task 2.4 names.

## Notes

None of these leaves a requirement unmet.

- The site has no `check-static` task, so the gate ran none for
  `targets.mdx`. `site:build`, task 2.4's check, is in `check-fast`.
- An `AccessTime` read from an answer's JSON is not checked for its form.
  `minutes()` reads a text outside the form, or past the hour, as sixty
  minutes, so it never names more than a yes grants.
- The decision of task 3.1 is proposed and waits on the person's
  acceptance in Boom.
- timber's store holds no rules until boomdrive-cloud defines a version
  of `Declared` whose installation holds `agents`, as the proposal's
  "Out of scope" says.
