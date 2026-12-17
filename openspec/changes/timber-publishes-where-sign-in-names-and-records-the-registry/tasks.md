# Tasks

Run every command from the place's root, inside the devenv shell, as
written.

- In `cli:test-files`, a filter after `--lib` runs that module of the
  `timber` crate's library tests.
- In `core:test-files`, a filter after `--test core` runs that module of
  `crates/timber-core/tests/core`.
- In `conformance:test-files`, a filter after `--test suite` runs that
  test of `crates/timber-conformance/tests/suite`.

Where a task changes a type or a function's arguments, it gives every
caller its change in the same task, the tests among them, so that each
task's commit builds. Where a task changes what a test asserts, it
updates that test in the same task. No task edits a spec, since the
change's deltas are written already.

## 1. A recorded store's opener

- [x] 1.1 Make the seam that opens a recorded store, as design 5 says.
  - In `timber-seams`, add
    `trait Stores { fn open(&self, store: &Source) -> SeamResult<Box<dyn Store>>; }`
    and the field `stores: Box<dyn Stores>` of `Seams`.
  - Add `Why::NoRegistry { drive }` and `Why::Unserved { store, index }`,
    each with its `Display` as design 3 and design 7 word it, and its
    strategy in `arbitrary.rs`.
  - In `timber-fakes`, add `FakeStores`. It maps a name to a
    `FakeStore`: the binding's own store answers as `fake`, and a test
    adds others by name, each answering as its own name. `Fakes` binds
    it.
  - In `crates/timber/src/profiles/store/`, add the module `recorded` with
    `Recorded`. It reads `registry <host>/<root>` and `layout <path>`,
    the forms that `named` writes. It binds each as `bind` binds that
    key, for the binding's repository, with `make` false. Any other text
    answers unreadable, naming it. `bind_in` gives `Seams.stores` a
    `Recorded` for the binding's repository, and every other builder of
    `Seams` gives its own.
  - Add `Recorded`'s tests:
    - `registry localhost:5000/r1`, for the repository `Acme/Site`,
      reads from `r1/acme/site`;
    - `layout /srv/timber`, where no layout is there, is unreadable
      naming the path, and makes nothing;
    - `tape /dev/st0` is unreadable naming it;
    - `registry, ghcr.io/acme/app` is unreadable naming it.
  - Specs: `version-stores`, "A record's store is opened for the
    checkout's repository".
  - Check: `devenv shell -- moon run cli:test-files -- --lib profiles::store::recorded`
    and `devenv shell -- moon run fakes:typecheck`.

## 2. The job's registry, and the store bound for each drive

- [x] 2.1 Read the registry from the job's trade, as design 1 says.
  - `Traded` gains `registry`.
  - `JobSync` keeps the newest answer's registry, written by
    `JobTokens` at each 200. Its value is
    - `Named`, for a string that `Registry::new` takes;
    - `None`, for `null`;
    - `Unnamed`, for no key or another value, holding the value.
  - No registry fails the trade. Give `JobSync` a constructor for tests
    that sets its registry without a cloud.
  - Add tests against the module's loopback stand-in of the cloud. Each
    trade is given its token, and:
    - `"registry": "registry.timber.dev/acme/shop"` gives `Named` of it;
    - `null` gives `None`;
    - no key gives `Unnamed` with no value;
    - `"https://ghcr.io"` gives `Unnamed` with that value;
    - a second trade's registry replaces the first's.
  - Specs: `ci-job-sync`, "A job's trade names its drive's registry".
  - Check: `devenv shell -- moon run cli:test-files -- --lib profiles::drive_store::drive::job`.
