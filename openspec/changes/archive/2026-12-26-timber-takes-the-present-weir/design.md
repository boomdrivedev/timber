# Design

## Context

See proposal.md, Why. `Client`
(`crates/timber-command/src/profiles/drive_store/drive/client.rs`) is a
command's one way to its drive's store. Each act goes through its
`ask`, which takes a way to the store, the serving process or the store
alone, and keeps it until the command ends. `let_go` drops the way, but
not in a job, and the next act takes one again. The core calls it at one
point, before an apply's target applies.

A publish, a follow and a promote read and write the store all through
their work, between the build, the signatures and the registry's calls.

This was tried in a scratch copy with the pins below. Every library test
of `timber-command` passes, 1,278, with only the edits that this design
names. `nix:typecheck`, `nix:test`, `root:lint-cargo-deny` and
`verify:module` pass. Of the 20 end-to-end tests whose names hold `serve`,
18 pass. The other two fail on this change's base too, in each of six
runs: `serve::a_process_ends_idle_and_one_a_service_manager_started_does_not`,
and, beside the others and not alone,
`cargo_served::a_consumer_with_no_lockfile_builds_from_the_hosts_process_holding_the_newest_crates_a_move_reached`.
They are not this change's work.

## Goals / Non-Goals

**Goals:**

- No publish, follow, promote or qualify outside a job holds the store
  through a call that can wait.
- One build holds one revision of each weir and LiveStore crate.

**Non-Goals:**

- One held moment that spans a read and the write that rests on it. The
  chain's append already checks the head it was given.

## Decisions

### 1. The client lets go after each act, for four commands

`Client` gets a switch, off by default, that `clone` and `for_root`
carry. With it on, `ask` calls `let_go` once the act is answered or has
failed. `bind_in` turns it on for `For::Publish`, `For::Follow`,
`For::Promote` and `For::Qualify`, which reads the store and then runs
`sluice check`. `let_go` already does nothing in a job.

An apply tells each tool of its deploy, such as Jira or GitHub, over the
network. The core lets the store go before each tell and each tool's
opening, and no tool's code opens the drive's store.

- Not taken: calls of `let_go` in the core before each build, signature
  and registry call. There are many such points, several in functions
  that apply shares, whose test fixes the order of its let-gos, and one
  point missed holds the store again.
- Not taken: the switch for every command. The brief names a publish, a
  follow and a promote, a qualify asks another program for work, and apply
  keeps its own points.

### 2. weir at `f107dcc8`, LiveStore at `edeedc8a`, sluice at `76b5facd`

| crates | revision |
|---|---|
| every `weir-*` | `f107dcc803e152a323a99ec2b5c2397ef47299c4` |
| `livestore`, `livestore-schema`, `livestore-sync` | `edeedc8a6522c08229500c429f71e0ccf4d11b4f` |
| `sluice-core`, `sluice-seams` | `76b5facd39538a5cb0f873d172210d3ea64b36f6` |

`timber-verify` names `weir-cadence` to read a channel's `check_schedule`,
at the same revision. It parses the schedule alone, so what weir changed
in when one is due, where a zone's clock changes, reaches nothing here.

`weir-resident` now takes `weir-decide`, and through it `weir-delivery`,
`weir-capture`, `weir-policy` and `weir-cadence`, which `sluice-core`
takes too. All are at version `0.0.0`. Nix's `importCargoLock`, by which
the flake vendors the crates, finds a git source's hash by name and
version, so two revisions of one of them leave a source with no hash.
Tried with weir at `6d8c5e7f` beside sluice's present pin, `nix:typecheck`
and `nix:test` fail so, and `nix:typecheck` is in every gate. So weir and
sluice's weir are one revision.

No commit of sluice names `6d8c5e7f`, weir's newest main. sluice's main
names `f107dcc8`, as flume's does. The one landing between the two, #239,
changes `weir-tree` alone and adds `RightEdge`, which timber does not
call. Both name LiveStore at `edeedc8a`.

- Not taken: weir at `6d8c5e7f`, for the reason above.
- Not taken: a `[patch]` in `Cargo.toml` that gives sluice's crates another
  weir. Cargo refuses a patch to the same source, and
  `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`
  refused such patches for LiveStore.
- Not taken: another way to vendor in the flake.
  `a-tools-flake-takes-each-git-dependency-from-its-lock` binds the one
  there is.

`nix/git-crates.nix` takes these hashes of the trees:

| source | hash |
|---|---|
| weir | `sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=` |
| LiveStore | `sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=` |
| sluice | `sha256-Dw71y1bYngG2TJgUaqO3H+/4av7j7TRw7pb5kMW1sq8=` |

Its entries are the 28 git packages of the lock. `sluice-events`,
`weir-decide`, `weir-duration` and `weir-words` are new.

### 3. What weir's API asks of timber

| weir | timber |
|---|---|
| `Spoken.names` in place of `versions` | `SPOKEN` is the generated `events::NAMES` |
| `OpenStore::leader` is private | rows by `tables()` and its `rows(sql, &[])`; `head` in `commands/serve/drive_store.rs` by `log()` and its `sync_state()` |
| `CloudSync` has `facts_refusal`, `head_refusal` and `proof` | each test's value gives `None` |
| `KeyStore::read` takes a halt and answers a boxed future | `HostCredentials` and the four `NoKeys` stand-ins of the tests |
| `credential_store` takes the child call that runs its program | decision 4 |
| the generator's Rust reads by `Event::read` and makes by `Event::write` | the events written again; decision 6 |

