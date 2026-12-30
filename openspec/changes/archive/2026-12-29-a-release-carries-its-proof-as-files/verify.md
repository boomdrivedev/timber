# Verify

The work meets the change by reading. Its tests were not run in this stage: they
run on the Mac Studio on the bolt's newest head, and are owed.

Read at `cbb09177e6`, against `bolt/timber-next`.

## The checks

- `sluice exec bolt/timber-next` was started once and ended by this stage before it
  finished, exit 143, on the person's direction, passed on by boomdrive-ops, that no
  tests run on this computer. It gives no result for the branch.
- `sluice exec main -- moon run core:lint command:lint root:format root:changes`:
  exit 0. A crate's lint is its type check too.
- After the archive, `sluice exec main -- moon run root:specs root:format cli:lint`: exit 0,
  so each spec that the archive wrote is valid under `--strict`.
- Before it was ended, the first run had passed `verify:lint`, `seams:lint`,
  `fakes:lint`, `conformance:lint`, `nix:typecheck`, `root:format`,
  `root:lint-biome` and `root:commits`.

**Owed:** the unit, seam and binary tests of `timber-seams`, `timber-core`,
`timber-fakes`, `timber-conformance`, `timber-verify`, `timber-command` and `timber`, among them
each test that `tasks.md` names, and `site:build`. The tasks that name them are ticked by the apply
stage; this stage confirms that the named tests exist, not that they pass.

**By hand:** `moon run command:github-release`, which proves the asset against
github.com, as the tasks' follow-up says.

## OpenSpec

- `openspec instructions apply --json`: 18 of 18 tasks done, `all_done`.
- `openspec validate a-release-carries-its-proof-as-files --strict`: valid.

## The requirements, by reading the code and its tests

| spec | what meets it |
|---|---|
| `github-release-target` | `github_release/mod.rs` reads `proof`, refuses `timber-proof.json` in `files`, makes the proof before it asks GitHub anything, uploads it last, leaves an immutable release and says so, and writes the proof alone on a published Action's release. `gh.rs` reads `isDraft` and `isImmutable`. Tests: the module `proofs` and those beside it |
| `installation-apply` | `timber-core/src/apply.rs` hands every move over by `with_moves`, and a version that runs to a target that keeps moves, with no apply and no tool told; what stops it stands in the report's place. Tests: `apply_moves_…` |
| `proof-verification` | `timber-verify/src/proof.rs` compares the reader's files by name and bytes, and makes the policy of one signer, which vouches for no landing. Tests: `given_file_…`, `one_signer_…`, and the published cases |
| `command-line` | `commands/verify.rs` and `verify/proof.rs` take `--file` and `--signer`, refuse `--signer` beside `--policy-file`, and exit 2 with neither. Tests: `proof_file_…`, `proof_signer_…` |
| `seam-contracts`, `seam-fakes` | `Target` has `keeps_moves`, no by default, and `keep_moves`; the fake keeps moves where a test says so |
| `adapter-definitions` | the adapter answers both by the code, writes no file or note for `keep_moves`, and holds the code's line for the report of that version alone |

The guide's "Checking a download" holds the command, both answers, where the signer is
learnt, what cannot be shown and what `proof = true` makes public. The work agrees with the accepted
`a-github-release-is-made-only-for-its-versions-tag@21898b99ef52`,
`a-github-release-target-runs-gh-with-a-token-read-at-use@6911c2c07610` and
`what-a-proofs-reader-says-for-itself@862979a190e2`.

No requirement or scenario was found unmet.
