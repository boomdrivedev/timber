# Design

## Context

See proposal.md for why. What the code does now:

- `serve_with` (`crates/timber/src/commands/serve/mod.rs`) takes `serve.lock`, binds the core's address and `drive-store.sock`, and looks every 25 ms for a connection. It ends after `IDLE`, unless a layout is served or an event waits to sync. It hears no signal and writes no log.
- `Client::connect` (`crates/timber/src/profiles/drive_store/drive/client.rs`) reads the `hello` and takes any line but its own as unreadable. Nothing can ask the process to end.
- `find_or_start` (`commands/serve/host.rs`) finds the process by `/serving.json` for `timber status --page` and `timber sync`. The herdr pane does the same in shell.
- timber reads no version of its own. The flake's `withVersion` and the documented installs already write `timber.version` beside the binary.
- `weir-resident` at `ebe20357` has `version::{Version, Newest, reach, Reach}` and `run::{Run, Ask, Why, Refused}`. boom's client and host use both the same way (`crates/boom/src/host.rs` and `version.rs` in boom), and this change takes their shape.

The claims that bind it: `the-service-manager-starts-each-resident@ee06cbb8fdaa`, `timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers@f5af8ef23091`, `an-older-client-never-ends-a-newer-resident@354bd512a4c9`, `a-tool-reads-its-version-from-the-package-that-installed-it@cce86692bd49`, `a-resident-writes-why-it-ends@9ad81850ea26`, `one-serving-process-answers-a-host@685dab6bca6c`, `residents-speak-json-lines-over-a-unix-socket@e206fd1f4f9f`, `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`.

## Goals / Non-Goals

**Goals:** one place on each side for the rule: the process's end in `commands/serve/resident.rs`, how it takes the lock in `commands/serve/lock.rs`, and what a command does with the process that answers in `profiles/drive_store/drive/reach.rs`. Each is tested with no built binary where it can be.

**Non-Goals:**

- Point 6 of `timbers-serving-process-leads-…@f5af8ef23091`: the program that nobody's service manager started and that stays for a registered repository. It is a later change of its own. This one keeps the idle end without the flag as it is.
- A job in timber's module. `nix/modules/` does not change.
- A record on disk that a service manager owns the program, or a setting that says so. A command that finds none answering, and that spoke to none before, starts its own for a change, as today. A record would stay behind when a person removes the job, and then every write would be refused. Decision 6 has the service manager's program take the place of that one.
- The herdr pane. It runs no version of timber's own and asks no store. It goes on starting `timber serve` where nothing answers.

## Decisions

### 1. The flag is `--managed`

`ServeArgs { managed: bool }`. sluice uses the same word for a host whose service manager keeps its daemon. The help says: "The host's service manager started this process and starts it again each time it ends. It then stays up while nothing asks it." With the flag the loop never takes the idle branch.

Not taken: reading launchd's or systemd's variables. Each service manager has its own, and a person's shell can carry one. Not taken: a key of the host's file, which says what the host does and not who started this process.

### 2. Protocol 9: a `hello` that says more, the ask to take over, and the last line

The process's first line becomes:

```json
{"hello":"timber","protocol":9,"version":"0.51.0","managed":true}
```

`version` is empty for no version. A reader takes both new fields by default where they are absent, so it reads the `hello` of protocol 7 and 8. It no longer compares the whole line. It reads `protocol` first and then decides.

One new line that a client writes, told from an ask by its one member, before the line is read as `Asked`:

```json
{"take_over":{"version":"0.51.0"}}
```

A command writes it so. `timber serve --managed` that finds the lock held adds a second member (decision 6), which reads as false where it is absent:

```json
{"take_over":{"version":"0.51.0","managed":true}}
```

It is answered in the form of every other answer: `{"answer":{"Ok":{"waiting":["d1"]}}}`, the drives in whose stores an event waits to sync, or `Err` with a refusal in its words. The process judges it by who asks:

| who asks | the process | judged by |
|---|---|---|
| a command | any | `Run::answer(&Ask::TakeOver { .. })`: passes for a newer version alone |
| a managed start | not managed | `Run::answer(&Ask::End { .. })`: passes for a version that is not older |
| a managed start | managed | refused, in timber's words: a service manager keeps this one |

So a command of the same version never ends a process. `Ask::End` takes the asker's process id, which the process reads from the socket (`peer_cred`) and never from the line. The line of the end then names the version and the process id that asked.

