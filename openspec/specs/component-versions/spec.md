# component-versions Specification

## Purpose
The version a landed revision takes for each declared component, derived
from the repository's history alone, and the claim of that version's
name in the history every publisher shares before anything is packed.

## Requirements

### Requirement: A version is derived from history alone

A version SHALL be derived from the repository's history at a landed
revision by the authors' rule, for one named component, and from
nothing a publisher supplies. The same revision under the same rule
SHALL always derive the same version (21, core.13, core.37).

#### Scenario: The same revision twice

- **WHEN** the version of one component is derived twice at the same landed revision under the same rule
- **THEN** both derivations give the same version

#### Scenario: No version without a component

- **WHEN** a version is derived
- **THEN** the derivation names the component it is for, and its tag carries that component's prefix

### Requirement: The rule runs over the component's own commits and tags

The rule SHALL run over the commits reachable from the landed revision
since the component's last release tag that touch the component's
paths, against the tags that carry the component's prefix in the shared
history as well as the local one. A commit that touches none of its
paths SHALL not version it (22, 123).

#### Scenario: A tag another publisher claimed

- **WHEN** the shared history holds a release tag with the component's prefix, on a revision the landed revision reaches, that the local history lacks
- **THEN** the derivation reads that tag as the component's last release tag

#### Scenario: A commit elsewhere in the repository

- **WHEN** the only commit since a component's last release tag touches no path the component names
- **THEN** that component gets no new version

#### Scenario: Another component's tags are not read

- **WHEN** a second component has a later tag under its own prefix
- **THEN** the first component's version is derived from its own prefix's tags alone

### Requirement: A landing that leaves a component as its newest tag holds it makes no version

When commits since a component's last release tag touch its paths, and
the landed revision holds every file its paths match as the revision of
its newest tag holds it, the component SHALL get no version, derived
unchanged since that tag: the highest by precedence of the default branch's
below the landed revision, or a bolt's own highest where its revision holds
that one. No name a tag holds is derived again at another revision
(`a-components-paths-hold-every-file-its-release-is-built-from`).

#### Scenario: A landing after a prerelease that changes none of its paths

- **WHEN** a component's last release tag is at 1.2.3, its newest tag is the prerelease 1.2.4-pre.1, and the one commit after it touches another component's paths alone
- **THEN** the component gets no version, derived unchanged since 1.2.4-pre.1

#### Scenario: A change undone before the landing

- **WHEN** a commit after a component's newest tag changes a file under its paths, and a later commit restores the file
- **THEN** the component gets no version, derived unchanged since that tag

#### Scenario: A landing after a prerelease that changes its paths

- **WHEN** a component's last release tag is at 1.2.3, its newest tag is the prerelease 1.2.4-pre.1, and a housekeeping commit after it touches its paths
- **THEN** the version is the prerelease 1.2.4-pre.2, numbered by both commits since the last release tag

### Requirement: A feature or a fix makes a release, anything else a prerelease

When a commit the rule runs over is a feature, a fix or a breaking
change, the version SHALL be a release, bumped from the last release
tag: while its major version is 0 as "While the major version is 0, a
breaking change bumps the minor version" says, and from 1.0.0 by
git-cliff's conventional bump. Otherwise it SHALL be a prerelease of the
next patch, numbered by how many of the component's commits follow the
last release tag (section 9, 21).

#### Scenario: A feature since the last release

- **WHEN** a component's last release tag is at 1.2.3 and a feature commit touching its paths follows
- **THEN** the version is 1.3.0 under the component's prefix

#### Scenario: A fix since the last release

- **WHEN** a component's last release tag is at 1.2.3 and only a fix touches its paths since
- **THEN** the version is 1.2.4

#### Scenario: Only housekeeping since the last release

- **WHEN** a component's last release tag is at 1.2.3 and three commits that are neither a feature, a fix nor a breaking change touch its paths since
- **THEN** the version is a prerelease of 1.2.4 numbered 3, which orders after 1.2.3 and before 1.2.4

#### Scenario: A component never released

- **WHEN** no release tag carries the component's prefix
- **THEN** the version is derived from the rule's initial version

### Requirement: A bolt's version is a prerelease of the coming one

On a bolt, a branch under `bolt/`, a version SHALL be
`<X.Y.Z>-bolt.<bolt>.<N>`: the number that the default branch would give, the
branch's name after `bolt/`, and one more than the highest count that a tag of
that bolt and number holds, from 1. A character that a version cannot hold
SHALL be a `-` in the name
(`a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count@84c9893f6c6c`).

#### Scenario: Three landings of one bolt

- **WHEN** a component's last release tag is at 1.2.3, and `bolt/x` lands a housekeeping commit, a fix and a feature that touch its paths, each published
- **THEN** the versions are 1.2.4-bolt.x.1, 1.2.4-bolt.x.2 and 1.3.0-bolt.x.1

