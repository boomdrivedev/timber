# Proposal

## Why

timber's program on a computer, `timber serve`, ends after ten minutes with no question, so news that comes later finds nobody. Where a service manager started it, it must stay up, and a command of a newer timber must have it end and leave its next start to the service manager. Today no command can ask it to end, and it writes nothing of why it ended.

## What Changes

- `timber serve --managed` is for the program that a service manager starts. It does not end for being idle. Without the flag, the program ends when idle as today.
- The program's `hello` on `drive-store.sock` gives its version and whether a service manager started it. **BREAKING** for the socket: its protocol becomes 9.
- timber reads its own version from `timber.version` beside its binary, where its installer wrote it.
- A command of a newer timber has an older program end. A command of an older timber, or of a build with no version, uses a newer program as it is and never ends it.
- Where a service manager started the program, the command waits for the service manager's new one, up to the 30 seconds that it waits for a held store, and starts none. Otherwise it starts its own.
- `timber serve --managed` that finds a command's program holding the lock asks it to end and takes its place, where that program is not newer. It then leads each store in which an event waits.
- A program that ends tells each connection so, and a command whose ask it did not take asks the next one.
- A program of protocol 8 or before knows no ask to end. The command says so, with what the person can do, and that program ends when it is idle.
- The program writes one line to `serve.log` in timber's state folder that says why it ends.
- A timber older than the newest one that has run as the program starts none.

## Out of scope

- The program that no service manager started and that stays while a `host.toml` names a drive with a registered repository that holds timber's policy. This is point 6 of `timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers@f5af8ef23091`. A later change of its own builds it. Until then, that program ends when idle as today.
- A job for a service manager. timber's own module adds none, and `host-bindings-module` keeps saying so. Whoever configures the computer writes the job.
- How a command learns of a service manager when no program answers. Only the program's `hello` says it, so a command that finds none answering acts as today. The program that it starts for a change ends when the service manager's asks it to.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `serving-process`: a program that a service manager started stays up; the `hello`'s version and owner; the hand-over to a newer timber; the line of why it ends; who may start one; the service manager's program in place of a command's.
- `drive-store`: a command that ended an older program starts its own or waits for the service manager's, a read too; a command whose connection closed takes a way to the store again.
- `command-line`: `timber serve` takes `--managed`.
- `versions-question`: the `hello` before a versions question names protocol 8 or later, where two scenarios named 8 alone.

## Impact

- `crates/timber`: `commands/serve/`, `commands/status.rs`, `commands/sync.rs`, `profiles/drive_store/drive/client.rs` and `protocol.rs`, and a new `version.rs`.
- `weir-resident`'s `run` and `version`, at the revision that timber pins. No pin moves. `tokio` gains its feature `signal`.
- timber's state folder gains `serve.log` and `resident/`.
- The site's pages on self-hosting and on ledgers.
- It merges after `timber-says-what-caused-each-version`, which takes protocol 8.
