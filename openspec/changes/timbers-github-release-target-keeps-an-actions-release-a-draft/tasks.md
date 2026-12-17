# Tasks

One agent works these in order, after reading this change's proposal,
design and specs. Every command runs from the place's root as the task
writes it. The headings are for reading, and each task's check is its
own. Each comment in code says its point or names the claims it rests
on, by the names design.md gives. Every path below is under
`crates/timber/src/profiles/target/github_release/` unless it says
otherwise.

## 1. The table reads `draft`

- [x] 1.1 In `table.rs`, add `pub(super) const DRAFT: &str = "draft"`
  and the field `draft: bool` to `Table`. Read it as design decision 1
  gives: an unwritten `draft` is `false`, a boolean is taken as written,
  and anything else is refused through `wanting(DRAFT, …)` with the words
  "draft is no boolean: it marks an Action's release, whose apply leaves
  it a draft and sets v<major>". Add `DRAFT` to `known`. Make `reads()`
  say "the github_release target reads credential, assets and draft".
  Say in the module's comment what `draft` holds, citing
  `a-github-release-target-runs-gh-with-a-token-read-at-use`. Pass
  `draft` in every other maker of `Table` that the compiler names. Extend
  the proptest, renamed
  `a_table_reads_as_its_credential_assets_and_draft_were_written`: it
  draws `draft` from `proptest::option::of(any::<bool>())`, writes the
  key only where it is `Some`, and reads `false` where it is `None`.
  Add `wrong/a-draft-that-is-no-boolean.toml`, whose first line is a
  comment saying what it holds, with `credential`, `assets` and
  `draft = "yes"`. Write its snapshot by running the check once with
  `INSTA_UPDATE=always`. Take the changed words of every other snapshot
  under `snapshots/`, which now name the three keys, and read each
  snapshot before keeping it. Check: `devenv shell -- moon run
  cli:test-files -- --lib profiles::target::github_release::table::tests`.
- [x] 1.2 In `site/src/content/docs/guides/integrations/targets.mdx`,
  under "A GitHub release": the table names three keys, two required.
  Add a `draft` row to the keys' table: optional, `false` where
  unwritten, `true` for a GitHub Action's release (see "An Action's
  release"). The refusal words name the three keys. In the targets'
  overview table, the `github_release` row says that a table with
  `draft = true` leaves the release a draft and sets `v<major>`, and
  that its current is what `v<major>` names. Check: `devenv shell --
  moon run site:build`.

## 2. GitHub's runs for a draft table

- [x] 2.1 In `gh.rs`, add `Backend::write(at, tag, notes)` and its `Gh`
  run, as design decision 2 gives: `gh release edit <tag> --repo
  github.com/<o>/<n> --verify-tag --title <tag> --notes-file <notes>`,
  with no `--draft`, `--prerelease` or `--latest`. Its comment says why
  it names none of them
  (`a-timber-action-release-is-listed-by-a-maintainers-publish-of-its-draft`).
  Add to `gh.rs`'s tests
  `a_draft_is_written_on_the_tag_with_its_title_and_notes_alone`. It
  checks the run's arguments in order, the notes file it was handed,
  that no argument begins `--draft`, `--prerelease` or `--latest`, and
  that the run's folder is of its own, as `of_their_own` checks. Check:
  `devenv shell -- moon run cli:test-files -- --lib
  profiles::target::github_release::gh::tests::a_draft_is_written`.