#### Scenario: Main's release merged into a bolt

- **WHEN** `bolt/x` holds a feature and the version 1.3.0-bolt.x.1, and takes `main`'s release 1.3.0
- **THEN** its next version is 1.4.0-bolt.x.1

#### Scenario: A bolt cut again

- **WHEN** `bolt/x` published 1.2.4-bolt.x.1 and was dropped, and another `bolt/x` that does not reach that tag lands a fix
- **THEN** its version is 1.2.4-bolt.x.2

### Requirement: A plain number held outside the branch's history is passed by a merge

A version whose name a tag of another commit holds SHALL be refused, and the
tag SHALL stay. Once the branch's history reaches that commit, the tag SHALL
count as its last release, so the next version comes after it.

#### Scenario: A bolt's tag of a plain number

- **WHEN** the tag 1.3.0 names a commit of a bolt that `main` does not hold, and `main` lands a feature
- **THEN** its version is refused, naming 1.3.0 and both commits; and after a merge that takes that commit in with none of its files, `main`'s next version is 1.4.0

### Requirement: A version too long for its store claims no tag

A publish SHALL ask its store whether it can hold the version's name before
any build, tag or write, and refuse with the store's words where it cannot.
A bolt's name SHALL never be shortened in its version, so a refusal of a
bolt's version SHALL name the bolt and say to land its work on a bolt with a
shorter name
(`a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count@84c9893f6c6c`).

#### Scenario: A bolt's name past a registry's tag

- **WHEN** a publish of a bolt whose name is 125 characters runs, and its store is a registry, whose tag holds 128 characters
- **THEN** it is refused naming the version, its length, 128 and the bolt, and no history holds a tag of the version

#### Scenario: A version that fills a registry's tag

- **WHEN** a version of the component `web` is 128 characters, and the store is a registry, which holds it as a tag of `web`'s own repository
- **THEN** the store can hold it, since the component's name is no part of the tag

### Requirement: The default branch's next version is free whatever a bolt published

A version of the default branch SHALL be derived with no bolt's tag read, one
at the landed revision itself among them, and a bolt's with no other bolt's
read. A bolt SHALL claim no version that a tag of the default branch names. The
version that a version's changes are counted from SHALL be none of another
bolt, and for the default branch none of any
(`a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count@84c9893f6c6c`).

#### Scenario: A bolt's merge with the same files

- **WHEN** `bolt/x` published a feature as 1.3.0-bolt.x.1, and `main` merges it with the same files
- **THEN** `main`'s version is 1.3.0

#### Scenario: A squash of a bolt

- **WHEN** `bolt/x` published a feature as 1.3.0-bolt.x.1, and `main` takes its files as one commit of its own
- **THEN** `main`'s version is 1.3.0

#### Scenario: Two bolts of one spelling

- **WHEN** `bolt/a_b` published 1.2.4-bolt.a-b.1, and `bolt/a-b` lands a fix
- **THEN** the version of `bolt/a-b` is 1.2.4-bolt.a-b.2

#### Scenario: Main at the bolt's own commit

- **WHEN** `main` lands the commit that the tag 1.3.0-bolt.x.1 names
- **THEN** `main`'s version there is 1.3.0, and the bolt's is still 1.3.0-bolt.x.1

#### Scenario: A bolt at main's version

- **WHEN** `bolt/x` is cut at the commit that the tag 1.2.3 names, and a version is derived for it there
- **THEN** it gets none, unchanged since 1.2.3

### Requirement: A bolt's version sorts before the default branch's of its number

Where timber itself picks the newest version, it SHALL order a bolt's version
before each of the default branch's of the same number, whatever word the
policy gives the default branch's prereleases, and otherwise by semantic
version precedence. npm, Cargo and the layouts for them go by that precedence
alone, so `timber check` refuses a word that it puts before `bolt`
(`a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count@84c9893f6c6c`).

#### Scenario: Prereleases named alpha

- **WHEN** the policy names prereleases `alpha`, and 1.4.0-alpha.1 and 1.4.0-bolt.x.3 are published
- **THEN** 1.4.0-alpha.1 is the newer

### Requirement: Tags are ordered by the version rules, never by time

The component's last release tag SHALL be the highest by semantic
version precedence among the release tags carrying its prefix that the
landed revision reaches, and never chosen by time, by spelling or by the
order git lists them (23).

#### Scenario: A later tag of a lower version

- **WHEN** a tag of 1.10.0 and a tag of 1.9.0 made after it both carry the prefix and are reachable
- **THEN** the last release tag is 1.10.0

### Requirement: A revision already claimed keeps its version

When a tag of the branch's own versions with the component's prefix already
names the landed revision, the version SHALL be that tag's, so a second publish of the
revision derives the version the first claimed (18, 21).

