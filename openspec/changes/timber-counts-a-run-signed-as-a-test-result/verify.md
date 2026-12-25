# Verification

The repository's checks and OpenSpec's pass, but the work falls short in four
points, so the change is not archived. Verified at `67d83a572` against
`bolt/what-timber-writes-and-signs-has-its-lasting-form`, at `5ed68543a`.

## The checks

`sluice exec bolt/what-timber-writes-and-signs-has-its-lasting-form`, run once
with no command: exit 0, "passed: 46 tasks (43 replayed)". It left out the three `cli:dist-*` archives and
`site:release`, which run only in the forge.

## OpenSpec

- `openspec instructions apply --json`: 13 of 13 tasks done.
- `openspec validate --strict`: "Change
  'timber-counts-a-run-signed-as-a-test-result' is valid".

## What falls short

Points 1 to 3 were measured. A test that is not kept ran the reader of
`5d3f009d2` and the one of `67d83a572` over the same signed bytes. Each run
below has one check, `a:t` on `x`.

### 1. A record in sluice's own form that was unreadable now counts as a pass

`Statement.predicate` is a `serde_json::Value` (`records.rs`), and a `Value`
keeps the last of two members of one name. The typed reader before refused
them.

| in the predicate | before | now |
|---|---|---|
| `"outcome":"pass","replayed":true,"replayed":false` | unreadable, duplicate field `replayed` | a pass |
| `"outcome":"fail","outcome":"pass"` | unreadable, duplicate field `outcome` | a pass |
| `results` twice, the first with a failure | unreadable, duplicate field `results` | a pass |
| `combination` twice, `d1` then `c0` | unreadable, duplicate field `combination` | a pass of `c0` |

### 2. A Test Result gives a pass from the same faults

Each of these reads as a pass of `a:t`, which `passedTests` names:

- `annotations` of `{"replayed":true,"replayed":false}`, or of
  `{"replayed":true,"replayed":null}`
- `"failedTests":["a:t@x"],"failedTests":[]`, and `result`, `passedTests`,
  `configuration` or `gitCommit` written twice
- `annotations` that is a list, `[{"replayed":true}]`, or a text, `"replayed"`
- `"replayed":null`, which sluice's own form refuses as no boolean

The comment of `annotated` says that a mark of another shape is refused,
"since a replay could then be taken for a pass". These cases pass by it.

### 3. Refusals of sluice's own form changed

Only the unknown type's was to change. These did too:

- Each fault inside the predicate lost its place: "missing field `outcome` at
  line 1 column 219" is now "missing field `outcome`". The same holds for a
  value of another type, an unknown outcome and missing `claims`.
- A fault in a subject's `name` or `digest` gives another column, and a subject
  of another shape is told as "expected struct Stated", before "expected struct
  Subject".
- A record with another `_type` and a bad predicate is now told by its `_type`.
- Three odd records that read before are now unreadable: a field that timber
  passes over that holds a lone surrogate or lists 200 deep, and a subject with
  `annotations` twice. So is a subject written as a list.

### 4. A file named twice, or out of order, is not named

The delta's requirement "A Test Result's files are held to the same rules" has
the refusal name "the record and the file or the check". For a file named twice
after one check, and for two files out of the byte order of their names, the
words are "the statement's subjects are not its results and their files", which
name neither. The test `a_test_results_files_are_held_to_the_same_rules` holds
those words. For the file named twice, the standing requirement "Only a check
that ran and passed names files" asks for the name too.

## What holds

- **Names in the lists** are compared byte for byte. A name in another case, or
  in another Unicode form, leaves the check with no outcome: unreadable.
  `replayed` as `"true"` and `annotations` twice are unreadable. `Replayed`, in
  another case, is a field of another name, passed over in both forms.
- **A second digest.** With a `sha512` beside each `sha256`, the example gives
  the same verdicts, version, tag, index and artifact as the other forms, in
  both tests of `published.rs`. Each verdict carries the envelope whole, so the
  second digest stays in what is carried and in nothing that is counted.
  `retain` runs for a Test Result alone. In sluice's own form a second digest is
  refused in the words of before.
- **The merge at `5d3f009d2`** made no change of its own: it differs from
  `84d49ec5f` by this change's five planning files alone. The build after it
  touched, outside `profiles/landing/sluice/`, one line of the site's page on
  landings and this change's own files.
- **sluice's plans** give the form of design 2 with no line changed
  (`change/sluice-signs-each-run-as-a-test-result` at `a537baf9b`,
  `change/sluice-reads-a-run-signed-as-a-test-result` at `289cd9225`).
- Every other requirement and scenario of the delta is met by the code and by
  the test that its task names. The fixture is design 2's JSON whole.

## Where the executor's `system` differs from the subjects'

timber reads the record, on the subjects' system. sluice's plan refuses it:
"the subjects are on <a> and the entry executor has the system <b>, and both
must name one system", and says that this refusal is sluice's alone. timber's
design says that the system is read from the subject's name alone and that
`system` is passed over. It does not say what follows where the two differ:
timber counts a record that sluice leaves out. The delta's rule that an unnamed
annotation is passed over covers the behaviour, so this is a sentence missing
from the design and no fault of the code.