- [x] 2.2 In `gh.rs`, add `Reference { repository: String, oid:
  Option<Revision> }`, `Backend::reference(at, name)` and
  `Backend::set(at, reference, name, to)`, with their `Gh` runs, as
  design decision 5 gives. The read is one `gh api graphql --hostname
  github.com -f query=… -f owner=… -f name=… -f ref=refs/tags/<name>`,
  answering the repository's node id and the ref's own object id, or
  none where `ref` is `null`. The move is one `updateRefs` mutation with
  `-f repository=… -f name=refs/tags/<name> -f before=<oid or forty
  zeros> -f after=<revision>` and `force: true`. Each run's JSON that is
  not GitHub's answer is unreadable naming the run. A run that `gh`
  fails, GraphQL's `errors` among them, is unreadable carrying `gh`'s
  words. The comments cite
  `a-name-moves-only-from-the-digest-it-is-expected-at` and
  `a-github-release-is-made-only-for-its-versions-tag`. Add to `gh.rs`'s
  tests `major_tag_is_read_with_the_repositorys_id`,
  `major_tag_github_does_not_hold_is_none`,
  `major_tag_is_moved_from_the_object_read` (its `before` the id read,
  its `after` the revision, `force` true),
  `major_tag_is_made_from_no_object` (its `before` forty zeros) and
  `major_tag_move_github_refuses_is_unreadable_in_its_words`. Check:
  `devenv shell -- moon run cli:test-files -- --lib
  profiles::target::github_release::gh::tests::major_tag_`.
