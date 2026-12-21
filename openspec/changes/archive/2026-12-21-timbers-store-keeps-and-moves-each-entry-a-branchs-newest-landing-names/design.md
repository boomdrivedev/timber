# Design

## Context

See proposal.md for why. The design rests on these accepted claims:

- `each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store@8cf153e9f10e`,
  the whole system's invariant: each entry that a passing verdict of a
  branch's newest landing names is in timber's store. Its breaks name
  a prune that removes such an entry and a move of the store that
  leaves one behind.
- `prune-removes-each-cache-entry-once-its-keeping-time-has-passed@51a53169afa3`,
  timber's decision: prune keeps each such entry however old, asks the
  landing for each branch's newest landed revision and its verdicts,
  and asks the store nothing where it cannot read them. Decision 2 says
  where this design reads it otherwise.
- `a-change-of-registry-takes-effect-at-the-next-publish@e9edcb58c069`:
  each publish writes to the registry that the account names, and a
  version stays where it was published. Decision 5 says where this
  design departs from one of its consequences.
- `a-publish-with-verdicts-asks-the-build-seam-for-nothing` and
  `only-a-publish-makes-an-artifact-of-a-cache-entry`: a publish takes
  each output from its entry, and an entry that no store holds refuses
  the publish naming the output.

What stands on the branch (the bolt `timber-reaches-the-clouds-registry`
at `e6edd1cd9`, main's head):

- **The landing** has two operations, `landed(branch, revision)` and
  `verdicts_of(revision)` (77, 78). No operation answers which branches
  the landing lands on or the newest revision of one. sluice keeps each
  branch's log at `refs/sluice/state/<branch>`, one `landing` and one
  `landed` line for each landing done; `profiles::landing::sluice`
  lists `refs/sluice/*` on the remote with `git ls-remote`, fetches what
  it reads in one fetch, and remakes the host's copy under
  `refs/timber/landing/`. The plain branch lists `refs/heads/*`. The
  fake keeps a set of revisions per branch, in no order.
- **Prune** (`timber-core/src/prune.rs`) checks the landing, reads
  `cache_kept` at the landed revision, lists the store's entries and
  answers each: unreadable carried, within its time `Kept`, otherwise
  removed. Nothing keeps an entry that a landing names.
- **The publish** (`timber-core/src/publish.rs`) runs landed, declared,
  rooted (`carry::root`, a repository's move of root inside one store),
  the policy, and then each component. Where the landing carries
  verdicts, `Run::filled` resolves `cache/<build>` in the bound store,
  and an output whose entry is absent refuses the version
  `Why::NotInStore`. `Ask::store` is the binding's name of its store,
  which the record keeps.
- **The record.** `DriveStore::published(None)` answers every publish
  of the drive in the order recorded, each `Publish` with `store:
  Source`. A refused publish is an `ActRefused`, and `published` never
  answers it.
- **The opener.** `Stores::open(&Source)` opens the store that a record
  names for the checkout's repository, `registry <host>/<root>` or
  `layout <path>`, never made. A registry opened so is bound for no
  build profile, and refuses a name under `cache/`.
- **The bindings.** publish binds its store for the build profile
  (`open(make, Some(build), false)`), so `cache/<build>` resolves in its
  cache repository. prune binds the landing, the policy and the store
  for the build profile, `NoDriveStore` and no signer that reaches a
  service.

## Goals / Non-Goals

**Goals:**

- No prune removes an entry that a passing verdict of a branch's newest
  landing names, on main or on a bolt, whatever the policy's channels
  name.
- The first publish after the store moves puts each such entry into the
  store it binds, so that publish and every later one finds the
  outputs that the verdicts name.
- One function answers which entries the newest landings name, for
  prune and for the carry alike.

**Non-Goals:**

- A move of root inside one store (out of scope in proposal.md).
- Carrying a published version. A version stays where it was published
  (`a-published-version-stays-where-it-was-published`).
- Removing anything from the store left. Its entries are its owner's,
  and a prune bound for it removes them as for any store.
- A command of its own for the carry, or a dry run.

## Decisions

### 1. The landing answers newest

`timber-seams` gains, beside `landed` and `verdicts_of`:

```rust
/// Each branch that the landing lands on and that the repository holds,
/// with the newest revision that the landing landed there, by name, and
/// how it was read.
fn newest(&self) -> SeamResult<Newest>;

pub struct Newest {
    pub landings: Vec<NewestLanding>, // ordered by branch
    pub read: Read,
}
pub struct NewestLanding { pub branch: Branch, pub revision: Revision }
```

- **sluice** opens as `verdicts_of` does, with the listing widened to
  `git ls-remote <remote> 'refs/sluice/*' 'refs/heads/*'`, fetching
  nothing more than today. Each branch whose log the listing holds and
  whose `refs/heads/<branch>` the listing holds is answered. Its newest
  revision is the `to` of the last `landed` line of its log that a
  `landing` line with the same `ids` and `to` comes before, as `landed`
  reads a landing done. A log that records no landing done answers no
  entry for its branch. With no remote bound, the repository's own
  `refs/heads/` and sluice's records are read. Read from the copy, the
  copy keeps no heads, so every branch whose log the copy holds is
  answered, with `Read::Kept`.
- **The plain branch** answers each branch the listing holds at its
  head, since its history holds every revision it landed. It records no
  verdicts, so prune and the carry find no entry through it.
- **The fake** keeps the order of `land`, answers the last revision
  landed on each branch, and gains `delete(branch)`, after which the
  branch is not answered.
- **`NoLanding`** in the bindings answers newest as it answers the other
  two.
- A branch deleted with its log left is not a branch of the
  repository's, and its entries are no branch's to keep.
- Not taken: the newest revision from the checkout's git, the `History`
  seam. The decision asks the landing, and a host's checkout does not
  hold every bolt.
- Not taken: newest of one branch, `newest(&Branch)`. A bolt's name is
  not known before the landing lists it.

### 2. Which branches count: each branch that the landing lands on

The keeping set is the build identity of each passing verdict of each
branch's newest landing that newest answers, whoever signed the verdict.

The decision's outcome says "each branch that the policy's channels
name, main and each bolt among them". timber's own policy declares no
channel pattern, so under that wording no channel names a bolt, and a
bolt held past `keep_days` loses its entries. That breaks the
invariant this decision keeps, and the decision's own consequence "A
bolt held for any time finds its entries when it lands on main". So
this design takes the branches that the landing lands on: sluice lands
only on main and on bolts. The decision's new version
`prune-removes-each-cache-entry-once-its-keeping-time-has-passed@777734afd6e6`,
proposed to Boom, says this in its option and its outcome, and the
person accepts or rejects it.

- A verdict counts whoever signed it, and whether or not the policy
  names its check. A kept entry too many costs its bytes alone. An
  entry removed too early costs a refused publish.
- Not taken: the branches that a channel pattern names, beside the
  branch asked. It leaves out each bolt of a repository whose policy
  declares no pattern.

### 3. One function reads the newest landings' entries

`timber-core` gains `named.rs`:

```rust
pub struct Named { pub landings: Vec<NamedLanding>, pub read: Read }
pub struct NamedLanding { pub branch: Branch, pub revision: Revision, pub builds: BTreeSet<BuildId> }
pub fn named(landing: &dyn Landing) -> SeamResult<Named>;
```

It asks `newest`, then `verdicts_of` for each revision, in branch
order, and keeps the build identity of each verdict whose outcome is
`Pass`. The first answer that is not an answer of both is its whole
answer. `Named::builds(&self, build) -> Vec<Branch>` gives the branches
whose newest landing names a build. `Read` is the newest answer's.

### 4. Prune keeps what a newest landing names

After the keeping time and before the store, prune calls `named`. Any
error ends prune with it, and the store is asked nothing. Each listed
entry is then answered in the decision's order:

1. listed otherwise than an entry: carried as answered, never removed;
2. its build identity named by one or more branches: `Fate::Named {
   pushed: Option<u64>, branches: Vec<Branch> }`, never removed;
3. no push moment: removed;
4. its moment plus the keeping time at or before the clock: removed;
5. otherwise: `Kept { pushed, until }`.

`Pruned` gains `landings: Vec<NamedLanding>` without the builds, each
branch with its newest revision, and `read`, so the answer says what it
kept by. The text prints a line for the newest landings, and each named
entry as `<build> kept, named by the newest landing of <branches>`.

### 5. The first publish after a move carries the entries

A publish gains a step after rooted and before the policy, `moved`:

1. Read `drive_store.published(None)`. Absent: no record, nothing to
   carry. Any other error is the publish's answer.
2. Take the last publish's `store`. Where its text is `Ask::store`'s,
   nothing is carried and the answer says nothing of it.
3. Otherwise the store moved. Call `named`. Any error is the publish's
   answer. An empty set carries nothing, opens nothing, and answers the
   move with no entry.
4. For each named build identity, in order, resolve `cache/<build>` in
   the bound store. Held: `held_already` at that digest, and the store
   left is not read. Absent: open the store left once through
   `Stores::cache_of(&store)`, resolve `cache/<build>` there; absent
   there: `not_held`, and the carry goes on. Held there: read the
   digest, put the bytes into the bound store, check the digest, and
   make the name from nothing. A name made: `carried`. A name held at
   any digest: `held_already` at that digest, unmoved, as `cache::write`
   answers it (a-name-moves-only-from-the-digest-it-is-expected-at).
5. Any other answer of either store, the opening among them, is the
   publish's answer, through `refused::recorded`, which records a
   refusal and records nothing of an answer absent or unreadable, as
   the drive-store spec's "Each refused act is a Refused event" says. A
   publish that ends so writes no `Publish`, so the newest record still
   names the store left, and the next publish carries again. Each entry
   carried before it is held already then.

`Publish` gains `moved: Option<Moved>`:

```rust
pub struct Moved { pub from: Source, pub to: Source, pub entries: Vec<(BuildId, MovedEntry)> }
pub enum MovedEntry { Carried { digest: Digest }, HeldAlready { digest: Digest }, NotHeld }
```

The publish's JSON carries it as `moved`, left out where none. Its
text prints `carried the cache from <from> to <to>: <n> carried, <m>
held already`, and a line for each entry that the store left did not
hold.

- The store left is the newest record's, never an older one's. The
  passes taken again were pushed while that store was the drive's, so
  their entries are there. A move back to an older store carries from
  the newest record's store too.
- An entry that the store left lacks is lost by a fault. The carry
  answers it and refuses nothing. The publish of a landing whose
  verdict names it refuses naming the output, as before, and the next
  landing that changes the output's inputs pushes a new entry.
- This departs from a consequence of
  `a-change-of-registry-takes-effect-at-the-next-publish`: "no step
  needs two registries' credentials". The first publish after a change
  reads the old registry and writes the new one. The read takes the
  host's Docker credentials at use, as each reader of a version
  published there already does: that decision's own "an old registry
  answers for each old version that someone installs". On GitHub's
  registry the job's token reads its own repository's packages.
- Not taken: carry at every publish each named entry that the bound
  store lacks, from each store a record names. It reads every named
  entry at every publish, for as long as the drive lives.
- Not taken: carry, at a publish, only the entries its own verdicts
  name. A bolt's entries stay behind, the next publish finds the newest
  record at the new store, and main's later publish of the bolt
  refuses.
- Not taken: the cloud carries when an owner names another registry.
  The cloud reads no landing, and holds neither registry's credential
  for a drive's packages.
- Not taken: a carry that answers an error apart and goes on. The
  publish would record the new store, and no later publish would carry
  what was left behind.

### 6. The opener opens a record's store for its cache

`Stores` gains:

```rust
/// The store `store` names, as `open` opens it, bound for the build
/// profile's cache repository, read only.
fn cache_of(&self, store: &Source) -> SeamResult<Box<dyn Store>>;
```

- `profiles::store::Recorded` binds `registry <host>/<root>` as `open`
  does and then `.bound_for(profiles::build::name(), false)`; a layout
  as `open` does, since a layout holds every name as written; `BOUND`
  as the binding's own table through `bind_for` with the build profile;
  any other text unreadable naming it.
- `FakeStores::cache_of` answers what `open` answers.
- `NoStores` answers it as it answers `open`.
- Not taken: `open` binding every recorded store for the build
  profile. A reader of a version would then reach a cache repository
  where it reads none.

## Risks / Trade-offs

- [A store left that no host can read, such as a layout on another
  host's disk or a registry whose credential is gone, refuses every
  publish of the drive.] → The refusal names the store and carries its
  words (58, 59). The carry opens the store left only for an entry the
  bound store lacks, so a host that carried once, or a landing whose
  newest verdicts are all held, opens nothing. An owner who deleted the
  old registry's repository gets absent answers, which refuse nothing.
- [A carried entry's push moment is the carry's, by the bound store's
  clock.] → It is kept while a newest landing names it, and removed
  `keep_days` after the carry once none does, which is later than the
  first push would give and costs bytes alone.
- [The text of two names of one store can differ, so a publish reads a
  move that is none.] → Every entry answers held already, and the store
  left is not read.
- [A long-held bolt keeps its entries for as long as it lives.] → That
  is the invariant. A deleted bolt keeps none.
- [Prune reads every branch's newest landing and its verdicts at each
  run.] → One listing and one verdicts read for each branch, on a
  schedule and off a landing's path, as the decision's consequences
  say.
- [The sibling change `timbers-landing-seam-reads-the-revision-that-judged-a-landing`
  on the same bolt changes the landing seam too.] → Each adds an
  operation or an answer field. Whichever lands second merges both,
  and the landing group holds every operation.

## Migration Plan

Nothing to migrate. The first publish after the family's account names
`registry.timber.dev` carries each entry that a branch's newest landing
names from the GitHub registry the last record names. The GitHub
registry's packages stay readable until that publish has run. A prune
bound for the store left then removes its entries by their time.
