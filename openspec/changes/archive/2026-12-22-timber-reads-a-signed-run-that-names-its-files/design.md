# Design

## Context

See proposal.md for why, and for the form with its source in sluice.

- `records::record` (`crates/timber/src/profiles/landing/sluice/records.rs`)
  reads every signed run, a host's and a pool's, whose envelope
  `dsse::read` opens. It makes one subject for each result and refuses a
  statement whose subjects are any others. serde passes over a member that
  it does not know, so today only the subjects of the new form make it
  refused.
- `records::verdicts` makes each `Verdict` of the seam from a result's
  check, key and outcome and the record's envelope. The core reads
  nothing else of a run.
- A record that is refused is `unreadable`, and so is the whole answer
  that needed it, a publish among them. sluice's reader passes over such a
  run with a warning. Both count it for nothing. timber's answer is as it
  is today (`absent-refused-and-unreadable-are-three-answers@828b967a760f`).
- `followed.rs` publishes a landing read through `records` over the
  conformance crate's `FakeWorld`, with no process and no network.

## Goals / Non-Goals

**Goals:**

- One place in the code reads a pass's files and `pushed`, which the
  later change
  `timber-takes-only-trusted-passes-and-each-file-by-its-digest` extends.
- timber and sluice give one answer on each point of the form.

**Non-Goals:**

- A file, a digest or `pushed` in a seam's `Verdict`, a claim, an event or
  a command's output. Nothing reads one yet.
- The members of a run that timber does not read, such as `branch`, `at`
  and `held`. The form says nothing of them, and timber passes over them
  as before.
- Verifying a signature in the landing. It verifies none today.

## Decisions

1. **A module `files.rs` beside `records.rs` is the one reader of both
   members.** It holds `Files`, a result's `files`, and `Pushed`, the
   run's `pushed`. Each is a newtype with a private field, so the compiler
   keeps every other module from reading inside. Its one function,
   `subjects(&Run) -> Result<Vec<Subject>, String>`, holds the run to the
   form and gives the subjects that its statement must have. `record`
   compares them with the statement's. `RunResult` gains `files: Files`
   and `Run` gains `pushed: Pushed`, both `#[serde(default)]`. The later
   change adds here what gives a pass's files to a verdict.
   - Not taken: plain public fields. A second reader could then take a
     file that the form was not checked for.
   - Not taken: the files in the seam's `Verdict` now. Every landing
     profile and fake would carry what nothing reads.
2. **The types are sluice's.** `Files` is
   `BTreeMap<String, String>` and `Pushed` is `Option<bool>`, each
   `#[serde(transparent)]`, as sluice's design gives `files` and `pushed`.
   So the two readers agree beyond the five points: an empty `files` reads
   as none, a `pushed` of `null` as absent, and a `files` that is `null`
   or holds a value that is no string is refused. A map gives the byte
   order of the names and holds no name twice.
3. **`subjects` checks in sluice's order, and each refusal says its
   point.** For each result in order that names a file: it ran and passed;
   then for each file, its name, then its digest. Then no file is named by
   two results, then `pushed`, and `record` compares the subjects last.
   The words, where `<check>` and `<file>` are the run's:
   - `<check> failed and names the file <file>`
   - `<check> was replayed and names the file <file>`
   - `<check> names the file <file>, which is not its key, alone or followed by a dot and an ending, in letters, digits, '.', '_' and '-'`
   - `<check> gives the file <file> the digest <digest>, which is not 64 lowercase hex digits`
   - `two results name the file <file>`
   - `the run names files and does not say whether it pushed them`
   - `the run names no file and says whether it pushed them`
   - `the statement's subjects are not its results and their files`

   A replayed result is told as replayed, whatever its outcome. The
   character set is checked over the whole name, the key among it, and
   only where a file is named, so a key alone is held to nothing new. An
   ending has at least one character.
4. **timber follows sluice's form at a named commit, and passes sluice's
   example.** `files.rs` names sluice's change and commit 905d7231a as the
   form's owner. This leaves two readers of one form, which departs from
   `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: timber cannot call
   sluice's reader, which lies in the crate of sluice's binary, and
   sluice's reader of this form is not built yet. timber has read sluice's
   statements through its own code from the start
   (`timber-reads-sluice-and-moon-and-neither-knows-timber@2fee66bb54b3`).
   The example, kept byte for byte, is what holds the two together. A
   crate of sluice's that both call would end the departure, and is
   sluice's to make.
5. **The example is kept as sluice wrote it.** `signed-run.json` and
   `statement.json` go to `fixtures/run-with-files/`, a folder under the
   one that treefmt and biome already leave alone. A test holds each to
   its SHA-256 and checks the envelope's signature by the key in
   proposal.md, in the namespace `sluice-run`, with the `ssh-key` crate
   that timber already depends on. The envelope is laid out over several
   lines, so it is not what `as_written` gives back, and no test asks
   that of it.
6. **A pool's run is the example in a bundle that the test makes.** The
   test puts the example's envelope as the `dsseEnvelope` of `POOL`, the
   real pool record in the fixtures. Its verification material is another
   run's, which nothing here reads: the landing and the publish verify no
   signature of a verdict. sluice has no signed bundle of the form to
   copy.
7. **The proof is a publish in the test's own process.** A new test module,
   `published.rs`, reads four landings through `records::record` and
   `records::verdicts`: the example, its bundle, the example with `pushed`
   false, and the example's run with neither member and the subjects of
   its results alone. It publishes each over a `FakeWorld` of its own whose
   one output is made by `cli:build`, and compares the version, the tag,
   the index's digest and the artifact's digest, bytes and build. The link
   and the provenance name each record's own envelope, so they differ and
   are not compared. The git reads around `record` do not change, so no
   test of the binary is added
   (`logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`).

## Risks / Trade-offs

- [sluice changes the form before its change lands] → The form is fixed
  by its accepted proposal, and the example's test fails on a copy that
  differs. A change of the form needs both tools to change before any
  signer writes it.
- [One malformed run makes a landing unreadable, where sluice passes over
  it] → It is as today, and only a record that no sluice writes does it.
- [An older timber still refuses the new form] → No signer writes it until
  every timber that publishes reads it.

## Migration Plan

A release of timber that holds this change is on every host and in every
job that publishes before a signer writes the form. Nothing stored
changes, so going back needs no step until then.
