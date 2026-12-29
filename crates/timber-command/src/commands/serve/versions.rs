//! What another tool on the host is answered when it asks for the versions
//! of a drive (timber-answers-for-a-followed-repository-as-for-the-drives-own):
//! each repository that the drive's store names, or the one that the
//! question names, once the store's copy holds the event that the question
//! names.
//!
//! Everything in an answer comes from the store of the one drive that the
//! question names, but whether a version breaks something, which its index
//! says: the index is read by the digest that this store records, in the
//! registry or layout that the version was published to
//! (a-version-that-timber-calls-breaking-is-offered-as-a-major-one,
//! a-published-version-stays-where-it-was-published). The host's file gives the path of a repository's
//! checkout alone, whatever drive its entry names, and the checkout gives
//! the notes, the landing and the policy of what that store records. So no
//! answer holds, or says, anything of another drive. The heads need the
//! store alone: where no checkout is there, or it cannot be bound, each
//! version says so in place of its notes, of whether it breaks something
//! and of what runs it, and the channels stand (absent-refused-and-unreadable-are-three-answers).

use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use timber_core::stored::{self, Stored};
use timber_core::versions::{entry, hand_roots, unrendered, DriveVersions, RepositoryVersions};
use timber_core::{channel, published_versions, History, OverviewAsk};
use timber_seams::{
    Branch, ComponentName, Digest, DriveStore as _, Held, IndexMeta, Manifest, Publish,
    RepositoryName, Seam, SeamError, SeamResult, Seams, Source, Why,
};
use weir_resident::store::DriveId;

use super::drive_store::{Leading, LedDriveStore};
use super::host::{checkout_of_any_case, Host};
use crate::bindings::For;
use crate::commands::now;
use crate::profiles::drive_store::drive::protocol::Question;
use crate::Binding;

/// How a checkout is bound for a drive: as the host binds it
/// ([`Host::bind_of`]), or, in a test, over fakes.
pub type BindOf<'a> = &'a dyn Fn(&Path, For, &DriveId) -> SeamResult<Binding>;

fn source() -> Source {
    Source::new(Seam::DriveStore, "serve")
}

/// `question`, whose line was read at `asked`, answered from the stores
/// that `leading` leads, each repository's checkout found on `host` and
/// bound by `bind`. A drive of no drive's form is refused, and one that
/// this computer keeps no store of is absent, each before any store is
/// opened; a repository that the drive's store does not name is absent.
pub fn answer(
    leading: &Arc<Leading>,
    host: &Host,
    bind: BindOf<'_>,
    question: &Question,
    asked: Instant,
) -> SeamResult<DriveVersions> {
    let drive = DriveId::new(&question.drive).map_err(|error| {
        SeamError::refused(
            &Source::new(Seam::Host, "drive"),
            Why::Said,
            Some(error.to_string()),
        )
    })?;
    if !leading.keeps(&drive) {
        return Err(SeamError::absent(
            &source(),
            format!(
                "timber store for the drive {} on this computer",
                drive.as_str()
            ),
        ));
    }
    let until = asked + leading.event_wait();
    if let Some(event) = question.event {
        leading.wait(&drive, event, until)?;
    }
    let mut repositories = leading.repositories(&drive, until)?;
    if let Some(named) = &question.repository {
        let named = named.lowercased();
        repositories.retain(|held| *held == named);
        if repositories.is_empty() {
            return Err(SeamError::absent(
                &source(),
                format!("repository {named} in the drive {}", drive.as_str()),
            ));
        }
    }
    let reads = Reads::within(leading.index_reads());
    let repositories = repositories
        .iter()
        .map(|repository| repository_in(&drive, leading, host, bind, repository, &reads))
        .collect::<SeamResult<_>>()?;
    Ok(DriveVersions {
        drive: drive.as_str().to_string(),
        repositories,
    })
}

/// How long an answer starts reads of indexes, from the first that it
/// starts, over all its repositories: the first one always starts.
struct Reads {
    first: Cell<Option<Instant>>,
    within: Duration,
}

impl Reads {
    fn within(within: Duration) -> Reads {
        Reads {
            first: Cell::new(None),
            within,
        }
    }

    /// Whether a read of an index starts now.
    fn start(&self) -> bool {
        match self.first.get() {
            None => {
                self.first.set(Some(Instant::now()));
                true
            }
            Some(first) => first.elapsed() < self.within,
        }
    }
}

/// The indexes of one repository's versions, each read in the store that
/// its publish records, or in the bound one where none is recorded
/// (a-published-version-stays-where-it-was-published). It reads each
/// component's records once and opens each store once.
struct Indexes<'a> {
    seams: &'a Seams,
    records: BTreeMap<ComponentName, SeamResult<Vec<Publish>>>,
    stores: BTreeMap<Option<String>, SeamResult<Stored<'a>>>,
}

