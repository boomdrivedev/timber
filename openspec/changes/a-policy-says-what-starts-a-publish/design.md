# Design

## Context

The policy's reader, `applied_by_of` in `timber-verify`, takes one form for
`runs` and gives an installation its `AppliedBy`. The core reads none of it.
GitHub's action holds the sequence of a release today: `timber publish <sha>`,
then `timber follow` for each version, then `timber follow` with none. A
computer has no command that does the whole.

A pool on AWS CodeBuild has two halves that are built apart: a template in
boomdrive, and what runs on the computers and inside the builds, in sluice and
in timber. One page, `aws-pool.md` of 29 December 2026, says what passes
between them. This design keeps its names, folders and forms, and the specs hold
the ones that timber reads or writes.

What the code gives:

- `Seams` holds every seam an act reads. A binding is made for one command by
  `bindings::load`, whose `For` says what the command needs.
- `DriveStore` answers chains, publishes, reports and signed policies, and has
  answers for a store that was not taught a question.
- `Verified` hands a target the version with its proof, whose moves come from the
  chain that the head was read from.
- The KMS signer runs under the AWS SDK with a stand-in for its HTTP in the
  tests, so no test calls AWS.
- A publish whose landing carries verdicts takes each output that a passing
  verdict names from its cache entry, and runs git and no other program for it.

Rules that bind this work:

| Rule | What it asks here |
|---|---|
| `a-publish-names-what-runs-it-as-an-apply-does@98645bf0c7af` | one table, the forms of an apply, a publish that takes the newest merged commit and then follows |
| `an-apply-runs-wherever-the-operator-binds-it@f44f09885208` | `timber apply` on a computer starts the build and records what it left |
| `the-core-starts-nothing-after-an-offer-or-a-landing@7e077ff4fec6` | the start is a command's, and no core crate holds one |
| `no-build-of-a-codebuild-pool-reaches-a-drives-store@d617226aa51a` | records go in and come back signed; each is checked before it is recorded; a move and its deploy are two starts; no deploy by an old chain |
| `a-confined-executor-is-started-with-names-alone@64f5ab7b5ac8` | the build reads source and policy at the forge |
| `one-public-template-makes-a-codebuild-pool-of-three-sorts-of-project@a3e3b420ec17` | a release build builds nothing and runs no program of the repository |
| `a-publish-runs-no-build-tool@539f19ff552a` | a publish takes what the results name from the registry; an output that a setup would build is refused in a release build, which builds nothing |
| `a-changed-policy-counts-once-an-approver-signs-it@b4cb86d0beb7` | the signed policies are handed over, and the core counts them as it does on a host |
| `verify-reads-a-key-service-signers-public-half-from-the-policy@9996167e8828` | `public` beside `kms` |
| `each-claim-that-timber-signs-names-its-repository-and-its-component@073e6f40211d` | a record for another repository is refused, on both sides |
| `a-promotion-is-appended-only-after-its-predecessor-is-the-head@ec196c0523bc` | the drive's store decides whether a move of a build stands |
| `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated` | a start is kept before the door is asked |
| `a-call-that-can-wait-never-holds-a-queue` | the drive store is let go while a build runs |
| `the-core-names-no-outside-system@1db04bfcca10` | AWS and GitHub are named in `timber-command` and in the policy's reader alone |
| `timber-keeps-no-credential@9f1fbdd83602` | the AWS session, the App's key, its token and ECR's stand in no file |
| `a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused` | `[publish]`, `[ci]` and `public` join the known keys |
| `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` | the proposal's table of what is left out |
| `public-design-names-no-client@9af78a449ba8` | invented names in each example |

Two accepted decisions say otherwise than this change, and each has a new
version proposed in Boom, which a person has yet to accept:

- `timber-reads-an-environments-runs-as-one-of-three-bindings@9902546da8d2` says
  that `ci` names `github-actions` alone. `@e7ad391a002d` adds `codebuild`,
  `[publish]` and `[ci.codebuild]`, as the accepted
  `a-publish-names-what-runs-it-as-an-apply-does@98645bf0c7af` has them.
- `timbers-drive-store-has-one-profile-its-livestore-store@4d344cc50cd0` gives
  the drive store one profile. `@70f2e59a0985` gives a release build one of its
  own, since such a build opens no store.

## Goals / Non-Goals

**Goals:**

- One word, `runs`, with one form, for a publish and for a deploy.
- One command for a scheduler, a kind and a person, that a second start can't
  harm.
- The same core in a build as on a host. What differs is what is bound.
- No record in the drive's store that the computer did not check.

