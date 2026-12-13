# Verify

The verify stage of `timbers-promotion-chain-holds-each-signed-promotion`,
on `change/timbers-promotion-chain-holds-each-signed-promotion` at
`478492a`, cut from `bolt/timber-gates-and-chains-every-promotion`, which
is at `1f22c59`, the branch's merge base.

The work holds: the checks pass, every task is done, the change is
valid, and each requirement and scenario of its specs is met.

## The checks

`sluice exec bolt/timber-gates-and-chains-every-promotion` ran the checks
that the branch's own changes affect since `1f22c59` on the bolt. It
passed 17 tasks, one of them replayed, and failed none, and recorded 16
results under their keys for `478492a`:

`cli:lint`, `cli:schema-generated`, `cli:typecheck`, `conformance:lint`,
`conformance:typecheck`, `core:lint`, `core:typecheck`, `fakes:lint`,
`fakes:typecheck`, `nix:typecheck`, `root:format`, `root:lint-biome`,
`root:lint-shellcheck` (replayed), `seams:lint`, `seams:typecheck`,
`verify:lint`, `verify:typecheck`.

It named no conflict with the bolt: the bolt's head is the branch's
merge base.

## OpenSpec

- `openspec instructions apply --change timbers-promotion-chain-holds-each-signed-promotion --json`:
  state `all_done`, 13 of 13 tasks complete.
- `openspec validate timbers-promotion-chain-holds-each-signed-promotion --strict`:
  `Change 'timbers-promotion-chain-holds-each-signed-promotion' is valid`.

## The specs against the work

**The base's gate.** `openspec/specs/` holds what the bolt holds at
`1f22c59`, with no difference. What the bolt's
`every-promotion-passes-one-gate` added to `conformance-suite`,
`publishing` and `seam-contracts` is requirements of its own, already in
the keeper's words, and no delta of this change modifies or renames
them. The code the branch changed since its last verify, at `2512aaa`,
is the bolt's own change at `1f22c59`, file for file and line for line,
under the keeper's paths. Task 1.9 holds: the core's publish records the
policy through `seams.keeper`; the keeper group's scenarios "a policy's
gates recorded and read back" and "a gate changed by a later landing"
take a `KeeperRig`; and the core's and the conformance's publish tests
read `fakes.keeper` and `KeeperOp::Record`.

**promotion.** *A move's appends stop at the first the keeper refuses*
is met by `Kept::bring` and `moved` in `crates/timber-core/src/promotion.rs`,
whose documentation says the appends before a refusal stand, citing
`each-promotion-of-one-act-is-appended-after-its-own-predecessor`. Its
two scenarios are the tests
`a_walk_refused_part_way_answers_the_refusal_naming_the_walked_claim_and_the_head`
and `a_moves_own_append_refused_after_its_walk_answers_naming_it_and_the_walk_stands`
in `crates/timber-core/tests/core/promotion.rs`: each asserts the
refusal's `Why::NotHead { head, promotion }`, the chain after it, the
appends given to the keeper, and no write to the store. *An append the
keeper refuses is the answer, never retried* is
`a_recorded_move_refused_as_not_after_the_head_answers_naming_it_and_the_refusal_is_recorded`,
which also asserts that the keeper records one refusal of `Act::Promote`
from `Seam::Keeper`, naming both digests. The renamed and modified
requirements name the promotion chain and the keeper, as the code does.

**seam-contracts.** `Why::NotHead` in `crates/timber-seams/src/error.rs`
holds `head` and `promotion` and is worded as design 5 words it. The
seam is `Seam::Keeper`, the trait `Keeper` in `keeper.rs`.

**seam-fakes.** `FakeKeeper::append` fills `promotion`.
`FakeKeeper::interpose(channel, envelope, before)` and its unit test in
`crates/timber-fakes/src/keeper.rs` meet *The fake keeper takes another
host's append between a move's appends*.

**conformance-suite.** The group `keeper`, in
`crates/timber-conformance/src/seams/keeper.rs`, asserts in
`a_stale_predecessor` that a refused append names the claim at the head
and the promotion's digest. The drive's profile, in
`crates/timber/src/profiles/keeper/drive/keeper.rs` and `conformance.rs`,
fills it.

**serving-process.** `PROTOCOL` is 5 in
`crates/timber/src/profiles/keeper/drive/protocol.rs`, and its comment
says why.

**The words, in the other capabilities.** `policy-moves`,
`channel-movement`, `channel-status`, `command-line`, `herdr-plugin`,
`host-bindings`, `installation-apply`, `installation-status`,
`move-checks`, `name-repair` and `publishing` name the chain and its
seam as the promotion chain and the keeper, and so do the code, the
plugin's documents and frames, the site and the README.
`git grep -n -i ledger -- crates plugins nix schema treefmt.nix` prints
only what design 3 and 4 keep: claims' names, `B.8 The ledger`, the
`[ledger]` table and `wrong/a-ledger-table.toml`,
`services.timber.settings.ledger` and its test, `refs/timber/ledger/`,
the schema's `ledger`, the generated `events/v1.rs`, and the drive's
mapping of `SourceSeam::Ledger`, with its unit test. The hyphenated
names that hold `ledger` are the same three before and after:
`a-ledger-table`,
`a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved` and
`the-ledger-is-a-signed-chain-held-behind-a-seam`. Where the site and
the README still say "ledger", they mean the trust domain's ledger, or
name `[ledger]` and `refs/timber/ledger/`, which design 3 keeps; the
bolt's words on a channel's gate in `guides/integrations/ledgers.mdx`
add none.

**Boom.** `timbers-store-names-the-keepers-seam-ledger-in-version-1@380e8d8d747f`
is proposed, as task 3.1 asks.
