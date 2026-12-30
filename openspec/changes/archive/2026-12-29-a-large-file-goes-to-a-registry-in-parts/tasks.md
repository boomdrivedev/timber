# Tasks

Every test speaks to the stub registry in its own process, and none to a registry
outside. The tests run on the Mac Studio at the branch's head and not on this
computer: write each test that a task names, tick the task as written, and say
at the end that its run is owed there. Before the end, format, and run once
`sluice exec main -- moon run command:lint`, which is the type check too.

## 1. A part under 1 MiB is refused

- [x] 1.1 `crates/timber-command/src/profiles/store/registry/mod.rs`, the tests of parts: `FILE` becomes 10 units of 256 KiB whose bytes differ from unit to unit, `in_parts` and each largest and least length are in those units, and each check of the file's bytes prints none of them. The tests keep their names, and the unreadable lengths stay as they are. Check: `sluice exec main -- moon run command:test-files -- --lib profiles::store::registry::tests::a_file_over_the_largest_part_named_goes_in_parts_and_is_closed_by_its_digest`
- [x] 1.2 `parts.rs`: the least largest part, 1 MiB, and the three answers of `length`, one request, parts, or a largest part that is too small. The table of its test gains a largest part of 1 byte, of 1 MiB less 1 byte and of 1 MiB, each with a file that it holds and one that exceeds it. In `mod.rs`, `upload_to` refuses the third answer before it sends a byte, in words that name the largest part, the digest and the size, and its comment says so. Check: `sluice exec main -- moon run command:test-files -- --lib profiles::store::registry::parts::tests`
- [x] 1.3 `mod.rs`, a new test `a_file_over_a_largest_part_under_1_mib_is_refused_and_none_of_it_is_sent`: for a put and for a declined mount, at a largest part of 1048575 bytes, the refusal's message names the registry, 1048575, the digest and the size, the stub was sent no `PATCH` and no `PUT`, and it holds no such blob; and a file of 10 bytes at a largest part of 10 goes in one request. Check: `sluice exec main -- moon run command:test-files -- --lib profiles::store::registry::tests::a_file_over_a_largest_part_under_1_mib_is_refused_and_none_of_it_is_sent`
- [x] 1.4 `site/src/content/docs/guides/integrations/stores.mdx`, the paragraph on `OCI-Chunk-Max-Length`: a largest part under 1 MiB, and that timber refuses a file that exceeds it, naming the registry, that length and the file. Check: `sluice exec main -- moon run site:build`
- [x] 1.5 `crates/timber-command/src/profiles/store/registry/login.rs`, the test `a_parts_next_address_that_another_host_names_is_refused`: its registry names a largest part of 1 MiB, and the file that it puts is 1 byte over that. It expects one part at the other host, the file's first 1 MiB with no login, and the refusal that names that host's address, and a failure prints none of the bytes. Check: `sluice exec main -- moon run command:test-files -- --lib profiles::store::registry::login::tests::a_parts_next_address_that_another_host_names_is_refused`
