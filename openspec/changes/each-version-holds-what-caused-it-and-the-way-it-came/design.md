# Design

## Context

See proposal.md for the why. What the code gives today:

- `publish.rs` derives a version from the commits since the last *release*
  (`version::derive`), claims its name, packs, puts the index
  (`IndexMeta`) last and signs a link whose body names the index's digest.
  Whatever stands in the index is under that signature.
- `oci::write` puts an index's component, version, revision and
  repository in its annotations, sorted, and `oci::read` builds the
  metadata back from them. `copy` and `carry` put the same index again
  and hold it to its digest.
- `History` reads commits, trees, tags, first parents, and the record of
  roots at `refs/timber/root`, pushed without force.
- `Stores::open` opens the store a record names, for the checkout's
  repository alone.
- timber reads no lock file but a projection's own, and headwater reads
  them all (`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate@943f0073eb16`).
  So timber cannot tell by itself which version a pin left or moved to.

**The sources, read again on 2026-12-23.**
`each-version-carries-the-path-of-what-caused-it@14fb1618885e` and
`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict@a9e871c980af`
are each the newest accepted version. The first one's source
`instant-updates-have-brakes-alerts-and-an-off-switch` moved on to
`c19b22806ce5`. Its brake on bumps still bounds a circle that no path
stops, so nothing here changes by it.

`published`, in `publish.rs`, tells whether a tag's version is published:
by the drive store's record of the tag's name and revision, else by a name
the bound store holds. D6 needs the same answer and the index with it.

## Goals / Non-Goals

**Goals:**

- Every way of being unsure ends at "this version counts as new", said in
  the publish's answer. No way ends in a path that says less than is true.
- No lock file is read, and no publish newly fails because another
  repository's registry is down.

**Non-Goals:**

- Checking the signature of a version taken. The commit names its digest,
  and each index names the digest before it, so the bytes are the ones the
  bump saw. A publisher that writes a false path holds nothing back for
  good, since a member can take the version by hand.
- Showing component names for marks. A mark is opaque.

## Decisions

### D1. The index holds four new fields, each in an annotation

`IndexMeta` gains `mark: Option<Mark>`, `previous: Option<Digest>`,
`causes: Vec<Cause>` and `private: Vec<Mark>`, set by one builder,
`caused(..)`, and left out of the JSON and of the annotations when empty.
`Cause` is `{ version: Version, path: Vec<Mark> }`.

```text
io.github.agentplot.timber.mark      0f3c…            32 hex digits
io.github.agentplot.timber.previous  sha256:…
io.github.agentplot.timber.causes    [{"path":["…","…"],"version":"0.62.1"}]
io.github.agentplot.timber.private   ["…"]
```

The two lists are canonical JSON. Causes are sorted by first mark and
then version, and `private` by mark, so one set writes one digest. A
malformed value makes the index unreadable, as a malformed `repository`
does.

Not taken: an artifact or a claim of its own beside the index. A follower
would read one more thing for each version, and the decision puts the
causes in the index.

### D2. The mark is recorded in git, one ref for each component

The ref is `refs/timber/mark/<component>`. Each byte of the component's
name outside `[A-Za-z0-9-]` is written `_` and two hex digits, so any name
is a ref and no two names share one. It points at a commit whose tree
holds one file, `mark`, made as `root_commit` makes the record of roots.
It is pushed without force. A push refused is followed by one more read,
and the mark found there is the one used.

The random digits are made by the command and handed in as
`Ask.fresh_mark`, as `at` is, so the core stays free of chance. A publish
can make the first mark of several components, so each one's mark is the
first 32 digits of the SHA-256 of those digits and its name. The digits
handed in are written nowhere, so a mark still says no name. The publish makes the mark after it claims the name and
before the index is put, only where no index is held for the name.

Not taken: reading the mark from the last version's index. Two first
publishes at once would make two marks. Not taken: a hash of the
repository's and the component's names, which anyone can guess, so it
would say a private repository's name. Not taken: the drive's store,
whose record would need a new version of a published schema.