One line serves both. The answer, the drives that wait and the end are the same, and only the judge differs. Not taken: a second line `end`. It would need the same answer and the same end again.

One new line that the process writes, as the last on a connection that it closes for its end, whatever the reason, and never while an ask of that connection may still be recorded:

```json
{"ends":true}
```

A client that reads it in place of an answer knows that its ask was not taken, so it may ask the next process (decision 5). Without it, an ask that crosses with the end could be neither trusted nor sent again. Decision 6 makes that crossing common: a command starts a process and asks it in the same moment as the managed one has it end.

The number: an older process reads `take_over` as an ask that does not read, and an older command compares the whole `hello`. So the number must move. 8 belongs to the change `timber-says-what-caused-each-version` (`d44f1102d`), which adds the question on the same socket. **This change takes 9 and merges after it.** `protocol.rs` says that protocol 9 has the longer `hello`, the ask to take over and the last line, and that all three forms stay in each later one.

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

- **`managed`:** connect again every 25 ms until a process answers. The old process removes its socket before it does anything else (decision 7), so what answers is the next one. The command starts none. At the limit: "timber's service manager started no new timber in 30 seconds. Look at the service, and at `<state>/serve.log`." Where `resident/newest` names a newer version than the old process's `hello` gave, the service manager's timber may be refused as too old. The words then name both versions and say to update the service.
- **Not managed:** once the old one has closed the connection, look every 25 ms. Where a process answers, use it: a service manager's may have taken the lock at once. Where none answers and `serve.lock` can be taken, let the lock go and run the `Starter`. A read does this too. Point 4 of `timbers-serving-process-leads-…` says that the asker which ended another version starts its own, and that any *other* read starts none.
- **The next one is older too:** the service still runs an old binary. The command does not ask a second time. It uses the process where the protocols agree, else it is unreadable, and either way it names both versions, the service manager's and its own, and says to update the service.

Then the command asks `sync` of each drive in `waiting`, so the new process leads those stores and sends their events. The process leads a store only once something asks for it, so without this an event could wait until the next command of its drive. A failure here is said on standard error and does not fail the command.

Point 5 of the same claim says that the process does not end while an event waits to sync. It holds as today for the idle end. At a hand-over point 4 rules: the event is in the store's folder, and the next process sends it. An offline host could otherwise never be updated.

`Client` keeps `managed` from the last `hello`. Where its connection ends, it takes a way again: with `managed`, it waits as above and starts none. An ask is sent again only where the process surely did not take it:

- the write of the line failed, since a line without its end is never taken, or
- the process wrote `ends` in place of an answer.

An ask that was written whole and got neither an answer nor `ends`, as when the process is killed, is unreadable and is never sent again, since it may have been recorded. All the tries of one ask stay in the 30 seconds.

### 6. The service manager's process takes the lock from a command's

`the-service-manager-starts-each-resident@ee06cbb8fdaa`: where a command started the process that runs, the service manager's asks it to end and takes its place. Without this, a process that a command started in the gap stays for as long as it serves a layout or an event waits, and the managed one never leads.

`lock.rs` takes `serve.lock`. Without the flag it asks for 250 ms, as today. With `--managed` it asks every 25 ms for 30 seconds, and while the lock is held it does this:

1. It connects to `drive-store.sock` only where `resident/run` is there. A process of protocol 8 or before writes no such mark, and a connection starts that process's ten idle minutes again. A start every 30 seconds would then keep it up for good.
2. It reads the `hello`. It asks nothing where the process is managed, where its version is newer, or where this timber has no version, since weir refuses an end by no version.
3. Otherwise it writes `take_over` with `managed`, one time.
4. It keeps that connection open, whatever the answer. While it is open the same process holds the lock, and it asks nothing more. Once it closes, that process has ended, and the next that answers is a new one, which it asks once in turn.

It asks none after its 30 seconds. Where one took its ask, it waits for the lock up to 30 seconds from that ask: an end takes ten seconds and the stores' shut. Where it gets no lock, it says where the first answers and exits 0, and the service manager starts it again, at most twice a minute. Where no `resident/run` was there, it also says the words of decision 4 for protocol 8 or before. It writes nothing to `serve.log` until it holds the lock.

Each read on the socket has the rest of the wait as its limit, so a process that does not answer holds it no longer.