impl<'a> Indexes<'a> {
    fn new(seams: &'a Seams) -> Indexes<'a> {
        Indexes {
            seams,
            records: BTreeMap::new(),
            stores: BTreeMap::new(),
        }
    }

    /// The index at `index`, a version's of `component`: the store's
    /// answer where it is not read, and unreadable naming it where the
    /// digest holds no index.
    fn read(&mut self, component: &ComponentName, index: &Digest) -> SeamResult<IndexMeta> {
        let seams = self.seams;
        let records = self
            .records
            .entry(component.clone())
            .or_insert_with(|| stored::records(seams, component))
            .as_ref()
            .map_err(Clone::clone)?;
        let recorded = records.iter().rev().find(|record| record.index == *index);
        let stored = self
            .stores
            .entry(recorded.map(|record| record.store.profile.to_string()))
            .or_insert_with(|| stored::of_index_among(seams, records, index))
            .as_ref()
            .map_err(Clone::clone)?;
        match stored.store().read(index)? {
            Held::Manifest(Manifest::Index(meta)) => Ok(meta),
            _ => Err(SeamError::unreadable(
                &stored.name,
                format!("{index} as an index"),
                Some(format!("{index} holds no index")),
            )),
        }
    }
}

/// `repository`'s entry from `drive`'s store. The chains are read before
/// the publishes, so a version that lands between the two reads is never a
/// head that the versions lack. Each version's index is as `leading` keeps
/// it, or read while `reads` lets one start.
fn repository_in(
    drive: &DriveId,
    leading: &Arc<Leading>,
    host: &Host,
    bind: BindOf<'_>,
    repository: &RepositoryName,
    reads: &Reads,
) -> SeamResult<RepositoryVersions> {
    let main = Branch::new("main");
    let store = LedDriveStore::new(leading, drive, repository);
    let bound = bound(drive, host, bind, repository, &store);
    if let Ok((binding, history)) = &bound {
        hand_roots(&binding.seams, history, &main);
    }
    let read = store.read()?;
    let channels: Vec<_> = store
        .channels()?
        .into_iter()
        .map(|id| {
            let at = channel(&store, &id);
            (id, at)
        })
        .collect();
    let versions = match &bound {
        Ok((binding, history)) => {
            let ask = OverviewAsk {
                branch: main,
                component: None,
                revision: None,
                at: now(),
            };
            published_versions(&binding.seams, history, &ask)
        }
        Err(not) => unrendered(&store, not),
    };
    let versions = match versions {
        Ok(versions) => Some(versions),
        Err(SeamError::Absent(_)) => None,
        Err(not) => return Err(not),
    };
    let mut indexes = match &bound {
        Ok((binding, _)) => Ok(Indexes::new(&binding.seams)),
        Err(not) => Err(not),
    };
    Ok(entry(
        repository,
        read,
        &channels,
        versions,
        |component, _, index| {
            let indexes = indexes.as_mut().map_err(|not| (**not).clone())?;
            let meta = leading.index(drive, repository, index, || {
                if !reads.start() {
                    return Err(SeamError::unreadable(
                        &source(),
                        format!("the index {index}"),
                        Some(
                            "the time for reading indexes ended before this one's turn. Ask again."
                                .into(),
                        ),
                    ));
                }
                indexes.read(component, index)
            })?;
            Ok(meta.breaking())
        },
    ))
}

/// The checkout of `repository` on `host`, bound for `drive` with `store`
/// as its drive store, in place of the one that would ask this process over
/// its own socket; and its history.
fn bound(
    drive: &DriveId,
    host: &Host,
    bind: BindOf<'_>,
    repository: &RepositoryName,
    store: &LedDriveStore,
) -> SeamResult<(Binding, History)> {
    let checkout = checkout_of_any_case(host, repository)?;
    let mut binding = bind(&checkout, For::Status, drive)?;
    binding.seams.drive_store = Box::new(store.clone());
    let history = binding.history(&checkout)?;
    Ok((binding, history))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::PathBuf;
    use std::rc::Rc;

    use git2::{Repository, RepositoryInitOptions, Signature};
    use proptest::prelude::*;
    use serde_json::{json, Value};
    use tempfile::TempDir;
    use timber_core::{answer_json, Noted, Reported};
    use timber_fakes::{
        FakeSharedHistory, FakeSigner, FakeStore, FakeStores, FakeTreeMerge, Fakes, Fault,
        LandingOp, StoreOp, Times,
    };
    use timber_seams::{
        AgentRules, Approvers, Audience, ChannelId, ChannelName, Claim, ClaimKind,
        DeclaredInstallation, Envelope, InstallationName, InstallationReport, NamedSigner, Record,
        Required, Revision, Signer as _, SignerId, Store, Stores, Version,
    };

    use super::super::drive_store::tests::attached;
    use super::super::host::name;
    use super::*;
    use crate::commands::MOMENT;
    use crate::profiles::drive_store::drive::conformance::moved;
    use crate::profiles::drive_store::drive::open;
    use crate::profiles::drive_store::drive::protocol::{About, Ask, Asked};

    /// The moment of a channel's first move, less one.
    const AT: u64 = 1_767_225_600;

    fn repository(name: &str) -> RepositoryName {
        RepositoryName {
            owner: "acme".into(),
            name: name.into(),
        }
    }

    fn drive(name: &str) -> DriveId {
        DriveId::new(name).unwrap()
    }

    fn next() -> ChannelId {
        ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("next"))
    }

    fn index(n: u32) -> Digest {
        Digest::of(format!("0.{n}.0's index").as_bytes())
    }

    /// The store that a publish records, unless a test gives it another.
    const STORE: &str = "layout, /srv/timber";

    /// The publish of 0.`n`.0 of `lib`, its notes rendered from `notes`.
    fn publish(n: u32, at: &Revision, notes: Option<&[&Revision]>) -> Record {
        publish_to(STORE, n, at, notes)
    }

