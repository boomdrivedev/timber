# Design

## Context

See proposal.md for why. The facts below were read on 24 December 2026 at
`origin/main` b037dae9b. The bolt stood at 5ed68543a, before main's followed
channels; `crates/timber-verify/src/export.rs` is the same file at both.

### How a document is read today

`Document` (`crates/timber-verify/src/export.rs:55-72`) is a serde struct that
refuses an unknown member. `Document::read` (`:77-79`) parses the bytes into it
in one step and gives serde's words where that fails. `ExportDocument::read`
(`:1046`) keeps those words, and `verify_export` (`:1120-1130`) answers the
store unreadable, with the file's name and the words in `said`. The command
line and the module both come through `ExportDocument::read`, so the format is
read in one place for both.

The leaf of an event and each signed head cover the events alone. No signature
covers the document, so `format` can be added to an example with its heads as
they are, and its answer does not change.

### Who writes the form, and who reads it

| Who | Where | Today |
|---|---|---|
| The writer: Boomdrive Cloud | none yet | Not built. `workers/control-plane/src/transparency-log/export.ts` (main fb52d63d8) anchors an account's newest head for an export and writes no document; its comment, `:10-11`, leaves the document to the export's own change |
| Reader: `timber verify --export` | `crates/timber/src/commands/verify.rs`, over `timber_core::export` | Built |
| Reader: the WebAssembly module | `crates/timber-verify/src/module.rs`, the flake's package `timber-verify-wasm` | Built. No page loads it yet |
| Tests that write a document | `crates/timber-verify/tests/verify/exports.rs`, `src/export.rs`, `src/module.rs`; `crates/timber/src/commands/command_line.rs` | Built |

A search of `origin/main` for the module, its package, `verify --export` and
the form's name found no reader or writer in Boom, Boomdrive, Boomdrive Cloud,
crew, eddy, Flume, headwater, millpond, Rollway, sluice, sluice-action,
timber-action, weir, the plugins or the two staging repositories. timber-action
runs `timber verify` of a version, never of an export. No module for Nix and
no test drive holds an export. So no line of another repository changes with
this one.

## Goals / Non-Goals

**Goals:**

- An older timber tells an owner that a newer one reads their file, whatever
  else the file holds.
- One reading of `format` for the command line and the module.

**Non-Goals:**

- A reader of a second format, or a table of formats. The first change of the
  form decides how it reads the one before.
- A `format` on the answer that `verify` prints, or on the trusted root.

## Decisions

### 1. Two readings of the bytes: `format` alone, then the document

`Document::read` first reads the bytes into a private struct whose one member
is an optional JSON value, `format`, and which passes over every other member.
Where the value is this timber's format, the bytes are read into `Document` as
today. Otherwise the answer is decision 3's, and nothing else of the document
is judged. Text that is not JSON fails the first reading with serde's words, as
today.

- Not taken: one reading into `Document`, and a look at `format` after it
  fails. serde stops at the first unknown member, and its words would have to
  be thrown away.
- Not taken: `format` read only as the first member of the text. JSON gives
  members no order, and a tool that rewrites the file can move it.

### 2. `Format` is a type with one value

`Document` gains `pub format: Format` as its first field, so that a written
document begins with it. `Format` holds nothing. It writes the text
`boomdrive-export/1` and reads that text alone, from one constant that the
messages use too. A document in the code can then hold no other format.

- Not taken: a `String`. Each place that builds a document could write
  another.
- Not taken: `serde(default)` on the member. A document with none would read,
  and the rule asks for it in each one.

### 3. What the answer says

The words go into `said`, as serde's do today, so the file's name stands beside
them. The command line exits 3, as for each document that does not read.

| `format` | Words |
|---|---|
| `boomdrive-export/<n>`, `<n>` above 1 | ``its format is `boomdrive-export/2`, and this timber reads `boomdrive-export/1`: check the export with a newer timber`` |
| any other value | ``its format is `"acme/1"`, which is no format of a drive's export: a document that this timber reads holds `"format": "boomdrive-export/1"` `` |
| none, or `null` | ``it names no format: a document that this timber reads holds `"format": "boomdrive-export/1"` `` |

In the second row the value is written as JSON, so the number `1` and the text
`"1"` differ. `<n>` is digits with no leading zero, compared as text, so a
number of any length is told as later and none overflows. `0` is no format: the
numbers begin at 1.

As text, the command prints:

```text
the host (timber_d1.json) could not read the export's document timber_d1.json
its format is `boomdrive-export/2`, and this timber reads `boomdrive-export/1`: check the export with a newer timber
```

### 4. The examples gain a line, and one example is new

Nine of the ten documents under `crates/timber-verify/tests/exports/` gain
`  "format": "boomdrive-export/1",` as their second line. The tenth,
`unreadable-document/export/timber_d1.json`, is no JSON and stays. Their
`answer.json` files do not change, which shows that no signature covers
`format`.

