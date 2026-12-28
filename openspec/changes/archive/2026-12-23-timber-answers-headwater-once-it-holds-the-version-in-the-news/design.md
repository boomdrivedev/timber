# Design

## Context

See proposal.md for the motivation. Both sources stand at the versions the
proposal cites, each its newest accepted one.

What is there today:

- `commands/serve/drive_store.rs` holds `Leading`, which leads one
  `OpenStore` for each drive, each behind one lock, and serves
  `drive-store.sock`. Each line is an `Asked`: a drive, a repository with
  its roots, and one of the drive store's operations.
- `profiles/drive_store/drive/live.rs` answers those operations for one
  repository. Nothing answers which repositories a drive has, or which
  channels a repository has: a reader takes the channels from the policy
  at the landed head.
- The status page at `/<owner>/<name>/status.json` binds the checkout
  that the host's file names, and reads the drive that the file's entry
  names. The file holds one entry for each repository, so a repository in
  two drives is read in the last one named.
- `timber_core::status` gives each publish with its notes, rendered from a
  history. `overview` adds to each version the installations that run it,
  from reports counted under the policy at the landed head.
- weir's `SyncHealth::Cloud` gives `heads.copy`, the number of the last
  event of the object that the tables hold, and `caught_up`.

## Goals / Non-Goals

**Goals:**

- One question whose answer a tool outside timber can read with no code
  of timber's.
- Heads that need the drive's store alone, so a repository with no
  checkout, or a landing that cannot be reached, still gives its channels.
- Isolation that comes from what the code can reach, not from a filter.
- A shape that a followed repository's answer can fill later, with no
  second form.

**Non-Goals:**

- A new operation on the drive store's seam. The commands do not ask this
  question, so the fakes and the seam's suite stay as they are.
- A command that prints the answer. `timber status` is a person's read.
- The three calls that each resident will serve for its store's events
  (`each-resident-serves-its-stores-to-a-caller-on-the-host`). weir makes
  those for every tool.

## Decisions

### D1. The question is a line of its own on the drive store's socket

```json
{"question":"versions","drive":"d1","repository":{"owner":"acme","name":"app"},"event":42}
```

`protocol.rs` gains `Question`. `Leading::serve` reads a line that is an
object with the member `question` as one, and any other line as an
`Asked`. A question goes to a new module, `commands/serve/versions.rs`.

The answer is written with `answer_json`, the form of every `--json`
answer, since its reader is not timber. The commands' answers keep their
own form.

`PROTOCOL` becomes 8: a serving process at 7 answers the question as an
ask that does not read. A command still speaks only its own version. The
question's form stays in each later version, so another tool takes 8 or
later, and does not break at each new version of the socket. The comment
at `PROTOCOL` says so. Where another change took 8 first, this one takes
the next number, and the spec's number moves with it before the archive.

- Not taken: an `Ask` variant. An `Asked` names a repository and its
  roots, which this asker does not know, and its answers are the seam's.
- Not taken: a path on port 7420. The decision puts the question on the
  socket, which has the permissions of the state folder. An HTTP answer
  is open to every process on the computer.

### D2. The answer's shape

```json
{"answer":"ok","value":{"drive":"d1","repositories":[{
  "repository":{"owner":"acme","name":"app"},
  "read":"source",
  "channels":[{"component":"lib","channel":"next",
    "head":{"answer":"ok","value":{"version":"0.2.0","index":"sha256:…","moved_at":1767225602}}}],
  "versions":[{"component":"lib","version":"0.2.0","index":"sha256:…","tag":"lib-v0.2.0",
    "moves":[{"channel":"next","moved_at":1767225602}],
    "notes":{"answer":"ok","value":"…"},
    "runs":{"answer":"ok","value":[{"installation":"site","converged_at":"…","at":1767225700}]}}]}]}}
```

The types and what fills them go into a new core module,
`timber-core/src/versions.rs`. It takes a repository's publishes, its
channels as `channel()` reads them, and the notes and runs, and it reads
no socket, clock or file. `read` is `timber_seams::Read` as it
serializes. `moved_at` is the promotion's `at`.

A version's `moves` replace the channel's chain. Two readers need them:
the merge check asks whether a channel ever held a pin, and a bump reads
the notes of each version that a channel held since the pin. A follower
reads the same fact from a version's own file, so the shape fits both
kinds of repository. The chain's claims, askers and policy revisions stay
in `timber status`.

A version is known by its component, its version and its index. Moves of a
version that no publish names give an entry with no `tag`.

- Not taken: `timber status`'s own JSON. It holds the whole policy and
  every chain's claims, which no follow gives, and it is unreadable as a
  whole where the landing is.
- Not taken: channels that the policy declares and nothing moved. The
  list would need the landed policy, and such a channel has no newest
  version to give. An asker reads a missing channel as one with no
  version.

### D3. The store answers the heads, and the checkout the notes and runs

For each repository, `commands/serve/versions.rs` does this in order:

1. It finds the checkout that the host's file names, whatever drive the
   entry names, and binds it for the drive that was asked about, through
   a new `Host::bind_of(checkout, command, drive)`. `bind_for` calls it
   with the entry's drive, as now.
2. It puts a drive store over `Leading` for that drive in the binding's
   seams, in place of the client that would ask this process over its own
   socket. This store answers reads, and refuses `append` and `record`.