    /// [`publish`] to `store`.
    fn publish_to(store: &str, n: u32, at: &Revision, notes: Option<&[&Revision]>) -> Record {
        Record::Publish(Publish {
            component: ComponentName::new("lib"),
            version: Version::new(format!("0.{n}.0")),
            tag: format!("lib-v0.{n}.0"),
            revision: at.clone(),
            branch: Branch::new("main"),
            index: index(n),
            store: Source::new(Seam::Store, store),
            notes: notes.map(|commits| timber_seams::VersionNotes {
                from: Noted {
                    last: None,
                    commits: commits.iter().map(|&c| c.clone()).collect(),
                },
                text: "notes\n".into(),
                cut: false,
                digest: Digest::of(b"notes"),
            }),
            link: None,
            outputs: vec![],
        })
    }

    /// A checkout of a repository on `main`, made in the test's own
    /// process, each commit of it landed, over fakes of its own.
    struct Checkout {
        dir: TempDir,
        commits: Vec<Revision>,
        fakes: Fakes,
        /// Each store its binding opened for a record, in order.
        opened: Rc<RefCell<Vec<String>>>,
    }

    /// The fakes' opener, telling each store it opens.
    struct Opening {
        stores: FakeStores,
        opened: Rc<RefCell<Vec<String>>>,
    }

    impl Stores for Opening {
        fn open(&self, store: &Source) -> SeamResult<Box<dyn Store>> {
            self.opened.borrow_mut().push(store.profile.clone());
            self.stores.open(store)
        }

        fn open_for(&self, store: &Source, of: &RepositoryName) -> SeamResult<Box<dyn Store>> {
            self.stores.open_for(store, of)
        }

        fn cache_of(&self, store: &Source) -> SeamResult<Box<dyn Store>> {
            self.stores.cache_of(store)
        }
    }

    impl Checkout {
        fn new() -> Checkout {
            Checkout::of(&["feat: the first thing", "feat: the second thing"])
        }

        /// The checkout whose commits have `messages`.
        fn of(messages: &[&str]) -> Checkout {
            let dir = TempDir::new().unwrap();
            let mut options = RepositoryInitOptions::new();
            let repo = Repository::init_opts(dir.path(), options.initial_head("main")).unwrap();
            let author = Signature::new("A. Uthor", "author@example.com", &git2::Time::new(0, 0));
            let author = author.unwrap();
            let tree = repo.treebuilder(None).unwrap().write().unwrap();
            let tree = repo.find_tree(tree).unwrap();
            let fakes = Fakes::new();
            let mut commits: Vec<Revision> = Vec::new();
            for message in messages {
                let parent = repo.head().ok().map(|head| head.peel_to_commit().unwrap());
                let parents: Vec<_> = parent.iter().collect();
                let made = repo
                    .commit(Some("HEAD"), &author, &author, message, &tree, &parents)
                    .unwrap();
                commits.push(Revision::new(made.to_string()));
                fakes
                    .landing
                    .land(&Branch::new("main"), &commits[commits.len() - 1]);
            }
            fakes.policy.require(
                Audience::Channel(next()),
                Required::Channel {
                    claims: vec![],
                    promotes_from: None,
                    promoted_by: vec![],
                    approvers: Approvers::NoneNamed(vec![]),
                },
            );
            Checkout {
                dir,
                commits,
                fakes,
                opened: Rc::default(),
            }
        }

        fn path(&self) -> PathBuf {
            self.dir.path().to_path_buf()
        }

        fn head(&self) -> &Revision {
            self.commits.last().unwrap()
        }

        /// The publish of 0.`n`.0, its notes rendered from the `n`th commit.
        fn publish(&self, n: u32) -> Record {
            publish(n, self.head(), Some(&[&self.commits[n as usize - 1]]))
        }

        /// The store `named`, as this checkout's binding opens it for a
        /// record, each version it holds an index of with what that says
        /// of a breaking change.
        fn holds(&self, named: &str, indexes: &[(u32, Option<bool>)]) -> FakeStore {
            let store = self.fakes.stores.add(named);
            for &(n, breaking) in indexes {
                let version = Version::new(format!("0.{n}.0"));
                let meta = IndexMeta::new(ComponentName::new("lib"), version, vec![]);
                let meta = meta.unwrap().says_breaking(breaking);
                store.hold_at(&index(n), Held::Manifest(Manifest::Index(meta)));
            }
            store
        }
    }

    /// A host of a temporary folder that leads its stores.
    struct Hosting {
        dir: TempDir,
        host: Host,
        leading: Arc<Leading>,
    }

    impl Hosting {
        fn new() -> Hosting {
            let dir = TempDir::new().unwrap();
            let state = dir.path().join("state/timber");
            std::fs::create_dir_all(&state).unwrap();
            let host = Host::of_state(&state);
            let leading = Arc::new(Leading::new(&state, None).unwrap());
            Hosting { dir, host, leading }
        }

        /// The checkout named to the host as `named`, by a command that
        /// read `drive`'s store.
        fn names(&self, named: &str, checkout: &Checkout, of: &str) {
            let (owner, name_of) = named.split_once('/').unwrap();
            let repository = RepositoryName {
                owner: owner.into(),
                name: name_of.into(),
            };
            name(&self.host, &repository, &checkout.path(), &drive(of)).unwrap();
        }

