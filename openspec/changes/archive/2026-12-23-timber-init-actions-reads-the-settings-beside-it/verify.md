# Verification

The repository's checks pass, OpenSpec's hold, and each requirement of the
change's specs is met by the work. Verified at `f7b73a886` against
`bolt/a-repository-is-set-up-with-timber-in-one-merge`, at `3e0dee42a`.

## The checks

`sluice exec bolt/a-repository-is-set-up-with-timber-in-one-merge`: exit 0,
"passed: 28 tasks", "recorded 28 results under their keys for f7b73a8". It
left out the three `cli:dist-*` archives and `site:release`, which run only
in the forge.

The command was first started in the change's own folder, where sluice
exited 3, "does not appear to be a git repository", and ran no check. The
outcome above is of the one run at the place's root.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 11 of 11 tasks.
- `openspec validate --strict`: "Change
  'timber-init-actions-reads-the-settings-beside-it' is valid".

## Requirements read against the work

Read in the code and in the tests that name them. The tests named here
passed in the checks, but for those of the last section.

| spec | what was read | |
|---|---|---|
| `seam-contracts` | `Policy::workflow` takes no revision, and `WorkflowPolicy` holds patterns, installations and the action's commit alone, empty by default; no `workflow_action` is left in `crates` | met |
| `seam-fakes` | `FakePolicy::in_checkout` and the three `the_workflows_policy_*` tests: nothing set at a revision is answered, the call names no revision, a fault is the answer | met |
| `conformance-suite` | the scenario "the workflow's policy", citing 136, passes over the fake; the policy file's rig writes the file and commits nothing | met |
| `policy-file` | `PolicyFile::checkout` reads the file and each root with `std::fs`, and no git; channels, installations, declarations and `[workflow]` are each judged by the parser a revision's file gets, the words naming the checkout | met |
| `landed-policy` | every other operation still reads through `PolicyFile::at`; `workflow` alone calls `checkout` | met |
| `actions-workflow` | `timber-core/src/actions.rs` and its snapshots: the header's first line, `v1` or the commit, the branches, the same bytes at two heads; the landing is asked nothing | met |
| `command-line` | `commands/init.rs` and the `init_actions_*` tests: `--branch trunk`, a head not landed, a policy edited and not landed with `timber policy` beside it, a file left or forced, and nothing written on a missing answer | met |

A run in a folder beneath the checkout's root does not read a policy that
declares nothing: `History` opens a repository at its root alone, so the
command is unreadable there before the policy is asked.

The site's guide says to land both files in one merge, and shows the
header and the answer as the command prints them.

## Not run here

The binary tier, `check-tools`, is run by hand and is no part of the checks
above. In it are `end_to_end/init_actions.rs`, with the repository of no
commit and the malformed file beside a landed one, and
`end_to_end/policy_file.rs`, with the policy's group over the policy file.
Both were read, and rest on the apply stage's own runs, as tasks 1.5 and
2.4 are ticked. The live proof, `live/actions_workflow.rs`, pushes to
GitHub with a person's token and was only read.
