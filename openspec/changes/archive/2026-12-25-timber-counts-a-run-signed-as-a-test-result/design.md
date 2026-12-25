# Design

## Context

See proposal.md for why. The code was read at each repository's `origin/main`:
timber `5ed68543a`, sluice `f5228ce55`, sluice-action `ff5401973`,
timber-action `c77a558a8`, boomdrive `ae5227a35`, boomdrive-cloud `fb52d63d8`.
A builder checks each fact marked **check** again.

- One function reads every run: `records::record`
  (`crates/timber-command/src/profiles/landing/sluice/records.rs:112`). `:34` names
  sluice's own type and `:137` refuses any other. **check**
- `files::subjects` makes the subjects that a run must have, and `record`
  refuses a statement whose subjects are any others. **check**
- `records::verdicts` matches a replay to a pass by the key and by
  `claims.system`, the repository's own name for the system. **check**
- One unreadable record makes the whole answer unreadable, a publish among
  them. So a timber that knows one form stops at the first record of the other.
- No other code of timber opens a run's payload but
  `crates/timber-verify/src/profiles/signer/workflow.rs:258`, which takes the
  first subject's SHA-256. The first subject stays a check, with its key.
  **check**
- `sigstore-types` 0.18.0 passes over a subject's `annotations`, so a bundle of
  the new form verifies with no change there. **check** at the lock's version.

The 3,142 records that this host's copies of timber, sluice, flume, weir and
boom held on 2026-12-24 were read once each:

| what | how many |
|---|---|
| a check twice in one record | 0 |
| a check whose name holds an `@` | 0 |
| a key that is not 64 hex digits, or a combination that is not 40 | 0 |
| an empty `system` | 1,072 |
| a record with a replay, from a host | 943 |
| a record with a replay, from a pool | 0 |

So a check's name can stand for it in a list, a name's last `@` parts the check
from its system, and the empty system has to keep working.

## Goals / Non-Goals

**Goals:** one run inside timber, whichever form it came in; the rules of files
and of replays written once; a contract with sluice that is as small as what
timber counts with.

**Non-Goals:** verifying a signature in the landing, which it does not do today;
a crate shared with sluice; reading what timber counts nothing with, such as the
platform, the grant and the times.

## Decisions

### 1. Both forms are read, and the old one has no end date

`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`
would drop the old form. Its own text keeps what is signed readable, and
`every-record-a-signer-signs-is-a-kind-from-in-totos-catalogue@f002c5157e5b`
says that a record of sluice's own kind stays on its ref and is read. A replay
rests on a pass that an earlier run signed, however long ago. *Not taken:* dropping the old form
once sluice writes the new one, which would leave each such replay with no pass
and stop the publish of its output.

### 2. What timber needs of sluice's Test Result

sluice owns the form. Its change `sluice-signs-each-run-as-a-test-result` had no
plan on its branch when this was written, so this is what timber needs. This is
the run of `fixtures/run-with-files/statement.json`, as a Test Result:

```json
{
  "_type": "https://in-toto.io/Statement/v1",
  "subject": [
    {
      "name": "cli:build@linux-x64",
      "digest": { "sha256": "8819760256c2c828f9a1c02b8f9777612e7213963d15f36459b93c95df283a0d" }
    },
    {
      "name": "8819760256c2c828f9a1c02b8f9777612e7213963d15f36459b93c95df283a0d.tar.gz",
      "digest": { "sha256": "e81556d3a54a48b644d8aef915838eb0083fbd34586446d1798344faf6b7407e" }
    },
    {
      "name": "cli:lint@linux-x64",
      "digest": { "sha256": "6b88148335eb09484dfc9b4a994a543a984b85e3e8debd076b6e27bcbe859667" }
    },
    {
      "name": "cli:test@linux-x64",
      "digest": { "sha256": "422ef5165bdbf037b64a247f9ee6c72b526651410c2f2491eb9b232e5fb4fc7f" }
    },
    {
      "name": "site:archive@linux-x64",
      "digest": { "sha256": "f22f0a1d360fa589fb0c2581f4a49c4d81c9c365b5796cb9bb5691595987ada3" },
      "annotations": { "replayed": true }
    }
  ],
  "predicateType": "https://in-toto.io/attestation/test-result/v0.1",
  "predicate": {
    "result": "FAILED",
    "configuration": [
      {
        "name": "combination",
        "digest": { "gitCommit": "f0b4e0048365b49a1ca11509b749ce04bbb4170e" }
      },
      {
        "name": "executor",
        "content": "Y29udGFpbmVy",
        "annotations": {
          "platform": "x86_64-linux",
          "system": "linux-x64",
          "confined": true,
          "pushed": true
        }
      }
    ],
    "passedTests": ["cli:build@linux-x64", "cli:lint@linux-x64"],
    "warnedTests": [],
    "failedTests": ["cli:test@linux-x64"]
  }
}
```