- [x] 2.2 Bind an account's drive in a job to its sign-in's registry, as
  design 2 and design 3 say.
  - `Client` answers the job's registry once it has reached.
  - In `bind_in`, for a job's drive other than `local`, publish,
    rebuild, push, `push --left` and prune each reach the store in
    binding. Then each binds as follows:
    - `Named`: the registry, as `[store] registry` binds one, named
      `registry <host>/<path>`, reading no `[store]` of the file.
    - `None`: a store and roots that answer each act refused with
      `Why::NoRegistry` naming the drive.
    - `Unnamed`: unreadable, naming the cloud's origin and the value,
      with no store bound.
  - The module's comment says which store each command binds for which
    drive.
  - Add tests to `bindings/tests.rs`, each binding a `DriveStorePlace`
    of the test's own with a job whose registry the test sets:
    - a publish of `d1` whose answer names `localhost:5000/acme/shop`,
      the file naming `[store] registry = "localhost:5000/other"`, binds
      `registry localhost:5000/acme/shop`;
    - the same with `TIMBER_REGISTRY` set to `localhost:5000/other` in
      the job's settings binds the same;
    - a push of `d1` reaches its store in binding;
    - `None` gives a store whose first put is refused naming `d1` and
      the account's registry;
    - `Unnamed` with no value is unreadable naming the cloud's origin;
    - a job's publish of `local` binds the file's `[store]` and makes no
      trade.
  - Specs: `host-bindings`:
    - "An account's drive in a job is bound to its sign-in's registry";
    - "A job whose account names no registry writes none";
    - "A job whose cloud names no registry binds none";
    - "timber reads no registry variable";
    - "A drive of no account is bound by the file", its job scenario.
  - Check: `devenv shell -- moon run cli:test-files -- --lib bindings::tests`.
- [x] 2.3 Bind the other cases of design 2's table.
  - Outside a job, for a drive that an account's `host.toml` names,
    publish, rebuild, push, `push --left` and prune answer unreadable
    naming the drive and the host's sign-in, as design 3 words it. Nothing
    is opened.
  - For an account's drive, promote, follow, apply, verify and status
    bind an `Unopened` store named `unbound`. Its words say that an
    account's drive reads each version where its record names.
  - sync and the serving process bind the file's `[store]`, or the given
    layout, whatever the drive.
  - A drive of no account binds as before.
  - Add tests to `bindings/tests.rs`:
    - a host whose accounts folder holds a `host.toml` naming `d1`, and
      whose file names `[store] layout`, has its publish of `d1`
      unreadable naming `d1`, and no layout is made;
    - the same host's sync of `d1` binds the file's layout;
    - a job's promote of `d1` binds the store `unbound`, and its file's
      `[store]` is not opened;
    - a host with no `host.toml` binds its file's layout for a publish
      of `d1`.
  - Specs: `host-bindings`:
    - "An attached host binds no registry for an account's drive";
    - "A reader of an account's drive binds no store";
    - "A consumer's layout reads through the host's store";
    - "A drive of no account is bound by the file";
    - "The file names the store, the landing and the signer";
    - "The given store is the layout in the data directory".
  - Check: `devenv shell -- moon run cli:test-files -- --lib bindings::tests`.

## 3. Each version read where its record names

- [x] 3.1 Add `crates/timber-core/src/stored.rs`, as design 6 says.
  - It has `Stored { index, name, store }`, and `of_version`, `of_index`
    and `of_tag` over `seams.drive_store.published(component)` and
    `seams.stores`.
  - Where no record names the version, each falls back to the bound
    store. `of_version` and `of_tag` resolve the name there, and
    `of_index` takes the index as given.
  - Add `crates/timber-core/tests/core/stored.rs`, named in its
    `main.rs`, over fakes with the stores `first` and `second`:
    - a record naming `first` opens `first`;
    - `of_index` finds the record whose index it is;
    - `of_tag` finds the record whose tag it is;
    - a version with no record resolves its name in the bound store;
    - an `unbound` bound store answers absent naming the tag;
    - a record naming a store that `FakeStores` lacks is unreadable
      naming it.
  - Specs: `version-stores`, "A version is read in the store its record
    names" and "A version with no record is read as its drive allows".
  - Check: `devenv shell -- moon run core:test-files -- --test core stored::`.
- [x] 3.2 Make `check::Judging::read` read the version through `stored`.
  - `Subject::Named` goes through `of_version`, and `Subject::At`
    through `of_index`.
  - Where the record's store answers the index absent, a move is
    refused with `Why::Unserved`, through `refused::recorded`, as
    design 7 says.
  - promote, asked, `--back` and `--signed`, takes the version this
    way.
  - Add tests to `crates/timber-core/tests/core/check.rs` and
    `promotion.rs`:
    - a person's move to `0.1.0`, recorded in `first` while the bound
      store is `second`, reads `0.1.0`'s claims in `first` alone;
    - a signed move judges its index in the store that the index's
      record names;
    - a move whose recorded store holds no index is refused naming the
      store and the index, records one refused promotion, and appends
      nothing.
  - Specs:
    - `move-checks`, "A check finds the version's index by its record
      first";
    - `promotion`, "A promotion finds its channel and its version's
      record first";
    - `version-stores`, "A recorded store that no longer serves the
      version refuses it".
  - Check: `devenv shell -- moon run core:test-files -- --test core check::`
    and `devenv shell -- moon run core:test-files -- --test core promotion::`.
