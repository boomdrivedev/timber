# Verification

The repository's checks pass, OpenSpec's hold, and the work meets each
requirement of the change's specs. Verified at `cfe5deddd` against
`bolt/timbers-core-names-no-github-in-its-workflow`, at `470d5a239`. That
commit merges the bolt, which already held `origin/main` at `6d92c8a2b`; the
merge had no conflict. The agent that verified it did not write the change.

## The checks

`sluice exec bolt/timbers-core-names-no-github-in-its-workflow`, run once:
exit 0, "passed: 21 tasks", "recorded 21 results under their keys for
cfe5ded". No test failed, so none was run again. It left out the three
archives `cli:dist-*` and `site:release`, which run only in the pool.

## OpenSpec

- `openspec instructions apply --json`: 10 of 10 tasks complete, none
  remaining.
- `openspec validate --strict`: "Change
  'timbers-core-names-no-github-in-its-refusals' is valid".

## Requirements read against the work

Each test named here is among the passes that the checks printed.

| spec | requirement | what was read | |
|---|---|---|---|
| `installation-apply` | The refusal of a key's place is held word for word | five tests `refusal_words_no_store_*` and `refusal_words_address_*` in `commands/check.rs`, each with the scenario's whole sentence, the "No store" ones from `timber check` and `timber apply` | met |
| `installation-setup` | The refusal of one joined name is held word for word | `refusal_words_one_joined_name_in_jobs`, from the three commands, and `refusal_words_one_joined_name_on_hosts` | met |
| `seam-contracts` | The binding gives the core the words about its CI service | `CiWords` and `Seams::ci` in `bind.rs`, which name no service; `WORDS` in the GitHub profile; `an_apply_and_an_init_are_given_githubs_words`; the tests of `core/apply.rs`, `core/setup.rs` and `core/actions.rs` that look for the fakes' words and refuse `GitHub` | met |
| `seam-contracts` | A CI service's words are said of what it runs alone | `runs` in `place.rs`, which `no_store` and `checked` ask; `another_ci_service_is_refused_in_a_hosts_words` | met |
| `seam-contracts` | The core's code names no GitHub | `the_core_names_no_github_but_in_a_cited_rules_name`; a search of all of `crates/timber-core/src` finds the word in the five files' citations of the two rules alone | met |
| `seam-fakes` | The fakes give the words of a CI service that does not exist | `CI_WORDS`; `the_ci_words_are_of_no_real_service` | met |
| `actions-workflow` | Only GitHub's installations are read for its workflow | `written_from` filters before it calls `installations_in_ci`; `actions_another_ci_services_installation_stops_nothing` | met |

The sentences were recorded in `056283cea`, before the code changed, and no
literal of them has changed since. The workflow's snapshots have no
difference either.

## Faults looked for

The change was read once for work lost or repeated, a permanent stop, a
failed check let through, and a leak. None was found, and nothing was mended.
The refusals stop an apply in the same cases as before; only where their
words come from has changed. The words hold no secret.

## Not run here

The binary tier, `check-tools`, is no part of the checks above, and was not
run.