| fact | where | what timber needs |
|---|---|---|
| the combination | `configuration[]` named `combination`, `digest.gitCommit` | exactly one, the full commit |
| a check, its system and its key | a subject `<check>@<system>`, `digest.sha256` | the names of today, the repository's own word for the system, the same on each check, and empty where there is none; each check once in a record |
| passed or failed | `passedTests`, `failedTests` | the subject's name whole; never `warnedTests` |
| a replay | the subject's `annotations.replayed`, `true` | in neither list |
| a check's file | a subject after its check's, the file's name and `digest.sha256` | the rules of today: the key, alone or with an ending; the byte order of the names; a check that ran and passed |
| the push of the files | the executor's `annotations.pushed` | a boolean, there only where a file is named |
| the whole | `result` | `FAILED` where a check failed, else `PASSED`, for replays alone too |
| the path, the envelope, the bundle, the signature | as today | unchanged: `<combination>/<system or any>/<16 hex>.json`, the payload type, `sluice-run` and Sigstore bundle v0.3 |

Everything else is sluice's to name, and timber passes over it: `platform`,
`system`, `confined`, the grant, the limits, the claim, the time and each
check's figures. in-toto asks each entry for a `uri`, a `digest` or a `content`,
so the executor needs one; the `content` above is the word `container`, and
which one it is does not matter to timber.

- **The system is read from the subject's name alone.** The passes signed before
  hold the repository's name for the system, `linux-x64`, and no platform. A
  match by the platform would find none of them. If sluice names the platform
  after the `@` instead, each replay across the two forms loses its pass. This
  is the point on which the two plans must agree first.
- **The executor's `system` is not compared with it.** Where the two differ,
  timber reads the subjects' alone, and the refusal of such a record is
  sluice's. This is safe: the system that a pass counts for comes from the
  subject's name, which is signed. The executor's word can neither move a pass
  to another system nor give a replay a pass that it does not have.
- **The platform is not asked for.** The accepted rule makes sluice write it, and
  sluice's own reader holds a record to that. timber counts nothing with it, and
  a publish that stops over a word that nothing reads helps nobody. Today's
  reader treats `executor` and `confined` the same way.
- **The subject's name whole stands in the lists.** *Not taken:* the check alone,
  `cli:test`, which a reader of in-toto would have to match to a subject by a
  rule of sluice's.

### 3. One run inside

`Run` becomes the run that both forms read to, with no serde of its own:
`combination`, `system`, `results`, `pushed`. A result is `check`, `key`,
`observed: Option<Outcome>` and `files`; none is a replay. A Test Result gives a
replay no outcome, and timber must not make one up. Today's code never uses the
outcome that a replay repeats. `verdicts` and `files::subjects` then work on
either form, and a replay matches across them with no code of its own.

*Not taken:* a second `verdicts` for the new form, two copies of the rule of
replays that can come apart.

### 4. The new reader is one module, and files keep their one reader

`test_result.rs` turns a predicate and its subjects into a `Run`:

