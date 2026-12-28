# Design

## Context

See proposal.md for why. The change rests on the four accepted claims
the brief names,
`the-ledger-is-a-signed-chain-held-behind-a-seam@ffc8ba7da52b`,
`the-ledger-holds-one-promotion-claim-per-event-in-timbers-store@ede5c5489f9e`,
`a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved@93946c0f03dc`
and
`each-promotion-of-one-act-is-appended-after-its-own-predecessor@2c424e46484c`,
on the term `ledger@bd1e88a8e3d3`, which says that "ledger" for timber's
chain of promotions breaks it, and on boomdrive-design's naming ruling,
`the-trust-domains-ledger-is-the-module-domain-and-the-promotion-chains-seam-is-the-keeper@8efa34aa5f6b`
(proposed, waiting on the person), which names this change: the
promotion chain's seam moves from `timber-seams/src/ledger.rs` to
`keeper.rs`, and the word `ledger` leaves the keeper's code, names and
comments, except where a comment cites a claim by its name.

What the claims ask of the chain already holds. Each move appends one
`Promoted` event, signed by whoever made it and naming its
predecessor's digest, in one commit of the store's leader
(`timbers-keeper-appends-a-promotion-in-one-commit-of-its-stores-leader@3c59f8d8b913`);
the append comes before the attach and the name's move; nothing removes
an event; a channel's name is `channel/…` by `channel_name`. The specs
call the seam the keeper in its contract, but "the ledger" in some
sixty requirements elsewhere.

The code holds the word in about 1,150 places:

- `crates/timber-seams`: `ledger.rs` (the trait `Ledger`, the body
  `Promotion`, `Chain`, the records), `Seam::Ledger`, displayed
  `ledger` and serialized `ledger`, `Seams::ledger` and `Left::ledger`
  in `bind.rs`, `arbitrary.rs`, and the table of seams in `lib.rs`.
- `crates/timber-fakes`: `ledger.rs` (`FakeLedger`, `LedgerOp`,
  `LedgerState`), `lib.rs`, `roots.rs`.
- `crates/timber-core`: `src/ledger.rs`, the promotion's code
  (`promote`, `record_signed`, `moved`, `Kept`, `kept`, `mirror`,
  `channel`, `ledger_source`), callers in fourteen other modules, and
  `tests/core/ledger.rs` with callers in the other tests.