**Non-Goals:**

- A start of a deploy after a publish. The cloud, a scheduler or a person makes
  it, once the store holds the move.
- A release build for a forge other than GitHub, or for a registry other than
  ECR. Each is refused by name.
- A narrower image, sealed builds as a policy's demand, or a statement in a claim
  that its executor was confined.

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

### 2. `timber publish` with no revision is the whole release of a branch

The action's three steps become one function of `timber-core`, `release::run`:
the newest landing of the branch, the publish, a follow of each version made,
and a follow of the reports and requirements. `timber publish <revision>` keeps
its meaning and its answer, so the action goes on as it is.

The core's publish still moves nothing
(`publish-offers-only-what-the-verdicts-name-and-moves-nothing`). The moves are
acts of their own, after it.

- Not taken: a scheduler that runs two commands. A clock's one line then holds a
  shell script, and the claim gives it one command.
- Not taken: a new word, such as `timber release`. The claim says that a scheduler
  or a person runs `timber publish`.

### 3. The start is a profile family of `timber-command`

`profiles/pool/` holds the trait `Pool` and its one profile, `codebuild`:

| Module | Side | What it does |
|---|---|---|
| `records.rs` | both | the form `timber-records/1`, read and written |
| `start.rs` | computer | the start's name, its hand-over, the door, the wait and the collect |
| `kept.rs` | computer | the starts kept in timber's state folder |
| `taken.rs` | computer | the check of each record, and its recording |
| `aws.rs` | both | the SDK's clients, each made from the host's own chain |
| `job.rs` | build | the variables, the policy's limits and the act |
| `forge.rs` | build | the App's token, the repository's number and default branch, the clone |
| `handed.rs` | build | the drive store over the records |
| `applied.rs` | build | the last move of an installation, around the target |

`timber publish` and `timber apply` read the policy first, over a binding that
asks for no signer and no registry (`For::Start`). Where the policy names no
build they are bound as today. So a computer that only starts builds needs no
`[signing]`, and its refusals come before AWS is asked.

The default branch is the one that the remote names as its `HEAD`. A publish of
another branch reads its binding there too, since one table holds for all.

- Not taken: `StartBuild` by the computer. Its caller can change the image and
  the commands, and no condition of AWS refuses that. The door takes names alone.
- Not taken: a seam in `timber-seams`. The core never asks it, and a seam that
  the core does not use has no place there.

### 4. The records have one form, both ways

```json
{
  "format": "timber-records/1",
  "repository": "https://github.com/acme/shop",
  "registry": "111122223333.dkr.ecr.us-west-2.amazonaws.com/acme",
  "records": [
    { "publish": { "…": "as the seam writes it, its link whole" } },
    { "promotion": { "channel": { "component": "shop", "name": "beta" }, "envelope": { "…": "…" } } },
    { "report": { "…": "…" } },
    { "signed_policy": { "…": "…" } }
  ],
  "answer": null
}
```

The forms of the records are those of `Record` in `timber-seams`, so there is one
writer and one reader. `answer` is what the build says of its act. No signature
covers it, so it is printed and recorded nowhere. A landing's declared policy is
no part of the file, since it carries no signature. The computer records it from
its own clone before the start.

The page names no way for a release build to learn the registry's address. The
computer knows it, from its bindings or from the cloud, so it stands among the
names in this file. It adds no trust: the build's role can write only to the
registries that the pool's setup names, and a version is read by its digest. The
build writes nowhere else, and refuses an address that is not ECR's.

- Not taken: the registry in the policy. Each drive has its own
  (`timber-binds-the-registry-of-the-checkouts-drive`).
- Not taken: the registry in the image. The pool's published image names no team.

### 5. A start is a small state machine that the disk remembers

`starts/<start>.json` in the state folder holds the pool, the act, the branch or
the installation, the repository and the random id. It is written before the
upload and removed after the collect.

| Found kept | Execution at AWS | What the command does |
|---|---|---|
| no | none | writes the start, uploads, asks the door |
| yes | none | uploads where the file lacks, asks the door by the same name |
| yes | running | waits for it |
| yes | ended, file there | collects, lets the start go |
| yes | ended, no file | says so, lets the start go; the next command makes a new one |

One lock file for each act keeps two commands of one computer from two starts.
Two computers can both start: the second build finds nothing to publish, or its
move is refused by the store, and neither does harm.

After it collected an earlier start, a publish goes on to a new one only where
the branch has a newer merged commit than that build took.

### 6. The computer checks by the core's own judgment

