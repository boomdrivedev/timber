# version-causes Specification

## Purpose
What caused each version and the way each cause came, held inside the
version's signed index, so a change that goes around repositories which
use each other passes once and stops where it began.

## Requirements

### Requirement: Each component has one opaque mark

At a component's first publish timber SHALL make its mark, 32 lowercase
hexadecimal digits from a random source, and record it in the history
that every publisher shares, never forced. Each later publish SHALL read
that mark. The mark SHALL hold nothing of the component's or the
repository's name (`each-version-carries-the-path-of-what-caused-it`).

#### Scenario: The first publish

- **WHEN** `lib`, which has no mark, is published at a landed revision
- **THEN** the shared history holds one mark for `lib`, and the version's index names it

#### Scenario: A later publish from another clone

- **WHEN** a second clone of the repository publishes `lib`'s next version
- **THEN** its index names the mark that the first publish recorded

#### Scenario: Two first publishes at once

- **WHEN** a publish offers a mark for `lib` and the shared history already took another publish's
- **THEN** the version's index names the mark the shared history holds, and that mark stays as it was

#### Scenario: Two components of one repository

- **WHEN** `lib` and `web` are each published for the first time
- **THEN** their marks differ

### Requirement: A mark that cannot be read or recorded stops its component

Where the shared history cannot be read for the mark, or refuses it and
holds none, the component's publish SHALL end with git's words before its
index is put, and the other components SHALL go on.

#### Scenario: A remote that refuses the mark

- **WHEN** the remote refuses the ref of `lib`'s mark and holds none, and the publish names no component
- **THEN** `lib` is refused with the remote's words and no index of it is put, and `web` takes its version

### Requirement: An index names its mark, the version before it and its causes

A new version's index SHALL name, in annotations under `dev.timber.`: its
component's mark as `mark`; the digest of the index of the component's
last version, where there is one, as `previous`; and its causes as
`causes`, a JSON list of objects, each with `version` and `path`, the path
a list of marks. An index with none of these SHALL carry none of the
annotations. The names of before SHALL read as made.

#### Scenario: The annotations read back

- **WHEN** an index naming a mark, a previous index and two causes is put in a layout and in a registry, and read from each
- **THEN** both hold it at one digest, and each read answers the same mark, previous index and causes

#### Scenario: An index put before this

- **WHEN** an index with none of the four annotations is read and put as a copy
- **THEN** its digest is the one it had

#### Scenario: A mark or a list that is not one

- **WHEN** an index's `causes` is no JSON list of that form, or a mark in it is not 32 lowercase hexadecimal digits
- **THEN** the index is unreadable naming the annotation

#### Scenario: Causes under the names of before

- **WHEN** an index that a published timber put names its mark, its previous index and its causes under `io.github.agentplot.timber.`
- **THEN** read answers each, and a later version's index names that index as its `dev.timber.previous`

### Requirement: The causes stand under the publish's signature

The causes SHALL be part of the bytes whose digest the publish's link to
its landing names, so a change to one makes another index that no link
of the publisher names.

#### Scenario: The link covers the causes

- **WHEN** a version is published and one mark is changed in a copy of its index
- **THEN** the copy's digest differs from the one the version's link names

### Requirement: A cause is a version with the path it came by

A cause SHALL be the version that brought something new, and its path the
marks of the components it came through in their order, the first being
the mark of the component that made it. A version SHALL name one cause
once, known by its first mark and its version. Where it comes by two
ways, its path SHALL hold the marks of both.

#### Scenario: One cause by two ways

- **WHEN** a version takes one version whose cause `1.2.0` of `A` came by `A`, `B`, and another whose same cause came by `A`, `C`
- **THEN** it names `1.2.0` of `A` once, its path holding `A`, `B`, `C` and then its own mark

### Requirement: A version that only takes other versions carries their causes on

Where every change to a component's paths since its last version is a
bump, the new version SHALL name the causes of the versions taken and no
other, its component's mark added at the end of each path that does not
hold it.

#### Scenario: A bump alone

- **WHEN** the one change since `web`'s last version takes `tool` `0.2.0`, whose one cause is itself by `tool`
- **THEN** `web`'s version names the one cause `0.2.0` by `tool`, `web`

#### Scenario: A path that holds the mark already

- **WHEN** a version taken names a cause whose path holds the taking component's mark
- **THEN** the new version names that cause with the path as it was

### Requirement: Any other change makes the version a cause of its own

Where a change to a component's paths since its last version is no bump,
or the component has no last version, the new version SHALL be a cause
too, its path the component's mark alone, beside the causes of each
version taken.

#### Scenario: A bump and a fix

- **WHEN** a bump that takes `tool` `0.2.0` and a person's fix both change `web`'s paths since its last version
- **THEN** `web`'s version `0.1.1` names `0.2.0` by `tool`, `web`, and `0.1.1` by `web`

#### Scenario: A first version

- **WHEN** a component is published for the first time
- **THEN** its version names itself alone, by its own mark

#### Scenario: A change elsewhere in the repository

