# Tasks

Each check runs as `sluice exec main -- <command>`, one at a time.
`cli:test-files` is `cargo test -p timber` narrowed to the tests that the
task names. Each new test is named for its scenario. A test serves in a
folder and on a port of its own, gives its own version, and ends only
what it started. Before task 2.1, read `PROTOCOL` on main: where it is 7
still, do as design decision 2 says.

## 1. The version and the run

- [x] 1.1 Add `crates/timber/src/version.rs` with `beside`, `own` and `word` (design decision 3). Test a file beside a linked binary, no file, a file that holds no version, and a prerelease. Check: `moon run cli:test-files -- --lib version::` passes.
- [x] 1.2 Add `crates/timber/src/commands/serve/resident.rs` with `serve.log`, its turn at 1 MiB, the run over `weir_resident::run::Run`, and `Ending` (decisions 7 and 8). Test the lines for idle, a take-over, an ask to end with its process id, a signal and an error, a last run that left no line, the refusal of an older version and of no version, and a first run of no version. Check: `moon run cli:test-files -- --lib serve::resident::` passes.

## 2. The socket

- [x] 2.1 In `drive/protocol.rs`, set `PROTOCOL` to 9, add `version` and `managed` to `Hello`, both read as absent from an older one, and add the line `take_over` with its `managed`, false where absent, its answer, and the last line `ends`. Say in the doc comment what 9 has, what 8 is, and that these forms stay. Test the bytes of each line, and that a `hello` of protocol 7 and of 8 reads. Check: `moon run cli:test-files -- --lib drive::protocol::` passes.
- [x] 2.2 In `commands/serve/drive_store.rs`, give `Leading` the process's version, `managed`, its run and its `Ending`: write the `hello`, judge `take_over` by the table of decision 2 with the asker's process id read from the socket, name the drives whose events wait, count the asks in progress, start the idle time again for an ask of a store alone, give up a wait for a held store at the end, and write `ends` on each connection before it closes. Test each row of the table, a command of the same version, one refused for an older and for no version, a connection that asks nothing and starts no idle time again, a connection that reads `ends`, an ask in progress that is answered, one past the limit whose connection closes with no line, and a wait that is given up with `ends`. Check: `moon run cli:test-files -- --lib serve::drive_store::` passes.

## 3. The process

- [x] 3.1 In `commands/serve/mod.rs`, add `--managed` with its help, pass it and the version through `serve_on` and `serve_with`, and leave out the idle end with it. Add the help and a wrong argument beside `--managed` to the command line's snapshots. Check: `moon run cli:test-files -- --lib command_line::` passes.
- [x] 3.2 End the process in the order of decision 7: start the run after the lock and before the address, set `Ending` from the idle branch, the take-over, and each error, and write the line before the stores shut. In `tests/end_to_end/serve.rs`, test that a managed process outlives its idle time and one without the flag ends, and that an address that cannot be bound leaves its line. Check: `moon run cli:test-files -- --features tools --test end_to_end serve::` passes.
- [x] 3.3 Add tokio's feature `signal` to `Cargo.toml`, and have `serve::run` alone set `Ending` on SIGTERM and SIGINT and read its version first. Test in `tests/end_to_end/serve.rs` that SIGTERM sent to the test's own program, once the listener is on, ends the process it serves with that line and the lock let go. Check: `moon run cli:test-files -- --features tools --test end_to_end serve::a_signal` passes.
- [x] 3.4 Add `commands/serve/lock.rs` with the taking of the lock (decision 6): 250 ms without the flag, and with it the wait, the look at `resident/run`, the one ask of each process, the connection kept open, and the drives that wait. Test with a stand-in holder on a socket and a lock of the test's own, and the wait given by the test: one asked once, a new one asked again, a managed one, a newer one and one with no `resident/run` asked nothing, a build with no version that asks nothing, a holder that never answers, the lock let go within the wait, and one held past it. Check: `moon run cli:test-files -- --lib serve::lock::` passes.
- [x] 3.5 In `serve_with`, take the lock through `lock.rs`, and lead the drives that wait on a thread once the process listens. In `tests/end_to_end/serve.rs`, test in this order that a process without the flag runs and serves a layout, the managed one starts, and it holds the lock within five seconds and answers for the layout. Test too that an event that waited is led by the managed one with no command asking. Check: `moon run cli:test-files -- --features tools --test end_to_end serve::a_managed_start` passes.

## 4. The command

- [x] 4.1 Add `drive/reach.rs` with the table of decision 4 and its words, over `weir_resident::version::reach`. Test each row with a stand-in process on a socket of the test's own, and that a process of protocol 7 and of 8 is asked nothing. Check: `moon run cli:test-files -- --lib drive::reach::` passes.
- [x] 4.2 In `reach.rs`, add what follows a take-over (decision 5): the wait for a service manager's next process, the start of its own, the one ask, another process that answers before its own start, the next one that is older too, a newer version that has run, and the ask of each drive whose event waits. Test each with the wait given by the test and a starter that counts its starts. Check: `moon run cli:test-files -- --lib drive::reach::after_` passes.
- [x] 4.3 In `drive/client.rs`, reach the process through `reach.rs`, keep `managed`, send an ask again only where its line was not written or `ends` came in place of the answer, and hold the store alone with the words where `reach` starts none. Test each scenario of `drive-store`'s two added requirements, with a stand-in process that writes `ends` and one that closes with no line, and that a read ends an older process and starts one. Check: `moon run cli:test-files -- --lib drive::client::` passes.
- [x] 4.4 In `commands/status.rs` and `commands/sync.rs`, reach the process so before `find_or_start`, and start none where `reach` says so. Test the page asked by a newer timber, by an older one, of protocol 8, and where the timber may start none. Check: `moon run cli:test-files -- --lib status::page_` and `moon run cli:test-files -- --lib sync::serving_` pass.
- [x] 4.5 In `tests/end_to_end/serve.rs`, serve 0.50.0 in a thread and have a client of 0.51.0 end it, once with `--managed` and a stand-in service manager that starts the next, and once without. Test that one process answers after, that a publish in progress is read from it, and that an event that waited is led by it. Check: `moon run cli:test-files -- --features tools --test end_to_end serve::a_newer_command` passes.

- [x] 4.6 In `tests/end_to_end/serve.rs`, have a managed process end, a client that never spoke to it record a publish for a synced drive with a starter that serves without the flag in a thread, and the next managed process start as that one takes the lock. Test that the managed one holds the lock at the end, that the client was answered, and that the managed one reads the publish one time. Check: `moon run cli:test-files -- --features tools --test end_to_end serve::a_command_in_the_gap` passes.

## 5. The site

- [x] 5.1 In `site/src/content/docs/guides/self-hosting.mdx`, write how a person runs `timber serve --managed` as a service, with launchd's `KeepAlive` and systemd's `Restart=always`, what an update does, that it takes the place of a program that a command started, what the first update asks of them, and `serve.log` and `resident/` among the state folder's files. Keep that timber's module adds no job. Check: `moon run site:build` passes.
- [x] 5.2 In `site/src/content/docs/guides/integrations/ledgers.mdx`, under "The leader", write that a newer command has an older program end, who starts the next, and that its waiting events go with the next one. Check: `moon run site:build` passes, and `moon run root:lint-biome` passes.
