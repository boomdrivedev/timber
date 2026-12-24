# Verification

The repository's checks and OpenSpec's pass, and the work meets each
requirement of the change's own specs. The change is not archived: two
scenarios of the standing spec `versions-question` are false with this
work, and the change has no delta for that spec. Verified at `27285ccb2`
against `bolt/timbers-program-stays-up-where-a-computer-keeps-it`, at
`4779b3a8f`.

## Found: `versions-question` still says protocol 8

The process's `hello` now names protocol 9 (`PROTOCOL` in
`drive/protocol.rs`; `tests/end_to_end/serve.rs` asserts 9 before it asks
a versions question). `openspec/specs/versions-question/spec.md` says:

- "Another tool asks for a drive's versions on the serving process's
  socket", scenario "A drive asked about": "**THEN** the `hello` names
  protocol 8". The requirement's own text, "protocol 8 or later", holds.
- "The answer grows within its protocol": `breaking` comes "in the answer
  of protocol 8, whose `hello` keeps its number", and scenario "A tool that
  knows only the earlier fields": "**THEN** the `hello` names protocol 8".

An archive would leave them so. What is missing is a delta spec of this
change, `specs/versions-question/spec.md`, that modifies the two
requirements to say protocol 8 or later, each scenario kept by its name,
and `versions-question` in the proposal's list of modified capabilities.
The code needs no change for it.

## The checks

`sluice exec bolt/timbers-program-stays-up-where-a-computer-keeps-it`, run
once: exit 0, "passed: 44 tasks (17 replayed)", "recorded 27 results under
their keys for 27285cc". It left out the three `cli:dist-*` archives and
`site:release`, which run only in the forge. The end-to-end tests that
tasks 3.2, 3.3, 3.5, 4.5 and 4.6 name are not among these checks. They were
read here and not run.

## OpenSpec

- `openspec instructions apply --json`: state `all_done`, 17 of 17 tasks.
- `openspec validate --strict`: "Change
  'timbers-program-stays-up-where-a-service-manager-started-it' is valid".

## Requirements read against the work

Read in the code, in weir-resident at `ebe2035`, and in the tests.

| spec | what was read | |
|---|---|---|
| `command-line` | `ServeArgs`, the snapshots of the help and of `--port` beside `--managed` | met |
| `drive-store`, a held store and a write to a synced drive | `Client::alone`, `way`, `started` | met |
| `drive-store`, a command too old to start one | `Reaching::may_not_start`, `Client::started`: alone, the words said once, a read says nothing | met |
| `drive-store`, a connection that closed | `Client::ask`, `Asking::put`: sent again only where the line was not written or `ends` came | met |
| `serving-process`, stays up, idle, what starts the idle time | `Listening::serve`, `Ending` | met |
| `serving-process`, the lock and a service manager's start | `lock.rs`, `Resident::asked`, `lead_waiting` | met |
| `serving-process`, the `hello` and the version | `protocol.rs`, `version.rs`, read before the lock is taken | met |
| `serving-process`, newer and older commands, the wait, its own start | `reach.rs`, `host::reached`, `status.rs`, `sync.rs` | met |
| `serving-process`, a process that knows no ask to end | `cannot_end`, `Reaching::address`, `judged` | met |
| `serving-process`, the line, the end's order, an older start | `resident.rs`, `end_connections`, `serve_with`, weir's `Run` | met |

The site's pages on self-hosting, ledgers and surfaces say what the work
does.

## Beside it

In the tests of `commands/serve/drive_store.rs`, the comment of `connected`
stands above the constant `READ`, which was put between the two. It fails
nothing.