        fn ask(&self, of: &str, repository: &RepositoryName, ask: Ask) {
            let asked = Asked {
                drive: of.into(),
                repository: repository.clone(),
                roots: vec![],
                ask,
            };
            self.leading.ask(asked).unwrap();
        }

        fn record(&self, of: &str, repository: &RepositoryName, record: Record) {
            self.ask(of, repository, Ask::Record { record });
        }

        /// `channel` moved to 0.1.0 up to 0.`to`.0 in `of`'s store, the
        /// `n`th move `n` seconds after `from`.
        fn promote(&self, of: &str, repository: &RepositoryName, to: u32, from: u64) {
            let mut predecessor: Option<Digest> = None;
            for n in 1..=to {
                let after = predecessor.clone();
                let promotion: Envelope = moved(&next(), n, after.clone(), from + u64::from(n));
                predecessor = Some(promotion.digest());
                let ask = Ask::Append {
                    channel: next(),
                    promotion,
                    predecessor: after,
                };
                self.ask(of, repository, ask);
            }
        }

        /// The question answered, each checkout bound to its fakes.
        fn answers(
            &self,
            checkouts: &[&Checkout],
            of: &str,
            repository: Option<RepositoryName>,
        ) -> SeamResult<DriveVersions> {
            let question = Question {
                question: About::Versions,
                drive: of.into(),
                repository,
                event: None,
            };
            let bind = |at: &Path, command: For, drive: &DriveId| {
                assert_eq!(command, For::Status);
                let checkout = checkouts.iter().find(|c| c.path() == at).unwrap();
                let mut seams = checkout.fakes.seams();
                seams.stores = Box::new(Opening {
                    stores: checkout.fakes.stores.clone(),
                    opened: checkout.opened.clone(),
                });
                Ok(Binding {
                    drive: drive.clone(),
                    seams,
                    store: Source::new(Seam::Store, "fake"),
                    signer: None,
                    trust: vec![],
                    upstreams: Default::default(),
                    shared: Arc::new(FakeSharedHistory),
                    merges: Arc::new(FakeTreeMerge::default()),
                })
            };
            answer(&self.leading, &self.host, &bind, &question, Instant::now())
        }

        /// The answer as an asker reads it.
        fn json(&self, checkouts: &[&Checkout], of: &str) -> Value {
            answer_json(&self.answers(checkouts, of, None))
        }
    }

    /// The names of the repositories an answer holds.
    fn named(answer: &DriveVersions) -> Vec<String> {
        answer
            .repositories
            .iter()
            .map(|entry| entry.repository.to_string())
            .collect()
    }

    /// The one repository's entry of an answer.
    fn only(answer: SeamResult<DriveVersions>) -> RepositoryVersions {
        let mut answer = answer.unwrap();
        assert_eq!(answer.repositories.len(), 1, "{answer:?}");
        answer.repositories.remove(0)
    }

    fn head(entry: &RepositoryVersions) -> (&str, u64) {
        let head = entry.channels[0].head.as_ref().unwrap();
        (head.version.as_str(), head.moved_at)
    }

    fn absent(answer: SeamResult<DriveVersions>) -> String {
        match answer {
            Err(SeamError::Absent(absent)) => absent.what,
            other => panic!("what is not there answered {other:?}"),
        }
    }

    #[test]
    fn answers_each_repository_of_the_drive_in_order() {
        let (hosting, app) = (Hosting::new(), Checkout::new());
        hosting.names("Acme/App", &app, "d1");
        hosting.record("d1", &repository("site"), app.publish(1));
        hosting.record("d1", &repository("app"), app.publish(1));
        hosting.record("d1", &repository("app"), app.publish(2));
        hosting.promote("d1", &repository("app"), 2, AT);
        let answer = hosting.answers(&[&app], "d1", None).unwrap();
        assert_eq!(answer.drive, "d1");
        assert_eq!(named(&answer), ["acme/app", "acme/site"]);
        let entry = &answer.repositories[0];
        assert_eq!(head(entry), ("0.2.0", AT + 2));
        let notes: Vec<&str> = entry
            .versions
            .iter()
            .map(|version| version.notes.as_deref().unwrap())
            .collect();
        assert!(notes[0].contains("The first thing"), "{notes:?}");
        assert!(notes[1].contains("The second thing"), "{notes:?}");
        assert_eq!(entry.versions[0].runs, Ok(vec![]));
        assert_eq!(entry.versions[0].moves[0].moved_at, AT + 1);
    }

    #[test]
    fn answers_the_one_repository_named_in_any_case() {
        let hosting = Hosting::new();
        let at = Revision::new("4f2a9c1");
        for name in ["app", "site"] {
            hosting.record("d1", &repository(name), publish(1, &at, None));
        }
        let named_so = RepositoryName {
            owner: "Acme".into(),
            name: "App".into(),
        };
        let answer = hosting.answers(&[], "d1", Some(named_so)).unwrap();
        assert_eq!(named(&answer), ["acme/app"]);
    }

    #[test]
    fn answers_absent_for_a_repository_the_drive_has_nothing_of() {
        let hosting = Hosting::new();
        let at = Revision::new("4f2a9c1");
        hosting.record("d1", &repository("app"), publish(1, &at, None));
        hosting.record("d2", &repository("other"), publish(1, &at, None));
        let what = absent(hosting.answers(&[], "d1", Some(repository("other"))));
        assert_eq!(what, "repository acme/other in the drive d1");
    }