The committed events are written from the schemas already pinned, by
`weir_schema::generate`. The shell has no `weir` program, so a scratch
example of `timber-command` calls it and is deleted before the commit.

### 4. The host's key is read by a child of the serving process

Only `timber serve` syncs through `host.toml`, so only it reads the
host's key. `HostCredentials` holds timber's state folder and a
`tokio::sync::OnceCell` of `weir_resident::children::Children`, owned at
the first read on the serving process's runtime, with a limit of 1. One
`Children` for the process matters: a second owner in one process takes
the first's running children for its own. `keep` answers an error, since
flume keeps the key and timber never does. `Accounts::at` takes the state
folder beside the accounts folder; its callers in the client and the
binding only ask which account names a drive, and own nothing.

- Not taken: `Children` made when the serving process starts. A process
  with no synced drive needs none.

### 5. The fields that timber names to weir

weir refuses a commit with an event that holds a secret, a mixed run of
32 characters or more, or a path of the computer, in a field its tool
does not name. `open` gives `Opening.fields`:

- `repository_names`, for every store: a mixed run there is no secret,
  and only a path under a home, a temporary folder or a volume is one.
  - the envelopes, `v1.Published /link/envelope`, `v1.Promoted
    /envelope`, `v1.Reported /envelope` and `v3.PolicySigned /envelope`.
    An envelope is the base64 of its JSON, a mixed run that a field
    not named would be refused for.
  - each field that holds a repository's own name: branch, tag,
    component, channel, installation, version, the last tag of the
    notes, the store, and in `v3.Declared` `after`, `boundTo`, `address`,
    `appliedBy/name`, `approvers`, `require/*/check`,
    `require/*/installation` and `require/*/signers`; in `v3.Refused` the
    source's profile and the words too.
- `paths`, only for a store opened with neither a `host.toml` nor a
  job's sync, since weir refuses an opening that names one and can sync:
  `v1.Published /store` alone, which names a layout's folder. It is never
  cleaned: apply, promote, follow, verify, status and the versions page
  read it back to open the store that holds the version.

A synced drive's `Published` never names a layout. A job writes the
registry that its trade names, and an attached host refuses a publish for
an account's drive before it writes
(`timber-binds-the-registry-of-the-checkouts-drive`). Three files of
tests publish to a synced store with a layout named, so they name a
registry.

A refusal's profile and words can name a checkout's folder.
`LiveDriveStore::record` gives them to `weir_words::clean`, weir's own
stand-ins, which always pass its check, in every store: a drive that is
local today and joins a cloud later sends its whole history, so a path
kept in for now goes out then. No reader opens anything by them. The
command prints the refusal as the core answered it.

- Not taken: leaving them as they are. weir would refuse the event, and
  the refusal would go unrecorded.
- Not taken: stand-ins only where the store syncs, for the reason above.

### 6. A read passes over what its version lacks

`Event::read` leaves out a property that the event's version lacks and
holds the rest to the version. `Event::write` and the store's check
refuse one. So timber reads a store in which a newer timber wrote a
version that grew (`a-released-schema-version-only-grows`). The test
`gate_outside_version_3_is_refused` holds version 1's refusal by
`Event::write`.

### 7. One test is new

`a_version_in_a_layout_named_with_a_tilde_is_found_from_another_folder`
publishes into a layout that the bindings file names with a `~`, and
holds status and an apply, run in another clone, to finding the version.
The existing tests hold the rest.

`a_file_with_no_drive_store_keeps_the_chain_in_the_drives_store_and_reaches_no_remote`
binds a command and reads the store. For each of the four commands, it
gets a second binding that reads while the first stands. Tried, that
passes with the switch on, and with it off fails after the 30 seconds'
wait. The client's test of `let_go`, the one of a
job, and the two of a refusal's record get the same kind of line. Two
other tests change for their own reasons: the conformance rig's wait makes
its sleep inside the runtime, since the sync now fails later than the
first look, and `the_revision_named_is_the_one_the_build_takes` lists
`sluice-events`.

## Risks / Trade-offs

- [Each act opens the store again] → Measured in the scratch copy, an act
  takes 5 to 9 ms with 20 publishes in the store and 11 to 12 ms with
  200, beside 0.4 and 3 ms where the store is held. The commands wait
  seconds on their registry.
- [Two commands' acts interleave] → A chain's append names the head it
  rests on, and the drive store refuses it, naming the new head, where
  another came first. That is how two commands meet through the serving
  process today.
- [weir's newest main is one landing on] → A later move of the pin takes
  it with the sluice that names it.
- [A store with no backend that an account later attaches holds the
  folders of its layouts, and the paths of refusals recorded before this
  change] → weir checks an event at its commit alone, so they go out with
  its history. A reader needs a layout's folder to find its versions.
- [`timber check` reads `.config/sluice.toml` by a newer sluice] → Its
  tests pass unchanged, and a refusal names the revision.

## Migration Plan

The store's files stay where they are. weir builds the tables again from
the log, since they name another build. Going back is the commits'
revert: no event has a new form.
