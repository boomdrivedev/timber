# Verification

Head read: `a31b722165`, against `bolt/timber-next` at `48b2fc6b23`.

**Outcome: the work holds, judged by reading the code, the tests and the page.
No test was run here.** By the person's word, which boomdrive-ops passed on, the
tests of this bolt run on the Mac Studio.

## Checks

| Check | Outcome |
|---|---|
| `sluice exec bolt/timber-next` | Not run. It was started once and ended by its own process ID on that direction, while it waited for room: `stopped: nothing ran`. |
| `sluice exec main -- moon run command:lint root:format root:specs` | Passed. `command:lint` is Clippy and the type check of the changed crate, its tests among them. |
| `openspec instructions apply --change a-large-file-goes-to-a-registry-in-parts --json` | 5 of 5 tasks done, `all_done` |
| `openspec validate a-large-file-goes-to-a-registry-in-parts --strict` | Valid |

**Owed, on the Mac Studio, on the bolt's newest head:** the whole tests, among
them each test run and the site build that `tasks.md` names as a check, and the
rest of the gate that `sluice exec bolt/timber-next` would have run.

## Requirements read

**A file goes in parts only where the registry names a part it exceeds: met.**
`parts::by` answers one request, or parts from 1 MiB up.

| Scenario | Test |
|---|---|
| No largest part named | `a_file_goes_in_one_request_where_the_registry_names_no_part_that_it_exceeds` |
| A blob over the largest part | `a_file_over_the_largest_part_named_goes_in_parts_and_is_closed_by_its_digest`, with the spec's three ranges |
| A mount declined | The test of a declined mount in `mod.rs`, at 1 MiB |
| A length that cannot be read | The first test's table |

**A blob over a largest part of less than 1 MiB is refused: met.** A put and a
declined mount both go through `upload_to`, which returns the refusal before a
`PATCH` or a `PUT`. The error's source names the registry, and its words name the
largest part, the digest and the size. The three scenarios are in
`a_file_over_a_largest_part_under_1_mib_is_refused_and_none_of_it_is_sent`.

`a_parts_next_address_that_another_host_names_is_refused`, in `login.rs`, names a
largest part of 1 MiB and puts a file 1 byte over it. So one part is sent and the
address that the other host names is refused, as the test expects. No other test
that expects parts names a largest part under 1 MiB.

The page on stores says the same as the code, and the work keeps
`timber-sends-a-file-over-64-mib-to-a-registry-in-parts@6059436e780c`, with the
one departure that `design.md` names, for a least part over 64 MiB.