#### Scenario: Deriving after the claim

- **WHEN** a component's version has been claimed at a revision and is derived again at that revision
- **THEN** the version is the one claimed

### Requirement: A publish versions the components a landing touched

The core SHALL answer, for a landed revision, every component a commit
since that component's last release tag touched: its version, or
unchanged since its newest tag where the landing leaves its paths as
that tag's revision holds them. A commit under a path two components
name SHALL touch both, and a component no such commit touched SHALL get
no version, index or move (124, S15).

#### Scenario: A landing that touches one component

- **WHEN** a repository declares two components and the commits since their last tags touch only the first's paths
- **THEN** only the first component is answered, its version derived from its own tags under its own prefix, and the second gets no version

#### Scenario: A touched component unchanged since its newest tag

- **WHEN** a repository declares two components, the first took a prerelease since its last release tag, and the one commit after that prerelease touches only the second's paths
- **THEN** both components are answered: the first unchanged since its prerelease, and the second with its version

#### Scenario: A path two components name

- **WHEN** two components both name a path and a commit since their last tags touches only that path
- **THEN** both components are answered, each with a version under its own prefix

### Requirement: The name is claimed in the shared history before anything is packed

The version's name SHALL be claimed as a tag on the landed revision in
the repository's history every publisher shares, before any artifact is
packed. A repository whose history no other publisher shares SHALL claim
in its own history alone (22).

#### Scenario: A new name claimed

- **WHEN** a version's name is claimed at a landed revision and no tag of that name exists
- **THEN** the tag names the revision in the local history and in the shared history

#### Scenario: The same revision claimed again

- **WHEN** the name is claimed again at the revision that already holds it
- **THEN** the claim succeeds, nothing in the shared history changes, and it is not an error

#### Scenario: A history no one else shares

- **WHEN** the branch has no shared history beyond the local repository
- **THEN** the name is claimed as a tag in the local history alone

### Requirement: A version's tag is claimed at the landing's remote

The remote whose history every publisher shares SHALL be the one that the
landing reads, as `[landing]` names it or as given. git's own
`branch.<name>.remote` SHALL count only where the landing reads none, since a
bare clone has no such setting.

#### Scenario: A runner's bare clone

- **WHEN** `[landing]` names `origin`, a publish runs in a bare clone with no `branch.main.remote`, and a second such clone then publishes the same landing
- **THEN** `origin` holds the version's tag after the first publish, and the second makes no version and answers the same index

#### Scenario: Two names

- **WHEN** `[landing]` names `origin` and git's `branch.main.remote` names `fork`
- **THEN** the tag is claimed at `origin`, and `fork` holds none

#### Scenario: A remote that refuses the tag

- **WHEN** the remote refuses the push of the version's tag
- **THEN** the component is refused with git's words, the publish does not exit 0, and the clone keeps no tag of that version

### Requirement: A publish needs a remote for its tag

Where the repository has a remote, and neither the landing nor git names one
that it has for the branch, `timber publish` SHALL be refused before anything is
made. Where none is named, it SHALL say that the tag would stay in this clone,
that another clone would make the version again, and which line to add to
`[landing]`. Where one is named that the repository lacks, it SHALL give the
line that adds it.

#### Scenario: No remote named anywhere

- **WHEN** the repository has the remote `origin`, `[landing]` names none, git has no `branch.main.remote`, and `timber publish` runs, with a revision or with none
- **THEN** it exits 1 with those words, and no tag, version or record is made

#### Scenario: A remote that the repository lacks

- **WHEN** the repository has the remote `origin` alone, `[landing]` names `upstream`, and `timber publish` runs
- **THEN** it exits 1 with `git remote add upstream <host>:<owner>/<name>.git`, and no tag, version or record is made

### Requirement: A publish needs a repository with a remote

`timber publish` in a repository that has no remote SHALL be refused before
anything is made, also where `[landing]` names a remote. It SHALL say that
timber can't tell its versions from another repository's without one, and SHALL
give each line that adds it: a first commit where there is none, the branch
where the commits are on another, the remote, at the address that `[landing]`
gives where it gives one, the push, and the bindings file's line where its
`[landing]` gives no remote's name.

#### Scenario: A repository with no remote

- **WHEN** the repository has no remote, and `timber publish` runs, with a revision or with none
- **THEN** it exits 1 with those words and `git remote add origin <host>:<owner>/<name>.git`, and no tag, version or record is made

#### Scenario: Commits on master

- **WHEN** the repository has no remote, its commits are on `master`, it has no `main`, and `timber publish` runs
- **THEN** the lines to run hold `git branch main` before the push

#### Scenario: The lines are followed