- **WHEN** a bump since `web`'s last version changes only `lib`'s paths, and a fix changes `web`'s
- **THEN** `web`'s version names no cause that the bump took

### Requirement: A change passes once around repositories that use each other

Where two repositories each take the other's versions, and each takes one
only where a cause of it does not name its own component, a change SHALL
give each of them one version and no more.

#### Scenario: A fix goes around and stops

- **WHEN** `A` publishes a fix, `B` takes it and publishes, and `A` looks at `B`'s version
- **THEN** each cause of `B`'s version names `A`'s mark, so nothing in it is new to `A`

#### Scenario: Something of the other's comes along

- **WHEN** `B`'s version holds the bump to `A`'s fix and a fix of `B`'s own
- **THEN** one of its causes does not name `A`'s mark, and once `A` has taken it, each cause of `A`'s version names `B`'s mark

### Requirement: The changes read are those since the component's last version

timber SHALL read the commits that the landed revision reaches and the
revision of the component's last version does not. The last version SHALL
be the nearest one that was published on the landed branch's own line,
following each merge's first parent. A tag whose publish stopped before
its index SHALL be passed over.

#### Scenario: A prerelease since the last release

- **WHEN** `web`'s last release is `0.1.0`, its prerelease `0.1.1-pre.1` took `tool` `0.2.0`, and a fix follows
- **THEN** `web`'s next version names itself alone, and its previous index is the prerelease's

#### Scenario: A version of a branch merged in

- **WHEN** a branch took versions of `web` of its own and is merged into main
- **THEN** main's version of `web` reads every commit since main's own last version, and names that one's index as the previous one

#### Scenario: A claim whose publish stopped

- **WHEN** `web`'s newest tag names a revision whose publish stopped before its index, and a landing follows
- **THEN** the changes of both landings are read, and the previous index is that of the version before the tag

### Requirement: A bump's commit names each version it took and the tree it made

A bump's commit message SHALL hold, among its trailers, one
`Timber-Takes` for each version that it moved a pin to, and one
`Timber-Tree` with the id of the tree that the bump made. `Timber-Takes`
SHALL be written `<registry>/<root> <owner>/<name> <store name> <index
digest> after <version>`, the version being the one the pin left. One
function of timber's SHALL write both and one SHALL read them.

#### Scenario: Written and read back

- **WHEN** the trailers of a bump that moved two pins are written into a commit's message and read from it
- **THEN** the read answers the same two versions, the version each pin left, and the tree

#### Scenario: A trailer that is not one

- **WHEN** a commit's `Timber-Takes` lacks the digest or the version left, or the commit has no `Timber-Tree`, or two
- **THEN** the commit is read as no bump

### Requirement: A commit that changes more than the versions it takes is another change

A commit SHALL count as a bump only where its `Timber-Tree` is the id of
its own tree. Any other commit that changes the component's paths SHALL
count as another change. The versions that a commit with well-formed
trailers took SHALL count in either case.

#### Scenario: A file added to a bump

- **WHEN** a file of `web`'s is added to a bump's commit after the bump made it, and the message is kept
- **THEN** `web`'s version names the causes of the version taken, and itself by its own mark alone

#### Scenario: A pin moved with no trailer

- **WHEN** a person moves a pin and commits it with no trailer
- **THEN** the version names itself by its own mark alone

#### Scenario: A bump taken back

- **WHEN** a bump and then a commit that reverts part of it change `web`'s paths
- **THEN** `web`'s version names itself among its causes

### Requirement: A merge that adds nothing of its own is no change

A merge SHALL count as no change where each file on the component's
paths is as one of its parents holds it, or as git's own merge of the
parents makes it. What its message says SHALL not matter then.

#### Scenario: A landing by sluice

- **WHEN** sluice lands a branch whose one commit is a bump onto a branch that moved on, both having changed one file in different places
- **THEN** the version names the causes of the version taken and not itself

#### Scenario: A merge with an edit in it

- **WHEN** a merge without a conflict also changes a file of `web`'s that neither parent changed
- **THEN** `web`'s version names itself among its causes

### Requirement: A merge that a bump makes after a conflict is part of its bump

A merge that is as neither parent nor git's own merge holds the files,
and that carries the trailers of a bump with its own tree's id, SHALL
count as a bump. Without them it SHALL count as another change.

#### Scenario: The script resolves a lock file

- **WHEN** a bump and its base both changed one lock file, and the bump's script merges the base, writes the lock file again and commits the merge with its trailers
- **THEN** the version names the causes of the versions taken and not itself

#### Scenario: A person resolves it

- **WHEN** a person resolves the same conflict and commits the merge with no trailer
- **THEN** the version names the causes of the versions taken, and itself

### Requirement: A bump takes the causes of every version since the pin it moved

For each version that a bump took, timber SHALL read its index and then
each previous one in turn, up to and without the version the pin left,
and take the causes of each.

#### Scenario: Several versions in one step