- [x] 3.3 Read through `stored` in the policy's moves: `follow` with a
  version, and `after`, the move on reports.
  - Each takes its version's index and store from its record.
  - A store that does not serve the index refuses the channel's move
    with `Why::Unserved`, recorded as a refused policy's move.
  - Add tests to `crates/timber-core/tests/core/follow.rs`:
    - `timber follow 0.2.0`, with `0.2.0` recorded at `D` in `first`
      and the bound store `second`, names `D` and reads `D` in `first`;
    - its `beta` is refused naming `first` and `D` where `first` holds
      no `D`.
  - Add a test to `after.rs`: a move on reports judges the reported
    index in its recorded store.
  - Specs: `move-checks`, "A check finds the version's index by its
    record first".
  - Check: `devenv shell -- moon run core:test-files -- --test core follow::`
    and `devenv shell -- moon run core:test-files -- --test core after::`.
- [x] 3.4 Write each later claim and the channel's name in the version's
  store, as design 8 says.
  - `promotion::mirror` attaches each claim of the chain beside its
    `to.index`, in the store that `of_index` gives.
  - `repair::follow` moves the channel's name in the store of the head's
    version.
  - Each failure stays in `Promoted.store`, beside the promotion.
  - The walk of a channel's attached chain reads the bound store as
    today, and reads an `unbound` store's absent answer as no attached
    chain.
  - Add tests to `crates/timber-core/tests/core/promotion.rs`:
    - a promotion to `0.1.0`, recorded in `first`, attaches its claim
      in `first`, and `second` holds none;
    - `stable` moved from `0.1.0` in `first` to `0.2.0` in `second`
      names `0.2.0` in `second`, and still names `0.1.0` in `first`;
    - a recorded store that refuses every write leaves the promotion in
      the chain, with that store's refusal in its answer;
    - an account's drive with no chain and an `unbound` store walks
      nothing.
  - Specs:
    - `version-stores`, "A later claim is attached only in its version's
      store" and "A channel's name is moved in the store of its version";
    - `promotion`, "The channel's name in the store is moved after the
      append".
  - Check: `devenv shell -- moon run core:test-files -- --test core promotion::`.
- [x] 3.5 Make apply judge, hand over and report in the head's recorded
  store.
  - `Verified` gains `store: Source`, which `Verified::new` takes.
  - The core's apply finds the head's record with `of_index`, judges the
    head's claims in its store, and hands the target `Verified` naming
    that store.
  - It attaches its report, and the newest report that it re-attaches,
    there.
  - A store that does not serve the head's index refuses the apply with
    `Why::Unserved`, recorded as a refused apply, and asks the target
    nothing.
  - Give every caller of `Verified::new` its store: the targets' and the
    adapters' tests, and `commands/apply.rs`'s.
  - Add tests to `crates/timber-core/tests/core/apply.rs`:
    - the head `D`, recorded in `first` while the bound store is
      `second`, is judged in `first`, and handed over naming `first`;
    - its report is attached in `first` alone;
    - a `first` that holds no `D` refuses the apply naming `first` and
      `D`, records it, and asks the target nothing.
  - Specs:
    - `installation-apply`, "Apply hands the target the verified
      version";
    - `version-stores`, "A recorded store that no longer serves the
      version refuses it", its apply scenario.
  - Check: `devenv shell -- moon run core:test-files -- --test core apply::`.
- [x] 3.6 Make verify take the version's index from its record, through
  `of_version`.
  - A version neither recorded nor named in the bound store answers
    absent, naming its name.
  - Add tests to `crates/timber-core/tests/core/verify.rs`:
    - a version recorded at `D` in `first` names `D`, and reads its
      artifacts in `first`;
    - a version with no record reads the bound store as before.
  - Specs: `attestation-verification`, "Verify finds the version's index
    by its record first".
  - Check: `devenv shell -- moon run core:test-files -- --test core verify::`.
