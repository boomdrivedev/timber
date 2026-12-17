# Verify: timbers-github-release-target-keeps-an-actions-release-a-draft

Verified at `c7b11370` on
`change/timbers-github-release-target-keeps-an-actions-release-a-draft`,
cut from `bolt/timber-writes-an-actions-workflow-and-drafts-its-release`
at `88c6fcd7`, which is still the bolt's head.

## The repository's checks

`sluice exec bolt/timber-writes-an-actions-workflow-and-drafts-its-release`,
run once with the host's sluice (0.133.0), ran the checks for what the
branch touches since `88c6fcd`:

| task | outcome |
|---|---|
| `root:format` | passed, 540 files, 0 changed |
| `cli:lint` | passed |
| `cli:typecheck` | passed |
| `nix:typecheck` | passed, every case holds |
| `cli:schema-generated` | passed, the drive's events are what weir writes from the schema |

"passed: 5 tasks", exit 0, the results recorded under their keys for
`c7b1137`. No wider suite or layer was run.

## OpenSpec

- `openspec instructions apply --change timbers-github-release-target-keeps-an-actions-release-a-draft --json`:
  state `all_done`, 15 of 15 tasks done.
- `openspec validate timbers-github-release-target-keeps-an-actions-release-a-draft --strict`:
  "Change 'timbers-github-release-target-keeps-an-actions-release-a-draft' is valid".

## The specs against the work

Each requirement of the delta spec `github-release-target`, read against
`crates/timber/src/profiles/target/github_release/` and the proof by hand.

| requirement | met by |
|---|---|
| The table's draft holds an Action's release (added) | `table.rs` reads `draft`, `false` where unwritten, refusing any other form with the words the task gives; `wrong/a-draft-that-is-no-boolean.toml` and its snapshot; the proptest `a_table_reads_as_its_credential_assets_and_draft_were_written`; `draft_apply_of_a_table_that_does_not_write_draft_publishes_marked_latest` |
| A draft table's apply leaves the release as a person left it (added) | `mod.rs` apply runs `write` in place of `publish`; `gh.rs` `write` runs `gh release edit <tag> --verify-tag --title <tag> --notes-file`, no `--draft`, `--prerelease` or `--latest` (`a_draft_is_written_on_the_tag_with_its_title_and_notes_alone`); `draft_apply_of_a_first_version_leaves_a_draft_with_its_assets_unmarked`, `draft_apply_leaves_a_release_a_person_published_as_they_left_it` |
| A draft table's apply sets v<major> to the version's commit (added) | `set_major` reads `reference` and runs `set` from the object read, nothing where it is the revision; the `updateRefs` run and its refusal in `gh.rs` (`major_tag_*`); `draft_apply_makes_the_major_tag_where_github_holds_none`, `…_moves_the_major_tag_back_within_a_major` (the versions' tags stay), `…_of_another_major_leaves_the_major_tag_where_it_is`, `…_at_the_major_tags_commit_sets_nothing`, `…_whose_major_tag_moved_after_its_read_is_unreadable_and_tries_no_second_move`, `…_of_a_version_that_is_no_semantic_version_is_refused_with_nothing_run` |
| A draft table's current is the version that its highest major version tag names (added) | `majored` takes the highest `v0` or `v<n>` with no leading zero, peeled, and keeps the candidate whose index names that commit and major; `draft_current_after_a_converged_apply_answers_the_index`, `draft_current_of_two_majors_answers_the_highest` |
| A draft table's current is unread where no major version tag names a version (added) | `majored`'s three unread answers; `draft_current_with_no_major_tag_is_unread_naming_the_repository`, `…_of_a_major_tag_made_by_hand_is_unread_naming_it_and_the_commit`, `…_of_a_version_of_another_major_at_the_commit_is_unread`, `…_of_several_versions_at_the_commit_is_unread_naming_each` |
| A draft table's report is the version that v<major> names and when its release was updated (added) | `report` and `updated` read `releases`; `draft_report_answers_the_index_and_its_releases_updated_at`, `…_of_a_version_with_no_release_is_unread_naming_its_tag`, `…_where_current_is_unread_is_unread_with_its_reason` |
| The table reads no other key (modified) | `known` holds the three keys, and `reads()` names them; the snapshots under `snapshots/` name the three |
| Apply releases only the tag GitHub holds at the version's revision (modified) | `tagged` unchanged; `write` carries `--verify-tag`; the refusal and move-back tests check that no `reference` or `set` is asked |
| Apply makes a release the tag lacks as a draft (modified) | unchanged steps 5 and 6, run for both tables |
| Apply publishes the release last, marked latest (modified) | the `publish` branch for a table without `draft` |
| current is the version of the release GitHub marks latest (modified) | `running` for a table without `draft` |
| current is unread where no release names a version (modified) | `running`'s unread answers, unchanged |
| report is the latest release's version and when GitHub updated it (modified) | `report` for a table without `draft` |
| The profile passes the target group (modified) | the existing group test and `the_target_group_passes_over_the_scripted_github_holding_a_marker_for_a_draft_table`, which checks no published release is held at its end |
| Against GitHub, by hand (modified) | `crates/timber/tests/end_to_end/live/github_release.rs`: `a_draft_table_keeps_d_and_e_drafts_moves_v0_with_each_and_leaves_a_published`, and `Drop` removes `v0` where it names one of the run's commits |

The site's `guides/integrations/targets.mdx` documents `draft` in the
keys' table and the overview, and adds "An Action's release". The
decision `a-draft-release-tables-current-is-the-version-its-highest-major-tag-names`
is proposed in Boom (entry 6367), citing the four claims the task names.

## Left for a person

- `devenv shell -- moon run cli:github-release` with
  `TIMBER_TOOLS_GITHUB_RELEASE` set, which proves `updateRefs` against
  github.com. No gate task runs it.
- Accepting the decision above in Boom.

## Outcome

The checks pass and the work meets every requirement and scenario of
the change's spec. The change is archived.
