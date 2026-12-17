## Why

A GitHub Action's release is listed in the Marketplace only when a
person publishes it from the release's page, and its callers name it by
its major version tag, `v<major>`. timber's `github_release` target
publishes every release and marks it latest, and moves no tag, so it
cannot hold timber-action's releases. The accepted decision
`a-github-release-target-runs-gh-with-a-token-read-at-use` now gives the
table `draft = true`: the apply leaves the release a draft, sets
`v<major>` to the version's commit, and current is what `v<major>`
names. `a-github-release-is-made-only-for-its-versions-tag` lets that
apply make or move `v<major>` alone. timber-action's releases wait on
this change (`a-timber-action-release-is-listed-by-a-maintainers-publish-of-its-draft`).

## What Changes

- **The table takes `draft`.** `target.github_release` reads a third
  key, `draft`, a boolean, `false` where it is not written. A `draft`
  of another form is unreadable naming it. The table's refusals name
  the three keys it reads.
- **With `draft = true`, apply leaves the release a draft.** Apply
  checks the tag, finds or makes the draft and uploads its assets as it
  does now. Its last write of the release sets only the title and the
  text. It never publishes the release, never marks it latest, and never
  turns a release that a person published back into a draft.
- **With `draft = true`, apply sets `v<major>` last.** `v<major>` is `v`
  followed by the version's major number. Apply reads it on GitHub, and
  where it is at another commit, or there is none, sets it to the
  version's commit in one `updateRefs` call that names the commit it
  read. GitHub refuses the call where the tag moved in the meantime.
  That refusal is the answer, and apply does not try again
  (`a-name-moves-only-from-the-digest-it-is-expected-at`). A move of
  the channel back moves `v<major>` back. A version of another major
  leaves `v<major>` where it is.
- **With `draft = true`, current is the version that `v<major>`
  names.** current reads the repository's major version tags and takes
  the highest. Its version is the component's version whose tag GitHub
  holds at that commit. current is unread, never a guess, where GitHub
  holds no major version tag, or where the tag names no version of that
  major. report gives the same digest, with the time GitHub last updated
  that version's release.
- **No version's tag moves.** The target makes, moves or deletes no
  version's tag. Only an apply of a table that sets `draft = true`
  makes or moves a tag, and that tag is `v<major>`. A table without
  `draft` keeps every behavior that it has now.
- **Proofs.** The scripted GitHub holds refs and major version tags,
  and refuses a move from a commit that the tag is no longer at. The
  target group also runs over a table that sets `draft = true`. The
  proof by hand applies versions through a table that sets `draft =
  true` too, and removes the major version tag that its run made.
- The site's targets page documents `draft`. A decision proposed to
  Boom holds this design's choices.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `github-release-target`: the table's `draft` key, the tags an apply
  may make or move, the draft apply's last write and its setting of
  `v<major>`, current and report for a table that sets `draft = true`,
  and the proofs that cover it.

## Out of scope, and what each waits on

- timber-action's own policy: its `github_release` installation on
  `stable` with `draft = true`, and its credential. This is
  timber-action's own change, after a timber release carries this one.
- The first Marketplace listing and each later one. A maintainer
  publishes the draft from its page. That is a person's act, and no
  workflow does it
  (`a-timber-action-release-is-listed-by-a-maintainers-publish-of-its-draft`).
- `timber.yml`, which `timber init actions` writes. That is this bolt's
  other change, `timber-init-actions-writes-a-repositorys-one-timber-workflow`.
- Moving `v<major>` on GitHub's `release: published` event. The
  decision did not take this.
- timber's own `github` installation. It does not set `draft`, so its
  releases stay as the `releases` spec gives them.

## Impact

- `crates/timber/src/profiles/target/github_release/`: `table.rs` (the
  `draft` key, a new `wrong/` case and the snapshots' words), `gh.rs`
  (the draft's write, the major version tag's read and `updateRefs`
  move, the list of tags and of releases), `mod.rs` (apply, current and
  report for a draft table), `scripted.rs` and `tests.rs`.
- `crates/timber/tests/end_to_end/live/github_release.rs`: the proof by
  hand.
- `site/src/content/docs/guides/integrations/targets.mdx`, "A GitHub
  release".
- No crate, dependency, seam or binding changes. The target seam is
  unchanged: current is still handed the installation alone.
- Claims kept: `a-github-release-target-runs-gh-with-a-token-read-at-use`,
  `a-github-release-is-made-only-for-its-versions-tag`,
  `a-name-moves-only-from-the-digest-it-is-expected-at`,
  `timbers-action-is-a-github-marketplace-action`,
  `a-timber-action-release-is-listed-by-a-maintainers-publish-of-its-draft`.