It keeps the drives of each answer's `waiting`. Once it holds the lock and listens, a thread of its own leads each of those stores, so their events go at once and no first ask waits for them. A store that it cannot lead is said on standard error and ends nothing.

In the process that is asked, only an ask of a store starts the idle time again, as it begins and as it is answered. A connection, its `hello` and an ask to take over do not. Else each managed start that is refused would keep a newer process up. A process does not end idle while an ask is in progress.

A served layout loses nothing: it lies in its checkout, and the process holds none.

Not taken: waiting for the lock with no limit, since `the-first-asker-starts-the-hosts-serving-process` says that the second one ends. Not taken: naming each process by its id to tell a new one, since the open connection says it with nothing to compare.

### 7. The run and its end

`resident.rs` holds the run. Once the process holds the lock, it opens `serve.log`, calls `Run::start(state, "timber serve", version, clock, log)`, and only then binds. weir's `Run` keeps `resident/newest` and `resident/run` in timber's state folder. It refuses an older start, says that a last run left no line, and writes the line of the end.

One value, `Ending`, holds the `Why` once there is one, and tells every waiter. The loop looks at it on each turn. It is set by:

- the idle branch: `Why::Idle(IDLE)`
- an ask to take over that passed: `Why::TakeOver` for a command's, `Why::Asked` for a managed start's
- SIGTERM or SIGINT, heard by a task on the process's own runtime: `Why::Signal`. Only `serve::run` listens, so a test that serves in a thread changes no signal of its program.
- an error of `serve_with` after the run started: `Why::Error`

The end, in this order:

1. Remove the socket's file and close both listeners.
2. Wait up to 10 seconds for the asks and requests that have begun. A wait for a store that a command holds (`Leading::led`), and after the merge a question's wait for an event, looks at `Ending` and gives up at once: that ask was not taken, so `ends` stands in place of its answer. A connection's thread that waits for a line is woken by a shutdown of the stream's read side. What it had not read whole was not taken either. Each connection gets `ends` once no ask of it is in progress, and is closed. One whose ask still runs at the ten seconds is closed with no line, since that ask may yet be recorded.
3. `Run::end(why)`, which writes the line. It comes before the stores shut, so a service manager that loses patience still leaves the line.
4. Shut the stores and let the lock go.

launchd kills a job 20 seconds after it asks it to stop. Ten seconds and the stores' shut stay under that.

An asker of a take-over is answered before step 1. A second one, asked in the same end, may read `ends` in place of an answer. It then waits as for a take-over, and the first asker holds the drives that wait.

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

Two tests hold the order of decision 6. In the first, a process without the flag runs and serves a layout, the managed one starts, and it holds the lock within seconds. In the second, a managed process ends, a command that nothing has told starts one for a write, and the next managed one starts at once. It ends with the managed one, which reads the write.

## Risks / Trade-offs

- [The service still runs an old binary, and each newer command ends it] → each command says so and names the version, and asks once. launchd waits up to ten seconds before it starts a job again so soon, which the 30 seconds cover.
- [Between the old process and the service manager's next, a command that never spoke to the old one finds none, and a write starts its own] → the managed one has it end and takes its place (decision 6). The write is answered by one of the two.
- [The process is killed after an ask is written and before it answers] → the command is unreadable and names the process. It never writes a publish twice.
- [The process that holds the lock is newer than the service's] → the managed start leaves it alone and exits 0 at its limit. Once the newer one ends, `timber serve --managed` is refused with both versions, until the service is updated.
- [A build with no version is what the service manager starts] → it ends nothing, and takes the lock once a command's process ends idle.
- [A killed process left `resident/run`, and then a timber of protocol 8 or before runs] → each managed start connects to it and starts its ten minutes again. Its words say how a person ends it.
- [A service is set back to an older timber] → `timber serve` refuses and its words name the file to remove.
- [A page's request takes longer than ten seconds at an end] → it is dropped, as every request is today when the process ends. The client asks again.

## Migration Plan

1. `timber-says-what-caused-each-version` merges, then this change.
2. On the first update, a program of protocol 7 or 8 runs on until it is idle or a person ends it. Commands say so.
3. Then whoever configures the computer adds a job that runs `timber serve --managed`. The flag needs a timber with this change: an older one refuses it and exits 2.

To go back: take the job away or drop its flag, install the older timber, and remove `resident/newest` from timber's state folder. An older timber reads neither `resident/` nor `serve.log`.
