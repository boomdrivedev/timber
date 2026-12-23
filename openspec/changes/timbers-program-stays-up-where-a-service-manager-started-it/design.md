# Design

## Context

See proposal.md for why. What the code does now:

- `serve_with` (`crates/timber/src/commands/serve/mod.rs`) takes `serve.lock`, binds the core's address and `drive-store.sock`, and looks every 25 ms for a connection. It ends after `IDLE`, unless a layout is served or an event waits to sync. It hears no signal and writes no log.
- `Client::connect` (`crates/timber/src/profiles/drive_store/drive/client.rs`) reads the `hello` and takes any line but its own as unreadable. Nothing can ask the process to end.
- `find_or_start` (`commands/serve/host.rs`) finds the process by `/serving.json` for `timber status --page` and `timber sync`. The herdr pane does the same in shell.
- timber reads no version of its own. The flake's `withVersion` and the documented installs already write `timber.version` beside the binary.
- `weir-resident` at `ebe20357` has `version::{Version, Newest, reach, Reach}` and `run::{Run, Ask, Why, Refused}`. boom's client and host use both the same way (`crates/boom/src/host.rs` and `version.rs` in boom), and this change takes their shape.

The claims that bind it: `the-service-manager-starts-each-resident@cdb21d180b33`, `timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers@f5af8ef23091`, `an-older-client-never-ends-a-newer-resident@354bd512a4c9`, `a-tool-reads-its-version-from-the-package-that-installed-it@cce86692bd49`, `a-resident-writes-why-it-ends@9ad81850ea26`, `one-serving-process-answers-a-host@685dab6bca6c`, `residents-speak-json-lines-over-a-unix-socket@e206fd1f4f9f`, `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`.

## Goals / Non-Goals

**Goals:** one place on each side for the rule: the process's end in `commands/serve/resident.rs`, and what a command does with the process that answers in `profiles/drive_store/drive/reach.rs`. Each is tested with no built binary where it can be.

**Non-Goals:**

- Point 6 of `timbers-serving-process-leads-…@f5af8ef23091`: the program that nobody's service manager started and that stays for a registered repository. It is a later change of its own. This one keeps the idle end without the flag as it is.
- A job in timber's module. `nix/modules/` does not change.
- A record on disk that a service manager owns the program. A command that finds none answering, and that spoke to none before, starts its own as today. A record would stay behind when a person removes the job, and then every write would be refused. Decision 6 keeps the case harmless.
- The herdr pane. It runs no version of timber's own and asks no store. It goes on starting `timber serve` where nothing answers.

## Decisions

### 1. The flag is `--managed`

`ServeArgs { managed: bool }`. sluice uses the same word for a host whose service manager keeps its daemon. The help says: "The host's service manager started this process and starts it again each time it ends. It then stays up while nothing asks it." With the flag the loop never takes the idle branch.

Not taken: reading launchd's or systemd's variables. Each service manager has its own, and a person's shell can carry one. Not taken: a key of the host's file, which says what the host does and not who started this process.

### 2. Protocol 9: a `hello` that says more, and the ask to take over

The process's first line becomes:

```json
{"hello":"timber","protocol":9,"version":"0.51.0","managed":true}
```

`version` is empty for no version. A reader takes both new fields by default where they are absent, so it reads the `hello` of protocol 7 and 8. It no longer compares the whole line. It reads `protocol` first and then decides.

One new line that a client writes, told from an ask by its one member, before the line is read as `Asked`:

```json
{"take_over":{"version":"0.51.0"}}
```

It is answered in the form of every other answer: `{"answer":{"Ok":{"waiting":["d1"]}}}`, the drives in whose stores an event waits to sync, or `Err` with a refusal in `weir_resident::run::Refused`'s words. The process answers it with `Run::answer(&Ask::TakeOver { .. })`.

There is no plain ask to end. weir's `Ask::End` also passes for a client of the same version, and nothing in timber would send it.

The number: an older process reads `take_over` as an ask that does not read, and an older command compares the whole `hello`. So the number must move. 8 belongs to the change `timber-says-what-caused-each-version` (`d44f1102d`), which adds the question on the same socket. **This change takes 9 and merges after it.** `protocol.rs` says that protocol 9 has the longer `hello` and the ask to take over, and that both forms stay in each later one.

If the other merges second:

