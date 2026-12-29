# Verification

Head read: `655768f329`, against `bolt/timber-next` at `48b2fc6b23`.

**Outcome: the work falls short. One test that the change did not touch fails
by reading, and the change is not archived.** No test was run here.

## What fails

`a_parts_next_address_that_another_host_names_is_refused`, in
`crates/timber-command/src/profiles/store/registry/login.rs` (its registry
names `oci-chunk-max-length: 2` at line 532), puts the 4 bytes `site`.
`parts::length` now answers `TooSmall(2)` for them, so `upload_to` refuses the
put before it sends a part. The test expects one part, `si`, at the other host,
and a refusal that names that host's address. Neither can happen.

The test holds the rule that the next address of a part comes from the
registry's own host, so it needs a file over a largest part of 1 MiB or more,
as the tests of parts in `mod.rs` have. Its rule has to stay tested. The
grep of `crates/` for the header and for the stub's `largest_part` finds no
other test with a largest part under 1 MiB that expects parts.

## Checks

| Check | Outcome |
|---|---|
| `sluice exec bolt/timber-next` | Not finished. It was started once and ended by its own process ID, by boomdrive-ops' direction that the gate does not run on this computer. Before that, `command:lint`, the type check of the changed crate, was answered from the cache as passed, and `root:format`, `root:commits` and `root:lint-biome` ended with no failure. `cli:lint` was under way. |
| `openspec instructions apply --change a-large-file-goes-to-a-registry-in-parts --json` | 4 of 4 tasks done |
| `openspec validate a-large-file-goes-to-a-registry-in-parts --strict` | valid |

**Owed, on the Mac Studio, on the bolt's newest head:** the whole tests, among
them each test run and the site build that `tasks.md` names as a check, and the
gate's lint and type checks that did not end here.

## Requirements read

What follows comes from reading the code and the tests.

| Requirement | Reading |
|---|---|
| A file goes in parts only where the registry names a part it exceeds | Met. `parts::by` answers one request, parts from 1 MiB up, or a refusal. The four scenarios have tests in `mod.rs`, with the ranges of the spec. |
| A blob over a largest part of less than 1 MiB is refused | Met. A put and a declined mount both go through `upload_to`, which returns before a `PATCH` or a `PUT`. The source names the registry, and the words name the largest part, the digest and the size. The new test holds the three scenarios. |

The page on stores says the same as the code.
