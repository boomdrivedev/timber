# Design

## Context

See proposal.md for why. `prune` in `crates/timber-core/src/prune.rs` asks
`named_in` (`named.rs`) what each branch's newest landing names, lists the
store's cache entries, and removes each by its build identity at the digest
listed. The listing leaves `cache/runs/` out.

Two proposed versions in Boom give the behavior:
`prune-removes-each-cache-entry-once-its-keeping-time-has-passed@6c4690867d83`
and `only-prune-removes-from-the-store-and-only-cache-entries@bc49898390aa`.
Until they are accepted, this change departs from the accepted ones in two
points: a removal in `cache/runs`, outside the build profile's repository
(`@582fd79ac44e`), and what is kept, which is by the results that a landing
commit names and no longer by its verdicts alone (`@2ed70f865fa7`). The path
is tried in the playground first, as in
`a-release-takes-the-signed-result-that-its-landing-names`.

```mermaid
flowchart TD
  landed["the revision is landed, the policy gives the keeping time"] --> newest["newest landing of each branch"]
  newest --> recent["landings within the keeping time,<br/>from every branch and tag"]
  recent -->|"clone not whole, remote silent"| stop["nothing removed"]
  recent --> read["read each named result once"]
  read --> list["list the entries and the results"]
  list --> named{"named?"}
  named -->|yes| keep["kept"]
  named -->|no| time{"time passed?"}
  time -->|no| keep
  time -->|yes| remove["removed, only at the digest and moment listed"]
```

## Goals / Non-Goals

**Goals:** what is kept is decided in the core from plain values. Git stays
in the landing profile, and the check of the date is one act with the removal.

**Non-Goals:** a dry run; a prune that timber starts itself; a repair of a
lost result.

## Decisions

1. **One new question to the landing: `naming_since(since)`.** It answers
   each landing commit dated after `since` that names signed results, newest
   first, as its revision, its date and its results. The moment is the
   landing commit's committer date. `since` is the prune's moment less the
   keeping time, so 30 days follows the policy's own number, and no second
   number exists. The answer is empty where there is none. It has no copy as
   last fetched: where the remote does not answer, it is unreadable in the
   remote's words. Not a wider `newest`, which the carry after a move asks
   too.
2. **Sluice reads it from every branch and tag of the remote**, whose objects
   `Remote::brought` fetches, or from the repository's own where no remote is
   bound. The walk takes every parent, not the first alone: a landed bolt's
   own landings are on the second parent. `commit.rs` gets the date into
   `line_format`, and one pure function over the line picks the commits
   after `since`. git's own `--since` is not used, since it stops at the
   first older commit. A line that is in no form of sluice's names nothing,
   and the commit's other lines count, since what is written on another branch
   stops no prune. Where it is the pruned branch's own newest landing, the
   prune is refused by what that landing says of its results.
   A tag that names no commit is passed over.
3. **The same question refuses a clone that is not whole**, so nobody else
   that reads a landing is refused. One helper in `profiles/landing` serves
   both profiles, in this order:
   - shallow, by `git rev-parse --is-shallow-repository`
   - partial, by `extensions.partialClone` or a `remote.<name>.promisor`
   - a branch missing. With a remote bound, the branches are the remote's
     listing, and each is brought into the clone before the answer, so a
     clone of one branch is made to hold them, and a branch that cannot be
     brought is unreadable. With none bound, the landing reads the
     repository's own branches, so each branch that a remote of the
     repository lists has to be there by name and hold the remote's head;
     else it is refused, naming the branch, the remote and `[landing]`
     `remote`. This is the case where a clone of one branch would else
     remove what it does not see.

   Not a refusal of each clone that lacks a remote-tracking branch: a branch
   made after a job's checkout would stop the prune, though the landing reads
   it from the remote.
4. **Prune asks `newest`, then `naming_since`, then reads.** `newest` first
   keeps today's answer for a remote that is silent, with the time of the
   copy. A landing that is made between the two is in the second.
5. **A result that a landing names is read by its hash and the landing's
   form alone.** Bytes that do not give the hash, or that do not read, stop
   the prune. What the line says of check and system is the release's to
   judge. Every check in the result counts, so `named.rs` takes its builds
   and files from the whole result and not from `results::all`. Each hash is
   read once, however many landings name it.
6. **A named result that is gone is said, not refused.** Its files are
   unknown, and a release of it refuses whatever prune does. A refusal would
   stop every prune until the landing is older than the keeping time.
   `Pruned` gets `lost`, each with check, system, hash and landing; the exit
   does not change for it.
7. **A result that no such landing names stays by its own date**, and so do
   its files, each by its own. Its files were pushed just before it, so they
   can go one prune earlier. No landing can ask for it then: a pass answers
   for 7 days, and `timber check` refuses less than 14 days of keeping.
   Reading every result in the store to close that gap costs a request each.
8. **A result is listed as `runs/sha256-<hex>`,** what its name has after
   `cache/`, as each entry is. So `cache_entries` and `remove_cache_entry`
   keep their shape for the wrappers, and `Pruned`'s JSON keeps `build`. Not
   a second pair of operations, which every stand-in would have to pass on.
   A tag in `cache/runs` of another shape is listed unreadable, so it is
   never removed.
9. **`remove_cache_entry` takes the listed `Pushed`**, the digest and the
   moment, in place of the digest. The registry reads the tag's manifest
   right before it deletes that manifest by its own digest, and a later push
   writes another manifest, so nothing of a later push can go. The layout
   compares under its lock. Not a second read by the core, which leaves a
   gap. Another moment at the same digest is the new refusal
   `Why::PushedAgain { at }`, which prune answers as the fate `pushed_again`,
   kept, with exit 0. Another digest is `NameAt`, as today.
10. **`Fate::Named` gets `landing`,** the newest recent landing that names the
    entry, only where no branch's newest does. One is enough: hundreds of
    landings name one result.

## Risks / Trade-offs

- [GitHub's registry may answer a repository `cache/runs` that was never
  pushed with a refusal and not a 404] → Prune then removes nothing and gives
  its words. The live test asks it once by hand.
- [A bad line in one recent landing stops prune until it is older] → Nothing
  is removed on a guess, and the answer names the commit.
- [A commit's date is the leading host's clock] → As with the push moment, a
  skew moves the end by the skew.
- [More requests: one for each result listed, and one read for each hash
  named] → On a schedule, off a landing's path.

## Migration Plan

The token of a prune job needs to delete in `cache/runs`: on GitHub's
registry the admin role on that package; ECR's example policy covers it. A
landing from before the first line is kept by its verdicts, as today. Going
back to an older timber removes no signed result.