- This change still takes 9. No released timber then spoke 8, and `protocol.rs` says that 8 names no protocol of main.
- The other then takes 10, never 8 or 9. Its rule is that a question is answered by any process whose `hello` names 8 or later. A process of 9 with no question would break that, so its spec `versions-question`, its doc comment and its test move to 10.
- The files that meet are `protocol.rs`, `client.rs`, `commands/serve/drive_store.rs`, `commands/serve/mod.rs` and `commands/serve/host.rs`. The two lines differ by their one member, so both branches of the read stay.

Whoever builds this change reads `PROTOCOL` on main first. Where it is still 7 as the change is submitted, that agent stops and tells the planner, and does not choose a number.

### 3. timber's version

`crates/timber/src/version.rs`, as boom's: `beside(executable)` follows each link and reads `timber.version`; `own()` reads once; `word()` gives the text or the empty string. `serve::run` calls `own()` first, before it takes the lock. The process asks its own socket as a client when it answers a page. If it read the file late, after an installer had replaced it, it would find itself older and end itself.

A test gives a version to `Client`, to `Host` and to the process, and none reads the file beside the test program.

### 4. What a command does with the process that answers

`reach.rs` holds one function that both ways in use: `Client::connect`, and a new step before `find_or_start` in `status --page` and `sync`. It connects to the socket, reads the `hello`, and asks `weir_resident::version::reach(state, own, Some(theirs))`:

| `reach` | the process's protocol | does |
|---|---|---|
| `Use` | the command's | uses it |
| `Use` | another | unreadable: both protocols, the process's version, and to run that version or newer |
| `TakeOver` | 9 or later | asks it one time to take over, then decision 5 |
| `TakeOver` | 8 or before | the words below; a store's act is unreadable with them, and the page and `sync` say them on standard error and use the process |

Where the process refuses the ask, the command goes on as for `Use`.

The words for protocol 8 or before: "An older timber runs on this computer, and it cannot be asked to end. It ends by itself once nothing has asked it for ten minutes and it serves no layout. Run this command again then. To go on now, end the process that http://127.0.0.1:7420/serving.json names, and run this command again." A command asks nothing more after it reads such a `hello`. Its connection still starts the ten minutes again, so the words say to wait first. timber never signals a process by its id: the id can be another program's by then.

So the first update to this version is no hand-over. Each later one is.

A CI job's command asks no process, as today.

### 5. After the old one ends

All in 30 seconds from the ask (`client::WAIT`, the wait for a held store).

- **`managed`:** connect again every 25 ms until a process answers. The old process removes its socket before it does anything else (decision 7), so what answers is the next one. The command starts none. At the limit: "timber's service manager started no new timber in 30 seconds. Look at the service, and at `<state>/serve.log`."
- **Not managed:** wait until the socket does not answer and `serve.lock` can be taken, let the lock go, and run the `Starter`. A read does this too. Point 4 of `timbers-serving-process-leads-…` says that the asker which ended another version starts its own, and that any *other* read starts none.
- **The next one is older too:** the service still runs an old binary. The command does not ask a second time. It uses the process where the protocols agree, else it is unreadable, and either way it names the version that the service manager starts and says to update the service.

Then the command asks `sync` of each drive in `waiting`, so the new process leads those stores and sends their events. The process leads a store only once something asks for it, so without this an event could wait until the next command of its drive. A failure here is said on standard error and does not fail the command.

Point 5 of the same claim says that the process does not end while an event waits to sync. It holds as today for the idle end. At a hand-over point 4 rules: the event is in the store's folder, and the next process sends it. An offline host could otherwise never be updated.

`Client` keeps `managed` from the last `hello`. Where its connection is closed between two acts, it takes a way again: with `managed`, it waits as above and starts none. Before each ask it looks for the end of the stream (`fill_buf` on the non-blocking socket) and writes only where the stream is open. An ask that was written and not answered is never sent again, since it may have been recorded.

### 6. The lock, for a process that a service manager starts

Today a second `timber serve` asks for the lock for 250 ms and exits 0. A service manager would then start one again at once, for as long as a program that a command started runs. systemd stops a unit that ends too often.

With `--managed` the process asks for the lock for 30 seconds, then says where the first answers and exits 0. This keeps the lock's rule, takes the place of an unmanaged program as soon as that one ends idle, and starts at most twice a minute. It writes nothing to `serve.log` until it holds the lock.