- **WHEN** a person runs each line that the refusal gives, with their remote's address, and then `timber publish`
- **THEN** the version is published, and the remote holds its tag

### Requirement: A name another revision holds refuses the publish

A claim of a name another revision already holds, in the local or the
shared history, SHALL be refused naming the name and both revisions,
carrying git's own words where git refused, and SHALL move no tag (22,
59, core.6).

#### Scenario: Two publishers, one name

- **WHEN** the shared history holds the name at another revision and the name is claimed at this one
- **THEN** the claim is refused naming the name, this revision and the other, with git's words verbatim, and no tag is moved

#### Scenario: The shared history cannot be reached

- **WHEN** the shared history cannot be reached while claiming
- **THEN** the answer is unreadable, naming the shared history and carrying git's words, never refused and never claimed

### Requirement: The build never learns the version

Deriving and claiming a version SHALL ask nothing of the build seam, so
no build is handed a version (24, core.13).

#### Scenario: No build asked

- **WHEN** a version is derived and claimed over the fakes
- **THEN** the fake build records no call

### Requirement: No component's tag enters a reserved space

The policy file SHALL be refused when a component's prefix, or the
rule's prefix where no component is declared, begins `artifact/`,
`cache/` or `channel/`, naming the component, the prefix and the space,
before any version is derived, so no version's name is ever an
artifact's, a cache entry's or a channel's name (138).

#### Scenario: A prefix in the artifact space

- **WHEN** a policy file declares a component whose prefix is `artifact/web-v` and a revision is published
- **THEN** the publish is refused naming the component, the prefix and `artifact/`, and no version is derived, claimed or offered

#### Scenario: The rule's prefix in the cache space

- **WHEN** a policy file declares no component and its rule's prefix is `cache/`
- **THEN** reading the policy file is refused naming the prefix and `cache/`

#### Scenario: A prefix that only begins like one

- **WHEN** a component's prefix is `artifact-v`
- **THEN** the policy file is read and the component's tags carry that prefix

### Requirement: A component's name names one repository

The policy file SHALL be refused, naming the component and what its
name would enter, before any version is derived, when a declared
component is named `artifact`, `cache` or `repository`, or its name
holds a `/` or a `:`; and SHALL be refused naming both when two declared
components' names are equal once lowercased, so every declared
component has a repository of its own on a registry, apart from the
store's other spaces and from the one component of a repository that
declares none (125, C.1).

#### Scenario: A component named for a reserved space

- **WHEN** a policy file declares a component named `cache`
- **THEN** reading the policy file is refused naming the component and `cache/`, and nothing is derived

#### Scenario: A component named as the undeclared one is

- **WHEN** a policy file declares a component named `repository`
- **THEN** reading the policy file is refused naming the component

#### Scenario: A name holding a slash

- **WHEN** a policy file declares a component named `web/app`, or one named `web:app`
- **THEN** reading the policy file is refused naming the component

#### Scenario: Two names differing only by case

- **WHEN** a policy file declares components named `Lib` and `lib`
- **THEN** reading the policy file is refused naming both components

### Requirement: While the major version is 0, a breaking change bumps the minor version

While a component's last release tag has the major version 0, a feature
or a breaking change since it SHALL bump the minor version, and a fix
alone the patch version, whatever the policy's `[version]` says or
leaves out. No commit SHALL make the version 1.0.0, a person's act. timber SHALL
read no bump from a `cliff.toml`, so the policy file alone sets the rule
(`a-breaking-change-bumps-the-minor-version-while-the-major-is-0@994d8597522f`).

#### Scenario: A breaking change at 0.137.0

- **WHEN** a component's last release tag is at 0.137.0, its policy holds no `[version]` table, and a `feat!:` commit touching its paths follows
- **THEN** the version is 0.138.0 ("a_breaking_change_bumps_the_minor_version_while_the_major_is_0" in `crates/timber-core/tests/core/version.rs`)

#### Scenario: A bump table in cliff.toml

- **WHEN** the last release tag is at 1.2.0, `cliff.toml` holds `[bump]` with `breaking_always_bump_major = false`, and a `feat!:` commit touching the component's paths follows
- **THEN** the version is 2.0.0

#### Scenario: A breaking change at 0.0.4

- **WHEN** a component's last release tag is at 0.0.4 and a `refactor!:` commit touching its paths follows
- **THEN** the version is 0.1.0

#### Scenario: A feature and a fix at 0.137.0

- **WHEN** a component's last release tag is at 0.137.0 and a feature commit touching its paths follows, or a fix alone
- **THEN** the version is 0.138.0 after the feature, and 0.137.1 after the fix

#### Scenario: A breaking change at 1.0.1

- **WHEN** a component's last release tag is at 1.0.1 and a `feat!:` commit touching its paths follows
- **THEN** the version is 2.0.0, by git-cliff's conventional bump
