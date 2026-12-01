# Design

## Context

See proposal.md for why. The four fixes touch three seams and the
release workflow. The state they start from:

- **The signer seam** has `sign` and `verify`. The core's `tell`
  (`crates/timber-core/src/verify.rs`) asks each bound signer profile in
  turn to verify an envelope and moves on at each refusal. The host key
  profile passes over a listing with no word that names an SSH key type
  (`host_key/listed.rs`). The KMS profile passes over a listing that is
  not `arn:` and `:kms:` (`kms/arn.rs`). A listing that is neither is
  read by no profile, and the signer it names is never told.
  Both signer profiles are bound on every host: the one it signs with
  first, the other verify-only.
- **The push after a landing** (`crates/timber-core/src/push.rs`, `push`)
  writes every build identity that a passing verdict names, packed from
  whatever archive the host's outputs directory holds. `push_left`
  already asks the build's `left` for the push before a landing.
- **The declarations** are read by the core: `Declared::read`
  (`crates/timber-core/src/declared.rs`) parses `.config/timber.toml` at
  the landed revision, and the gate, the promotion, publish, apply,
  verify, record, notes, status and after call it. The moon build profile
  parses the same file for `[build.outputs.<output>] task`
  (`crates/timber/src/profiles/build/moon/mod.rs`, `tasks`). The policy
  file profile reads only its own tables and each component's `name`.
- **The version line** is `timber <version>, revision <revision>, built
  by <build>` (`crates/timber/src/lib.rs`, `VERSION_LINE`), and CI's
  build and binaries jobs match it (`.github/workflows/ci.yml`, held by
  `check-release.sh`).

What sluice does after a landing decides B-1. An instrumented run of
`crates/timber/tests/push_after_landing.rs` on 2026-11-30 (sluice
0.93.2, moon 2.6.1) found that once sluice has landed, no checkout on
the landing host holds a moon run report of the landing's tasks:

- the host's own checkout ran nothing;
- the session's worktree held no run report, even where the unit changed
  the tasks' inputs;
- the candidate's places were gone, since sluice releases each place it
  made for a candidate once it reads the verdict
  (`a-candidates-place-is-released-at-its-verdict-and-a-sessions-place-never`).

sluice removes a place's run report only before a run, so the report is
still in the candidate's place up to its release. The release runs the
policy's `[tests] release` command in the place, with the environment of
the place's checks. Where the branch has no hold, sluice lands first and
then releases, in the same round. A release that fails is tried again on
later rounds (`a-release-ends-everything-started-in-its-place`,
`a-release-command-runs-under-its-checks-executor-and-may-run-again`,
`a-failed-release-holds-its-place-and-never-its-branch`).

## Goals / Non-Goals

**Goals:**

- Each of the four fixes is built with a test that fails before it and
  passes after it. Each crate layer compiles and passes its own tests
  once its tasks are done, in the order seams, fakes, core, conformance,
  profiles, binary.
- No source of the core, and no source of the moon build profile, names
  `.config/timber.toml` once C-1 is done.

**Non-Goals:**

- The build seam's read that `a-publish-with-verdicts-asks-the-build-seam-for-nothing`
  proposes. That read reads the policy at the landed revision. This
  change hands each output's task from the policy's answer, the newer
  decision `the-policy-seam-answers-the-repositorys-declarations`, so
  that read takes the task the same way when it is built.
- A change to sluice. The push depends on sluice's release command as
  its claims state it.
- The family's version lines. sluice's binary prints its version. The
  person's rulings of 2026-11-17 and 2026-11-30 bind timber's binary
  alone (`timbers-binary-names-its-revision-and-its-build`). Whether the
  other tools follow is for their own claims.

## Decisions

### D1. The signer seam's third operation, `reads`

`Signer::reads(&self, listing: &NamedSigner) -> bool` answers whether
the listing's verifier is of the profile's form. A listing of its form
that does not parse is still the profile's, so `verify` can answer it
unreadable naming the signer, as it does today. `reads` is a check of
text. It reads no file and reaches no service, so the verify-only and
unreaching profiles answer it as the signing one does.

- The host key profile reads a listing with a word that begins `ssh-`,
  `ecdsa-` or `sk-`. This is the test `listed::read` makes before it
  answers `None`, which it shares with `reads`.
- The KMS profile reads a listing that begins `arn:` and names `:kms:`.
  This is the test before `NotKeyArn::Other`, which it shares with
  `reads`.