    #[test]
    fn answers_the_heads_with_no_checkout_on_the_host() {
        let hosting = Hosting::new();
        let at = Revision::new("4f2a9c1");
        hosting.record("d1", &repository("app"), publish(1, &at, None));
        hosting.record("d1", &repository("app"), publish(2, &at, Some(&[&at])));
        hosting.promote("d1", &repository("app"), 2, AT);
        let entry = only(hosting.answers(&[], "d1", None));
        assert_eq!(head(&entry), ("0.2.0", AT + 2));
        let [before, noted] = &entry.versions[..] else {
            panic!("{entry:?}")
        };
        assert!(
            matches!(before.notes, Err(SeamError::Absent(_))),
            "{before:?}"
        );
        for not in [noted.notes.clone().err(), noted.runs.clone().err()] {
            let Some(SeamError::Unreadable(unreadable)) = not else {
                panic!("with no checkout {noted:?}")
            };
            let said = unreadable.said.unwrap();
            assert!(
                said.contains(
                    "repository acme/app: no command run in a checkout of it on this host has \
                     named it"
                ),
                "{said}"
            );
        }
    }

    #[test]
    fn answers_the_heads_beside_notes_that_cannot_be_had() {
        let (hosting, app) = (Hosting::new(), Checkout::new());
        hosting.names("acme/app", &app, "d1");
        let gone = Revision::new("4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c");
        hosting.record("d1", &repository("app"), app.publish(1));
        let lost = publish(2, app.head(), Some(&[&gone]));
        hosting.record("d1", &repository("app"), lost);
        hosting.promote("d1", &repository("app"), 2, AT);
        let entry = only(hosting.answers(&[&app], "d1", None));
        assert_eq!(head(&entry), ("0.2.0", AT + 2));
        assert!(entry.versions[0].notes.is_ok(), "{entry:?}");
        let Err(SeamError::Unreadable(unreadable)) = &entry.versions[1].notes else {
            panic!("notes of a commit that is gone: {entry:?}")
        };
        assert!(unreadable.said.as_deref().unwrap().contains(gone.as_str()));
    }

    #[test]
    fn answers_the_heads_and_the_notes_where_the_landing_cannot_be_read() {
        let (hosting, app) = (Hosting::new(), Checkout::new());
        hosting.names("acme/app", &app, "d1");
        hosting.record("d1", &repository("app"), app.publish(1));
        hosting.promote("d1", &repository("app"), 1, AT);
        let words = "fatal: unable to access 'https://example.com/acme/app.git/'";
        app.fakes.landing.fault(
            LandingOp::Landed,
            Fault::Unreadable(words.into()),
            Times::UntilHealed,
        );
        let entry = only(hosting.answers(&[&app], "d1", None));
        assert_eq!(head(&entry), ("0.1.0", AT + 1));
        assert!(entry.versions[0].notes.is_ok(), "{entry:?}");
        let Err(SeamError::Unreadable(unreadable)) = &entry.versions[0].runs else {
            panic!("with the landing unread: {entry:?}")
        };
        assert_eq!(unreadable.said.as_deref(), Some(words));
    }

    #[test]
    fn answers_which_installation_runs_a_version() {
        let (hosting, app) = (Hosting::new(), Checkout::new());
        hosting.names("acme/app", &app, "d1");
        for n in [1, 2] {
            hosting.record("d1", &repository("app"), app.publish(n));
        }
        hosting.promote("d1", &repository("app"), 2, AT);
        let deployer = SignerId::new("deployer");
        app.fakes.policy.require(
            Audience::Layout,
            Required::Layout {
                claims: vec![],
                given: false,
                signers: vec![NamedSigner {
                    id: deployer.clone(),
                    verified_by: "deployer's key".into(),
                    kinds: vec![ClaimKind::Report],
                    checks: vec![],
                    root: None,
                    installations: None,
                    machines: None,
                }],
            },
        );
        let site = InstallationName::new("site");
        app.fakes.policy.declares_at(
            app.head(),
            DeclaredInstallation {
                name: site.clone(),
                channel: next(),
                waits: false,
                approvers: vec![],
                target: None,
                applied_by: None,
                setup: vec![],
                address: None,
                agents: AgentRules::default(),
            },
        );
        let held = app.fakes.store.put_bytes(b"0.2.0's index").unwrap();
        assert_eq!(held.digest, index(2));
        let report = Reported {
            installation: site.clone(),
            component: next().component_name(),
            channel: next().name,
            version: Version::new("0.2.0"),
            index: index(2),
            runs: index(2),
            converged_at: "2026-12-05T14:02:11Z".into(),
            at: AT + 100,
            credentials: Default::default(),
        };
        let theirs = FakeSigner::new();
        theirs.hold(&deployer);
        let claim = Claim {
            subject: index(2),
            kind: ClaimKind::Report,
            revision: app.head().clone(),
            build: None,
            body: serde_json::to_value(&report).unwrap(),
        };
        let envelope = theirs.sign(&claim, &deployer).unwrap();
        app.fakes.store.attach(&index(2), &envelope).unwrap();
        hosting.record(
            "d1",
            &repository("app"),
            Record::Report(InstallationReport {
                installation: site,
                component: next().component_name(),
                channel: next().name,
                index: index(2),
                envelope,
            }),
        );
        let answer = hosting.json(&[&app], "d1");
        let versions = &answer["value"]["repositories"][0]["versions"];
        assert_eq!(
            versions[1]["runs"],
            json!({ "answer": "ok", "value": [{
                "installation": "site",
                "converged_at": "2026-12-05T14:02:11Z",
                "reported_at": crate::render::utc(AT + 100),
            }] }),
            "{answer}"
        );
        assert_eq!(
            versions[0]["runs"],
            json!({ "answer": "ok", "value": [] }),
            "{answer}"
        );
    }