1. it finds the two entries of `configuration`;
2. it walks the subjects: a name with an `@` opens a check, and a name with none
   is a file of the check before it. A file's name can hold no `@`, by the rule
   that `files.rs` keeps;
3. it takes each check's outcome from the lists or the mark `replayed`.

`record` then runs `files::subjects` over the `Run`, as for the old form, and
compares the names and digests with the statement's. So a file's name, digest,
order and check, and the word of the push, are held by the code of today.
`Files` and `Pushed` stay private to `files.rs`, which gains the one way to make
`Files` from subjects. It takes a check's files one by one, in the order in
which they stand, and names a file that comes twice or out of order.

`record` reads `predicateType` alone first, whatever follows the statement, then
hands the whole payload to the reader of that type, so another type is told as
another type and never as a bad shape.

- **sluice's own form has a module of its own, `own.rs`**, with the one typed
  read of the whole payload that timber has had for it. Its results, its refusals
  and their places in the payload stay the same, byte for byte. Its structs keep
  their names, since the parser's words hold them. Where `predicateType` does not
  read, this reader says what is wrong with the payload.
- **A Test Result is read typed too**, with no `serde_json::Value` between the
  bytes and what is judged. A `Value` keeps the last of two members of one name,
  and a pass could then stand on a member that a second one contradicts. A
  derived struct also reads a list of its members, and an `Option` reads a null
  as left out, so each object is read from an object alone, and each member that
  may be left out is held to its shape where it stands.
- **Each entry of `configuration` is read by a typed read of its own**, from its
  bytes in the payload. The read of the whole payload passes over the entries and
  the marks, and refuses a mark that stands twice. An entry's name is then read
  first, and an entry of another name is passed over whatever its shape. A mark
  is judged from its bytes, where the refusal can name its subject and print the
  mark as it is written.
- **The bytes are found with the parser that the crate has**, as it stands, so
  every other JSON that the command reads reads as it did. The check of a drive's
  export hashes a JSON value, and the page runs that check in a build of its own,
  so a test holds the command's build to the same reading.

### 5. What a refusal says

Each comes after the remote, the ref and the path, as today, and says what must
stand there:

- `the statement's predicate is <type>, and must be https://in-toto.io/attestation/test-result/v0.1 or https://agentplot.github.io/sluice/run/v1`
- `configuration holds <n> entries named <combination|executor>, and must hold one`
- `the entry combination has no gitCommit, and must give the commit that the run tested`
- `the statement names no check, and must have a subject <check>@<system> for each`
- `the subject <name> has no sha256 digest`
- `two subjects are named <name>, and each check must be named once`
- `the subjects name the systems <a> and <b>, and must name one`
- `the file <name> comes before any check, and must follow the check that made it`
- `<name> has no outcome, and must be in passedTests or failedTests, or be marked replayed`
- `<name> is marked replayed and is in <list>, and a replay must be in neither list`
- `<name> is named twice in passedTests and failedTests, and must be named once`
- `<list> names <name>, which is no check's subject`
- `warnedTests names <name>, and a check must be in passedTests or failedTests`
- `result is <word>, and must be <PASSED|FAILED>, as failedTests names <a|no> check`
- `<check> names the file <name> twice, and must name it once`
- `<check> names the file <name> after <name>, and must name its files in the byte order of their names`
- `<the subject <name>|the entry executor> has <replayed|pushed> <value>, and it must be true or false`
- `the envelope holds no Test Result: <the parser's words and the place>`, for a
  member that stands twice or has another shape, or for bytes after the statement
- `the entry <combination|executor> is not a Test Result's: <the parser's words>`
- `an entry of configuration does not read: <the parser's words>`, for an entry
  that gives its name twice

An empty system prints as `""`. The refusals of files keep their words.

### 6. The tests need no binary

The reader is a function of bytes, and the git reads around it do not change, so
each scenario is a unit test (`logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`).
The scratch recorder of `tests/end_to_end` stays in the old form.
`a_real_landing` there runs the sluice that `devenv.nix` pins, 0.93.2, and covers
the new form when that pin moves to a sluice that signs it.

