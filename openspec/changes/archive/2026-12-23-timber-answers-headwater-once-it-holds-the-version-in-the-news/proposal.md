# Proposal

## Why

A tool that moves pins must learn of a new version the moment a channel
moves. Today it reads one repository's status page from timber's serving
process. That page is read for the drive that the repository's checkout
last named, and it can answer before the host's copy of the store holds
the move that the news told of. The accepted decision
`timber-answers-for-a-followed-repository-as-for-the-drives-own@9e6353495091`
gives such a tool one question, which names the drive and can name the
number of an event.
`timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers@79969d1347f7`
puts it on the serving process's socket.

## What Changes

- **One question for a drive.** On `drive-store.sock`, another tool on
  the host, such as headwater, asks for the versions of a drive: every
  repository of it, or one that it names.
- **One answer for each repository.** It gives each channel's newest
  version and when the channel moved there. It gives the versions, each
  with its notes, the channels that moved to it, and the installations
  that run it.
- **It waits for the event that is asked about.** A question can name the
  number of an event of the drive's timber store. timber answers once the
  host's copy holds that event. After 30 seconds it says that the copy
  does not hold it yet, and the asker tries again later.
- **A drive sees its own.** An answer holds only what the asked drive's
  store records, also where one repository is in two drives.
- **It says how fresh it is.** An answer from a copy that is cut off from
  its source says when the copy was last read from it, and why.
- The protocol of the socket takes its next version, 8.

Out of scope:

- **Repositories that the drive follows.** The second half of the
  decision adds them to the same question in the same shape: the fetch
  and the check of a followed move, the list of followed channels, and
  the watch of a channel. It waits on the change that brings timber on a
  host the publisher's answer.
- **headwater's side.** headwater asks the question, and tries a
  repository that was not read again, in a change of its own.
- **The news.** The cloud writes it and millpond hands its number on
  (`a-channels-move-runs-each-source-that-reads-it-within-a-minute`).
- **What starts the serving process.** The question is a read, so it
  starts none (`the-service-manager-starts-each-resident`).

## Capabilities

### New Capabilities

- `versions-question`: the question that another tool on the host asks
  the serving process about a drive's versions, its wait for a named
  event, and the answer's shape.

### Modified Capabilities

None. The commands' asks on the socket, the pages and `timber status`
answer as they do.

## Impact

- `crates/timber-core`: a new module of the answer's types and how it is
  made; `status.rs` gives the versions with what runs each on their own.
- `crates/timber`: the serving process's `commands/serve/`, the socket's
  protocol, and two reads of the store in
  `profiles/drive_store/drive/live.rs`.
- The pages `guides/integrations/surfaces.mdx` and
  `guides/integrations/ledgers.mdx` of the site.
- A command and a serving process of different protocol versions do not
  speak, as at each version before.
- No new dependency, event, table or setting.