- The fake signer reads every listing but those whose verifier a test
  names, and records the call (`SignerOp::Reads`).

`tell` asks `reads` of each signer it is given, over every bound
profile, before its verify loop. The first listing that no profile reads
ends it: unreadable, from `Source::new(Seam::Signer, BOUND)`, what
`the listing <verifier> of the signer <id>`, and the words `no signer
profile this host binds reads it`. Every path that tells an envelope
(verify, the gate, the promotion, render, status) goes through `tell`,
so one check covers them.

Alternatives:

- A refusal of its own from `verify` for a listing of another form.
  `verify` answers once for an envelope over every listing, so it has no
  place to say which listing was no profile's. And a fifth kind of
  answer breaks "Four answers, and no other".
- The policy file refuses a `[signers.<name>]` key other than `ssh` and
  `kms`. The policy profile would then name the signer profiles, which a
  host binds and the policy does not know.
- The core matches the listing's form itself. The core would then name
  SSH and KMS (`the-core-names-no-outside-system`).

### D2. The push after a landing asks `left` of its own working tree

`PushAsk` gains `at`, the working tree the push runs in, which the
command resolves as `ask_left` does today: absent naming the working
tree where there is none. `push` reads the landing first, as now, then
asks `seams.build.left(at)`. For each build identity that a passing
verdict names, once, in the verdicts' order:

- where `left` names it with a pass, it is written by `cache::write`,
  packed as an output named for the verdict's check with the files that
  `left` names;
- otherwise it is answered absent, from `Source::new(Seam::Build,
  BOUND)`, naming the build identity and the checkout, and nothing is
  packed for it.

`left` answering unreadable ends the push with that answer. The
landing's verdicts keep their place as the list of what may be pushed,
and `left` narrows it to what this checkout's run made
(`a-host-pushes-only-the-cache-entries-of-its-own-tasks`).

**The reading that keeps "A landing on one host replays on another".**
The push after a landing runs in the checkout that ran the landing's
checks. On a sluice host, that is the candidate's place. The repository's
`.config/sluice.toml` names the push as the branch's `[tests] release`
command, which sluice runs in the place after the landing. The command
names the landed revision, since the place holds the candidate's revision
and the local branch may not have moved:

```sh
git fetch -q origin main && timber push origin/main
```

The scenario's words hold: sluice lands on one host, the push runs
there, and a second host replays every task. The claim holds too: the
push writes only what the place's own run left that the landing passed.
`timber-reads-sluice-and-moon-and-neither-knows-timber` holds, since the
command is the repository's own policy and sluice runs it as it runs a
check.

The tools test changes to match:

- `Gate` gains a way to name a release command in the scratch
  repository's `.config/sluice.toml`.
- The test names the built binary's push as that command, under host A's
  configuration directory and home, writing its JSON to a file in the
  scratch directory.
- After the landing, it steps sluice until that file holds the push's
  answer, or a deadline passes. sluice may try the release again on a
  later round.
- The test asserts the push's answer in place of the answer of the push
  in host A's own checkout. It also asserts that `timber push` in host
  A's own checkout writes nothing and answers each build identity absent.
  That assertion fails before the fix.

Alternatives:

- The push in the host's own checkout, as the scenario's test runs it
  today. Its `left` names nothing, so it writes nothing.
- The push in the session's worktree. sluice ran no task there in the
  instrumented run, so its `left` names nothing either.
- `timber push --left` as the release command. It meets the claim, but
  it is the push before a landing. It writes every passing build of a
  candidate that may never land, and it leaves the push after a landing
  with no host that can run it.
- `left` read across every checkout of the repository on the host. That
  pushes what another checkout's run left, which the claim rules out.

### D3. The declarations cross the policy seam

The seams define:

- `VersionRule`, the core's `Rule` moved, with its defaults: the prefix
  `v`, the initial version `0.1.0`, the prerelease `pre`, and both bump
  settings true.
- `BuildTask`, a text type: a task's target, such as `web:build`.
- `OutputTask { output: OutputName, task: Option<BuildTask> }`.
- `Declarations { rule, components, tasks: BTreeMap<OutputName,
  BuildTask>, projections: BTreeMap<ComponentName, BTreeMap<OutputName,
  Ecosystem>> }`, with `Declarations::one_component()`: the component
  `repository` over `**` under the default rule, with no output.

Each round-trips through JSON (57).

`Policy::declarations(&self, revision) -> Answer<Declarations>`.
`Build::ensure(&self, revision, outputs: &[OutputTask])` and
`Build::report(&self, revision, output: &OutputTask)`.

