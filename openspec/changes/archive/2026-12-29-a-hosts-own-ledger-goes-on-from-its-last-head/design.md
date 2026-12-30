# Design

## Context

See proposal.md for the motivation. The names below are those of the fix
`a-ledger-that-lost-its-end-is-refused`, which this change builds on.

- `LastHead` (`profiles/domain/last_head.rs`) keeps `last-head.json` in the
  state folder. Its `hold` judges a store's events by weir's
  `Ledger::read_entries` with `Known::Last`, through `goes_on`.
- `LocalLedger` (`profiles/domain/local.rs`) comes to `hold` only with a store
  opened. Three paths pass it by where `exists` is false:
  - `entries` answers no entry;
  - `once` answers none, on which `of_host.rs` says `absent`, and
    `HostKeys::own_domain` says that the host has no domain;
  - `open` marks the store `made`, on which `held` skips the last head.
- `by_a_standing_key` (`timber-core/src/check.rs`) asks `LedgerKeys::unheld`.
  An answer that the host holds no ledger leaves the key to the policy with a
  warning; an unreadable one stops the check. So a revoked key counts again by
  the second path above, and an unreadable ledger is all that core needs.

## Goals / Non-Goals

**Goals:**

- One judgement of a ledger against its last head, for a ledger that is
  shorter, emptied or gone.
- One place in `LocalLedger` that every path to an absent store passes.

**Non-Goals:**

- A change in `timber-core`, in a seam or in the last head's file. The file
  keeps no list of revoked keys: it is a head, and the ledger is the history.

## Decisions

1. **The absent store is judged where it is found.** `LocalLedger` gets one
   private function that `entries`, `once` and `open` call where `exists` is
   false, before a folder is made. It asks `LastHead` for a new answer,
   `gone`: nothing where no head is kept, and the refusal otherwise. `open`
   calls it too, so an append writes nothing. The alternative, a check in each
   caller such as `of_host.rs` and `HostKeys`, leaves the next caller open.
2. **`gone` goes through `goes_on` with no events.** weir's reader then says
   `AnotherDomain` with no first entry found, as it does for an emptied store,
   so no second reader judges the ledger. `goes_on` takes whether the folder is
   there only to choose the words: "it is not there, and timber last read 5
   entries of it: entries 1 to 5 are missing".
3. **The refusal has its own way on.** `as_it_is` tells a person to move
   `last-head.json` away and to revoke again, which needs a ledger. With the
   ledger gone and no backup, there is none to revoke in. So the words name
   `timber init --key <file>`, and moving `last-head.json` away for a computer
   that is to have no ledger. They say first to take each revoked key out of
   the policy, since without the old ledger the policy alone says whether such
   a key counts.
4. **`timber init --key` alone begins a ledger anew.** The rule lets a person
   begin a new ledger once the old one's folder is moved away, and timber
   cannot tell a folder that was moved from one that was lost. A
   `LocalLedger::beginning()` marks the ledger of an `init` that names
   `--key`. For it, an absent store is no refusal where `ledger/host/` of the
   data folder is not there either. Where that folder is there, a part of the
   old ledger's folder is left, and it is refused as for any other command. The
   alternative, that a person also moves `last-head.json` away first, asks two
   steps for one intent and goes against the scenario "A new ledger" of
   `domain-ledger`.
5. **A last head that does not read refuses `init` too.** Taking it as none
   breaks the rule, and the refusal names the file to move away.
6. **What `init` says goes through the ledger's `say`.** The append of the
   first entry says it, after the store took the entry and before the new head
   is kept, so a run that a person broke off at the touch has said nothing and
   changed nothing, and a second run has nothing to say. It reaches standard
   error, where `init` gives the ledger's other words. The words name the old
   ledger's entries, that nothing signed before counts in the new one, the
   pins to change, and the way back: put the folder back and move
   `last-head.json` away.

## Risks / Trade-offs

- [A computer whose folder was removed on purpose is refused until a person
  acts] → The refusal names both ways on, and each is one step.
- [`ledger_local` is read before an account's copy, so a gone ledger refuses
  the check of an account's key too] → A ledger that lost its end does so
  already, and an attached computer's own ledger still proves what was signed
  before the attach.
- [A test that gives one folder as data and state, as `folders(path)` does,
  loses the last head with `ledger/host/`] → The tests of a gone ledger use
  `apart`, or delete the store's folder alone.
- [A person runs `init` by habit after a loss] → A new ledger begins, and the
  words say how to go back. The old folder is not touched.

## Migration Plan

Nothing is moved or converted. A computer that keeps no last head behaves as
before. To go back, install the version before: it reads the same files.
