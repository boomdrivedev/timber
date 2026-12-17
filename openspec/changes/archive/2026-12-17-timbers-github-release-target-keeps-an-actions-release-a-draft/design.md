## Context

See proposal.md for why. The GitHub release target is built
(`crates/timber/src/profiles/target/github_release/`):

- `table.rs` reads `credential` and `assets`, both required. It refuses
  any other key, and each refusal ends with the words that name the
  keys the table reads.
- `mod.rs` holds apply's steps. Apply reads the table, the index, the
  notes, the assets and the token. It checks the version's tag on GitHub
  (`gh api …/git/ref/tags/<tag>`, peeled). It finds the tag's release
  with `gh release view`, makes a draft with `gh release create
  --verify-tag --draft`, uploads with `gh release upload --clobber`, and
  publishes with `gh release edit --verify-tag --draft=false
  --prerelease=false --latest`. current and report read
  `…/releases/latest`.
- `gh.rs` holds `Backend`, the profile's own trait: `tag`, `release`,
  `create`, `upload`, `publish` and `latest`. `Gh` runs `gh` for each
  of them in a folder of its own, with the token in `GH_TOKEN` alone.
  `scripted.rs` is a GitHub in memory that records each `Asked`.
  `tests.rs` holds the `World` and the conformance rig `GithubRig`.
- The target seam hands `desired` the channel's head. `current`,
  `apply` and `report` are handed the installation, and apply is handed
  the `Verified` version too: its index, its `Version` (semver) and its
  tag, `<prefix><version>`.
- The core runs desired, then current, and applies only where current
  is not the head. It then signs a report only where report names the
  index applied (`crates/timber-core/src/apply.rs`).

What `gh` and GitHub give, which the choices below rest on:

- `gh release edit` sends only the fields whose flags it is given. An
  edit with `--title` and `--notes-file` alone leaves a release's draft
  state, its prerelease mark and its latest mark as they were.
- `gh release view <tag>` finds a draft by its tag.
  `repos/<o>/<n>/releases/tags/<tag>` finds no draft.
  `repos/<o>/<n>/releases` lists drafts to a token that may write the
  repository, each with `tag_name` and `updated_at`. `gh release view
  --json` answers no `updatedAt`.
- GitHub's GraphQL `updateRefs` mutation applies a `RefUpdate` only
  where the ref is at its `beforeOid`. Forty zeros mean that the ref
  must not exist. `force: true` allows a move that is not a
  fast-forward. The REST `PATCH …/git/refs/<ref>` takes no expected
  value.
- `gh api graphql --paginate` follows `pageInfo { hasNextPage
  endCursor }` where the query declares `$endCursor`. `--slurp` gives
  every page in one JSON array. `gh api` exits non-zero and prints
  GitHub's message where GraphQL answers `errors`.

## Goals / Non-Goals

**Goals:**

- A table that sets `draft = true` leaves its release for a person to
  publish, and never takes back what that person did.
- `v<major>` moves only from the commit at which the apply read it, and
  only after the release is complete.
- current and report for a draft table come from what GitHub holds, with
  no marker of timber's own. They are unread, never a guess.
- Every table written now reads and runs as it does today.

**Non-Goals:**

- Listing a release in the Marketplace. That is a person's act, and
  GitHub's API has no field for it.
- A change to the target seam. current stays handed the installation
  alone.
- Moving or deleting a version's tag, or any tag but `v<major>`.

## Decisions

### 1. `draft` is an optional boolean, `false` where unwritten

`Table` gains `draft: bool`. `DRAFT` joins `CREDENTIAL` and `ASSETS` as a
known key. An unwritten `draft` reads as `false`. A value that is not a
boolean is refused, naming `draft`: "draft is no boolean". The words
that every refusal ends with name the three keys.

- Not taken: a required `draft`. It would break every table written now,
  timber's own `github` installation among them.
- Not taken: a second profile, `github_action`. It would share every
  step but the last two. The decision names a key of the table
  (`a-github-release-target-runs-gh-with-a-token-read-at-use`).

### 2. A draft table's last write sets the title and the text alone

`Backend::write(at, tag, notes)` runs `gh release edit <tag> --repo
github.com/<o>/<n> --verify-tag --title <tag> --notes-file <notes>`. It
names no `--draft`, `--prerelease` or `--latest`. So GitHub keeps a draft
a draft, and keeps a release that a person published as they published
it.

- Not taken: `--draft=true`. It would turn a published release back into
  a draft, which `a-github-release-is-made-only-for-its-versions-tag`
  lists among what breaks it.
- Not taken: no write. The text of a release edited by hand would then
  stay, which a table without `draft` writes back.

### 3. The major version tag is `v` and the version's major number

The tag is `format!("v{}", version.version().major)`, whatever the
component's prefix. The claims name it `v<major>`, and an Action's
callers write `@v1`.

- Not taken: `<prefix><major>`. It is the same for an Action, whose
  prefix is `v`. current could not find it, since current is handed no
  prefix.

### 4. `v<major>` is set last

Apply's steps for a draft table are steps 1 to 7 as now: table, index,
notes, assets, token, tag check, release found or made, assets
uploaded. Then step 8 is the write of decision 2, and step 9 sets
`v<major>`. A failure at any step leaves `v<major>` where it was.

- Not taken: set it first. current reads `v<major>`. An apply that
  stopped after moving the tag would then read as converged, so the next
  apply would never finish the release. Callers of `@v<major>` would also
  get a version whose release lacks its assets.

### 5. The move is one `updateRefs` call from the commit read

