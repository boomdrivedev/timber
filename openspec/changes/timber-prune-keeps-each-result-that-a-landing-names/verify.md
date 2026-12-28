# Verify

Outcome at d6c34c8e0: the change goes back to apply, with the one finding
below. It is not archived.

## Checks

- `sluice exec bolt/timber-reaches-the-clouds-registry`: no outcome. It was
  stopped before its end and recorded nothing. Until then `root:format`,
  `root:commits`, `root:lint-biome` and `nix:typecheck` ended with no failure,
  and the lint of `core`, `command`, `conformance`, `fakes` and `seams` was
  answered from an earlier pass. The lint of `verify` and `cli` did not end.
- No test ran for this report. The whole of the gate's checks is owed on the
  bolt's newest head, and with it, by hand, the binary tier's
  `landing_sluice::`, `landing_branch::`, `the_landing_group_over` and
  `signed_results::`, which no gate runs.
- The live runs against GitHub's registry and ECR wait for a person's
  credential.
- `openspec instructions apply --json`: 27 of 27 tasks done.
- `openspec validate --strict`: the change is valid.

The specs were held against the code, the tests and the site's pages by
reading.

## Finding

**A line whose name and hash are both whole is not plainly broken.**
`sluice-landing`, "Each line of a landing is read on its own", takes a name
and a `sha256:` hash as plainly broken where one of the two is not whole, and
any other line as in a form that is not known. `is_plainly_broken` in
`crates/timber-command/src/profiles/landing/sluice/commit.rs` splits the line
at any white space and answers broken for every second word that starts with
`sha256:`, whole or not. `result_of` splits at one space. So
`cli:build@linux-x64  sha256:<64 hex digits>`, with two spaces, names no
result and is answered as plainly broken, and the prune removes the result
that it gives once its time has passed. By the spec, and by design decision
11, "Unsure is taken as unknown", such a line keeps each signed result. git
gives the value with both spaces, as a scratch repository showed.

To settle it: answer broken for two parts only where the name or the hash is
not whole, and add the line with two spaces to the unknown forms of
`a_broken_line_is_told_from_one_in_a_form_that_is_not_known`.

## What holds, by reading

| spec | read in |
|---|---|
| `cache-keeping` | `named.rs`, `prune.rs`, `results.rs`, and `tests/core/{named,prune}.rs` |
| `seam-contracts` | `timber-seams`: `landing.rs`, `store.rs`, `error.rs` |
| `sluice-landing`, but for the finding | `landing/sluice/{mod,commit}.rs`, `landing/whole.rs`, and `landing_sluice.rs` |
| `branch-landing` | `landing/branch/mod.rs`, and `landing_branch.rs` |
| `registry-store`, `layout-store` | `store/registry/mod.rs`, `store/layout/mod.rs`, with their tests |
| `seam-fakes`, `conformance-suite` | `timber-fakes`, `timber-conformance` |
| `host-bindings` | `bindings/mod.rs`, and `bindings/tests.rs` |
| `command-line` | `commands/prune.rs`, and `signed_results.rs` |

Each scenario but those that turn on the finding has code that meets it, and
the tests that `tasks.md` names are there. The site's pages `stores`,
`landings` and `self-hosting` say the same as the specs.
