# Design

## Context

See proposal.md for why. The design rests on these accepted claims:

- `the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`
- `the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy@0c7c0400f6fd`
- `every-merge-and-each-deploy-runs-one-timber-workflow@95969dc919b8`
- `a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@d0b19605ecdb`

What stands: `core::actions` reads the branch's head from the history,
asks the landing whether it is landed, and then asks the policy seam four
operations at that revision: `channels`, `installations`, `declarations`
and `workflow_action`. Only `actions` asks `workflow_action`. Every
operation of the seam takes a revision. `PolicyFile::at` takes the file
and each root it names from the revision's tree with git, and
`AtRevision::new` parses them apart from git. The command writes the file
under `History::workdir`, and `History` opens a repository with no commit.

## Goals / Non-Goals

**Goals:** one read of the checkout's policy, which no other command can
reach by mistake; the landed reads left as they are.

**Non-Goals:** a general read of a working tree for `timber check`. That
command judges far more of the file, and its change says what it needs.

## Decisions

### 1. The policy seam answers the workflow's policy in one operation

`Policy` gets `workflow(&self) -> SeamResult<WorkflowPolicy>`, where
`WorkflowPolicy` holds `patterns: Vec<ChannelPattern>`,
`installations: Vec<DeclaredInstallation>` and
`action: Option<ActionCommit>`. It takes no revision, and its doc says
that it answers for the checkout. `workflow_action` goes away, since
nothing else asks it.

The answer holds no signer, claim, gate or approver. So no code can judge
a landing by a checkout's file: the seam gives it nothing to judge by.
One answer from one read also keeps the three parts of one file.

- Not taken: a revision that means "the checkout", handed to the
  operations that stand. Each of them would then answer from a checkout,
  and a wrong caller would look right.
- Not taken: binding `init` a policy profile that reads the checkout for
  every revision. Its answers would name a revision that it did not read.
- Not taken: reading the file in the command. Only the policy profile
  reads a key of the file.

### 2. The profile judges the working tree's file as it judges a revision's

`PolicyFile::workflow` reads `.config/timber.toml` and each root that it
names under the checkout's root with `std::fs`, and runs no git. It hands
them to the parser that `at` uses. No file is a repository that declares
nothing, as at a revision. Any other failure to read is unreadable.

It answers after the channels, the installations, the declarations and
`[workflow]` each read. So a file that a landed read would find
unreadable or refused writes no workflow.

The parsed file keeps where it was read, a revision or the checkout, in
place of a revision alone. Its words say `.config/timber.toml at <revision>`
for the one, as today, and `.config/timber.toml in the checkout` for the
other. The words for a root file that is not there name the same place.

### 3. The core asks the policy and the targets alone

`actions(&Seams, &ActionsAsk)` takes no `History`. It asks
`policy.workflow()`, refuses two installations of one name, and asks each
target its credentials, as today. `ActionsAsk` keeps `branch`, the branch
that the push trigger names. `ActionsWorkflow` and the command's
`Initialized` lose `revision`.

The binding of `init` stays as it is, the landing bound and asked
nothing. Unbinding it would change what a host's file must name, which
this change does not need.

The command finds the working tree before it asks the core, so a bare
repository is absent naming the working tree, as today, and not a
repository with no policy.

### 4. The words

- The header's first line: ``# Written by `timber init actions` from the policy beside it:``.
  The core names no policy file, so the line names none.
- The command: `wrote .github/workflows/timber.yml: from the policy in this checkout`,
  and `.github/workflows/timber.yml is as timber writes it, left as it is: from the policy in this checkout`.

## Risks / Trade-offs

- [A person lands the workflow and forgets the policy, or edits one
  alone] → The guide says to land both. A run after an edit names the
  first line that differs.
- [A checkout behind its branch writes an old policy's workflow] → The
  file lands with the tree that made it, so the review of that landing
  shows it.
- [Each repository's workflow differs at its first line after the
  upgrade] → The command names the line, and `--force` writes the file.
  Nothing in the job changes, so a workflow left alone still runs.

## Migration Plan

A repository runs `timber init actions --force` once, when it next
changes its workflow. Going back to an older timber needs the same.