- [x] 2.3 In `gh.rs`, add `Tagged { name: String, commit:
  Option<Revision> }`, `Backend::tags(at)` and `Listed { tag: String,
  updated_at: Option<String> }`, `Backend::releases(at)`, with their
  `Gh` runs. `tags` is design decision 6's one `gh api graphql
  --hostname github.com --paginate --slurp` query over `refs(refPrefix:
  "refs/tags/", first: 100, after: $endCursor)`, each tag peeled to its
  commit. A tag object that names another tag object is peeled through
  `Backend::tag`'s walk, made a helper both share, and a tag that names
  no commit has `commit` none. `releases` is design decision 7's `gh api
  --hostname github.com --paginate --slurp repos/<o>/<n>/releases`, read
  page by page. Add to `gh.rs`'s tests
  `listed_tags_are_read_on_every_page_each_peeled_to_its_commit` and
  `listed_releases_are_read_on_every_page_drafts_among_them`. Check:
  `devenv shell -- moon run cli:test-files -- --lib
  profiles::target::github_release::gh::tests::listed_`.
- [x] 2.4 In `scripted.rs`, hold each tag as a ref with its own id and
  its commit, and each release's `draft` state and `updated_at`, as
  design decision 8 gives. Answer `write`, `reference`, `set`, `tags` and
  `releases` from them. `write` sets the title and the text alone.
  `set` refuses a `before` that is not the ref's id, in GitHub's words,
  and makes or moves the ref otherwise. Add `holds_major(name, commit)`,
  `moves_after_read(name, commit)`, `major(name)` (the commit a ref
  names, for a test's check) and `published(tag)`. Add `Asked::Write`,
  `Reference`, `Set`, `Tags` and `Releases`, with their names in
  `Asked::name`. Let `fails` take each new operation's name. Every test
  of the profile that runs now still passes. Check: `devenv shell --
  moon run cli:test-files -- --lib
  profiles::target::github_release::tests`.

## 3. A draft table's apply

- [x] 3.1 In `mod.rs`, after the uploads, a table with `draft` runs
  `write` in place of `publish`, then sets `v<major>` as design decisions
  3 to 5 give. It reads `reference(at, "v<major>")`, runs nothing more
  where the ref's id is the index's revision, and otherwise runs `set`
  from the id read. A table without `draft` runs as now. Rewrite the
  module's comment: steps 8 and 9 for a draft table, "No step makes,
  moves or deletes a version's tag", and that a draft table makes or
  moves `v<major>` alone
  (`a-github-release-is-made-only-for-its-versions-tag`). Add to
  `tests.rs` a module `draft_applies`, beside `applies`, holding these
  tests, each named for its spec scenario:
  `draft_apply_of_a_first_version_leaves_a_draft_with_its_assets_unmarked`,
  `draft_apply_leaves_a_release_a_person_published_as_they_left_it`,
  `draft_apply_makes_the_major_tag_where_github_holds_none`,
  `draft_apply_moves_the_major_tag_back_within_a_major`,
  `draft_apply_of_another_major_leaves_the_major_tag_where_it_is`,
  `draft_apply_at_the_major_tags_commit_sets_nothing`,
  `draft_apply_whose_major_tag_moved_after_its_read_is_unreadable_and_tries_no_second_move`,
  `draft_apply_runs_its_steps_in_order` (`tag`, `release`, `create`,
  `upload`, `write`, `reference`, `set`),
  `draft_apply_of_a_table_that_does_not_write_draft_publishes_marked_latest`
  and `draft_apply_failure_at_each_step_is_the_answer_and_nothing_runs_after`.
  In `refusals`' `a_tag_at_another_revision_is_refused_naming_it_and_both_revisions`
  and `applies`' `a_move_back_marks_the_earlier_release_latest_again_with_its_notes`,
  check that no `reference` or `set` is asked. Check: `devenv shell --
  moon run cli:test-files -- --lib
  profiles::target::github_release::tests::`, the profile's tests,
  since the task changes three of their modules.
- [ ] 3.2 In `site/src/content/docs/guides/integrations/targets.mdx`, add
  after "Nothing is removed" the section "An Action's release" (design
  decisions 2 to 5). A GitHub Action's release is listed in the
  Marketplace only when a person publishes it from its page, and its
  callers name it `@v<major>`. With `draft = true`, apply runs steps 1
  to 7, then writes the title and text alone, never publishing or
  marking the release and never making a published release a draft
  again, then sets `v<major>` from the commit it read, in one
  `updateRefs` call that GitHub refuses where the tag moved after the
  read. Show an example table for timber-action on `stable`. Under
  "What apply checks and runs" and "Nothing is removed", say that no
  step makes, moves or deletes a version's tag, and that only a draft
  table moves `v<major>`. Check: `devenv shell -- moon run site:build`.

## 4. A draft table's current and report

- [ ] 4.1 In `mod.rs`, current for a table with `draft` reads `tags` and
  answers as design decision 6 gives: the highest major version tag; the
  candidates at its commit, each resolved by `version_name` in the
  store and kept where its index names that revision and that major;
  one kept candidate answers its digest. The unread answers name the
  repository where there is no major version tag, the tag and the
  commit where no candidate is kept, and each tag where several are
  kept (119). The comments cite
  `a-github-release-target-runs-gh-with-a-token-read-at-use`. Add to
  `tests.rs` a module `draft_reads`, beside `reads`, holding these
  tests, each named for its spec scenario:
  `draft_current_after_a_converged_apply_answers_the_index`,
  `draft_current_of_two_majors_answers_the_highest`,
  `draft_current_with_no_major_tag_is_unread_naming_the_repository`,
  `draft_current_of_a_major_tag_made_by_hand_is_unread_naming_it_and_the_commit`,
  `draft_current_of_a_version_of_another_major_at_the_commit_is_unread`
  and `draft_current_of_several_versions_at_the_commit_is_unread_naming_each`.
  Check: `devenv shell -- moon run cli:test-files -- --lib
  profiles::target::github_release::tests::draft_reads::draft_current_`.
- [ ] 4.2 In `mod.rs`, report for a table with `draft` answers current's
  digest, with `converged_at` the `updated_at` of the release that
  `releases` lists under that version's tag, as design decision 7
  gives. It is unread naming the tag where the tag has no release, and
  where that release has no `updated_at`. Add to `tests.rs`'
  `draft_reads` `draft_report_answers_the_index_and_its_releases_updated_at`,
  `draft_report_of_a_version_with_no_release_is_unread_naming_its_tag`
  and `draft_report_where_current_is_unread_is_unread_with_its_reason`.
  Check: `devenv shell -- moon run cli:test-files -- --lib
  profiles::target::github_release::tests::draft_reads::draft_report_`.
- [ ] 4.3 In `tests.rs`, give `GithubRig` the table it writes (design
  decision 8). Add
  `the_target_group_passes_over_the_scripted_github_holding_a_marker_for_a_draft_table`,
  whose rig writes `draft = true` in every installation's table, the
  unreadable one and the foreign settings among them. Like the existing
  group test, it allows only "applied where no marker is held" to be
  inapplicable, and it checks that the scripted GitHub holds no
  published release at its end. Check: `devenv shell -- moon run
  cli:test-files -- --lib
  profiles::target::github_release::tests::group::the_target_group_passes_over_the_scripted_github`.
- [ ] 4.4 In `site/src/content/docs/guides/integrations/targets.mdx`,
  under "An Action's release", say what current and report read for a
  draft table (design decisions 6 and 7). current takes the highest
  major version tag and the component's version tagged at its commit.
  report takes that version's release's `updated_at`. Each answers
  unread where design decision 6 says so. Also give design.md's risk: a
  move of the channel back across majors leaves the higher `v<major>`
  where it is, so current answers its version until a person moves it.
  Under "The release marked latest", say that it holds for a table
  without `draft`. Check: `devenv shell -- moon run site:build`.

## 5. The proof by hand

- [ ] 5.1 In `crates/timber/tests/end_to_end/live/github_release.rs`,
  carry out design decision 9. Publish D and E after C, then add the
  test
  `a_draft_table_keeps_d_and_e_drafts_moves_v0_with_each_and_leaves_a_published`.
  Through an installation that sets `draft = true`, it applies D, E and
  D. After each apply it checks that the release stays a draft, that
  `v0` names the applied version's commit, that current answers its
  index, and that report answers its release's `updated_at`. It then
  applies A, already published, and checks that A stays published. The
  run's `Drop` removes D's and E's releases and tags, and `v0` where an
  apply of the run set it, through `gh`, whatever it answered. Rewrite
  the module's opening comment to say so. No gate task runs it, since
  its token is a file a person makes. Its run, `devenv shell -- moon run
  cli:github-release`, waits on a person's
  `TIMBER_TOOLS_GITHUB_RELEASE`. Check: `devenv shell -- moon run
  cli:lint`, which builds the `tools` feature's program.

## 6. Boom

- [ ] 6.1 Propose to Boom, through the `boom:proposing-claims` skill, the
  decision
  `a-draft-release-tables-current-is-the-version-its-highest-major-tag-names`.
  It holds design decisions 1 to 7, each with the paths not taken, and
  the risk of a move back across majors. It cites
  `a-github-release-target-runs-gh-with-a-token-read-at-use`,
  `a-github-release-is-made-only-for-its-versions-tag`,
  `a-name-moves-only-from-the-digest-it-is-expected-at` and
  `a-timber-action-release-is-listed-by-a-maintainers-publish-of-its-draft`
  by name, and gives this change's design as its provenance. Check:
  `boom show a-draft-release-tables-current-is-the-version-its-highest-major-tag-names`
  prints the claim, proposed.

## 7. The specs

- [ ] 7.1 Read the change's delta spec against what was built. Amend
  any requirement or scenario that the build showed wrong, keeping each
  requirement to 500 characters or fewer. Check: `devenv shell -- moon
  run root:changes`.

## Workflow follow-up

- Archive the change once every task is done and the verify stage has
  run `sluice exec bolt/timber-writes-an-actions-workflow-and-drafts-its-release`:
  `devenv shell -- openspec archive timbers-github-release-target-keeps-an-actions-release-a-draft --yes`,
  so `openspec/specs/github-release-target/spec.md` takes the delta.
- A person runs `devenv shell -- moon run cli:github-release` with
  `TIMBER_TOOLS_GITHUB_RELEASE` set, which proves `updateRefs` against
  github.com.
- The person accepts the claim of task 6.1 in Boom.
- timber-action's own change installs `github_release` on `stable` with
  `draft = true`, after a timber release carries this change.
