# Design

## Context

`timber_core::version::derive` gives a component a release when a
commit since its last release tag is a feature, a fix or a breaking
change. `bump` handed git-cliff the last version and the commits, with
the rule's `features_always_bump_minor` and
`breaking_always_bump_major` as git-cliff's `[bump]` settings. The
policy file profile took each key from `[version]`, and where the table
left one out, the given `true`.

git-cliff 2.14.2 bumps through `next_version` 0.3.4. Both settings
change its bump only while the major version is 0:

| last  | commit     | given (`true`, `true`) | (`true`, `false`) |
|-------|------------|------------------------|-------------------|
| 0.y.z | breaking   | 1.0.0                  | 0.(y+1).0         |
| 0.0.z | breaking   | 1.0.0                  | 0.0.(z+1)         |
| 0.y.z | feature    | 0.(y+1).0              | 0.(y+1).0         |
| 1.y.z | breaking   | 2.0.0                  | 2.0.0             |

So a policy with no `[version]`, as sluice's is, made its first
breaking commit 1.0.0. And even the family's settings bump only the
patch for a breaking change at 0.0.z.

The claims that bind this change:

- `a-breaking-change-bumps-the-minor-version-while-the-major-is-0@994d8597522f`:
  while the major version is 0, a feature and a breaking change bump the
  minor version, and a move to 1.0.0 is a person's act.
- `a-version-belongs-to-a-declared-component@599ce9146994` and
  `the-version-is-derived-from-history-after-the-landing@a48a73614f48`:
  the rule is git-cliff over conventional commits.
- `the-policy-seam-answers-the-repositorys-declarations@d6dd356a8a64`:
  the policy file profile alone reads `[version]`.
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`: each
  refusal of the policy file is a case of its `wrong/` table.
- `a-published-version-stays-where-it-was-published@34e1ca977684`:
  sluice's 1.0.0 and 1.0.1 stay.

## Goals / Non-Goals

**Goals:**

- A 0.x component's breaking change or feature bumps its minor version,
  whatever its policy says or leaves out, and no commit makes it 1.0.0.
- A policy cannot ask for another bump at 0.x: the key that would is
  refused, naming the claim.
- From 1.0.0, the bump is git-cliff's, as before.

**Non-Goals:**

- A person's move to 1.0.0. No claim designs it yet.
- sluice's published 1.0.0 and 1.0.1.

## Decisions

### 1. The rule gives the 0.x bump itself, and git-cliff reads each commit

While the last release's major version is 0, `bump` gives the next
minor version when git-cliff reads a commit since it as a feature or a
breaking change, and the next patch otherwise, since a commit that makes
a release is there. From 1.0.0, `bump` hands git-cliff the commits as
before. Each commit is read by git-cliff's conventional parser, the one
`releases` already used, so a commit's kind is git-cliff's at every
version.

This departs from the two claims that name git-cliff as the rule, at
0.x alone: the bump there is the claim's, which git-cliff's settings
cannot give at 0.0.z, and no commit can reach 1.0.0 through it. The
newer, whole-system
`a-breaking-change-bumps-the-minor-version-while-the-major-is-0` decides
the 0.x bump.

- Not taken: git-cliff with the family's settings fixed at 0.x, and a
  correction after it for 0.0.z and for 1.0.0. It is two corrections of
  a tool's answer, and a later `next_version` could move what they
  correct.

### 2. The rule has no bump setting

`VersionRule` keeps `prefix`, `initial` and `prerelease`, and loses
`features_always_bump_minor` and `breaking_always_bump_major`. At 0.x
the claim fixes the bump, and from 1.0.0 neither setting changes
git-cliff's bump, so neither has a use in the rule.

- Not taken: keeping the fields, each with one value it may take. A
  field that never varies tells a reader the bump is configurable.

### 3. A key against the claim is refused at the policy read

`[version]`'s `breaking_always_bump_major = true` and
`features_always_bump_minor = false` refuse the declarations, naming
the key and the claim. Each key's other value reads, since the claim's
decision has each component's policy name the family's bump, and every
family policy at main that names a key names that value: boom,
boomdrive, crew, flume, headwater, millpond, rollway, staging-lib,
timber and weir. sluice and sluice-action name neither.

The refusal is the policy's, at every revision, for every component,
not the version rule's at a 0.x component alone. Either key changes the
bump only at 0.x, so a value that the rule never takes is wrong where
it is written, and `timbers_own_policy_reads` fails it before it lands.

- Not taken: refusing at the derivation, only for a component at 0.x.
  The same file would read for one component and fail for another, and
  a publish would find it only after the landing.
- Not taken: reading a contrary key and taking the claim's bump in its
  place. A key that timber reads and then does not do is silent.

### 4. `features_always_bump_minor = false` is refused too

The brief names the key that makes a breaking change major. The
claim's statement holds a feature at 0.x to the minor version as well,
and `features_always_bump_minor = false` made a 0.x feature bump the
patch version. So it is refused in the same words.

### 5. timber's own policy names the family's bump still

`.config/timber.toml` keeps its `[version]` table, as the claim's
decision has each component's policy name it, and `root:release` keeps
requiring `breaking_always_bump_major = false` there. Its words for a
table that leaves the key out were "unnamed, true as given", and the
given is no longer true, so they are "unnamed".

## Risks / Trade-offs

- [A repository outside the family names a contrary key] → Its policy
  is refused at the read, naming the key and the claim, and it reads
  again once the key goes. Every family policy at main reads.
- [git-cliff's kinds and the rule's bump part at 0.x] → The rule reads
  each commit with git-cliff's own parser, so a commit is a feature, a
  fix or a breaking change by git-cliff's reading alone.