The new example `newer-format` holds Boom's store as `unreadable-document` does,
and this `timber_d1.json`:

```json
{
  "format": "boomdrive-export/2",
  "store": "timber_d1",
  "anchors": []
}
```

The test that writes the examples writes this one too. A write makes new keys
for every example, so the builder keeps the new folder and restores the others.

- Not taken: writing every example again. Each key, head and answer would
  change, and nobody could read the difference.

### 5. What the cloud must write

The branch of `a-customer-exports-and-verifies-their-drive-offline` in
Boomdrive Cloud holds no plan: it stands at an older landing of main, and the
unit is on hold until the research on what an export carries to prove its
signers is accepted. So this section says what its writer owes to this form.

For each store of the drive, one file, `<store id>.json`, holding one object
with the members in this order:

```json
{
  "format": "boomdrive-export/1",
  "store": "timber_d1",
  "class": "TimberStore",
  "events": [
    { "number": 1, "parent": 0, "name": "v2.ApplyStarted", "args": {}, "client": "c1", "session": "s1" }
  ],
  "heads": ["boomdrive.dev/TimberStore/timber_d1\n1\n…\n\n— boomdrive.dev/TimberStore/timber_d1 …\n"]
}
```

- `format` is always there, and is that text.
- `heads` holds each head's `checkpoint`, as `treeHead()` answers it
  (`workers/control-plane/src/store/sync-server.ts:1341-1350`), with the origin
  that `originOf` gives (`src/store/tree-head.ts:29-30`), unchanged.
- `before`, `consistency` and `included` stand only where they hold something.
- An entry of `consistency` is `{earlier, later, proof}`, and one of `included`
  is `{event, size, path}`. The object's calls also answer `outcome`, and the
  inclusion proof's `leafIndex` (`sync-server.ts:1362-1386`). The writer leaves
  both out, since a member of no form makes the document unreadable.

**A member more is a new number.** That research proposes two more members,
`newest` and `anchors`. A timber of this change answers them under
`boomdrive-export/1` as an unknown member, which is what the format is there to
prevent. So the new version of the rule that adds them names
`boomdrive-export/2`, and the timber that reads them is released before the
cloud writes them.

## Migration Plan

An export is a file that the cloud gives and a customer reads, and no store
holds it. So the reader goes first:

1. This change lands, and a timber with it is released, with the package
   `timber-verify-wasm` of the same version.
2. A page that loads the module takes that version or a later one. None loads
   it today.
3. The cloud's writer is deployed, and writes `format` from its first export.
   Its tests check an export of a test drive with that timber.

Nothing stops in between: until step 3 there is no export to read. To go back,
revert the change before step 3. After it, a timber without the change refuses
each export, naming `format` as an unknown field.

## Risks / Trade-offs

- [Each document is parsed twice, and a store can be large] → The first reading
  keeps one value and passes over the rest. Its time was not measured. The rule
  already accepts that a document is read whole.
- [An existing test passes for the wrong reason: a document with no `format` now
  fails before the member that the test is about] → Task 1.1 and task 2.1 give
  those documents a format and hold the answer to the member's name.
- [`timber-prints-each-error-in-one-form` writes again each `answer.json` that
  holds an error, and changes the tests beside these] → Whichever lands second
  writes `newer-format/answer.json` in the form that then stands. The words in
  `said` are the same in both.

## Facts for the builder to check again

1. `crates/timber-verify/src/export.rs` still has `Document` at `:55`, its
   `read` at `:77`, and one call of it, in `ExportDocument::read` at `:1046`:
   `grep -rn "Document::read" crates`.
2. The places that build a `Document` are `export.rs:1293`, `:1700` and
   `:2394`, `module.rs:228` (`:291` at `origin/main`),
   `tests/verify/exports.rs:252` and
   `crates/timber/src/commands/command_line.rs:3726`. The `Document` under
   `crates/timber/src/profiles/target/dash0/` is another type.
3. The inline documents in `export.rs`'s tests are at `:1232`, `:1234`,
   `:1249`, `:1269`, `:1274-1276` and `:1281`, and the one in
   `command_line.rs` is in
   `verify_export_unreadable_document_exits_3_naming_it`, near `:3899`.
4. There are ten documents under `crates/timber-verify/tests/exports/`:
   `ls crates/timber-verify/tests/exports/*/export/*.json`. An example that
   main gained since takes the line too.
5. `timber_core::export` is still `timber_verify::export` under another name
   (`crates/timber-core/src/lib.rs`).
6. Whether `timber-prints-each-error-in-one-form` has landed in the bolt:
   `grep -n '"error"\|"answer"' crates/timber-seams/src/error.rs`. Where it has,
   a test reads the words at `error.said`, not `unreadable.said`.
7. The formatter still passes over the examples (`treefmt.nix`), so the added
   line keeps the bytes given here.
8. No export has been written: Boomdrive Cloud's main still has no writer
   (`git grep -n "boomdrive-export" origin/main` there). Where it has one, stop
   short and say what it writes.