    #[test]
    fn answers_the_drive_local_as_read_from_its_source() {
        let hosting = Hosting::new();
        let at = Revision::new("4f2a9c1");
        hosting.record("local", &repository("app"), publish(1, &at, None));
        let answer = hosting.json(&[], "local");
        assert_eq!(
            answer["value"]["repositories"][0]["read"], "source",
            "{answer}"
        );
    }

    #[test]
    fn answers_a_store_cut_off_after_a_read_as_last_read_then() {
        let mut hosting = Hosting::new();
        let at = Revision::new("4f2a9c1");
        hosting.record("d1", &repository("app"), publish(1, &at, None));
        hosting.promote("d1", &repository("app"), 1, AT);
        let source = only(hosting.answers(&[], "d1", None));
        assert_eq!(source.read, timber_seams::Read::Source);
        // The first lead ends, and lets the store go, before the next.
        let elsewhere = TempDir::new().unwrap();
        hosting.leading = Arc::new(Leading::new(elsewhere.path(), None).unwrap());
        hosting.leading = Arc::new(attached(&hosting.host.state));
        let cut_off = only(hosting.answers(&[], "d1", None));
        let timber_seams::Read::Kept { at, said } = &cut_off.read else {
            panic!("a store that is cut off was read from its source: {cut_off:?}")
        };
        assert_eq!(*at, MOMENT);
        assert!(!said.is_empty());
        assert_eq!(head(&cut_off), ("0.1.0", AT + 1));
        assert_eq!(cut_off.versions, source.versions);
    }

    #[test]
    fn answers_absent_for_a_drive_this_computer_keeps_no_store_of() {
        let hosting = Hosting::new();
        let what = absent(hosting.answers(&[], "d9", None));
        assert_eq!(what, "timber store for the drive d9 on this computer");
        assert!(!open::folder(&hosting.host.state, &drive("d9")).exists());
        assert_eq!(hosting.leading.drives(), Vec::<String>::new());
    }

    #[test]
    fn answers_a_drive_asked_twice_alike_and_records_nothing() {
        let (hosting, app) = (Hosting::new(), Checkout::new());
        hosting.names("acme/app", &app, "d1");
        hosting.record("d1", &repository("app"), app.publish(1));
        hosting.promote("d1", &repository("app"), 1, AT);
        let held = |event| hosting.leading.wait(&drive("d1"), event, Instant::now());
        let first = hosting.answers(&[&app], "d1", None);
        assert!(first.is_ok(), "{first:?}");
        assert_eq!(hosting.answers(&[&app], "d1", None), first);
        assert_eq!(held(2), Ok(()));
        assert!(held(3).is_err(), "an answer recorded an event");
    }

    /// How many times `store` was asked to read `n`'s index.
    fn reads(store: &FakeStore, n: u32) -> usize {
        store
            .calls()
            .iter()
            .filter(|call| call.op == StoreOp::Read && call.given["digest"] == index(n).to_string())
            .count()
    }

    /// Whether each version of an entry breaks something, in order.
    fn breaking(entry: &RepositoryVersions) -> Vec<&SeamResult<bool>> {
        entry.versions.iter().map(|held| &held.breaking).collect()
    }

    /// What an answer that is not there names.
    fn unsaid(answer: &SeamResult<bool>) -> &str {
        match answer {
            Err(SeamError::Absent(absent)) => &absent.what,
            other => panic!("an index that says nothing answered {other:?}"),
        }
    }

    /// The words of an answer that could not be read, with what it names.
    fn unread(answer: &SeamResult<bool>) -> String {
        match answer {
            Err(not @ SeamError::Unreadable(_)) => not.to_string(),
            other => panic!("an index that was not read answered {other:?}"),
        }
    }

    /// `d1` holding the publishes of 0.1.0 up to 0.`to`.0 of `acme/app`,
    /// whose checkout is `app`, each to [`STORE`].
    fn versions_of(app: &Checkout, to: u32) -> Hosting {
        let hosting = Hosting::new();
        hosting.names("acme/app", app, "d1");
        for n in 1..=to {
            let record = publish(n, app.head(), Some(&[app.head()]));
            hosting.record("d1", &repository("app"), record);
        }
        hosting
    }