- `crates/timber-conformance`: `seams/ledger.rs` (`LedgerRig`, group
  `ledger`), `lib.rs`, `fakes.rs`, `statement.rs` ("B.8 The ledger",
  the statement's heading), the core groups, and the suite's tests
  (`FakeLedgerRig`, `KeptLedgerRig`,
  `the_fake_ledger_keeps_the_ledgers_contract`,
  `the_core_follows_the_ledger_over_the_fakes`).
- `crates/timber`: the profile folder `src/profiles/ledger/drive/`,
  whose struct `Keeper<'a>` in `keeper.rs` is the keeper over one open
  store and whose generated `events/v1.rs` holds `SourceSeam::Ledger`;
  the folder's path in `moon.yml`'s `schema-generated` inputs, in
  `examples/schema-generated.rs` and `examples/schema-generated/check.rs`,
  and in `treefmt.nix`'s excludes; `bindings/` (`[ledger]` refused,
  `NoLedger`, `bound_ledger`, `left_ledger`), `commands/` (among them
  `promote.rs`'s "the ledger holds the move, and the store did not
  follow:"), and the binary tier's tests.

A `Refused` event's source names its seam by the schema's enum, read
and written by a JSON round trip of `Seam`. The serving process speaks
protocol 4 over `keeper.sock`, and a command that finds another
protocol answers unreadable. `Why::NotHead { head }` names only the
head. `Kept::bring` appends the walked chain with `?` on each append,
so it stops at the first refusal and leaves the appends before it.

## Goals / Non-Goals

**Goals:**

- One word for each thing: the promotion chain, or a channel's chain,
  for the records; the keeper for the seam that holds them; `ledger`
  for the trust domain's signing tree alone.
- A refused append, and so a move that stops part way, names the
  promotion that stopped it.

**Non-Goals:**

- No behavior of a move changes but the words of its answers and the
  refused promotion they name. No event, schema file or table changes.

## Decisions

1. **The words.** A record is the promotion chain, or a channel's
   chain; the seam that holds it is the keeper, as `seam-contracts`
   already names it. "The ledger's words" are the keeper's words; "held
   by the ledger" is held in the promotion chain; "the ledger seam" is
   the keeper. Not taken: "the chain store" or "the promotion store",
   which no claim names.

2. **The code's names.** In `timber-seams`, `ledger.rs` is `keeper.rs`,
   the trait `Keeper`, `Seams::keeper` and `Left::keeper`, and
   `Seam::Keeper`, displayed and serialized `keeper`. In `timber-fakes`,
   `keeper.rs`, `FakeKeeper`, `KeeperOp`, `KeeperState`. In
   `timber-conformance`, `seams/keeper.rs`, `KeeperRig`, the group
   `keeper`, `FakeKeeperRig`, `KeptKeeperRig`,
   `the_fake_keeper_keeps_the_keepers_contract`, and
   `the_core_promotes_over_the_fakes` for the core's promotion group. In
   `timber-core`, the promotion's module is `promotion.rs`, the name of
   its conformance group, and its tests are `tests/core/promotion.rs`;
   `ledger_source` is `keeper_source`. In `timber`, the profile folder
   is `src/profiles/keeper/drive/`, and its struct `Keeper<'a>` is
   `StoreKeeper<'a>`, so the seam's trait keeps the name; `NoLedger`,
   `bound_ledger` and `left_ledger` are `NoKeeper`, `bound_keeper` and
   `left_keeper`. A test named for the ledger takes the keeper where it
   means the seam and the chain where it means the records. Not taken:
   naming the core's module `keeper`, which is the promotion's code and
   not the seam's.

3. **Where `ledger` stays.** A claim's name, cited as it is. The
   statement's heading `B.8 The ledger` in `statement.rs`, with a
   comment that it is the statement's own heading, as `A.7` has. The
   `[ledger]` table, its file `wrong/a-ledger-table.toml` and its
   snapshot, `services.timber.settings.ledger` in `nix/`, and the ref
   `refs/timber/ledger/`: the old names that timber still refuses or
   still never writes. The schema's `ledger` (decision 4). Everything
   else of the code, the plugins, the site and the README that means
   the chain loses the word. Where the site or the README means the
   trust domain's ledger of keys, such as the landing page's
   `Offboarding`, `NoCloud`, `Close`, `Ownership`, `People` and
   `routes.ts`, and the thin center's "signed ledger", the word stays.

4. **The store keeps its word for the keeper's seam.** Version 1's
   `SourceSeam` keeps `ledger`. The drive's profile maps `Seam::Keeper`
   to `SourceSeam::Ledger` and back by a function of its own, in place
   of the JSON round trip that would now fail, so an event written
   before reads as the keeper's and a new one is written as before.
   This departs from the naming ruling for the generated variant
   `SourceSeam::Ledger` alone, which weir's generator writes from the
   schema's literal and the store's events already hold. Not taken: a
   `keeper` literal added to version 1 in place, which the cloud,
   checking each pushed event as it speaks version 1, would refuse until
   its set took it; and a version 2, which the cloud defines
   (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`)
   and which no change plans.

5. **A refused append names its promotion.** `Why::NotHead` is
   `{ head: Option<Digest>, promotion: Digest }`, the digest of the
   envelope the append was given, worded "the promotion `<p>` is not
   after the head, which is `<head>`" or "the chain is empty, so
   nothing is its head, and the promotion `<p>` names a predecessor".
   The drive's profile and the fake fill it. The core passes it on
   unchanged, so a walk that stops at a walked claim names that claim,
   and a move's own append names its own claim. Not taken: the core
   wrapping the keeper's refusal with the promotion it gave, which every
   caller would have to repeat, where the seam's refusal is checked once
   per profile by the keeper's group.

6. **Protocol 5.** `Seam`'s JSON word and `Why::NotHead`'s fields both
   cross `keeper.sock`, so `PROTOCOL` is 5 and its comment says why. A
   command and a serving process of protocol 4 ask nothing of each
   other, as at each bump before. One bump serves both, since no
   release carries one without the other.

7. **No appends as one.** The keeper's append takes one promotion, and
   no operation takes several. Its one profile commits one event to an
   append, so it is the chain that "cannot", which appends in order and
   reports the first refused. `Kept::bring` and `moved` already do so;
   only the refusal's words change. Not taken: an operation that
   appends several with a profile's word on whether it holds them as
   one, which no profile would answer yes.

8. **The fake keeper's other host.** `FakeKeeper::interpose(channel,
   envelope, before: n)` holds `envelope` at the head of `channel`'s
   chain just before the fake's nth append to it, as another host's
   append between two of a move's. It is how the core's tests of a walk
   refused part way set it up over the fakes.

9. **The site keeps its page's address.** The page "timber's store" is
   `guides/integrations/ledgers.mdx`, served at
   `/guides/integrations/ledgers/`, and three pages link to it. Its
   words change; its file and address stay, since a published address
   is linked from outside. Not taken: moving it and adding a redirect,
   which the site does not configure today.

## Risks / Trade-offs

- [A mechanical rename changes a claim's name in a comment, which then
  cites nothing] → The rename leaves every hyphenated name holding
  `ledger` as it is: `git grep -ohE '[a-z0-9-]*-ledger[a-z0-9-]*|ledger-[a-z0-9-]+'`
  over the crates gives the same set before and after, and each task
  that renames checks it.
- [A use of the word is missed] → The last code task lists every line
  of the crates that still holds `ledger` and leaves only decision 3's
  and 4's.
- [A serving process of protocol 4 still runs on a host after the
  upgrade] → The command answers unreadable naming the protocol, as at
  each bump; the serving process is started again by the host's own
  service or by hand.
- [The fourteen scenario names and four Purpose lines keep "ledger"]
  → OpenSpec refuses a MODIFIED requirement that drops a scenario's
  name, and a delta cannot write a Purpose; a later change made for
  that writes them.