Not taken: waiting for the lock with no limit, since `the-first-asker-starts-the-hosts-serving-process` says that the second one ends.

### 7. The run and its end

`resident.rs` holds the run. Once the process holds the lock, it opens `serve.log`, calls `Run::start(state, "timber serve", version, clock, log)`, and only then binds. weir's `Run` keeps `resident/newest` and `resident/run` in timber's state folder. It refuses an older start, says that a last run left no line, and writes the line of the end.

One value, `Ending`, holds the `Why` once there is one, and tells every waiter. The loop looks at it on each turn. It is set by:

- the idle branch: `Why::Idle(IDLE)`
- an ask to take over that passed: `Why::TakeOver`
- SIGTERM or SIGINT, heard by a task on the process's own runtime: `Why::Signal`. Only `serve::run` listens, so a test that serves in a thread changes no signal of its program.
- an error of `serve_with` after the run started: `Why::Error`

The end, in this order:

1. Remove the socket's file and close both listeners.
2. Wait up to 10 seconds for the asks and requests that have begun. A wait for a store that a command holds (`Leading::led`), and after the merge a question's wait for an event, looks at `Ending` and gives up at once. Then close every connection on the socket.
3. `Run::end(why)`, which writes the line. It comes before the stores shut, so a service manager that loses patience still leaves the line.
4. Shut the stores and let the lock go.

launchd kills a job 20 seconds after it asks it to stop. Ten seconds and the stores' shut stay under that.

An asker of a take-over is answered before step 1.

### 8. The log is a file that the process opens itself

`serve.log` in the state folder, appended, whoever started the process. A command and the herdr pane both start `timber serve` with its output thrown away, so a line on standard error would be lost. One place is also one answer to "why did it end". At a start with more than 1 MiB in it, the file is kept as `serve.log.1` in place of the one before.

Not taken: the starter redirects the output, as boom does. The pane would need the same code in shell.

### 9. A timber that may not start one

`reach(state, own, None)` gives `StartNone` for a timber older than the newest that has run, and for one with no version once a version has run.

- A write to a synced drive opens the store alone and says why on standard error, as boom does.
- `status --page`, and `sync` with a served layout, are unreadable with the words, since only a process serves the page.
- `timber serve` itself is refused by `Run::start` and exits 3.

This changes the day of an agent that runs a build of its own on a host with an installed timber: that build uses the installed program where one answers and starts none.

### 10. Words

Help, messages and pages name no service manager in the program's own words, no other product and no computer of ours. The site's page gives the two settings a person needs: launchd's `KeepAlive` set to true, and systemd's `Restart=always`. Each starts timber again after an exit of 0, which a hand-over is. A setting that starts it again only after a failure would leave no program.

### 11. Tests

The core's address is fixed and a timber may run on the host of the test, so no test runs the built binary as a process that serves. `serve_on` runs in a thread on a port and in a folder of the test's own, with a version that the test gives. A test ends only what it started.

## Risks / Trade-offs

- [The service still runs an old binary, and each newer command ends it] → each command says so and names the version, and asks once. launchd waits up to ten seconds before it starts a job again so soon, which the 30 seconds cover.
- [Between the old process and the service manager's next, a command that never spoke to the old one finds none, and a write starts its own] → it takes the lock, the service manager's waits up to 30 seconds and is started again until that one ends idle. Commands are answered throughout. The rule says that a command refuses where a service manager owns the resident; only a record on disk could tell it so, which is a Non-Goal here and named to the planner.
- [An ask is written in the moment that the process closes] → the command is unreadable and names the process. It never writes a publish twice.
- [A service is set back to an older timber] → `timber serve` refuses and its words name the file to remove.
- [A page's request takes longer than ten seconds at an end] → it is dropped, as every request is today when the process ends. The client asks again.

## Migration Plan

1. `timber-says-what-caused-each-version` merges, then this change.
2. On the first update, a program of protocol 7 or 8 runs on until it is idle or a person ends it. Commands say so.
3. Then whoever configures the computer adds a job that runs `timber serve --managed`. The flag needs a timber with this change: an older one refuses it and exits 2.

To go back: take the job away or drop its flag, install the older timber, and remove `resident/newest` from timber's state folder. An older timber reads neither `resident/` nor `serve.log`.