`Backend::reference(at, name)` runs one `gh api graphql --hostname
github.com` query. The query reads `repository(owner, name) { id
ref(qualifiedName: "refs/tags/<name>") { target { oid } } }`, and answers
the repository's node id and the ref's own object id, or none.

Where that id is the index's revision, nothing more runs. Otherwise
`Backend::set(at, reference, name, to)` runs one `updateRefs` mutation.
Its one `RefUpdate` is `{ name: "refs/tags/<name>", beforeOid: <the id
read, or forty zeros>, afterOid: <revision>, force: true }`. A refusal
from GitHub is unreadable, carrying `gh`'s words, and apply does not
try again (`a-name-moves-only-from-the-digest-it-is-expected-at`).

A `v<major>` that is a tag object has its own id, never the commit's.
So apply replaces it with a plain ref at the commit.

- Not taken: REST `PATCH …/git/refs/tags/<name>` with `force`. It names
  no expected commit, so a move made after the read would be overwritten
  blind.
- Not taken: `git push --force-with-lease`. It needs git, a checkout
  holding the commit, and the token as a git credential: a second tool
  and a second way for the token to travel, for one ref.

### 6. A draft table's current reads the highest major version tag

current lists the repository's tags through `Backend::tags(at)`: one
paginated `gh api graphql --paginate --slurp` query over
`refs(refPrefix: "refs/tags/")`, each tag with its own id and, where it
is a tag object, its target. A tag object that names another tag object
is peeled as `Backend::tag` peels.

The major version tags are the names `v0` and `v` followed by a number
with no leading zero. current takes the highest. Its candidates are
every other tag at that commit. For each candidate, current resolves
`version_name(component, tag)` in the store. It keeps the candidates
whose index names that revision and whose version's major is the
number. One kept candidate is the answer, its digest. None is unread,
naming the tag and the commit. Several are unread, naming each.

- Not taken: the major of the channel's head. current is not handed the
  head, and changing the seam for one profile changes every target.
- Not taken: a `major` key in the table. It restates what the version
  says, and a new major would not be current until a person edits the
  table.
- Not taken: only the tags that begin `v<N>.`. A component whose prefix
  is not `v` would never be found. Every tag costs nothing more in a
  paginated query.
- Not taken: REST `git/matching-refs/tags/`. It peels no tag object, so
  each tag object would cost a read of its own.

### 7. A draft table's report reads that version's release from the list

report takes current's digest and tag. `Backend::releases(at)` runs
`gh api --hostname github.com --paginate --slurp
repos/<o>/<n>/releases`, and report takes the `updated_at` of the
release whose `tag_name` is the tag. A tag with no release is unread,
naming the tag. A release with no `updated_at` is unread.

- Not taken: `releases/tags/<tag>`, which finds no draft. Not taken:
  `gh release view --json`, which answers no time.

### 8. The scripted GitHub holds refs, and moves them only from where they are

`Scripted` holds each tag as a ref, with its own id and the commit it
names. `holds_tag` keeps a plain ref at the commit. Releases keep their
`draft` state and `updated_at`. `write` sets the title and the text alone.

`reference`, `set`, `tags` and `releases` answer from those refs and
releases. `set` refuses, in the words GitHub uses, a `beforeOid` that is
not the ref's id. `moves_after_read(name, commit)` moves a ref between
`reference` and `set`, so a test can prove the refusal.

`Asked` gains `Write`, `Reference`, `Set`, `Tags` and `Releases`.
`GithubRig` takes the table it writes, so the target group runs once
over each kind of table.

### 9. The proof by hand applies two more versions through a draft table

The proof publishes D and E beside A, B and C. An installation that sets
`draft = true` applies D, E and D. After each apply the proof checks
four things: the release stays a draft; `v0` names the applied
version's commit; current answers its index; and report answers its
release's `updated_at`. The proof then applies A, which is published,
through the draft table, and A stays published. At its end the run
removes D's and E's drafts and tags, and `v0` where its applies set
it, through `gh` itself.

### 10. The rule is Boom's, and these choices stay in this design

The rule these choices build is the accepted decision
`a-github-release-target-runs-gh-with-a-token-read-at-use@da70db01bf2f`:
with `draft = true`, an Action's release stays a draft, the apply sets
`v<major>` to its commit, and current is what `v<major>` names. The
choices themselves are timber's construction, and stay in this design
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).
They also rest on `a-github-release-is-made-only-for-its-versions-tag`
and `a-name-moves-only-from-the-digest-it-is-expected-at`. No rule or
decision is written as a file.

## Risks / Trade-offs

- [A move of the channel back across majors does not converge] Say
  stable moves from 2.0.0 back to 1.9.0. Apply sets `v1` and leaves
  `v2`, as `a-timber-action-release-is-listed-by-a-maintainers-publish-of-its-draft`
  requires. current then answers what `v2` names. So each later apply
  runs again, and the core finds the report naming 2.0.0 where 1.9.0
  was applied. → That is true of what `@v2`'s callers run. The site
  says so. A person settles it by moving stable forward again or
  deleting `v2` by hand.
- [`updateRefs` may be refused to the token, or changed by GitHub] →
  The proof by hand runs it against github.com. Its refusal is the
  answer in GitHub's words, and nothing is written in its place.
- [A repository with many tags] current's list is one query per hundred
  tags. → An Action's repository holds few. The cost is paid at current
  alone, once for each apply.
- [`@v<major>` names a version whose release is still a draft] → The
  decision accepts this, until a maintainer lists the release.

## Migration Plan

There is nothing to migrate. Every table written now has no `draft` and
reads as `draft = false`. timber-action's own policy sets `draft = true`
in its own change, after a timber release carries this one. Rollback is
a revert. No tag that an earlier apply made needs removing.
