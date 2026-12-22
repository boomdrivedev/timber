# Verify: an-environments-binding-names-its-setup <!-- boom: allow environment -->

Verified on `change/an-environments-binding-names-its-setup` at <!-- boom: allow environment -->
`5cb845c4`, against `bolt/an-environment-names-the-setup-its-ci-runs`. <!-- boom: allow environment -->

## Outcome

The work holds. The checks pass, every task is done, the change
validates strictly, and every requirement and scenario of its four
delta specs is met by the code. The notes below leave no requirement
unmet, so the change is archived.

## The checks

`sluice exec` on the bolt, run once with no command, ran the checks the
head touches since `c062e75`: `root:format`, `nix:typecheck`,
`cli:schema-generated`, and lint and typecheck of `seams`, `fakes`,
`core`, `verify`, `conformance` and `cli`. **Passed: 15 tasks, exit 0.**
The results are recorded under their keys for `5cb845c`.

## OpenSpec

- `openspec instructions apply --change <name> --json`: state
  `all_done`, 11 of 11 tasks done.
- `openspec validate <name> --strict`: the change is valid.
- The two MODIFIED requirements of `policy-file`, "The installations'
  words are read" and "An installation's words outside C.10 are
  unreadable", keep every scenario of `openspec/specs/policy-file/spec.md`
  and add one each, so the archive drops none.
- Task 4.1: `boom show timber-reads-an-installations-setup-beside-its-ci-binding`
  answers the decision proposed (`5bd6ece9aed7`, in entry 5795), caused
  by `an-installation-applied-in-ci-names-its-setup` and citing
  `a-pool-names-the-setup-of-its-machines`,
  `an-apply-runs-wherever-the-operator-binds-it`,
  `timbers-action-installs-the-installations-setup-from-its-own-pins`,
  `a-tools-action-reads-the-policy-from-the-tool` and
  `a-released-schema-version-never-changes`.

## Requirements and scenarios

Each scenario was traced to the code that does it and the test that
asserts its THEN. Each scenario below is met.

| Spec | What holds it |
|---|---|
| policy-file, an installation applied in CI names its setup | `policy/file/mod.rs`: `InstallationTable` takes `setup`, and `setup_of`, called after `applied_by_of`, answers a string as one name and an array as names in their order, each as written, judging none by a list. Tests: `setup_one_for_staging_of_a_component`, `setup_two_in_the_order_of_their_install` and `setup_a_name_the_profile_does_not_know_is_carried_as_written` (`acme-tools`). |
| policy-file, no `setup` names none | `setup_of` answers `vec![]` for a `setup` left out and for `[]`. Tests: `setup_unwritten_names_none` and `setup_an_empty_list_names_none`. |
| policy-file, a `setup` outside its form | `setup_of` refuses a value that is no string and no array, an array item that is no string, an empty name and a name written twice, each naming the table and `setup`, the name too where it is twice, and saying `SETUP_FORM`. The snapshots of `setup-that-is-a-number`, `setup-given-a-table`, `setup-of-no-name`, `setup-list-holding-a-number` and `setup-naming-one-twice` (which names `proto`) answer the channels and the installations unreadable with the scenarios' words. |
| policy-file, only CI names a setup | `setup_of` refuses names where `applied_by` is no `AppliedBy::Ci`, saying only an installation whose `runs` names `ci` names a setup, as a kind's host and a scheduler's machine keep their own tools. Snapshots: `setup-on-a-kinds-installation` (`[installations.cache]`) and `setup-with-no-runs`. Test: `setup_an_empty_list_on_a_schedulers_installation_names_none` (`close`, applied by the scheduler `dagu`). |
| policy-file, the installations' words (MODIFIED) | Step 4 hands `setup` to `tables()` after `runs`, so `setup` is no nested installation. Test: `setup_beside_ci_makes_no_channel` (`listed` answers the givens alone). The refusal of any other key names `setup` after `runs`; the `a-targets-key-on-an-installation` and `access-on-the-installation` snapshots take the new words. |
| policy-file, words outside C.10 (MODIFIED) | The snapshot of `toolchain-beside-the-setup` names `[installations.site]` and `toolchain`. |
| seam-contracts | `timber-seams/src/policy.rs`: `SetupName`, and `DeclaredInstallation.setup` under `#[serde(default, skip_serializing_if = "Vec::is_empty")]`. Test: `setup_is_written_and_read_back` (`["proto"]`, `["mise", "proto"]` in order, no `setup` key for none, and an answer with no `setup` read as none and written back with none). No apply, publish, check or move reads `setup`: outside tests, its only readers are the policy file profile that makes it and status, which copies it and prints it. |
| conformance-suite | `timber-conformance/src/seams/policy.rs`: the scenario "each installation's setup", which cites 136, declares `cache` (`proto`), `stage` (`mise`, `proto`) and the manual `prod` (none), all applied by `github-actions`, and its failure words name each installation's setup. `Declares` carries `setup` and `answered()` copies it. The policy file's rig in `end_to_end/policy_file.rs` writes `setup = [...]` after `runs` where there is one. |
| installation-status, the setup | `timber-core/src/status.rs`: `InstallationStatus.setup`, copied from the declared installation, under `skip_serializing_if = "Vec::is_empty"`. Test: `status_carries_each_installations_setup` (`srv` with `[proto]`, `desk` with none, the fake target asked nothing, and the JSON). |
| installation-status, the command line | `commands/status.rs`'s `installation` pushes `setup` then the names joined by `, ` right after the `applied by` part, and nothing where there are none. Test: `each_installations_setup_prints_on_its_line_and_in_its_json` (`srv`'s line ends `; applied by ci github-actions; setup mise, proto`, `desk`'s holds no `setup`, and `--json` carries `["mise", "proto"]` and no `setup` for `desk`). |

The site's `targets.mdx`, in "What runs an installation's apply", and
`surfaces.mdx`, with its example line ending `; setup proto`, say each
point that tasks 2.4 and 3.3 name.

## Notes

None of these leaves a requirement unmet.

- The gate runs no test and the site has no `check-static` task, so the
  checks ran neither the tests named above nor `site:build`. Each task's
  own check ran them in the apply stage; the tests are in `check-fast`,
  and the policy file's run of the conformance scenario is in
  `check-tools`.
- timber-fakes builds no `DeclaredInstallation`, so task 1.2 changed
  nothing there.
- The decision of task 4.1 is proposed and waits on the person's
  acceptance in Boom.
- timber's store records no setup: version 3's `Declared` installation
  holds none, as the proposal's "Out of scope" says.