3. It hands that store the repository's roots from the landed record, so
   a repository that moved is read across its names. Where the landing
   or the record cannot be read, it reads the one name.
4. It reads the channels, then each chain, then the publishes. In that
   order, a version that lands between two reads is never a head that the
   versions lack.
5. It takes the notes, and what runs each version, from
   `timber_core::published_versions`, a function taken out of
   `overview`: `status` with `where_each_runs`. It renders nothing of its
   own, so the change that puts the notes in the publish record alters
   that one function, and `timber status`, the pages and this answer move
   to it together.

With no checkout, or a binding that fails, steps 1 to 3 and 5 give their
answer as each version's notes and runs, through `never_absent`, and the
heads stand.

**A departure.** `published_versions` renders a version's notes again
from the commits that its publish names. That departs from
`a-versions-notes-are-rendered-by-the-version-rules-tool@990a3f831b04`,
under which each surface shows the notes that the publish record carries.
The reason: no record carries the text yet, and each surface renders
today. The departure ends for all of them when the record carries it.

Notes have three answers, now and then: the text, also where it names no
step; `absent`, where the version has none, as one offered before records
carried them; and `unreadable`, with why, where the render or the read
fails. A refusal or an absence on the way of a render is `unreadable`.
A version whose publish the store does not hold has unreadable notes.

Two reads are new in `live.rs`: the drive's repositories, from
`publishes` and `promotions` together, and a repository's channels across
its roots, from `promotions`. Both are inherent, not the seam's.

The store's lock is held for each read and never while notes are rendered
or a landing is asked, so a long answer holds back no command.

- Not taken: only a checkout whose entry names the asked drive. A
  repository in two drives would lose its notes in one of them each time
  the other is used. The notes are made from commits that the asked
  drive's own events name.

### D4. What may be reached is one drive's

The question's code gets one `DriveId`, and each read goes through the
store that `Leading` holds for it. No function of the module takes a
repository's rows without it. The host's file gives a checkout's path
alone. The absent answer for a repository names the asked drive and never
looks in another.

The rule holds for every input, so one property test proves it
(`a-rule-over-every-input-is-one-property-test`): records are made for
two drives, some for a repository of both, and each answer is compared
with the answer of a host that holds that drive's records alone.

### D5. The wait looks at the copy's head

A question has one deadline, 30 seconds after its line was read. The
opening of the store counts in it, so `led` takes the deadline as an
argument, and a command's ask gives `now + WAIT` as today. `Leading`
holds the length, which a test makes short.

The wait is a loop: take the lock, read the head and whether the store
can be read, let the lock go, and look again after `LOOK_EVERY`, 25 ms.
It ends when the head is at the event or past it and the store can be
read, or at the deadline. The head is:

| Store | Head |
|---|---|
| synced | `heads.copy` of its health |
| no backend | the leader's local head |

`heads.copy` counts only the object's events. An event of this host that
waits to go has a number too, and gets another when the object takes
other events first. The news names the object's number, so a waiting
event must not stand for it.

The store must also be readable, because a copy that was never read from
its source would else hold the event and answer unreadable a moment
before it catches up. A copy that was read before is answered as last
read, with the sync's words.

- Not taken: `OpenStore::caught_up`. It waits for the head that the
  object had when the sync connected, which can be before the event.
- Not taken: a watch on the leader. The tables follow the leader a moment
  later, so weir's own wait looks again on a timer too. The loop runs only
  while a question waits, so an idle host does nothing.

### D6. The words of an event that is missing

The answer is unreadable. Its `what` is `event 42 of the store timber_d1`,
and its `said` is `this computer does not hold it yet: its copy holds
events up to 41. Ask again later.` Where the sync is not connected, or
has a last error, those words stand before the last sentence. It names no
length of the wait and no repository. A copy with none of the object's
events says `its copy holds none of the store's events`.

The asker needs no other mark: it treats every answer that is not `ok` as
a repository that was not read, and asks again.

### D7. A drive that this host does not know

Before it opens a store, the question looks for the folder
`stores/timber_<drive>` and for a `host.toml` that names the drive. With
neither, it is absent, and says that this computer keeps no timber store
for that drive. The commands' asks open a store as before, since a first
write needs one.

### D8. Where the decisions stand

These decisions are this change's own. The rules that bind other work are
the accepted claims that this design names, so nothing is proposed to
Boom.

## Risks / Trade-offs

- [A question about a whole drive renders the notes of every version of
  every repository] → An asker that wants one repository names it, and
  the page of a repository costs the same today. No lock is held
  meanwhile.
- [The landing is asked for each repository, and its remote can be slow]
  → It is needed for the roots and `runs` alone, and the landing's own
  bounds hold. Its failure leaves the heads and the notes.
- [`Leading` opens a store under the lock of its map, so a store that a
  command holds alone keeps a question about another drive waiting] → It
  is so for every ask today, and lasts at most as long as that wait.
- [No serving process runs, and the asker gets no answer] → The question
  is a read, so it starts none. The asker counts the repository as not
  read and tries again.
- [A version whose publish is not in the store has no notes] → It is
  given with its moves and says why. `timber rebuild` records the publish.

## Migration Plan

The question is new, and nothing asks it before the host's timber holds
it. A tool reads the `hello` first, and asks where the protocol is 8 or
later. A serving process of the version before ends when idle, or is
restarted with the update, as at each new protocol. To go back, install
the version before: no event, table or setting changed.