    #[test]
    fn breaking_is_yes_no_or_absent_as_each_index_says() {
        let app = Checkout::new();
        let store = app.holds(STORE, &[(1, None), (2, Some(false)), (3, Some(true))]);
        let hosting = versions_of(&app, 3);
        hosting.promote("d1", &repository("app"), 2, AT);
        let entry = only(hosting.answers(&[&app], "d1", None));
        let [first, second, third] = breaking(&entry)[..] else {
            panic!("{entry:?}")
        };
        let what = unsaid(first);
        assert!(what.contains("lib 0.1.0"), "{what}");
        assert_eq!((second, third), (&Ok(false), &Ok(true)));
        // No channel took the version that breaks something.
        assert_eq!(entry.versions[2].moves, []);
        assert_eq!([1, 2, 3].map(|n| reads(&store, n)), [1, 1, 1]);
        assert_eq!(*app.opened.borrow(), [STORE]);
    }

    /// The commits show a break that the index does not say, and the word
    /// is the index's alone.
    #[test]
    fn breaking_that_only_the_history_shows_is_absent() {
        let app = Checkout::of(&["feat!: drop the old flag"]);
        app.holds(STORE, &[(1, None)]);
        let hosting = versions_of(&app, 1);
        let entry = only(hosting.answers(&[&app], "d1", None));
        let notes = entry.versions[0].notes.as_deref().unwrap();
        assert!(notes.contains("Drop the old flag"), "{notes}");
        unsaid(&entry.versions[0].breaking);
    }

    #[test]
    fn breaking_is_read_in_the_store_each_version_was_published_to() {
        let (hosting, app) = (Hosting::new(), Checkout::new());
        hosting.names("acme/app", &app, "d1");
        let stores = [(1, "registry one"), (2, "registry two")]
            .map(|(n, named)| (n, named, app.holds(named, &[(n, Some(true))])));
        for (n, named, _) in &stores {
            let record = publish_to(named, *n, app.head(), None);
            hosting.record("d1", &repository("app"), record);
        }
        let entry = only(hosting.answers(&[&app], "d1", None));
        assert_eq!(breaking(&entry), [&Ok(true), &Ok(true)]);
        let read = stores.map(|(_, _, store)| [1, 2].map(|n| reads(&store, n)));
        assert_eq!(read, [[1, 0], [0, 1]]);
        assert_eq!(*app.opened.borrow(), ["registry two", "registry one"]);
    }

    /// A version that a chain moved a channel to, and whose publish is not
    /// recorded, is read in the bound store.
    #[test]
    fn breaking_of_a_version_with_no_publish_is_read_in_the_bound_store() {
        let (hosting, app) = (Hosting::new(), Checkout::new());
        hosting.names("acme/app", &app, "d1");
        hosting.record("d1", &repository("app"), app.publish(2));
        hosting.promote("d1", &repository("app"), 1, AT);
        app.holds(STORE, &[(2, Some(false))]);
        app.holds(timber_seams::BOUND, &[(1, Some(true))]);
        let entry = only(hosting.answers(&[&app], "d1", None));
        assert_eq!(entry.versions[0].tag, None);
        assert_eq!(breaking(&entry), [&Ok(true), &Ok(false)]);
    }

    #[test]
    fn breaking_in_a_store_that_does_not_answer_is_unreadable_until_it_does() {
        let (hosting, app) = (Hosting::new(), Checkout::new());
        hosting.names("acme/app", &app, "d1");
        let up = app.holds("registry one", &[(1, Some(false))]);
        let down = app.holds("registry two", &[(2, Some(true))]);
        for (n, named) in [(1, "registry one"), (2, "registry two")] {
            let notes: &[&Revision] = &[&app.commits[n as usize - 1]];
            let record = publish_to(named, n, app.head(), Some(notes));
            hosting.record("d1", &repository("app"), record);
        }
        hosting.promote("d1", &repository("app"), 2, AT);
        let words = "connection refused";
        down.fault(
            StoreOp::Read,
            Fault::Unreadable(words.into()),
            Times::UntilHealed,
        );
        let entry = only(hosting.answers(&[&app], "d1", None));
        assert_eq!(entry.versions[0].breaking, Ok(false));
        let said = unread(&entry.versions[1].breaking);
        assert!(said.contains(words), "{said}");
        assert_eq!(head(&entry), ("0.2.0", AT + 2));
        assert!(entry.versions.iter().all(|held| held.notes.is_ok()));

        down.heal(StoreOp::Read);
        let entry = only(hosting.answers(&[&app], "d1", None));
        assert_eq!(breaking(&entry), [&Ok(false), &Ok(true)]);
        assert_eq!((reads(&up, 1), reads(&down, 2)), (1, 2));
    }

    #[test]
    fn breaking_of_an_index_the_store_no_longer_holds_is_unreadable_naming_it() {
        let app = Checkout::new();
        let store = app.holds(STORE, &[(1, Some(false))]);
        let hosting = versions_of(&app, 3);
        // What 0.3.0's digest holds is no index.
        store.hold_at(&index(3), Held::Bytes(b"0.3.0's index".to_vec()));
        let entry = only(hosting.answers(&[&app], "d1", None));
        assert_eq!(entry.versions[0].breaking, Ok(false));
        for (at, n) in [(1, 2), (2, 3)] {
            let said = unread(&entry.versions[at].breaking);
            assert!(said.contains(&index(n).to_string()), "{said}");
        }
    }