`taken.rs` hands each record to the check that a move, a link and a report meet
everywhere: `names::tell_for` with the repository and the component, through the
signers that the counted policy names for the kind. To that it adds what only the
starter knows: the act, the branch or the installation, and that the commit
landed. It then calls `append` or `record` of the real drive store. The store's
own rule on the predecessor is the last word on a move.

### 7. A build's drive store is the records in memory

`handed.rs` implements `DriveStore` over the file and over what the core adds. It
answers as read from the source: the build trusts the computer for which records
the store holds. `place`, `tree` and `roots` are unreadable, naming the store, so
nothing rests on an order that nobody proved. The binding gives no ledger, as a
job of GitHub has none.

- Not taken: a store of weir's on the build's own disk. Its event numbers and its
  tree would differ from the drive's, and an answer from them would be false.

### 8. The guard on an apply stands around the target

The core judges a move and then calls the target's `apply`. `applied.rs` wraps the
target of the installation: at that call it reads the file, refuses an old chain
or a build at work, writes its line with `If-Match` or `If-None-Match`, and only
then calls the inner target. So a move that did not count never reaches the file,
where it would refuse every good chain after it. The core is unchanged.

The target's reads of what runs pass through. A version that runs already hands
the target nothing, and writes no line.

### 9. What a release build may run

The binding of a build takes the adapters of the image's bindings file and those
of timber's own that need no checkout. It leaves out the policy's
`[adapters.<name>]` and each definition with `at_revision = true`: `alchemy`,
`cloudflare_workers` and `nix_cache` run programs that the repository brings. One
function, `runs_in_a_build(definition, tools)`, answers this for the build and for
`timber check`, so both refuse in one set of words.

The landing is bound with no ask, so a channel that wants a check waits.

### 10. The App's token

`forge.rs` signs a JWT of 9 minutes with the App's key, finds the App's
installation on the repository, and asks for a token of that repository's number
with `contents: write` alone. Git gets it from timber itself, through
`GIT_ASKPASS` and a pipe, so no argument and no file holds it. A token with less
than 5 minutes left is replaced before the next use.

The number of the repository, and not its name, makes the folder under
`applied/`, so a rename keeps the guard.

### 11. The public half

`SIGNER` gains `public`, read only beside `kms`, as sluice's policy writes it. The
listing carries the half, as a machine's listing from the ledger does. The state
of the key is still asked of KMS. A computer that starts builds holds no right
over the keys, so a refusal of that read leaves the half to stand alone, as
`verify-reads-a-key-service-signers-public-half-from-the-policy` gives it where
verify reaches no service. A key that is disabled is then seen by whoever may
read its state, and a team takes a signer out of force by its policy.

`timber check` asks for the half where the policy names `codebuild`, before the
first build leaves records that nobody could check.

### 12. The workflow follows the policy

`written_from` makes the triggers from `publish`. With `github-actions` or none
its bytes are today's, so no repository has to write its file anew. With another
binding the dispatch alone is left, for the installations that GitHub applies.

## Risks / Trade-offs

- [A build is killed after it pushed a version and before it left its file] →
  The version's tag and files stand, and its record lacks. The next publish at
  that commit makes the same record. At a newer commit, `timber rebuild` records
  the version from its index, as for any publish whose record was not kept.
- [A computer hands over an old chain for a first deploy] → The pool holds no move
  yet, so nothing shows it. Each later deploy is held to the one before. The claim
  accepts this trust.
- [A person's move can't be deployed by a build where the policy pins a domain] →
  The apply says so by name, as in GitHub's job. Such an installation names a kind
  or a scheduler.
- [Five more crates of AWS's SDK] → They stand in `timber-command` alone, each
  with default features off, on the HTTP client that KMS's uses. Task 4.1 measures
  the build before and after, and its report names the seconds.
- [Nothing here ran in AWS] → The tests play AWS by its documented answers. A live
  test by hand, `check-codebuild`, starts one publish and one apply in a pool that
  the host names. It can run once the template stands.
- [The contract is a page, and two units build to it] → The specs hold each name
  and form that timber relies on, and one test holds the start's name to the value
  that the page's rule gives.

## Migration Plan

1. A policy with neither table reads as before, and its `timber.yml` keeps its
   bytes.
2. A repository adds the tables once the timber that reads its policy knows them:
   the one that its workflow installs, its hosts', and the image of its pool. An
   older one refuses the file, naming `[publish]`.
3. To go back, a repository names `github-actions` or removes the table, and runs
   `timber init actions --force`.