The core replaces `Declared::read(history, landed)` with
`declared(seams, landed)`. It asks `seams.policy.declarations` at the
landed revision, so the landing is asked first (`Landed` proves it).
Each caller that ensures or reports an output hands the output with
`declarations.tasks.get(output)`. The core's words that named the file
name the policy at the revision. For example, `component <name> in
.config/timber.toml at <rev>` becomes `component <name> in the policy at
<rev>`.

The parsing moves whole from `declared.rs` into the policy file profile,
as a module of its own (`profiles/policy/file/declarations.rs`), with its
checks:

- reserved spaces and names;
- two components with one name, once lowercased, or one prefix;
- an output packed as `notes`;
- a projection of an output that its component does not declare.

It also reads `[build.outputs.<output>] task`. The names those checks
compare against come from the seams, not the core, so the profile
imports nothing of the core. The core's `declared.rs` tests move with it,
to the profile's unit tests.

The fake policy answers what a test sets, for every revision or for one,
and otherwise `Declarations::one_component()`. The conformance worlds and
the core's test world, which committed declarations as a policy file,
set the same value on the fake policy. A fixture that still commits a
policy file does so only where a test reads git history, not as the
declarations' source.

The moon profile drops `POLICY_FILE`, `PolicyFile` and `tasks`, and runs
or reports the task it is handed. An output handed no task is unmade in
ensure and absent in report, as today.

The conformance policy group gains three scenarios: the declarations a
policy answers, no component declared, and declarations that cannot be
reached. Its rig gains one way to make a revision that declares a given
`Declarations`: the file rig writes the file, and the fake rig sets the
fake. The build group hands each output with its task.

Two source scans hold the rule
`the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy`.
One is a core test that reads every file under `crates/timber-core/src`.
The other is a moon unit test that reads every file under
`crates/timber/src/profiles/build/moon`. Each fails where the text
`.config/timber.toml` appears.

Alternatives:

- The declarations stay outside the policy (option 2 of the decision),
  which the person did not take.
- The build profile asks the policy seam itself. A profile then reaches
  another seam, which `each-seam-is-reached-through-one-interface`
  rules out.

### D4. The version line names the revision and the build

`VERSION_LINE` becomes `revision <TIMBER_REVISION>, built by
<TIMBER_BUILD>`, so clap prints `timber revision <revision>, built by
<build>`. The rest of the old line is kept, so a reader that matches
`revision <rev>` still matches. CI's build job matches `"timber revision
$(git rev-parse HEAD), built by "*)`, and its binaries job matches
`"timber revision $COMMIT, built by "*)`. Both keep their package-version
checks, since the package's name carries the version
(`timbers-own-github-release-tags-a-release-commit`). `check-release.sh`
names the new patterns and lacks the old ones. The end-to-end test
`the_binary_says_its_version_its_revision_and_its_build` becomes
`the_binary_names_its_revision_and_its_build`.

Alternative: a line with no fixed prefix, such as `timber <revision>
(<build>)`. It changes more than the ruling asks, and it breaks every
reader that matches `revision `.

## Risks / Trade-offs

- [A branch with a hold releases a candidate's place at its verdict,
  before the landing] → The release command's push then reads the
  previous landing, and writes only what both name, often nothing. A
  repository with a hold can name `timber push --left` as its release
  command instead, which asks no landing.
- [Several landings in one round] → `origin/main` names the last one, so
  an earlier candidate's place writes only what that landing's verdicts
  also pass. The claim allows this miss. It never allows a write of
  another checkout's run.
- [The release runs in sluice's executor, with the checks' environment]
  → The command names the binary and the host's configuration directory
  itself. The tools test does the same.
- [C-1 changes the signature of `ensure` and `report`, and adds an
  operation to two traits] → The tasks run layer by layer, so each
  crate's check passes before the next crate starts. The workspace does
  not compile whole until the binary's layer is done.
- [The fake policy's default declarations differ from what a test's
  world committed as a file] → Each world sets the same declarations on
  the fake that its file declared. A test whose answer changes says so.

## Migration Plan

- No data migrates. A repository's `.config/timber.toml` reads as before.
- A repository whose landing host ran `timber push` after a landing in
  its own checkout names the push as its sluice `[tests] release`
  command. The site's pages say so.
- Every signer, policy and build profile is in this repository, so the
  trait changes need no outside migration.
- Rollback is a revert of the change's commits.