- [x] 3.7 Run the `version-stores` scenarios in the conformance suite, as
  design 10 says.
  - `FakeWorld` gains a publish into a store of another name. Its
    record names that store, and its bytes go there.
  - Add the group `crates/timber-conformance/src/core/version_stores.rs`
    with one scenario for each scenario of the `version-stores` delta.
    Each cites the clauses that the group's scenario of the same act
    cites in `promotion.rs`, `apply.rs` or `verify.rs`.
  - Add `the_core_reads_each_version_where_its_record_names_over_the_fakes`
    to `tests/suite/fakes.rs`.
  - Specs: `version-stores`, every requirement.
  - Check: `devenv shell -- moon run conformance:test-files -- --test suite the_core_reads_each_version_where_its_record_names_over_the_fakes`.

## 4. The targets

- [x] 4.1 Make each target read the version in `Verified`'s store, as
  design 9 says.
  - `profiles::target::bound` takes a clone of the binding's `Recorded`
    in place of the store closure.
  - Each code target and each adapter opens `verified.store()` in its
    `apply`, and reads `file_artifact::index` and `bytes` there.
  - Add a test to the GitHub release target's tests: apply handed
    `0.31.0` with the store `first`, where the target was bound beside
    `second`, reads its index, notes and assets in `first`, and asks
    `second` nothing.
  - Specs: `github-release-target`, "Apply reads the notes and the assets
    by digest".
  - Check: `devenv shell -- moon run cli:test-files -- --lib profiles::target::`.
- [x] 4.2 Make the GitHub release target find the latest release's
  version through `stored::of_tag`.
  - Build the target with a clone of the binding's drive store, and the
    bound store.
  - `running` reads the index's revision in the record's store.
  - Add tests to the target's tests:
    - GitHub's latest `v0.31.0`, recorded at `A` in `first`, answers
      `A`, read in `first`;
    - `nightly`, recorded nowhere and named in no store, is unread
      naming `nightly`.
  - Specs: `github-release-target`, "current is the version of the
    release GitHub marks latest" and "current is unread where no release
    names a version".
  - Check: `devenv shell -- moon run cli:test-files -- --lib profiles::target::github_release`.

## 5. The site, the nix option and the claim

- [ ] 5.1 Write where a drive's store comes from, as design 11 says.
  - In `site/src/content/docs/guides/integrations/stores.mdx`, where the
    layout and a registry are bound:
    - the file's `[store]` binds a drive of no account;
    - an account's drive in a job binds the registry that its trade's
      answer names, and on an attached host none yet;
    - timber reads no registry variable;
    - each version is read, and its later claims and its channel's name
      written, in the store that its record names.
  - In `site/src/content/docs/guides/self-hosting.mdx`, say the same in
    the bindings section, and make the publish workflow that sets
    `TIMBER_DRIVE` write no `[store]`.
  - Check: `devenv shell -- moon run site:build`.
- [ ] 5.2 In `nix/modules/options.nix`, make the `settings.store` option's
  description say that it binds the drives of no account.
  - Check: `devenv shell -- moon run nix:typecheck`.
- [ ] 5.3 Load the skill `boom:proposing-claims`, and propose to Boom the
  decision
  `timber-binds-a-jobs-registry-from-its-trade-and-reads-each-version-by-its-record`.
  - It binds timber, as design 12 gives it: design decisions 1, 2, 3, 5,
    6, 7, 8 and 9, each with its paths not taken, as built.
  - Its sources are
    `a-published-version-stays-where-it-was-published@34e1ca977684`,
    `timber-binds-the-registry-of-the-checkouts-drive@172500e05fa2` and
    `an-outside-registry-is-reached-with-the-callers-own-credential@3432175d8f90`.
  - Its provenance is this place's apply stage and session, and the
    design of the OpenSpec change
    `timber-publishes-where-sign-in-names-and-records-the-registry`.
  - Where a task departed from design.md, the claim says what was built.
  - Leave it proposed: the person accepts it in Boom.
  - Check: `boom show timber-binds-a-jobs-registry-from-its-trade-and-reads-each-version-by-its-record`
    lists one version, proposed, binding timber, naming those three
    sources.