### D3. The trailers, and who writes them

```text
Timber-Takes: registry.example.com/acme acme/tools lint:lint-v0.4.0 sha256:… after 0.1.0
Timber-Tree: 9c1f…
```

`Takes { registry, repository, name, index, after }` and
`Bump { takes, tree }` live in `timber-seams/src/cause.rs`, with one
`Bump::trailers()` that writes and one `Bump::of_message()` that reads.
Trailers are read from the message's last paragraph, as
`git interpret-trailers --no-divider` reads them. headwater takes the
crate or the form (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`).

`after` is there because timber reads no lock file. `Timber-Tree` answers
the question "is there more in this commit than the bump made?". The
script writes the tree, asks git for its id, and commits that tree. Add
a file, amend the commit or resolve it again, and the id no longer fits.
It works for a merge as for a plain commit. What the script's own package
manager changed beside the pin is part of the bump.

Not taken: telling pins by file names, such as `Cargo.lock`. A manifest
holds more than pins, and each ecosystem would need a rule. Not taken: a
digest of the diff. A merge has no one diff.

A bump that is rebased, squashed or cherry-picked onto another base gets
another tree, and counts as another change. sluice lands a branch with a
merge and never rewrites its commits, so this meets only a repository
that lands in another way.

### D4. Sorting the commits

`History::changes_since(landed, last)` walks every commit that the landed
revision reaches and `last` does not. For each it gives the paths it
changed, by file id and mode:

1. **A plain commit:** each path that differs from its parent.
2. **A merge:** each path that differs from every parent and from
   `git merge-tree --write-tree <parents>`. That is the command sluice
   merges with, so a landing equals it. It is run only where some path of
   the component differs from every parent. Where it reports a conflict,
   the conflicted paths count as changed. A merge of more than two parents
   counts each path that differs from every parent.

Then, for each commit that changed a path of the component:

| The commit | It is |
|---|---|
| `Timber-Tree` is its own tree, one or more `Timber-Takes` | a bump: its takes |
| well-formed trailers, another tree | its takes, and another change |
| no trailers, or malformed ones | another change |

A landing copies no trailer and changes nothing of its own, so it drops
out before its message is read. A git that cannot run the merge makes the
merge another change, said in the answer.

Where neither a bump nor another change is found, the version counts as
its own cause: an index never holds an empty list that means "nothing".

The merge is asked through a trait of its own in `timber-seams`, beside
`SharedHistory` and no seam, for the same reason: timber takes git as
given. `GitCommand` implements both. The core's tests start no process
(`logic-is-tested-as-units-and-few-tests-run-the-binary`), so they merge
through a fake, which one walk in the conformance suite holds to git. The
fake refuses a merge that holds a rename. A landing with a rename is
tested in `end_to_end`, where git runs.

Not taken: libgit2's merge in timber itself. It finds renames in another way than
`git merge-tree`, and a landing that it merges otherwise would count as
a change with no one noticing.

### D5. Reading what a bump took

`Stores` gains `open_for(&self, store: &Source, repository:
&RepositoryName)`. `Recorded` binds the registry for that repository, as
`open` does for the checkout's. The core opens `registry <root>`, resolves
the store name, which is what makes the registry profile keep the
repository that the digest was reached in, and holds it to the digest
named. A name at another digest is refused with `Why::NameAt`, naming
both: the store answered, so nothing was unreadable
(`absent-refused-and-unreadable-are-three-answers@828b967a760f`).
It then follows `previous` until an index's version is `after`.
`oci::named` gives an index's `previous` too, so each step is asked of
the repository that the last one was read in.

One take gives either all its causes or one reason, never a part. The
bound of 100 indexes keeps a wrong `after` from walking a whole history.
A publish reads each index once, however many components took it.

Not taken: listing the versions of the component and comparing them. The
store seam lists none for a component, a list is not signed, and the
order of versions mixes in those of branches.

### D6. The last version is the nearest published one on the branch's line

`derive` compares with the highest tag below the landed revision. A
branch's prerelease can be that tag once the branch is merged, and main's
version would then cover almost nothing. So this walks the first parents
from the landed revision's own first parent, and takes the first commit
that carries a tag of the component's prefix whose version is published.
`published` is changed to answer the version's index, or none: a recorded
publish's from the drive's store, with no registry read, and otherwise the
one the bound store's name is at. The check of an unchanged component and
this read then share one rule. The commits of D4 and `previous` both
come from that one tag, so the chain of `previous` covers every change
once and has no gap. Where one commit carries several such tags, the
highest is taken.

### D7. Is the repository public?

The command reads it once for each publish, and hands it in as
`Ask.visibility`, a `SeamResult<Visibility>`. The reader takes the
address of the landed branch's remote as git's configuration writes it,
drops the user, makes `https://<host>/<path>` of an SSH address, and gets
`<address>/info/refs?service=git-upload-pack` with no credential and ten
seconds to answer. That is the first request of every clone, so it needs
no forge's own interface.

| Answer | Read as |
|---|---|
| 200 with git's list of refs | public |
| 401 or 404, or 200 with anything else | private |
| no remote, a path or `file:` | private, nothing asked |
| any other status, no answer | unknown |

Unknown writes no causes. Taken as private, a public repository could
write a private mark where anyone reads it. Taken as public, a private
one would carry its own mark into public versions.

Not taken: the visibility in a CI job's identity token, which only one
forge gives and only in a job. Not taken: a line in the policy file,
which is wrong from the day the repository is opened or closed.

### D8. Private marks

A private version's index lists in `private` its own mark and each mark
that a version it took lists. A public version drops those marks as it
merges paths. Where the *first* mark of a cause is private, the cause
goes, and the version becomes its own cause: the change is new to the
public side from here. The path of a circle through both then holds the
public component's mark, and the change stops there.

The publish's answer names a version taken by the repository and name in
the commit's trailer. Who can read the answer can read that commit.

### D9. Order in the publish

For a version with no index held: claim the name, render the notes, pack
and offer, then the mark, the last version, the changes, the takes, the
index. `Published::Version` gains `causes`, `takes` (each with its reason
where it was not read), `own`, and `unsaid`, the reason where the index
names no causes, beside `unmerged`, each merge that git could not make
again, with its answer. For a held index `causes` and `own` are given,
both from the index.

The order of causes in code is one pure function,
`cause::combine(own, takes, mark, visibility)`, which holds the rules of
D8, the merging of two paths, and the bounds of 32 and 256.

### D10. Where the decisions stand

The form of the trailers binds headwater as well as timber, so the last
group proposes it to Boom as one claim. Everything else here is this
change's own and stays in this design.

## Risks / Trade-offs

- [A bump's script writes no trailer, or a wrong tree] → The version
  counts as its own cause. The change goes around until millpond's brake
  stops it, and the publish's text shows a change of its own.
- [A clone that copies every ref publishes as another repository] → Both
  carry one mark, and one side takes nothing from the other by itself. A
  forge's fork copies branches and tags alone, so it makes its own mark.
- [A repository that becomes private] → Its older versions named its mark
  while it was public. Later versions list it as private.
- [A shallow clone] → A commit that is not there makes the changes
  unreadable, and the component stops with git's words, as its notes do.
- [An index is larger] → 32 causes of a few marks each are some
  kilobytes, and the bounds keep it far under a registry's limit.
- [Two components of one commit] → A bump that touches both gives both
  all its causes. A path can then hold a mark whose version a component
  did not take. Nothing is held back by it, since the cause itself is the
  same change.

## Migration Plan

Each index put from here on carries its mark, and the first of each
component names the version before it with no causes. A repository that
takes such an older version counts as its own cause once. Nothing is
rewritten, and an older timber reads the new indexes, since it passes
over annotations it does not know. An older timber that *copies* one
writes it without them and is refused by the digest, so a host that
copies versions between stores takes this version of timber first.

headwater's part starts once a version of timber holds this change.
