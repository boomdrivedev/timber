# Verification

Head read: `fbddf32054`, against `bolt/timber-next`.

**Outcome: the work falls short of one requirement. The change is not
archived.** No test result stands behind this report.

## Checks

| Check | Outcome |
|---|---|
| `sluice exec bolt/timber-next` | Started once and ended by this stage before any check finished: `stopped: the run was ended; nothing recorded`. boomdrive-ops directed that no tests run on this computer. It had reached `cli:lint`, with no failure shown. |
| `openspec instructions apply --change a-policy-says-what-starts-a-publish --json` | 17 of 17 tasks done |
| `openspec validate a-policy-says-what-starts-a-publish --strict` | valid, exit 0 |

**Owed, on the Mac Studio, on the bolt's newest head:** the whole tests, among
them each check that `tasks.md` names, and the format, lint and type checks of
the projects that the change touches. None of them has a result here.

The rest of this report comes from reading the code, the tests and the
documents.

## Found

### 1. A publish of a named revision passes the refusal of `codebuild` where the branch's local head has not landed

Requirement: "timber starts no build in AWS, and does not take its place", in
`release-binding`. Where the policy at the branch's landed head names
`codebuild`, `timber publish` SHALL be refused, "with a revision or none".

- `at_head` in `crates/timber-command/src/commands/in_aws.rs` reads the local
  branch's head and gives none where that head has not landed, or where the
  checkout holds no such local branch. `publish` there then answers `Ok`.
- The comment there leaves such a case "to the act itself, whose answer it is".
  With no revision that holds: `release::run` refuses an unlanded head. With a
  revision it does not: `publishing` in `crates/timber-core/src/publish.rs`
  checks that the named revision landed, and never the branch's head.
- So on a `main` with one commit that is not pushed, where the landed policy
  names `codebuild`, `timber publish <landed revision>` goes on to sign and
  publish on the computer. The same holds in a checkout with no local `main`.
- No test covers it. `codebuild_named_for_a_publish_refuses_it_before_anything_is_asked`
  has a landed head, and `codebuild_that_cannot_be_read_is_left_to_the_core`
  has a policy that can't be read.

To settle it: judge the binding also where the local head is unlanded or
missing, such as at the named revision once it is landed, and add a test of
`timber publish <landed revision>` over an unlanded head and over no local
branch.

The same read has a second effect to look at with it. With no revision, the
commit to publish comes from the landing, which is the remote's where one is
bound, and the binding comes from the local head. A checkout whose local `main`
is behind publishes the newest commit under the older `[publish]`, so a
`codebuild` that the newest commit lands is not seen.

### 2. A broken sentence in a comment

`crates/timber-fakes/src/policy.rs`, the module's comment, now reads "The What
starts a publish, with a build's project and region, is what a test sets". The
"The" belonged to the sentence on the tools told of each deploy.

## Requirements read

| Spec | Reading |
|---|---|
| `policy-file` | Met by the code. Each scenario has a test or a snapshot. |
| `seam-contracts`, `seam-fakes`, `conformance-suite` | Met by the code. The policy's group declares the scenario for both rigs. |
| `command-line` | Met by the code |
| `actions-workflow` | Met by the code. The snapshot of a publish elsewhere holds the dispatch alone. |
| `policy-check` | Met by the code |
| `release-binding` | Met by the code but for finding 1 |