The fixture is this design's JSON, signed by no real signer. When sluice has a
signed example, timber takes it byte for byte in the fixture's place, as it did
for `run-with-files`. If sluice's plan is on its branch when the build starts
and differs from design 2, the builder stops short and names the field.

## Who writes and who reads a run

| repository | writes | reads |
|---|---|---|
| sluice | `crates/sluice/src/signing/statement.rs:18` and `:136`; a host at `profiles/remote_refs.rs:920`, a pool's job at `job.rs:1188-1199` | each host, its own and the others': `profiles/remote_refs.rs:772-801`, `job.rs:511-518` |
| sluice-action | the pool's statement, `action/src/sigstore.ts:40-78`, from the files that `sluice job sign` leaves | none |
| timber | none | `records.rs`, at a publish, on a host and in a job |
| timber-action | none | none; it installs the timber that reads, `action/release.json:2` |
| boomdrive | none | none; its flake installs both on a host, `flake.nix:138` and `:299` |
| boomdrive-cloud | none | no code opens one. `v5.RunCarried` holds the bytes whole. One test opens an example: `workers/control-plane/test/node/store-versions.test.ts:4841` |
| flume, crew, weir, boom, headwater, millpond, rollway, the plugins, the site theme, the staging repositories | none | none; a search of each `origin/main` for the type and for the ref found no code |

The lines that other repositories change, none of them here:

- **sluice**: `statement.rs:18`, the structs below it, the writer at `:136` and the readers at `:163` and `:173`;
  the test at `profiles/github/keyless.rs:173`; the example
  `crates/sluice/tests/signing/run-with-files/`.
- **sluice-action**: `action/src/sigstore.ts:27-30` gives a subject a name and a digest
  alone, and `:40-53` reads `<sha-256>  <name>` lines. A pool's subject would
  lose the mark `replayed`, and timber would refuse the record as a check with
  no outcome. No pool has signed a replay so far, but nothing forbids one. The
  action must take a subject's annotations from sluice before a pool's sluice
  signs the new form. Its tests name the type at `sign-run.test.ts:71` and
  `:260`, `sigstore-sign.test.ts:29` and `cases/sigstore/predicate-type:1`.
- **timber-action**: `action/release.json:2`, the timber that it installs.
- **boomdrive**: `flake.nix:299` and its lock, the timber on each host.
- **boomdrive-cloud**: nothing must change first. The test's example can take
  the new form at any time.

## Risks / Trade-offs

- [sluice's plan names a field otherwise] → Nothing signs the form yet. Design 2
  is one table, and one module reads it.
- [A timber of before meets a new record] → It answers unreadable and publishes
  nothing. The order below keeps the two apart.
- [timber's own `test` claims take the same type, in the change
  `timber-signs-each-claim-under-a-type-that-stays`] → The two never meet: a run
  lies on a signer's ref or whole inside a provenance, and a claim is attached to
  a version. A run read as a claim names no revision and counts for nothing. A
  claim read as a run has no `combination` and is unreadable. **check** that
  change's reader if it lands first.
- [One bad record stops a publish, where sluice passes over it] → As today.

## Migration Plan

1. Boomdrive Cloud: nothing to do, since it opens no run.
2. This change lands, and a version of timber holds it.
3. timber-action installs that version, and its `v1` moves. Each repository's
   `timber.yml` names `timber-action@v1`, so each job then reads both forms. A
   repository that pins another ref moves it by hand.
4. boomdrive's flake pins that version, and each host updates.
5. sluice-action keeps a subject's annotations, and each repository's
   `sluice.yml` moves to that commit. All of them pin a commit today.
6. A version of sluice that reads both forms is on every host, for sluice's
   hosts read each other's records.
7. sluice signs the new form, the last step. A host or a job that is behind at
   step 3 or 4 publishes nothing for that repository until it is updated.

Going back before step 7 needs nothing. After it, sluice goes back first: timber
keeps this reader, since the records signed by then stay.
