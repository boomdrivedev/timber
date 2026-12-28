# Verification

The repository's checks and OpenSpec's pass, and the work meets each
requirement and scenario of the change's specs. Verified at `fa05ba629`
against `bolt/timbers-program-stays-up-where-a-computer-keeps-it`, at
`4779b3a8f`.

## The checks

`sluice exec bolt/timbers-program-stays-up-where-a-computer-keeps-it`, run
once: exit 0, "passed: 44 tasks (35 replayed)", "recorded 9 results under
their keys for fa05ba6". It left out the three `cli:dist-*` archives and
`site:release`, which run only in the forge. The end-to-end tests that
tasks 3.2, 3.3, 3.5, 4.5 and 4.6 name are not among these checks. They were
read here and not run.

## OpenSpec

- `openspec instructions apply --json`: 17 of 17 tasks done.
- `openspec validate --strict`: "Change
  'timbers-program-stays-up-where-a-service-manager-started-it' is valid".

## Requirements read against the work

Read in the code, in weir-resident at `ebe2035`, and in the names of the
tests.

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
| `versions-question`, protocol 8 or later | `PROTOCOL` is 9, `Connection::serve` answers a question beside a command's ask; the delta keeps each scenario by its name | met |

The site's pages on self-hosting, ledgers and surfaces say what the work
does.