- **WHEN** a pin moves from `tool` `0.1.0` to `0.4.0`, `0.2.0` having been a fix of `tool`'s, `0.3.0` a bump to `core` `2.0.0`, and `0.4.0` a fix
- **THEN** the version names `0.2.0` and `0.4.0` by `tool` and its own mark, and `2.0.0` by `core`, `tool` and its own mark

#### Scenario: Two pins in one commit

- **WHEN** one bump moves the pins of `tool` and of `core`
- **THEN** the version names the causes of both

### Requirement: A version taken that says no cause counts as another change

Where the version taken is refused, or an index on the way from it to the
one the pin left cannot be read, names no cause, or is the last with no
version the pin left found, or the way is longer than 100 versions, the
bump SHALL count as another change and the publish SHALL go on. Causes
read from it SHALL be left out.

#### Scenario: A version published before causes

- **WHEN** a bump takes a version whose index names no cause
- **THEN** the new version names itself by its own mark alone

#### Scenario: A registry that does not answer

- **WHEN** the registry that a bump names does not answer
- **THEN** the version is published, names itself, and the publish's answer names the version taken with the registry's words

#### Scenario: A pin that was never on the way

- **WHEN** the versions before the one taken do not hold the version the pin left
- **THEN** the new version names itself, and no cause of the versions read

### Requirement: A version with more than 32 causes names none

Where a version would name more than 32 causes, or a path would hold more
than 256 marks, its index SHALL name its mark and its previous index and
no `causes`, and the publish SHALL go on. A reader counts such a version
as new.

#### Scenario: Thirty-three causes

- **WHEN** a bump takes versions that together name 33 causes
- **THEN** the version is published and its index holds no `causes`

### Requirement: Whether a repository is public is asked of its remote with no credential

A publish SHALL ask the landed branch's remote for its list of refs over
the web, sending no credential. A remote that gives them is public. One
that answers that it needs a sign-in or holds no such repository, or that
answers with anything but refs, is private, and so is a repository with
no remote or one at a path. Any other answer SHALL leave it unknown.

#### Scenario: A public repository

- **WHEN** the remote is `git@forge.example:acme/site.git` and `https://forge.example/acme/site.git` gives its refs to a request with no credential
- **THEN** the repository is public

#### Scenario: A private repository

- **WHEN** the address answers 401 or 404
- **THEN** the repository is private

#### Scenario: A remote at a path

- **WHEN** the remote is `/srv/git/site.git`
- **THEN** the repository is private and no request is sent

#### Scenario: A credential in the address

- **WHEN** the remote's address holds a user and a token
- **THEN** the request holds neither

### Requirement: A private repository's version says which marks are private

The index of a private repository's version SHALL name, as
`dev.timber.private`, each mark in its paths that is a private
repository's, its component's own among them. The index of a public
repository's version SHALL hold no such annotation.

#### Scenario: A private version of a public cause

- **WHEN** a private repository's `app` takes a public `tool`'s version
- **THEN** `app`'s index names `app`'s mark as private and not `tool`'s

### Requirement: A public version holds no private repository's mark

A public repository's version SHALL leave each mark that a taken index
names as private out of the paths it carries on. A cause whose first mark
is private SHALL become a cause of the public version's own, its path the
component's mark alone. The index SHALL hold no private mark anywhere.

#### Scenario: A change that came through a private repository

- **WHEN** public `site` takes a version of private `app` whose cause came by public `tool` and `app`
- **THEN** `site`'s version names the cause by `tool`, `site`

#### Scenario: A change that began in a private repository

- **WHEN** public `site` takes a version of private `app` whose cause is `app`'s own
- **THEN** `site`'s version names itself by `site` alone, and `app`'s mark is nowhere in the index

#### Scenario: A circle through both

- **WHEN** `app` then takes that version of `site`, and `site` looks at `app`'s version
- **THEN** each cause of `app`'s version names `site`'s mark, so the change stops at `site`

### Requirement: A version of a repository not known public or private names no cause

Where a publish cannot tell whether its repository is public, the index
SHALL name its mark and its previous index and no `causes`, and the
publish SHALL go on, its answer saying why.

#### Scenario: The forge does not answer

- **WHEN** the remote's web address answers 503
- **THEN** the version is published, its index holds no `causes`, and the answer holds the address's words

### Requirement: A repeat publish leaves a version's causes as they are

A publish of a revision whose version's index is held SHALL answer the
causes that index names, read no commit and no taken version for them,
and make no mark.

#### Scenario: The same revision again

- **WHEN** a version that took `tool` `0.2.0` is published again, and `tool`'s registry no longer answers
- **THEN** the answer names the same index and the same causes, and `tool`'s registry is asked nothing

### Requirement: An index's causes read under either set of names

read SHALL answer an index's mark, its previous index, its causes and its
private marks from the annotations `dev.timber.mark`,
`dev.timber.previous`, `dev.timber.causes` and `dev.timber.private` where
the index has the type `application/vnd.timber.index.v1`, as it answers
them under the names of before.

#### Scenario: Causes under each set of names

- **WHEN** the same index naming a mark, a previous index, two causes and a private mark is held under each set of names
- **THEN** a read of each answers the same four
