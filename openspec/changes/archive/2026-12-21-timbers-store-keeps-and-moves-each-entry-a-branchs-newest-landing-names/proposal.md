# Proposal

## Why

A publish takes each output that a passing verdict names from its cache
entry, and builds none of it
(`a-publish-with-verdicts-asks-the-build-seam-for-nothing`). sluice
takes an old pass again for each later landing with the same inputs
(`a-result-belongs-to-its-key-and-its-system`). So an entry that a
branch's newest landing names must stay in timber's store, however old
it is and wherever the store goes
(`each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store@8cf153e9f10e`).
Two acts have to hold to it:

- `timber prune` removes an entry once its keeping time has passed, and
  only where no branch's newest landing names it. So a bolt held longer
  than `keep_days` lands on main with its verdicts' entries in the store,
  and main's publish takes them
  (`prune-removes-each-cache-entry-once-its-keeping-time-has-passed@51a53169afa3`).
- A change of the account's registry takes effect at the next publish
  (`a-change-of-registry-takes-effect-at-the-next-publish@e9edcb58c069`).
  The entries that were pushed before a move are in the registry that the
  account left. So the first publish after it carries each one that a
  newest landing names into the registry that it writes, and a publish
  whose verdicts are passes taken again finds their entries there.

## What Changes

- The landing gains one operation, newest: each branch that the
  landing lands on and that the repository still holds, with the newest
  revision that the landing landed there. sluice answers it from each
  branch's log, the plain branch from each branch's head, and the fake
  from what a test lands.
- `timber prune` asks the landing for each branch's newest landing and
  its verdicts after the keeping time, and before the store. It keeps
  each entry whose build identity a passing verdict of those revisions
  names, however old, and answers it kept naming each branch. Where the
  newest landings or their verdicts cannot be read, prune asks the store
  nothing and removes nothing.
- A publish reads the store that the drive's newest publish record
  names. Where that store is another than the one the publish binds,
  the store moved, and the publish carries each cache entry that a
  passing verdict of a branch's newest landing names from the store
  left into the bound store, before any component is built. An entry
  that the bound store holds is not read again, and an entry that the
  store left does not hold is answered and carried nowhere. Any other
  answer ends the publish, and no publish is recorded, so the next
  publish carries again.
- The opener of the store that a record names gains a second open: the
  store bound for the build profile's cache repository, read only.
- The publish's answer names the move and each entry carried, and
  prune's answer names each branch's newest landing and each entry
  that one names. Both commands print them.
- The site's pages on cache entries say that prune keeps what a
  branch's newest landing names, and that a move carries it.

Out of scope:

- A repository's move to a new root within one store. Its first publish
  carries the history and no cache entry, as
  `a-moved-repositorys-first-publish-carries-its-history` says. No
  later change is planned for it.
- An attached host's sign-in naming its registry. The cloud's
  `calls/host` version and weir come first, as the change
  `timber-publishes-where-sign-in-names-and-records-the-registry`
  said.
- The reach of `registry.timber.dev` itself, its sign-in and its
  chunked upload. The change
  `timbers-registry-profile-reaches-registry-timber-dev` on the same
  bolt holds them. This change carries entries through the store seam
  alone, and needs nothing of that change but a store that answers
  the seam.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cache-keeping`: prune keeps each entry that a passing verdict of a
  branch's newest landing names, and asks the store nothing where it
  cannot read those landings.
- `seam-contracts`: the landing's interface holds newest beside landed
  and verdicts-of, and its contract says what newest answers.
- `sluice-landing`: newest from each branch's log, for each branch that
  the remote still holds.
- `branch-landing`: newest from each branch's head.
- `seam-fakes`: the fake landing answers newest from what a test lands,
  and forgets a branch that a test deletes.
- `version-stores`: a record's store is opened for its cache entries,
  read only.
- `publishing`: the first publish after a move of the store carries
  each entry that a branch's newest landing names, and answers what it
  carried.
- `command-line`: prune prints each entry that a branch's newest
  landing names, and publish prints the entries it carried.
- `conformance-suite`: the landing group holds newest, and the cache
  group holds prune's kept entries and the carry over the fakes.

## Impact

- `crates/timber-seams`: `Landing::newest` and its answer type,
  `Stores::cache_of`.
- `crates/timber-core`: a module that reads each branch's newest
  landing and the build identities its passing verdicts name, used by
  `prune` and by the publish's carry; `prune.rs`'s new fate; a carry
  step in `publish.rs` and its answer.
- `crates/timber`: the sluice and plain branch landings' newest, the
  bindings' `NoLanding`, the recorded opener's `cache_of`, and the
  publish and prune commands' text.
- `crates/timber-fakes`: the fake landing's newest and deletion, the
  fake opener's `cache_of`.
- `crates/timber-conformance`: the landing group's newest scenarios
  and the cache group's prune and carry scenarios.
- `site/src/content/docs/guides/integrations/stores.mdx` and
  `site/src/content/docs/guides/self-hosting.mdx`.
- Boom: the proposed version
  `prune-removes-each-cache-entry-once-its-keeping-time-has-passed@777734afd6e6`,
  whose outcome names the branches that the landing lands on in place
  of the branches that the policy's channels name (design, decision 2).
- No schema, event, table or protocol of the drive store changes.
