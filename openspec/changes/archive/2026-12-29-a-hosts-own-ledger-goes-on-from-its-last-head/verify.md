# Verification

Head read: `eb6c28e607`, against `bolt/timber-next` at `48b2fc6b23`.

**Outcome: the work holds by reading. No check of the gate finished here, and
no test was run: both are owed on the Mac Studio.**

## Checks

| Check | Outcome |
|---|---|
| `sluice exec bolt/timber-next` | Started once and ended by this stage before it finished, exit 143, by boomdrive-ops' direction that no gate or test runs on this computer. It recorded no result and had shown no failure. |
| `openspec instructions apply --change a-hosts-own-ledger-goes-on-from-its-last-head --json` | 9 of 9 tasks done |
| `openspec validate a-hosts-own-ledger-goes-on-from-its-last-head --strict` | valid |
| `git merge-base --is-ancestor 9a100edbc6 HEAD`, task 1.1 | holds |

**Owed, on the Mac Studio, on the bolt's newest head:** the gate's format, lint
and type checks, and the whole tests, among them each test run and site build
that `tasks.md` names as a check. This stage did not compile the code. The
ticks in `tasks.md` are no evidence that those runs passed.

What follows comes from reading the code, the tests and the documents.

## Requirements read

| Spec | Requirement | Reading |
|---|---|---|
| `domain-ledger` | A ledger whose folder is gone is refused | Met. `entries`, `once` and `open` of `LocalLedger` all pass `there`, which asks `LastHead::gone` before a folder is made. Tests delete the whole folder and the store alone, put the folder back, and give a last head that does not read. |
| `domain-ledger` | A removed key stays removed where the ledger is gone | Met, in two halves. `HostKeys` answers `unheld`, `holder` and `standing` as unreadable, which a test holds over a real ledger. `by_a_standing_key` passes an unreadable answer on, and a test of `timber-core` holds, with a fault of `holder`, that the target is then asked nothing. No one test joins the two. |
| `domain-ledger` | A refusal of a ledger that is gone says what to do | Met. The words name each thing that the scenario lists, and the test looks for them. |
| `domain-ledger` | A read of a ledger that is not there makes none | Met. With no last head kept, `gone` refuses nothing and the read answers no entry. |
| `domain-ledger` | A host with no ledger is told from an error | Met. Both questions, their commands and a given head are tested as `unreadable`, the commands with exit 3. |
| `trust-domain` | timber init begins a new ledger once the old one's folder is away | Met. `run` asks for `beginning` only where `--key` is named. `--second-key` alone is refused at the core's first read of the ledger, before a key is asked. |
| `trust-domain` | timber init says that the old ledger is gone | Met. The first append says it, on standard error, before the new head replaces the old one, so a second run has nothing to say. |

The design's six decisions are followed, and the work keeps to
`timber-refuses-a-hosts-own-ledger-that-does-not-go-on-from-the-last-head-it-read@0bd5d74e5c1f`.

## Noted, and no requirement broken

In `signers.mdx`, "If the ledger is gone, `timber init --key` makes no second
one" is true only while a part of `ledger/host/` is still there. With the whole
folder gone the command begins a new ledger, as the list just above it says.