    #[test]
    fn breaking_with_no_checkout_on_the_host_is_unreadable_saying_so() {
        let hosting = Hosting::new();
        let at = Revision::new("4f2a9c1");
        for n in [1, 2] {
            hosting.record("d1", &repository("app"), publish(n, &at, None));
        }
        let entry = only(hosting.answers(&[], "d1", None));
        assert_eq!(entry.versions.len(), 2);
        for held in &entry.versions {
            let said = unread(&held.breaking);
            assert!(
                said.contains(
                    "repository acme/app: no command run in a checkout of it on this host has \
                     named it"
                ),
                "{said}"
            );
        }
    }

    /// Where the time ends after one read, the newest version is the one
    /// answered, and the next question reads the others alone.
    #[test]
    fn breaking_past_the_time_for_reads_says_to_ask_again_and_goes_on_then() {
        let app = Checkout::new();
        let says = [(1, Some(false)), (2, None), (3, Some(true))];
        let store = app.holds(STORE, &says);
        let mut hosting = versions_of(&app, 3);
        hosting.promote("d1", &repository("app"), 3, AT);
        let leading = Arc::get_mut(&mut hosting.leading).unwrap();
        leading.read_indexes_for(Duration::ZERO);
        let entry = only(hosting.answers(&[&app], "d1", None));
        assert_eq!(entry.versions[2].breaking, Ok(true));
        for at in [0, 1] {
            let said = unread(&entry.versions[at].breaking);
            assert!(said.contains("Ask again"), "{said}");
        }
        assert_eq!(head(&entry), ("0.3.0", AT + 3));
        assert!(entry.versions.iter().all(|held| held.notes.is_ok()));
        assert_eq!([1, 2, 3].map(|n| reads(&store, n)), [0, 0, 1]);

        let leading = Arc::get_mut(&mut hosting.leading).unwrap();
        leading.read_indexes_for(Duration::from_secs(600));
        let entry = only(hosting.answers(&[&app], "d1", None));
        assert_eq!(entry.versions[0].breaking, Ok(false));
        unsaid(&entry.versions[1].breaking);
        assert_eq!(entry.versions[2].breaking, Ok(true));
        assert_eq!([1, 2, 3].map(|n| reads(&store, n)), [1, 1, 1]);
    }

    /// What a drive holds of a version: whether it has notes, and what its
    /// index says of a breaking change in the store that the drive's
    /// publish names, none where that store does not hold it.
    #[derive(Clone, Debug)]
    struct Holding {
        noted: bool,
        index: Option<Option<bool>>,
    }

    /// What a drive holds of one repository: which of 0.1.0 and 0.2.0 it
    /// has the publish of, and how many moves.
    #[derive(Clone, Debug)]
    struct Holds {
        published: [Option<Holding>; 2],
        moves: u32,
    }

    fn holds() -> impl Strategy<Value = Holds> {
        let holding = (any::<bool>(), any::<Option<Option<bool>>>())
            .prop_map(|(noted, index)| Holding { noted, index });
        (
            proptest::array::uniform2(prop::option::of(holding)),
            0u32..3,
        )
            .prop_map(|(published, moves)| Holds { published, moves })
    }

    /// The repositories the two drives hold: `app` has a checkout on each
    /// host and `site` has none.
    const NAMES: [&str; 2] = ["app", "site"];

    /// `held` recorded in the drive `of` of `hosting`, its moves later in
    /// one drive than in the other, and its versions in a store of the
    /// drive's own, so one digest is another index in each.
    fn fill(hosting: &Hosting, app: &Checkout, of: &str, held: &[Holds; 2]) {
        for (name, held) in NAMES.iter().zip(held) {
            let store = format!("registry {of}/{name}");
            for (n, published) in (1..).zip(&held.published) {
                let Some(holding) = published else { continue };
                let indexes: Vec<_> = holding.index.iter().map(|&says| (n, says)).collect();
                app.holds(&store, &indexes);
                let commits = [&app.commits[n as usize - 1]];
                let notes = holding.noted.then_some(&commits[..]);
                let record = publish_to(&store, n, app.head(), notes);
                hosting.record(of, &repository(name), record);
            }
            let from = if of == "d1" { AT } else { AT + 5_000 };
            hosting.promote(of, &repository(name), held.moves, from);
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..ProptestConfig::default() })]

        /// Whatever two drives hold, and whichever of them the checkout's
        /// entry names, each drive is answered as by a host that holds that
        /// drive's records alone.
        #[test]
        fn an_answer_for_one_drive_is_that_of_a_host_that_holds_it_alone(
            first in proptest::array::uniform2(holds()),
            second in proptest::array::uniform2(holds()),
            entry_names in prop::sample::select(vec!["d1", "d2"]),
        ) {
            let app = Checkout::new();
            let both = Hosting::new();
            both.names("acme/app", &app, entry_names);
            fill(&both, &app, "d1", &first);
            fill(&both, &app, "d2", &second);
            for (of, held) in [("d1", &first), ("d2", &second)] {
                let alone = Hosting::new();
                alone.names("acme/app", &app, of);
                fill(&alone, &app, of, held);
                let asked = [None, Some(repository("app")), Some(repository("site"))];
                for question in asked {
                    // An answer names the host's own files where a checkout
                    // is not there; each host's are in a folder of its own.
                    let said = |hosting: &Hosting| {
                        answer_json(&hosting.answers(&[&app], of, question.clone()))
                            .to_string()
                            .replace(hosting.dir.path().to_str().unwrap(), "")
                    };
                    prop_assert_eq!(said(&both), said(&alone));
                }
            }
        }
    }
}
