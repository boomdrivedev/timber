# Design

## Context

The policy's reader, `applied_by_of` in `timber-verify`, takes one form for
`runs` and gives an installation its `AppliedBy`. The core reads none of it.
GitHub's action holds the sequence of a release today: `timber publish <sha>`,
then `timber follow` for each version, then `timber follow` with none. A
computer has no command that does the whole.

GitHub is the only CI service that a policy can name today, and one place rests
on that. `in_ci` of `timber-core`'s `actions.rs` takes every CI service as the
workflow's. `place.rs` and `timber init` compare the service's name.

The lines that a team writes are the last block of part 10 of `aws-pool.md`, the
page between the pool's template and the tools, a draft of 29 December 2026. Its
names of projects may still change.

Rules that bind this work:

| Rule | What it asks here |
|---|---|
| `a-publish-names-what-runs-it-as-an-apply-does@98645bf0c7af` | one table, the forms of an apply, a publish that takes the newest merged commit and then follows |
| `an-apply-runs-wherever-the-operator-binds-it@f44f09885208` | `codebuild` for an apply, by the same table |
| `the-core-starts-nothing-after-an-offer-or-a-landing@7e077ff4fec6` | no core crate reads a binding to start or refuse an act |
| `publish-offers-only-what-the-verdicts-name-and-moves-nothing@bcf096144d17` | the moves after a publish are acts of their own |
| `mains-ci-job-runs-timber-follow-after-its-publish@ffc08f315fa1` | a follow after each publish, also after an empty one |
| `every-merge-and-each-deploy-runs-one-timber-workflow@89ada45d8400` | `timber.yml` keeps its triggers wherever GitHub starts the publish |
| `the-policy-is-read-from-a-landed-revision@8dc9c8ac3849` | a command judges by the landed policy; `timber init actions` reads the checkout's |
| `the-core-names-no-outside-system@1db04bfcca10` | AWS and GitHub are named in `timber-command` and in the policy's reader alone |
| `a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused@9a5dab7e209a` | `[publish]` and `[ci]` join the known keys |
| `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` | the proposal's table of what is left out |
| `public-design-names-no-client@9af78a449ba8` | invented names in each example |

One accepted decision says otherwise than this change.
`timber-reads-an-environments-runs-as-one-of-three-bindings@9902546da8d2` says
that `ci` names `github-actions` alone. Its version `@e7ad391a002d`, proposed in
Boom and not yet accepted, adds `codebuild`, `[publish]` and `[ci.codebuild]`, as
the accepted `a-publish-names-what-runs-it-as-an-apply-does@98645bf0c7af` has
them.

## Goals / Non-Goals

**Goals:**

- One word, `runs`, with one form, for a publish and for a deploy.
- One command for a scheduler, a kind and a person, that a second start can't
  harm.
- One place that knows the keys of `[ci.codebuild]`.

**Non-Goals:**

- Any call of AWS, and any dependency for one.

## Decisions

### 1. The two tables are read by the policy's reader, and answered by one operation

`applied_by_of` becomes the reader of every `runs`. It is given the table's name
and the keys allowed there, so `[publish]` refuses `preview` in the same words
as an installation refuses a fifth key. `CI_SERVICES` gains `codebuild`.

The seam gains `Policy::release(revision)`, which answers `ReleaseBinding {
publish: Option<StartedBy>, codebuild: Option<CodeBuild> }`, and
`WorkflowPolicy` gains `publish`. `StartedBy` is `Ci`, `Kind` or `Schedule`, with
no `Preview`, so a publish run as a preview can't be written in the code.

- Not taken: `AppliedBy` for both, with a check beside it. Its fourth word would
  be a case that every reader of a publish has to refuse.
- Not taken: the project in each binding. The claim gives it one place.

### 2. One function reads `[ci.codebuild]`

`codebuild_of` in `policy/mod.rs` holds the table's two keys and their forms, and
gives `CodeBuild { project, region }`. Every other place takes that type: the
seam, `timber policy` and the refusals. timber derives no name from a project's
name and knows no pool's name. So a change of the page's names changes this
function, its tests and the guide's one block.

### 3. `timber publish` with no revision is the whole release of a branch

The action's three steps become one function of `timber-core`, `release::run`:
the newest landing of the branch, the publish, a follow of each version made,
and a follow of the reports and requirements. `timber publish <revision>` keeps
its meaning and its answer, so the action goes on as it is. The core's publish
still moves nothing.

A clock starts it again at a commit that it published already. So a channel whose
chain held the version and was moved from it since is left out: a start of the
clock's undoes no person's move back. `timber follow <version>` still moves it.
A component that is unchanged has its newest version's move asked for, since
that is the one that may have failed. Each act takes its own moment, so no move
is dated before the claims of its publish.

- Not taken: a scheduler that runs two commands. A clock's one line then holds a
  shell script, and the claim gives it one command.
- Not taken: a new word, such as `timber release`. The claim says that a scheduler
  or a person runs `timber publish`.

### 4. A command refuses where a build in AWS is named

`commands/publish.rs` and `commands/apply.rs` read the binding before they ask
the core. One function gives both their words. An apply reads it at the branch's
landed head, whose policy it applies. A publish reads it at the branch's newest
landing, as the landing answers it: a checkout's own branch can be behind that
landing, hold a commit that has not landed, or not be there, and a publish of a
named revision goes on in each case. Where the newest landing's policy can't be
read, the checkout's landed head counts, and then the revision named. A policy that can't be read is left to the core, whose answer
it is today. The core's own apply and publish read nothing of it. The refusal is
not recorded in the drive's store, since no act began.

- Not taken: the computer publishes, and prints a warning. The policy says that a
  build's key signs. A computer that signs in its place makes versions that the
  channels then refuse, or that a wider policy lets through.
- Not taken: `codebuild` refused by the policy's reader. The cloud's unit and the
  release build's both read the line, and a team can write it with its pool.

### 5. The workflow follows the policy

`written_from` makes the triggers from `publish`. With `github-actions` or none
its bytes are today's, so no repository has to write its file anew. With another
binding the dispatch alone is left, for the installations that GitHub applies.

`installations_in_ci` keeps those whose service is the one that its `CiWords`
name, as `place.rs` does. So an installation in AWS brings no credential into GitHub.

## Risks / Trade-offs

- [A team writes `codebuild` before a timber that starts the build] → Nothing
  releases. Each command says so by name, and the guide says it at the line.
- [A repository changes `[publish]` and leaves `timber.yml`] → GitHub still runs
  `timber publish <sha>`. With `codebuild` the command refuses. With a kind or a
  scheduler it publishes, and the second start finds nothing to do. `timber
  check` refuses the file.
- [The page's names change] → Decision 2.

## Migration Plan

1. A policy with neither table reads as before, and its `timber.yml` keeps its
   bytes.
2. A repository adds the tables once each timber that reads its policy knows them:
   the one that its workflow installs, and its hosts'. An older one refuses the
   file, naming `[publish]`.
3. To go back, a repository names `github-actions` or removes the table, and runs
   `timber init actions --force`.
