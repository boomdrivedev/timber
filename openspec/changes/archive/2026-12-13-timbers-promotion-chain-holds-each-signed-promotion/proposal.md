# Proposal

## Why

timber's word `ledger` now means the signing tree of one trust domain:
each principal's key events and the signed head of each store
(`ledger@bd1e88a8e3d3`). Its chain of promotions is the promotion chain,
and "ledger" for that chain breaks the term. The four claims that hold
the chain say so in their new versions: the promotion chain holds each
promotion claim, signed by whoever made the move and naming its
predecessor's digest, as events of timber's store for the drive
(`the-ledger-is-a-signed-chain-held-behind-a-seam@ffc8ba7da52b`), one
claim to an event, each channel named under `channel/` by the seam's one
function
(`the-ledger-holds-one-promotion-claim-per-event-in-timbers-store@ede5c5489f9e`);
a promotion is in the chain before the channel reads as moved, and
nothing removes or rewrites an entry
(`a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved@93946c0f03dc`);
and an act that asks several promotions appends each after its own
predecessor, all or none only where the chain can hold them as one
(`each-promotion-of-one-act-is-appended-after-its-own-predecessor@2c424e46484c`).

timber already holds the chain this way, but its specs and code still
call the chain and its seam "the ledger": the seam's trait is `Ledger`
in `ledger.rs`, every refusal names "the ledger", and the specs read
"held by the ledger", "the ledger's words". The trust domain's ledger
comes into timber's code in a unit of another bolt, in the module
`domain`
(`the-trust-domains-ledger-is-the-module-domain-and-the-promotion-chains-seam-is-the-keeper@8efa34aa5f6b`,
proposed, waiting on the person). Until the promotion chain's seam
leaves the word, one word names two things. And where a move appends
several promotions, the walk of a chain the store's claims project and
then the move's own, a refusal names only the head, not which
promotion stopped the act, as the fourth claim asks.

## What Changes

- **BREAKING** The promotion chain's seam is the keeper in every answer:
  each absent, refused or unreadable answer of the seam names `the
  keeper (<profile>)`, where it named `the ledger (<profile>)`, and its
  JSON names the seam `keeper`. The serving process's protocol goes to
  version 5, so a command and a serving process of before ask nothing
  of each other.
- **BREAKING** An append the keeper refuses as not after the head names
  the promotion it refused beside the claim at the head, in its words
  and its JSON.
- A move that appends several promotions, the chain it walked from the
  store's claims and then its own, appends each after its own
  predecessor, stops at the first the keeper refuses, and answers that
  refusal, naming the promotion that stopped it. The appends before it
  stand, and nothing is undone or retried. The keeper holds no appends
  as one: its one profile commits one `Promoted` event to an append
  (`timbers-keeper-appends-a-promotion-in-one-commit-of-its-stores-leader@3c59f8d8b913`).
- The specs call the chain the promotion chain, or a channel's chain,
  and its seam the keeper. Stale words of the git ref ledger, which no
  binding holds since the drive's store took the chains, go too.
- The code: the seam's module `crates/timber-seams/src/ledger.rs` is
  `keeper.rs`, its trait `Keeper`, its value in the binding `keeper`;
  the drive's profile is under `profiles/keeper/`; the core's promotion
  module is `promotion.rs`; the fake is `FakeKeeper`; the suite's
  group is `keeper`. The word `ledger` leaves the keeper's names, types
  and comments, but where a comment cites a claim by its name.
- The site's pages and the README call the chain the promotion chain
  where they called it the ledger. Their words for the trust domain's
  ledger of keys stay.

Out of scope:

- The trust domain's ledger, its module `domain`, `timber init` and
  `timber keys`. They are the units
  `timber-init-makes-a-local-trust-domain-that-policies-pin` and
  `timber-lists-adds-and-revokes-every-key-of-every-principal` of the
  bolt `timber-keeps-each-accounts-ledger-of-keys`.
- The store's word for the keeper's seam. A `Refused` event of version
  1 names its source's seam `ledger`, and the cloud checks each event
  as it speaks version 1. The drive's profile keeps writing and reading
  that word for the keeper. A new word waits on a version of the
  store's schema that the cloud defines
  (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`),
  which no change plans yet.
- A promotion chain that holds several appends as one and refuses them
  all, naming the chain. No profile of the keeper can; it waits on one
  that can, which no change plans.
- The names of claims that hold the word `ledger` for the promotion
  chain, which are cited as they are; the statement's heading "B.8 The
  ledger", cited as the statement places it; the `[ledger]` table and
  the setting `services.timber.settings.ledger`, still refused by those
  names; and the ref `refs/timber/ledger/`, still named as what a
  publish never writes.
- The Purpose line of a spec and the name of a scenario, which a
  change's delta cannot write: OpenSpec refuses a MODIFIED requirement
  that drops a scenario's name. The Purpose lines of `promotion`,
  `name-repair`, `channel-movement` and `cache-keeping`, and fourteen
  scenarios' names, keep "ledger" until a change that can write them.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `promotion`: the chain and its seam named as the promotion chain and
  the keeper; a move's appends stop at the first refused and name it.
- `seam-contracts`: the keeper's refusal of an append names the
  promotion it refused; the promotion claim's body and a channel's name
  are the keeper's; a chain read from its copy says so in the keeper's
  words.
- `seam-fakes`: the fake keeper refuses an append naming the promotion,
  and takes another host's append that a test scripts between two of a
  move's appends.
- `conformance-suite`: the keeper's and promotion's groups, and the
  scenarios that read "the ledger".
- `policy-moves`, `channel-movement`, `channel-status`, `command-line`,
  `herdr-plugin`, `host-bindings`, `installation-apply`,
  `installation-status`, `move-checks`, `name-repair`, `publishing`,
  `serving-process`: each requirement that names the promotion chain or
  its seam as the ledger names it as the promotion chain or the keeper.

## Impact

- `crates/timber-seams`: `ledger.rs` moved to `keeper.rs`; `Ledger`,
  `Seam::Ledger` and `Seams::ledger` renamed; `Why::NotHead` gains the
  promotion refused.
- `crates/timber-fakes`, `crates/timber-core`, `crates/timber-conformance`
  and `crates/timber`: every caller, test and comment of the seam; the
  drive's profile moved to `profiles/keeper/`, its generated events'
  folder with it, which `cli:schema-generated` and `treefmt.nix` name;
  the protocol's version.
- `plugins/herdr`: the status documents, frames and tests that read
  `the ledger (drive, timber_local)`.
- `site/` and `README.md`: words.
- No dependency, no schema file and no event changes.
