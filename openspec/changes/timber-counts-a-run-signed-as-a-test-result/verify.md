# Verification

The repository's checks and OpenSpec's pass, and the work meets each
requirement of the delta. One point outside the delta falls short: the feature
`raw_value` changes how the rest of the command reads JSON. So the change is not
archived. The checks and both readings are of `69e99d79d`, against
`bolt/what-timber-writes-and-signs-has-its-lasting-form` at `5ed68543a`.

## What falls short

### 1. `raw_value` changes what other code reads

`timber-command` alone turns the feature on, and Cargo joins it into every
crate of the command's build. With it, `serde_json` reads an object whose first
member is named `$serde_json::private::RawValue` into a `Value` as the JSON that
the member's text holds, and not as that object (`value/de.rs:131` at 1.0.154).

The check of a drive's export reads each event's `args` as a `Value` and hashes
it (`timber_verify::export::leaf`). The page's module is built from that crate
without the feature. The leaf of one event, measured in both builds:

| `args` | `timber-verify` alone, as for the page | built with the command |
|---|---|---|
| `{"n":1}` | `e2fb6558...` | `e2fb6558...` |
| `{"$serde_json::private::RawValue":"{\"n\":1}"}` | `4b1691d2...` | `e2fb6558...` |

So the command takes an export whose `args` were rewritten to the second form as
the event that was signed, and the page refuses it. The rewritten form reads to
the arguments that were signed and to no others, so it forges no content. Yet
the two run one check (`the-check-of-a-drives-export-is-one-crate-that-the-binary-and-the-page-run@cc369e9fa298`)
and now differ on such a file. `Claim::from_envelope` reads a signed body as a
`Value` too.

The name `$serde_json::private::Number` parts the two builds in the same way
already, by `arbitrary_precision`, which `keeper-secrets-manager-core` turns on.
That is not of this change.

What must hold: the build of the command reads every other JSON as it did, so
the readers of a Test Result do without `raw_value`. The design's part 4 and the
proposal's Impact, which name the feature, change with it.

### 2. Two small points of words

- Bytes after a Test Result are refused in sluice's own form's words, and with
  the wrong fault: "the envelope holds no run's statement: missing field
  `results`". The fault is the bytes that follow. The record is refused and named.
- The design's part 4 says "a file's name, digest, digest and check". The second
  "digest" stands where "order" was.

## The second reading, of what changed since `7f7995013`

Measured with tests that are not kept, one of them over the reader of
`5d3f009d2` beside the one of now.

- **sluice's own form.** 66 payloads: `predicateType` twice, in each pair of
  types and at both ends, missing, of another shape, spelled with an escape,
  first and last; bytes after the statement; a byte order mark; cut short; not
  UTF-8. 56 gave the same answer, words and place. The other 10 are statements
  of the Test Result's type or of another, whose refusal is this change's own.
- **A failure or a replay read as a pass.** None found. A member spelled with an
  escape is the same member, so once it counts and twice it is refused. Two
  entries named `combination`, one spelled with an escape, are two. A `name`
  that is null, a number, a list or an object is of another entry, and is passed
  over. `passedTests` and `failedTests` that are null are refused. A value
  a million lists deep, or five million characters long, is passed over. A member
  of another name, `failed_tests` or `Replayed`, is passed over, as in-toto asks
  of a field that a reader does not know.
- **A refusal's lines.** sluice's own form prints a `_type`, an outcome, a
  check's name and a type with their line breaks and control characters, before
  this change and now: two lines, and an escape character that reaches the
  terminal. A Test Result's names print the same way, and a mark written over
  three lines prints as three. A mark's text keeps its escapes and prints on one
  line. Neither form cuts a long value. So a record can write a line of its own
  in either form, and the Test Result gives it nothing new.
- **The four new tasks and the two new requirements** say what the code does.

## The checks

`sluice exec bolt/what-timber-writes-and-signs-has-its-lasting-form`, run once
with no command: exit 0, "passed: 46 tasks (43 replayed)". `command:test` was
among the replays, on the key of this tree, with 1,285 unit tests passed, each
test that a task names among them. It left out the three `cli:dist-*` archives
and `site:release`, which run only in the forge.

## OpenSpec

- `openspec instructions apply --json`: 17 of 17 tasks done.
- `openspec validate --strict`: "Change
  'timber-counts-a-run-signed-as-a-test-result' is valid".

## The requirements

The tests are under `profiles::landing::sluice::`. Each was read against its
requirement, with the code that it runs.

| requirement | held by |
|---|---|
| A run signed as a Test Result is read | `one_run_reads_the_same_in_the_two_forms`, `a_test_result_in_a_pools_bundle_reads_and_is_kept_whole` |
| A record of another type is unreadable | `a_malformed_record_is_unreadable_naming_its_ref_and_path` |
| A Test Result names one combination and one executor | `a_test_result_names_one_combination_and_one_executor`, `a_replay_rests_on_a_pass_in_either_form` for another combination |
| A Test Result gives each member once | `a_member_that_stands_twice_in_a_test_result_is_refused` |
| Each member of a Test Result has its own shape | `a_member_of_another_shape_in_a_test_result_is_refused`, `what_a_test_result_holds_beside_is_passed_over_in_any_shape` |
| Each check of a Test Result is a subject on one system | `each_check_is_one_subject_on_one_system` |
| Each check of a Test Result passed, failed or was replayed | `each_check_passed_failed_or_was_replayed` |
| A Test Result's result agrees with its lists | `the_result_agrees_with_the_lists` |
| A Test Result's files are held to the same rules | `a_test_results_files_are_held_to_the_same_rules` |
| The form of a run changes no verdict and no publish | `a_replay_rests_on_a_pass_in_either_form`, both tests of `published.rs` |

The fixture is design 2's JSON, compared value by value. The site's page on
landings names both forms.

## The points that the verification at `67d83a572` found

1. **sluice's own form with a member twice** is refused again. `own.rs` reads
   the whole payload in one typed read, into structs with the names, fields and
   order of those at `84d49ec5f`. `a_member_that_stands_twice_is_refused` holds
   the four cases that had counted as a pass.
2. **A Test Result with the same faults** is refused. No part of it is read
   into a `Value`, each object is read from an object alone, and a null is no
   member left out.
3. **The refusals of sluice's own form** have their words and places again, and
   the odd records that read before read. `a_fault_is_told_with_its_place` and
   `what_read_before_a_test_result_was_read_still_reads` hold them. The reader
   of before was compared by reading its code and not run again.
4. **A file named twice or out of order** in a Test Result is named, with its
   check.

The design now says what follows where the executor's `system` differs from the
subjects': timber reads the subjects' alone, and the refusal is sluice's.

## Beside the work

The standing scenario "Subjects that say other than the results" gives one
sentence for each such refusal: that the subjects are not the run's results and
their files. It speaks of the files that a result names, which is sluice's own
form, where that sentence stands. For a Test Result, whose files are subjects
alone, the delta's own scenarios give other words, and the code says those. The
scenario does not say that it is of the one form.
