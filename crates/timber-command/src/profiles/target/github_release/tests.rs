//! The GitHub release target, the adapter over timber's own
//! `github_release` definition with its code over a scripted GitHub: the
//! token handed to each run, its reads, its refusals, its applies and the target
//! group.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;

use serde_json::{json, Value};
use timber_fakes::{FakeDriveStore, FakeStore, FakeStores, OneStore};
use timber_seams::{
    version_name, Artifact, ArtifactMeta, ChannelId, ChannelName, ComponentName, CredentialName,
    Ecosystem, EcosystemName, Envelope, Given, Held as Holds, Installation, InstallationName,
    Manifest, Name, OutputName, OutputSetting, Put, Seam, Secret, Store, Target, Version,
};

use super::scripted::{Asked, Held, Scripted, CLOCK};
use super::*;
use crate::credentials::file::stand_in::given as handing;
use crate::profiles::target::adapter::definition::Typed;
use crate::profiles::target::adapter::proof::proven;
use crate::profiles::target::adapter::table::Table;
use crate::profiles::target::adapter::{self, Adapter};
use crate::profiles::target::{read_shipped, Reaching};
use proptest::prelude::*;

const COMPONENT: &str = "flume";
const CREDENTIAL: &str = "FLUME_RELEASES";
const TOKEN: &str = "ghp_0123456789secret";
const REVISION: &str = "4f2a9c1d8e0b7a6c5f4e3d2c1b0a998877665544";
const LINUX: &str = "flume-x86_64-linux.tar.gz";
const DARWIN: &str = "flume-aarch64-darwin.tar.gz";

fn repository() -> RepositoryName {
    RepositoryName {
        owner: "boomdrivedev".into(),
        name: "flume".into(),
    }
}

fn installation(name: &str, settings: Value) -> Installation {
    Installation {
        name: InstallationName::new(name),
        channel: ChannelId::new(
            Some(ComponentName::new(COMPONENT)),
            ChannelName::new("stable"),
        ),
        waits: false,
        settings,
    }
}

/// The table attaching the outputs `files`.
fn table(files: &[&str]) -> Value {
    json!({ "credential": CREDENTIAL, "files": files })
}

/// `github`, whose release carries the Linux and Darwin binaries.
fn github() -> Installation {
    installation("github", table(&[LINUX, DARWIN]))
}

/// The table attaching the outputs `files` to a GitHub Action's release,
/// setting `draft = true`.
fn draft_table(files: &[&str]) -> Value {
    json!({ "credential": CREDENTIAL, "files": files, "draft": true })
}

/// `action`, a GitHub Action's release carrying the Linux and Darwin
/// binaries, its table setting `draft = true`.
fn action() -> Installation {
    installation("action", draft_table(&[LINUX, DARWIN]))
}

/// The commit version `version` of the component was published from, one
/// of its own.
fn commit(version: &str) -> String {
    format!("{:0<40}", version.replace('.', ""))
}

/// The tag version `version` of the component was claimed under.
fn tag(version: &str) -> String {
    format!("v{version}")
}

/// The notes of version `version`.
fn notes(version: &str) -> String {
    format!("## {version}\n\n### Features\n\n- flume grows\n")
}

/// The bytes of the output `output` at version `version`.
fn binary(output: &str, version: &str) -> Vec<u8> {
    format!("{output} at {version}").into_bytes()
}

/// The line of the checksum file of `name`, whose bytes are `bytes`.
fn line(name: &str, bytes: &[u8]) -> Vec<u8> {
    format!("{}  {name}\n", Digest::of(bytes).hex()).into_bytes()
}

/// `held` holding each of the Linux and Darwin binaries of `version` and
/// its checksum file.
fn carrying(held: Held, version: &str) -> Held {
    [LINUX, DARWIN].into_iter().fold(held, |held, output| {
        let bytes = binary(output, version);
        held.with(output, &bytes)
            .with(&checksum_name(output), &line(output, &bytes))
    })
}

/// A store that answers a read of a digest it was told stands for another
/// with what that other holds, so the target group can hand the target a
/// version at a digest of its own choosing, as the core hands one after
/// its verify.
#[derive(Clone, Default)]
struct Aliased {
    store: FakeStore,
    aliases: Rc<RefCell<BTreeMap<Digest, Digest>>>,
}

impl Store for Aliased {
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        self.store.put_bytes(bytes)
    }
    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        self.store.put_artifact(manifest)
    }
    fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
        self.store.put_copy(manifest, digest)
    }
    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        self.store.attach(subject, attestation)
    }
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        self.store.claims_of(digest)
    }
    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        self.store.name(name, to, expected)
    }
    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.store.resolve(name)
    }
    fn read(&self, digest: &Digest) -> SeamResult<Holds> {
        let to = self.aliases.borrow().get(digest).cloned();
        self.store.read(to.as_ref().unwrap_or(digest))
    }
    fn bytes_of(&self, digest: &Digest) -> SeamResult<Vec<u8>> {
        let to = self.aliases.borrow().get(digest).cloned();
        self.store.bytes_of(to.as_ref().unwrap_or(digest))
    }
    fn versions(&self, ecosystem: &Ecosystem, name: &EcosystemName) -> SeamResult<Vec<Version>> {
        self.store.versions(ecosystem, name)
    }
    fn cache_entries(
        &self,
    ) -> SeamResult<Vec<(timber_seams::BuildId, SeamResult<timber_seams::Pushed>)>> {
        self.store.cache_entries()
    }
    fn remove_cache_entry(
        &self,
        build: &timber_seams::BuildId,
        listed: &timber_seams::Pushed,
    ) -> SeamResult<()> {
        self.store.remove_cache_entry(build, listed)
    }
}

/// What a test publishes of a version.
struct Publishing<'a> {
    version: &'a str,
    component: &'a str,
    files: Vec<(&'a str, &'a str, Vec<u8>)>,
    notes: Option<Vec<u8>>,
    revision: Option<&'a str>,
    repository: Option<RepositoryName>,
}

impl<'a> Publishing<'a> {
    /// Version `version` of the component as its publish makes it: the
    /// Linux and Darwin binaries as file artifacts, its notes, the
    /// revision and the checkout's repository.
    fn of(version: &'a str) -> Publishing<'a> {
        Publishing {
            version,
            component: COMPONENT,
            files: vec![
                ("file", LINUX, binary(LINUX, version)),
                ("file", DARWIN, binary(DARWIN, version)),
            ],
            notes: Some(notes(version).into_bytes()),
            revision: Some(REVISION),
            repository: Some(repository()),
        }
    }
}

/// The checkout every run runs in.
const CHECKOUT: &str = "/work/flume";

/// A store, a drive store holding no
/// record until a test records one, a scripted GitHub and the adapter over
/// timber's own definition, its code over them.
struct World {
    store: Aliased,
    drive_store: FakeDriveStore,
    github: Scripted,
    target: Adapter,
}

impl World {
    fn new() -> World {
        World::of(Ok(repository()))
    }

    /// The world with the checkout's repository `repository`.
    fn of(repository: SeamResult<RepositoryName>) -> World {
        let store = Aliased::default();
        let drive_store = FakeDriveStore::new();
        let github = Scripted::new(&source());
        let target = over(
            &github,
            Reaching {
                stores: Box::new(OneStore(store.clone())),
                drive_store: Box::new(drive_store.clone()),
                store: Box::new(store.clone()),
            },
            repository,
        );
        World {
            store,
            drive_store,
            github,
            target,
        }
    }

    /// `publishing` put into the store as a publish puts a version: each
    /// file and the notes an artifact of one layer, the index naming them,
    /// and the version's name at the index; and the version verified.
    fn publish(&self, publishing: Publishing<'_>) -> Verified {
        let store = &self.store.store;
        let version = Version::new(publishing.version);
        let notes = publishing
            .notes
            .map(|bytes| ("notes", publishing.component, bytes));
        let mut artifacts = Vec::new();
        for (ecosystem, name, bytes) in publishing.files.into_iter().chain(notes) {
            let layer = store.put_bytes(&bytes).unwrap().digest;
            let meta = ArtifactMeta::new(
                Ecosystem::new(ecosystem),
                EcosystemName::new(name),
                version.clone(),
            )
            .unwrap();
            let manifest = Manifest::Artifact {
                meta: meta.clone(),
                layers: vec![layer],
            };
            let digest = store.put_artifact(&manifest).unwrap().digest;
            artifacts.push(Artifact { digest, meta });
        }
        let component = ComponentName::new(publishing.component);
        let index = IndexMeta::new(component.clone(), version.clone(), artifacts)
            .unwrap()
            .with(
                publishing.revision.map(Revision::new),
                publishing.repository,
            );
        let digest = store.put_artifact(&Manifest::Index(index)).unwrap().digest;
        let tag = tag(publishing.version);
        store
            .name(&version_name(&component, &tag), &digest, None)
            .unwrap();
        let store = Source::new(Seam::Store, "fake");
        proven(Verified::new(digest, version, tag, store))
    }

    /// Version `version` of the component published, and GitHub holding
    /// its tag at its revision, as its publish pushed it.
    fn version(&self, version: &str) -> Verified {
        let verified = self.publish(Publishing::of(version));
        self.github.holds_tag(verified.tag(), REVISION);
        verified
    }

    /// Version `version` of the component published from a commit of its
    /// own, [`commit`]'s, and GitHub holding its tag there.
    fn version_at(&self, version: &str) -> Verified {
        let commit = commit(version);
        let verified = self.publish(Publishing {
            revision: Some(&commit),
            ..Publishing::of(version)
        });
        self.github.holds_tag(verified.tag(), &commit);
        verified
    }
}

/// The adapter over timber's own definition in a checkout of `repository`,
/// reading through `reaching`, its code over `github`.
fn over(github: &Scripted, reaching: Reaching, repository: SeamResult<RepositoryName>) -> Adapter {
    let definition = read_shipped(
        adapter::github_release::NAME,
        adapter::github_release::DEFINITION,
    )
    .unwrap();
    Adapter::new(definition, Path::new(CHECKOUT), repository, reaching).with_code(Box::new(
        GithubRelease::with_backend(Box::new(github.clone())),
    ))
}

/// What the core hands each operation: the token and a newline.
fn given() -> Given {
    handing(&[(CREDENTIAL, &format!("{TOKEN}\n"))])
}

/// The words of a refusal by the target.
fn refused_said<T: std::fmt::Debug>(answer: SeamResult<T>) -> String {
    match answer {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.source, source());
            assert_eq!(r.why, Why::Said);
            r.said.expect("the target's words")
        }
        other => panic!("answered {other:?}, not refused"),
    }
}

/// What an unreadable answer by the target names, and its words.
fn unreadable<T: std::fmt::Debug>(answer: SeamResult<T>) -> (String, String) {
    match answer {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, source());
            (u.what, u.said.expect("the words"))
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

/// An answer's words, whatever it is.
fn words<T: std::fmt::Debug>(answer: &SeamResult<T>) -> String {
    format!("{answer:?}")
}

mod credential {
    //! Requirement: The credential is the installation's, handed by
    //! value.

    use super::*;

    #[test]
    fn the_token_is_handed_with_its_trailing_newline_trimmed() {
        let world = World::new();
        let version = world.version("0.31.0");
        world.target.apply(&github(), &version, &given()).unwrap();
        world.target.current(&github(), &given()).unwrap();
        world.target.report(&github(), &given()).unwrap();
        let tokens = world.github.tokens();
        assert_eq!(tokens.len(), 9, "{:?}", world.github.ran());
        assert!(tokens.iter().all(|t| t == TOKEN), "{tokens:?}");
    }

    #[test]
    fn the_token_is_in_no_answers_words() {
        let world = World::new();
        let version = world.version("0.31.0");
        let words_of_gh = "HTTP 403: Resource not accessible by personal access token";
        world.github.fails("create", words_of_gh);
        let applied = world.target.apply(&github(), &version, &given());
        let (_, said) = unreadable(world.target.apply(&github(), &version, &given()));
        assert_eq!(said, words_of_gh);
        let current = world.target.current(&github(), &given());
        let report = world.target.report(&github(), &given());
        for answer in [words(&applied), words(&current), words(&report)] {
            assert!(!answer.contains(TOKEN), "{answer}");
        }
        assert!(!format!("{:?}", world.github.asked()).contains(TOKEN));
    }
}

mod reads {
    //! Requirements: desired is the channel's head; current is the
    //! version of the release GitHub marks latest; current is unread where
    //! no release names a version; report is the latest release's version
    //! and when GitHub updated it.

    use super::*;

    /// `version` applied and its release marked latest.
    fn converged(world: &World, version: &str) -> Verified {
        let verified = world.version(version);
        world.target.apply(&github(), &verified, &given()).unwrap();
        verified
    }

    #[test]
    fn nothing_is_live_only_where_github_lists_no_published_release() {
        let world = World::new();
        world.version("0.31.0");
        let what = "version live on installation github of flume";
        let absent = |answer: Result<(), SeamError>| match answer {
            Err(SeamError::Absent(a)) => assert_eq!(a.what, what),
            other => panic!("answered {other:?}, not absent"),
        };
        absent(world.target.current(&github(), &given()).map(drop));
        absent(world.target.report(&github(), &given()).map(drop));
        assert_eq!(
            world.github.ran(),
            ["latest", "releases", "latest", "releases"]
        );
    }

    /// GitHub answers 404 for the latest release of a repository that the key
    /// may not see too, and then lists no releases.
    #[test]
    fn a_repository_whose_releases_cannot_be_listed_is_unread() {
        let world = World::new();
        world.github.fails("releases", "gh: Not Found (HTTP 404)");
        let (_, said) = unreadable(world.target.current(&github(), &given()));
        assert_eq!(said, "gh: Not Found (HTTP 404)");
    }

    #[test]
    fn another_components_version_under_the_same_tag_is_not_taken() {
        let world = World::new();
        let theirs = world.publish(Publishing {
            component: "sluice",
            ..Publishing::of("0.31.0")
        });
        world.github.holds_tag(theirs.tag(), REVISION);
        world
            .github
            .holds_release(theirs.tag(), Held::of(theirs.tag(), "sluice's", false));
        world.github.marks_latest(theirs.tag());
        for (what, said) in [
            unreadable(world.target.current(&github(), &given())),
            unreadable(world.target.report(&github(), &given())),
        ] {
            assert_eq!(what, "what installation github of flume runs");
            assert!(
                said.starts_with(
                    "the release github.com/boomdrivedev/flume marks latest is of the tag \
                     v0.31.0, which names no version of flume that the drive store records or \
                     the store holds"
                ),
                "{said}"
            );
        }
    }

    /// A target over `world`'s GitHub and drive store, opening each
    /// record's store through `stores` and bound beside `bound`.
    fn beside(world: &World, stores: FakeStores, bound: &FakeStore) -> Adapter {
        over(
            &world.github,
            Reaching {
                stores: Box::new(stores),
                drive_store: Box::new(world.drive_store.clone()),
                store: Box::new(bound.clone()),
            },
            Ok(repository()),
        )
    }

    #[test]
    fn the_latest_releases_version_recorded_in_first_is_read_there() {
        let world = World::new();
        let published = converged(&world, "0.31.0");
        let first = world.store.store.clone();
        let second = FakeStore::named("second");
        let stores = FakeStores::new(second.clone());
        stores.bind("first", first.clone());
        timber_seams::DriveStore::record(
            &world.drive_store,
            &timber_seams::Record::Publish(timber_seams::Publish {
                component: ComponentName::new(COMPONENT),
                version: published.version().clone(),
                tag: published.tag().to_string(),
                revision: Revision::new(REVISION),
                branch: timber_seams::Branch::new("main"),
                index: published.index().clone(),
                store: Source::new(Seam::Store, "first"),
                notes: None,
                link: None,
                outputs: vec![],
            }),
        )
        .unwrap();
        let target = beside(&world, stores, &second);
        let before = first.calls().len();
        assert_eq!(
            target.current(&github(), &given()),
            Ok(published.index().clone())
        );
        assert!(
            first.calls()[before..]
                .iter()
                .any(|c| c.op == timber_fakes::StoreOp::Read
                    && c.given["digest"] == json!(published.index())),
            "the index was not read in first"
        );
        assert!(
            second.calls().is_empty(),
            "the bound store was asked: {:?}",
            second.calls()
        );
    }

    #[test]
    fn a_tag_recorded_nowhere_and_named_in_no_store_is_unread_naming_it() {
        let world = World::new();
        world.github.marks_latest("nightly");
        let second = FakeStore::named("second");
        let target = beside(&world, FakeStores::new(second.clone()), &second);
        let (what, said) = unreadable(target.current(&github(), &given()));
        assert_eq!(what, "what installation github of flume runs");
        assert!(said.contains("the tag nightly"), "{said}");
        assert!(
            said.contains("names no version of flume that the drive store records"),
            "{said}"
        );
    }

    #[test]
    fn a_latest_release_whose_tag_github_holds_elsewhere_is_unread_naming_both_revisions() {
        let world = World::new();
        converged(&world, "0.31.0");
        let other = "9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0d";
        world.github.holds_tag("v0.31.0", other);
        for (what, said) in [
            unreadable(world.target.current(&github(), &given())),
            unreadable(world.target.report(&github(), &given())),
        ] {
            assert_eq!(what, "what installation github of flume runs");
            assert!(
                said.starts_with(&format!(
                    "github.com/boomdrivedev/flume holds the tag v0.31.0 of its latest release \
                     at {other}, and the index the store resolves the tag to names the revision \
                     {REVISION}"
                )),
                "{said}"
            );
        }
    }

    #[test]
    fn an_unread_checkout_repository_is_the_answer_with_nothing_asked() {
        let reason = SeamError::unreadable(
            &Source::new(Seam::Store, "the checkout"),
            "the repository of this checkout",
            Some("its remote origin names no owner and name".into()),
        );
        let world = World::of(Err(reason.clone()));
        let version = world.version("0.31.0");
        assert_eq!(
            world.target.current(&github(), &given()),
            Err(reason.clone())
        );
        assert_eq!(
            world.target.report(&github(), &given()),
            Err::<Running, _>(reason.clone())
        );
        assert_eq!(
            world.target.apply(&github(), &version, &given()),
            Err(reason)
        );
        assert_eq!(world.github.ran(), Vec::<&str>::new());
    }
}

mod draft_reads {
    //! Requirements: A draft table's current is the version that its
    //! highest major version tag names; A draft table's current is unread
    //! where no major version tag names a version; A draft table's report
    //! is the version that v<major> names and when its release was
    //! updated.

    use super::*;

    /// What a draft table's current answers unread, once it names what
    /// `action` runs; its words.
    fn unread_current(world: &World) -> String {
        let (what, said) = unreadable(world.target.current(&action(), &given()));
        assert_eq!(what, "what installation action of flume runs");
        said
    }

    #[test]
    fn draft_current_after_a_converged_apply_answers_the_index() {
        let world = World::new();
        let verified = world.version_at("1.4.0");
        world.target.apply(&action(), &verified, &given()).unwrap();
        assert_eq!(
            world.target.current(&action(), &given()),
            Ok(verified.index().clone())
        );
        let asked = world.github.asked();
        assert_eq!(asked.last(), Some(&Asked::Tags), "{asked:?}");
    }

    #[test]
    fn draft_current_of_two_majors_answers_the_highest() {
        let world = World::new();
        world.version_at("1.5.0");
        let second = world.version_at("2.0.0");
        world.github.holds_major("v1", &commit("1.5.0"));
        world.github.holds_major("v2", &commit("2.0.0"));
        assert_eq!(
            world.target.current(&action(), &given()),
            Ok(second.index().clone())
        );
        // By number, not by the names' order.
        let tenth = world.version_at("10.0.0");
        world.github.holds_major("v10", &commit("10.0.0"));
        assert_eq!(
            world.target.current(&action(), &given()),
            Ok(tenth.index().clone())
        );
    }

    #[test]
    fn draft_current_with_no_major_tag_says_that_nothing_is_live() {
        let world = World::new();
        world.version_at("1.4.0");
        // Neither a leading zero nor a suffix makes a major version tag.
        world.github.holds_tag("v01", &commit("1.4.0"));
        world.github.holds_tag("v1-rc", &commit("1.4.0"));
        let current = world.target.current(&action(), &given());
        assert!(matches!(current, Err(SeamError::Absent(_))), "{current:?}");
    }

    #[test]
    fn draft_current_of_a_major_tag_made_by_hand_is_unread_naming_it_and_the_commit() {
        let world = World::new();
        world.version_at("1.4.0");
        let elsewhere = "9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0d";
        world.github.holds_major("v1", elsewhere);
        let said = unread_current(&world);
        assert!(
            said.starts_with(&format!(
                "github.com/boomdrivedev/flume holds the major version tag v1 at {elsewhere}, \
                 where no version 1 of flume that the drive store records or the store \
                 holds is tagged"
            )),
            "{said}"
        );
    }

    #[test]
    fn draft_current_of_a_version_of_another_major_at_the_commit_is_unread() {
        let world = World::new();
        world.version_at("2.0.0");
        world.github.holds_major("v1", &commit("2.0.0"));
        let said = unread_current(&world);
        assert!(
            said.contains(
                "where no version 1 of flume that the drive store records or the store \
                 holds is tagged"
            ),
            "{said}"
        );
    }

    #[test]
    fn draft_report_answers_the_index_and_its_releases_updated_at() {
        let world = World::new();
        let verified = world.version_at("1.4.0");
        world.target.apply(&action(), &verified, &given()).unwrap();
        let draft = world.github.release_of("v1.4.0").unwrap();
        assert!(draft.draft);
        let when = "2026-12-17T10:00:00Z";
        world.github.holds_release("v1.4.0", draft.updated(when));
        assert_eq!(
            world.target.report(&action(), &given()),
            Ok(Running {
                digest: verified.index().clone(),
                converged_at: when.into(),
                note: None,
            })
        );
        let ran = world.github.ran();
        assert_eq!(ran[ran.len() - 2..], ["tags", "releases"]);
    }

    #[test]
    fn draft_report_of_a_version_with_no_release_is_unread_naming_its_tag() {
        let world = World::new();
        world.version_at("1.4.0");
        world.github.holds_major("v1", &commit("1.4.0"));
        let (what, said) = unreadable(world.target.report(&action(), &given()));
        assert_eq!(what, "when installation action of flume converged");
        assert!(
            said.starts_with("github.com/boomdrivedev/flume holds no release of the tag v1.4.0"),
            "{said}"
        );
    }

    #[test]
    fn draft_report_of_a_release_with_no_updated_at_is_unread_naming_its_tag() {
        let world = World::new();
        world.version_at("1.4.0");
        world.github.holds_major("v1", &commit("1.4.0"));
        world
            .github
            .holds_release("v1.4.0", Held::of("v1.4.0", &notes("1.4.0"), true));
        let (what, said) = unreadable(world.target.report(&action(), &given()));
        assert_eq!(what, "when installation action of flume converged");
        assert!(
            said.starts_with("GitHub answered the release of the tag v1.4.0 with no updated_at"),
            "{said}"
        );
    }

    #[test]
    fn draft_report_where_current_is_unread_is_unread_with_its_reason() {
        let world = World::new();
        world.version_at("1.4.0");
        let current = world.target.current(&action(), &given());
        assert!(current.is_err(), "{current:?}");
        assert_eq!(
            world.target.report(&action(), &given()),
            current.map(|_| unreachable!())
        );
        assert!(!world.github.ran().contains(&"releases"));
    }

    #[test]
    fn draft_current_of_several_versions_at_the_commit_is_unread_naming_each() {
        let world = World::new();
        world.version_at("1.4.0");
        let at = commit("1.4.0");
        world.publish(Publishing {
            revision: Some(&at),
            ..Publishing::of("1.4.1")
        });
        world.github.holds_tag("v1.4.1", &at);
        world.github.holds_major("v1", &at);
        let said = unread_current(&world);
        assert!(
            said.contains("several versions 1 of flume are tagged, v1.4.0, v1.4.1"),
            "{said}"
        );
    }
}

mod refusals {
    //! Requirements: The release is the checkout's repository's; Apply
    //! reads the notes and the assets by digest; Apply releases only the
    //! tag GitHub holds at the version's revision.

    use super::*;

    /// The refusal `publishing`'s apply answers, once nothing but `ran`
    /// was asked of GitHub.
    fn refused_after(world: &World, verified: &Verified, ran: &[&str]) -> String {
        let said = refused_said(world.target.apply(&github(), verified, &given()));
        assert_eq!(world.github.ran(), ran, "{said}");
        said
    }

    #[test]
    fn another_repositorys_index_is_refused_naming_both() {
        let world = World::new();
        let sluice = RepositoryName {
            owner: "boomdrivedev".into(),
            name: "sluice".into(),
        };
        let verified = world.publish(Publishing {
            repository: Some(sluice),
            ..Publishing::of("0.31.0")
        });
        let said = refused_after(&world, &verified, &[]);
        assert!(
            said.contains("names the publishing repository boomdrivedev/sluice, and this checkout is of boomdrivedev/flume"),
            "{said}"
        );
        let none = world.publish(Publishing {
            repository: None,
            ..Publishing::of("0.32.0")
        });
        let said = refused_after(&world, &none, &[]);
        assert!(said.contains("names no publishing repository"), "{said}");
    }

    #[test]
    fn an_index_naming_no_revision_is_refused() {
        let world = World::new();
        let verified = world.publish(Publishing {
            revision: None,
            ..Publishing::of("0.31.0")
        });
        let said = refused_after(&world, &verified, &[]);
        assert!(
            said.contains(
                "of version 0.31.0 names no revision, so the tag v0.31.0 cannot be checked"
            ),
            "{said}"
        );
    }

    #[test]
    fn notes_that_are_not_utf8_are_refused() {
        let world = World::new();
        let verified = world.publish(Publishing {
            notes: Some(vec![b'#', 0xff, b'\n']),
            ..Publishing::of("0.31.0")
        });
        let said = refused_after(&world, &verified, &[]);
        assert!(
            said.starts_with("the notes of version 0.31.0 are not UTF-8"),
            "{said}"
        );
    }

    #[test]
    fn a_tag_github_does_not_hold_is_refused_naming_it_and_the_repository() {
        let world = World::new();
        let verified = world.publish(Publishing::of("0.31.0"));
        let said = refused_after(&world, &verified, &["tag"]);
        assert!(
            said.starts_with("github.com/boomdrivedev/flume holds no tag v0.31.0"),
            "{said}"
        );
        assert_eq!(world.github.asked(), [Asked::Tag("v0.31.0".into())]);
    }

    #[test]
    fn a_tag_at_another_revision_is_refused_naming_it_and_both_revisions() {
        for installation in [github(), action()] {
            let world = World::new();
            let verified = world.publish(Publishing::of("0.31.0"));
            let other = "9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0d";
            world.github.holds_tag("v0.31.0", other);
            let said = refused_said(world.target.apply(&installation, &verified, &given()));
            assert_eq!(world.github.ran(), ["tag"], "{said}");
            assert_eq!(
                said,
                format!(
                    "github.com/boomdrivedev/flume holds the tag v0.31.0 at {other}, and the \
                     index of version 0.31.0 names the revision {REVISION}"
                )
            );
            assert!(world.github.release_of("v0.31.0").is_none());
            // No tag is made or moved, v<major> among them.
            assert!(
                !world
                    .github
                    .ran()
                    .iter()
                    .any(|op| ["reference", "set"].contains(op)),
                "{:?}",
                world.github.ran()
            );
            assert_eq!(world.github.major("v0"), None);
        }
    }
}

mod applies {
    //! Requirements: Apply makes a release the tag lacks as a draft;
    //! Apply attaches each asset the release does not hold; Apply
    //! publishes the release last, marked latest; GitHub's words are the
    //! answer.

    use super::*;

    fn upload(tag: &str, assets: &[&str]) -> Asked {
        Asked::Upload {
            tag: tag.into(),
            assets: assets.iter().map(|a| a.to_string()).collect(),
        }
    }

    fn publish(tag: &str, version: &str) -> Asked {
        Asked::Publish {
            tag: tag.into(),
            notes: notes(version),
        }
    }

    /// The release of `tag` holding each named asset of `version`'s
    /// bytes and its checksum file, published or a draft.
    fn holding(tag: &str, version: &str, draft: bool) -> Held {
        carrying(Held::of(tag, &notes(version), draft), version)
    }

    #[test]
    fn a_first_apply_makes_a_draft_uploads_its_assets_and_publishes_it_latest() {
        let world = World::new();
        let verified = world.version("0.31.0");
        assert_eq!(world.target.apply(&github(), &verified, &given()), Ok(()));
        assert_eq!(
            world.github.asked(),
            [
                Asked::Tag("v0.31.0".into()),
                Asked::Release("v0.31.0".into()),
                Asked::Create {
                    tag: "v0.31.0".into(),
                    notes: notes("0.31.0"),
                },
                upload(
                    "v0.31.0",
                    &[LINUX, &checksum_name(LINUX), DARWIN, &checksum_name(DARWIN),],
                ),
                publish("v0.31.0", "0.31.0"),
            ]
        );
        let release = world.github.release_of("v0.31.0").unwrap();
        assert!(!release.draft && !release.prerelease, "{release:?}");
        assert_eq!(release.title, "v0.31.0");
        assert_eq!(release.notes, notes("0.31.0"));
        assert_eq!(release, holding("v0.31.0", "0.31.0", false).updated(CLOCK));
        assert_eq!(world.github.latest_tag().as_deref(), Some("v0.31.0"));
    }

    /// What the release holds of an asset before an apply.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Before {
        /// Nothing of its name.
        Lacking,
        /// The version's bytes, uploaded.
        Uploaded,
        /// Other bytes, uploaded.
        Other,
        /// The version's bytes, their upload not finished.
        Starter,
        /// The version's bytes, GitHub answering no digest of them.
        NoDigest,
    }

    fn before() -> impl Strategy<Value = Before> {
        prop::sample::select(vec![
            Before::Lacking,
            Before::Uploaded,
            Before::Other,
            Before::Starter,
            Before::NoDigest,
        ])
    }

    proptest! {
        /// An apply makes a release only where the tag has none, uploads
        /// in one run each asset the table names, and each one's checksum
        /// file, that the release holds in no uploaded asset of the
        /// version's bytes or of their line, removes none, and
        /// publishes the release last, marked latest: from no release, a
        /// draft an earlier apply left, or a release published, whatever
        /// of its assets it holds, none to every one
        /// (a-github-release-target-runs-gh-with-a-token-read-at-use,
        /// a-github-release-is-made-only-for-its-versions-tag).
        #[test]
        fn an_apply_uploads_each_named_asset_the_release_lacks_and_removes_none(
            release in prop::option::of(any::<bool>()),
            named in prop::sample::subsequence(vec![LINUX, DARWIN], 0..=2),
            assets in prop::array::uniform4(before()),
            by_hand in any::<bool>(),
        ) {
            let world = World::new();
            let verified = world.version("0.31.0");
            // Each file and its checksum file, in the order of `assets`.
            let all: Vec<(String, Vec<u8>)> = [LINUX, DARWIN]
                .into_iter()
                .flat_map(|output| {
                    let bytes = binary(output, "0.31.0");
                    let sum = (checksum_name(output), line(output, &bytes));
                    [(output.to_string(), bytes), sum]
                })
                .collect();
            let held = release.map(|draft| {
                let mut held = Held::of("v0.31.0", &notes("0.31.0"), draft);
                for ((asset, made), before) in all.iter().zip(assets) {
                    let bytes = match before {
                        Before::Lacking => continue,
                        Before::Other => b"other bytes",
                        _ => made.as_slice(),
                    };
                    held = held.with(asset, bytes);
                    let kept = held.assets.get_mut(asset).unwrap();
                    match before {
                        Before::Starter => kept.state = "starter".into(),
                        Before::NoDigest => kept.digest = None,
                        _ => {}
                    }
                }
                if by_hand {
                    held = held.with("checksums.txt", b"made by hand");
                }
                held
            });
            if let Some(held) = &held {
                world.github.holds_release("v0.31.0", held.clone());
            }
            let installation = installation("github", table(&named));
            prop_assert_eq!(world.target.apply(&installation, &verified, &given()), Ok(()));

            let attached: Vec<(&(String, Vec<u8>), Before)> = all
                .iter()
                .zip(assets)
                .filter(|((asset, _), _)| {
                    named.iter().any(|&n| *asset == n || *asset == checksum_name(n))
                })
                .collect();
            let lacking: Vec<&str> = attached
                .iter()
                .filter(|(_, before)| held.is_none() || *before != Before::Uploaded)
                .map(|((asset, _), _)| asset.as_str())
                .collect();
            let mut ran = vec!["tag", "release"];
            if held.is_none() {
                ran.push("create");
            }
            if !lacking.is_empty() {
                ran.push("upload");
            }
            ran.push("publish");
            prop_assert_eq!(world.github.ran(), ran);
            if !lacking.is_empty() {
                prop_assert!(world.github.asked().contains(&upload("v0.31.0", &lacking)));
            }
            let mut after = held.unwrap_or_else(|| Held::of("v0.31.0", &notes("0.31.0"), true));
            for ((asset, made), _) in &attached {
                after = after.with(asset, made);
            }
            after.draft = false;
            prop_assert_eq!(world.github.release_of("v0.31.0"), Some(after.updated(CLOCK)));
            prop_assert_eq!(world.github.latest_tag(), Some("v0.31.0".to_string()));
        }
    }

    #[test]
    fn a_move_back_marks_the_earlier_release_latest_again_with_its_notes() {
        let world = World::new();
        let earlier = world.version("0.30.0");
        let later = world.version("0.31.0");
        world.target.apply(&github(), &earlier, &given()).unwrap();
        world.target.apply(&github(), &later, &given()).unwrap();
        assert_eq!(
            world.target.current(&github(), &given()),
            Ok(later.index().clone())
        );
        let mut edited = world.github.release_of("v0.30.0").unwrap();
        edited.notes = "edited by hand".into();
        world.github.holds_release("v0.30.0", edited);
        let before = world.github.asked().len();
        world.target.apply(&github(), &earlier, &given()).unwrap();
        assert_eq!(
            world.github.asked()[before..],
            [
                Asked::Tag("v0.30.0".into()),
                Asked::Release("v0.30.0".into()),
                publish("v0.30.0", "0.30.0"),
            ]
        );
        assert_eq!(world.github.latest_tag().as_deref(), Some("v0.30.0"));
        assert_eq!(
            world.github.release_of("v0.30.0").unwrap().notes,
            notes("0.30.0")
        );
        assert_eq!(
            world.target.current(&github(), &given()),
            Ok(earlier.index().clone())
        );
        // A table without draft makes or moves no tag.
        assert!(
            !world
                .github
                .ran()
                .iter()
                .any(|op| ["reference", "set"].contains(op)),
            "{:?}",
            world.github.ran()
        );
    }

    #[test]
    fn a_failure_at_each_step_is_the_answer_in_ghs_words_and_nothing_runs_after() {
        let words = "HTTP 403: Resource not accessible by personal access token (https://api.github.com/repos/boomdrivedev/flume/releases)";
        for (step, ran) in [
            ("release", &["tag", "release"][..]),
            ("create", &["tag", "release", "create"][..]),
            ("upload", &["tag", "release", "create", "upload"][..]),
            (
                "publish",
                &["tag", "release", "create", "upload", "publish"][..],
            ),
        ] {
            let world = World::new();
            let verified = world.version("0.31.0");
            world.github.fails(step, words);
            let (_, said) = unreadable(world.target.apply(&github(), &verified, &given()));
            assert_eq!(said, words, "{step}");
            assert_eq!(world.github.ran(), ran, "{step}");
            assert_ne!(
                world.github.latest_tag().as_deref(),
                Some("v0.31.0"),
                "{step}"
            );
        }
    }
}

// Requirement: Apply attaches each asset the release does not hold,
// whatever its name and wherever its bytes are

const LIST: &str = "list.txt";
const SUM: &str = "list.txt.sum";

/// A code whose apply attaches two files of its own, no output of the
/// component's, to the release of the version's tag.
struct Attaching {
    github: Scripted,
    folder: std::path::PathBuf,
}

impl Code for Attaching {
    fn current(&self, _: &Handed<'_>) -> SeamResult<Digest> {
        unreachable!("the test applies alone")
    }

    fn report(&self, _: &Handed<'_>) -> SeamResult<Running> {
        unreachable!("the test applies alone")
    }

    fn apply(&self, handed: &Handed<'_>, applied: &Applied<'_>) -> SeamResult<Option<String>> {
        let attachments = [LIST, SUM]
            .into_iter()
            .map(|name| Attachment::read(handed.source, &self.folder, name))
            .collect::<SeamResult<Vec<_>>>()?;
        let at = GithubRelease::at(handed);
        let tag = applied.version.tag();
        let held = self.github.release(&at, tag)?.unwrap().assets;
        GithubRelease::with_backend(Box::new(self.github.clone()))
            .attach(&at, tag, &held, &attachments)
            .map(|()| None)
    }
}

/// The world whose GitHub holds the release `held`, its target
/// attaching what `folder` holds.
fn attaching(folder: &Path, held: Held) -> (World, Verified) {
    let mut world = World::new();
    let verified = world.version("0.31.0");
    world.github.holds_release("v0.31.0", held);
    let github = world.github.clone();
    world.target = world.target.with_code(Box::new(Attaching {
        github,
        folder: folder.to_path_buf(),
    }));
    (world, verified)
}

#[test]
fn attachments_of_their_own_names_are_compared_uploaded_and_left_when_held() {
    let folder = tempfile::tempdir().unwrap();
    for name in [LIST, SUM] {
        fs::write(folder.path().join(name), name).unwrap();
    }
    let bare = Held::of("v0.31.0", "", true).with("by-hand.txt", b"by hand");
    for (held, uploaded) in [
        (bare.clone(), vec![LIST, SUM]),
        (
            bare.clone()
                .with(LIST, b"other bytes")
                .with(SUM, SUM.as_bytes()),
            vec![LIST],
        ),
        (
            bare.with(LIST, LIST.as_bytes()).with(SUM, SUM.as_bytes()),
            vec![],
        ),
    ] {
        let (world, verified) = attaching(folder.path(), held.clone());
        world.target.apply(&github(), &verified, &given()).unwrap();
        let mut asked = vec![Asked::Release("v0.31.0".into())];
        if !uploaded.is_empty() {
            asked.push(Asked::Upload {
                tag: "v0.31.0".into(),
                assets: uploaded.iter().map(|name| name.to_string()).collect(),
            });
        }
        assert_eq!(world.github.asked(), asked);
        let after = held.with(LIST, LIST.as_bytes()).with(SUM, SUM.as_bytes());
        assert_eq!(world.github.release_of("v0.31.0"), Some(after));
    }
}

#[test]
fn attachments_with_no_file_are_unreadable_naming_it_with_nothing_asked() {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join(LIST), LIST).unwrap();
    let (world, verified) = attaching(folder.path(), Held::of("v0.31.0", "", true));
    let (what, _) = unreadable(world.target.apply(&github(), &verified, &given()));
    assert!(what.contains(SUM), "{what}");
    assert_eq!(world.github.ran(), Vec::<&str>::new());
}

// Requirement: A checksum file holds what shasum prints

#[test]
fn checksum_line_is_what_shasum_prints() {
    let (files, sums) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    fs::write(files.path().join(LIST), "hello\n").unwrap();
    let list = Attachment::read(&source(), files.path(), LIST).unwrap();
    let sum = list.checksum(&source(), sums.path()).unwrap();
    assert_eq!(sum.name, "list.txt.sha256");
    assert_eq!(sum.file, sums.path().join("list.txt.sha256"));
    let line = b"5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03  list.txt\n";
    assert_eq!(fs::read(&sum.file).unwrap(), line);
    assert_eq!(sum.digest, Digest::of(line));
}

#[test]
fn checksum_file_not_written_is_unreadable_naming_it() {
    let files = tempfile::tempdir().unwrap();
    fs::write(files.path().join(LIST), "hello\n").unwrap();
    let list = Attachment::read(&source(), files.path(), LIST).unwrap();
    let (what, _) = unreadable(
        list.checksum(&source(), &files.path().join("no-folder"))
            .map(|sum| sum.name),
    );
    assert!(what.contains("list.txt.sha256"), "{what}");
}

// Requirement: No two assets of a release have one name

#[test]
fn clashing_files_are_unreadable_naming_both_with_nothing_run() {
    let sum = checksum_name(LINUX);
    // In either order, and for a draft table too.
    for settings in [
        table(&[LINUX, &sum]),
        table(&[&sum, DARWIN, LINUX]),
        draft_table(&[LINUX, &sum]),
    ] {
        let world = World::new();
        let verified = world.publish(Publishing {
            files: vec![
                ("file", LINUX, binary(LINUX, "0.31.0")),
                ("file", DARWIN, binary(DARWIN, "0.31.0")),
                ("file", &sum, b"the output's own bytes".to_vec()),
            ],
            ..Publishing::of("0.31.0")
        });
        world.github.holds_tag(verified.tag(), REVISION);
        let github = installation("github", settings);
        for (what, said) in [
            unreadable(world.target.current(&github, &given())),
            unreadable(world.target.apply(&github, &verified, &given())),
            unreadable(world.target.report(&github, &given())),
        ] {
            assert_eq!(what, "setting files of installation github of flume");
            assert!(
                said.contains(&format!("files names both {LINUX} and {sum}")),
                "{said}"
            );
        }
        assert_eq!(world.github.ran(), Vec::<&str>::new());
    }
}

/// The table attaching the outputs `files` and the version's proof.
fn proof_table(files: &[&str]) -> Value {
    json!({ "credential": CREDENTIAL, "files": files, "proof": true })
}

/// `github`, whose release carries the binaries and the version's proof.
fn proving() -> Installation {
    installation("github", proof_table(&[LINUX, DARWIN]))
}

/// The folder of the site's cases of a proof, whose records and moves are real
/// signed ones.
fn case(file: &str) -> Vec<u8> {
    let cases = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../site/public/examples/version-proof/cases");
    fs::read(cases.join(file)).unwrap()
}

fn proof_of(file: &str) -> timber_seams::Proof {
    serde_json::from_slice(&case(file)).unwrap()
}

/// The kept release of `1.0.0` after the channel moved to it, to `1.1.0` and
/// back, whose proof holds the three moves.
const WAY_BACK: &str = "a-release-after-going-back.json";

/// `verified` as an apply hands it over: with the proof of the case `file`, and
/// with `moves`, every one of its channel. The code judges neither, so the
/// case's version is another.
fn with_moves(verified: Verified, file: &str, moves: &[Envelope]) -> Verified {
    let proof = proof_of(file);
    verified.with_proof(Ok(proof)).with_moves(moves.to_vec())
}

// Requirement: No file of the table takes the proof's name

#[test]
fn a_file_named_as_the_proof_is_unreadable_with_nothing_run() {
    for asks in [true, false] {
        let mut settings = table(&[LINUX, PROOF]);
        settings["proof"] = json!(asks);
        let github = installation("github", settings);
        let world = World::new();
        let verified = world.publish(Publishing {
            files: vec![
                ("file", LINUX, binary(LINUX, "0.31.0")),
                ("file", PROOF, b"the output's own bytes".to_vec()),
            ],
            ..Publishing::of("0.31.0")
        });
        world.github.holds_tag(verified.tag(), REVISION);
        for (what, said) in [
            unreadable(world.target.current(&github, &given())),
            unreadable(world.target.apply(&github, &verified, &given())),
            unreadable(world.target.report(&github, &given())),
        ] {
            assert_eq!(what, "setting files of installation github of flume");
            assert!(said.contains(&format!("files names {PROOF}")), "{said}");
        }
        assert_eq!(world.github.ran(), Vec::<&str>::new());
    }
}

// Requirement: No release is made without a proof that can be read

#[test]
fn a_proof_that_cannot_be_read_makes_no_release() {
    let world = World::new();
    let verified = world.version("0.31.0");
    let records = Source::new(Seam::Store, "registry");
    let not = SeamError::unreadable(&records, "the records beside it", Some("503".into()));
    let moves = proof_of(WAY_BACK).moves;
    let unread = verified.clone().with_proof(Err(not)).with_moves(moves);
    let (what, said) = unreadable(world.target.apply(&proving(), &unread, &given()));
    assert_eq!(what, "the proof of version 0.31.0");
    assert!(said.contains("503"), "{said}");
    // So does a version handed over with no move of its channel.
    let (what, said) = unreadable(world.target.apply(&proving(), &verified, &given()));
    assert_eq!(what, "the proof of version 0.31.0");
    assert!(said.contains("no move"), "{said}");
    assert_eq!(world.github.ran(), Vec::<&str>::new());
}

/// The release of a version that its channel came back to holds the very file
/// that the site keeps as a case, which a reader made from the guide's words
/// alone checks.
#[test]
fn the_released_proof_is_the_published_cases() {
    let world = World::new();
    let moves = proof_of(WAY_BACK).moves;
    let verified = with_moves(world.version("1.0.0"), "going-back.json", &moves);
    world.target.apply(&proving(), &verified, &given()).unwrap();
    let held = world.github.uploaded("v1.0.0", PROOF).unwrap();
    assert!(held == case(WAY_BACK), "the asset is not the kept case");
}

mod proofs {
    //! Requirements: The table turns the release's proof on; A release's
    //! proof holds every move of its channel; Each later apply writes the
    //! release's proof again; An immutable release keeps the proof that it
    //! has; A release's proof holds the listed kinds of record alone; A draft
    //! table's apply leaves the release as a person left it.

    use timber_core::Reported;
    use timber_seams::{
        Address, Branch, Claim, ClaimKind, Fingerprint, Origin, Proof, Signature, SignerId,
        TestOutcome, TestResult, IN_TOTO,
    };
    use timber_verify::profiles::signer::workflow::Root;
    use timber_verify::proof::{check, Anchors, Answer, Checked, Given as Policy, Taken};

    use super::*;

    /// The moves of the way back: to `1.0.0`, to `1.1.0`, and to `1.0.0`.
    fn moves() -> Vec<Envelope> {
        let moves = proof_of(WAY_BACK).moves;
        assert_eq!(moves.len(), 3);
        moves
    }

    /// Version `1.0.0` after the first `n` moves.
    fn first(world: &World, n: usize) -> Verified {
        with_moves(world.version("1.0.0"), "one-file.json", &moves()[..n])
    }

    /// The proof that `tag`'s release holds, as an apply uploaded it.
    fn held(world: &World, tag: &str) -> Proof {
        let bytes = world.github.uploaded(tag, PROOF).expect("a proof");
        serde_json::from_slice(&bytes).unwrap()
    }

    fn assets(world: &World, tag: &str) -> Vec<String> {
        let release = world.github.release_of(tag).unwrap();
        release.assets.into_keys().collect()
    }

    /// The assets of each upload that ran, in order.
    fn uploads(world: &World) -> Vec<Vec<String>> {
        let asked = world.github.asked().into_iter();
        asked
            .filter_map(|asked| match asked {
                Asked::Upload { assets, .. } => Some(assets),
                _ => None,
            })
            .collect()
    }

    /// What the report of `installation` says beside the version that runs.
    fn note(world: &World, installation: &Installation) -> Option<String> {
        world.target.report(installation, &given()).unwrap().note
    }

    /// `proof` as a reader checks it who last took the move `taken`, by the
    /// policy that the site keeps beside its cases.
    fn read(proof: &Proof, taken: &Digest) -> SeamResult<Checked> {
        let policy = Policy::read("policy.toml", case("policy.toml"), &|path| {
            Ok(Some(case(path)))
        })?;
        let anchors = Anchors {
            policy: &policy,
            repository: &Address::parse("https://github.com/acme/shop").unwrap(),
            component: &ComponentName::new("shop"),
            channel: &ChannelName::new("beta"),
            branch: &Branch::new("main"),
            taken: Taken::Move(taken),
            files: &[],
        };
        // A day after the last move.
        check(proof, &anchors, &Root::public_good(), 1_798_329_600)
    }

    #[test]
    fn a_projects_release_holds_its_files_and_its_proof() {
        let world = World::new();
        let verified = first(&world, 1);
        let table = installation("github", proof_table(&[LINUX]));
        world.target.apply(&table, &verified, &given()).unwrap();
        assert_eq!(
            assets(&world, "v1.0.0"),
            [LINUX, &checksum_name(LINUX), PROOF]
        );
        let proof = held(&world, "v1.0.0");
        assert_eq!(proof.indexes, proof_of("one-file.json").indexes);
        assert_eq!(proof.indexes.len(), 1);
        assert_eq!(note(&world, &table), None);
    }

    #[test]
    fn a_table_that_does_not_ask_uploads_none_and_leaves_the_one_there() {
        let world = World::new();
        let verified = first(&world, 1);
        let before = Held::of("v1.0.0", "", false).with(PROOF, b"from before");
        world.github.holds_release("v1.0.0", before.clone());
        assert!(!world.target.keeps_moves(&github()).unwrap());
        world.target.apply(&github(), &verified, &given()).unwrap();
        assert!(!uploads(&world).concat().contains(&PROOF.to_string()));
        let after = world.github.release_of("v1.0.0").unwrap();
        assert_eq!(after.assets[PROOF], before.assets[PROOF]);
    }

    #[test]
    fn a_release_of_notes_alone_holds_the_proof_alone() {
        let world = World::new();
        let verified = first(&world, 1);
        let table = installation("github", proof_table(&[]));
        world.target.apply(&table, &verified, &given()).unwrap();
        assert_eq!(assets(&world, "v1.0.0"), [PROOF]);
    }

    /// Every move that the version was handed over with, and not those alone
    /// that the proof for a deploy tool begins with.
    #[test]
    fn a_release_after_others_holds_every_move() {
        let world = World::new();
        let verified = with_moves(world.version("1.0.0"), "going-back.json", &moves());
        assert_eq!(verified.proof().unwrap().unwrap().moves.len(), 2);
        world.target.apply(&proving(), &verified, &given()).unwrap();
        assert_eq!(held(&world, "v1.0.0").moves, moves());
    }

    #[test]
    fn the_same_move_applied_again_uploads_nothing() {
        let world = World::new();
        let verified = first(&world, 1);
        world.target.apply(&proving(), &verified, &given()).unwrap();
        world.target.apply(&proving(), &verified, &given()).unwrap();
        world
            .target
            .keep_moves(&proving(), &verified, &given())
            .unwrap();
        assert_eq!(uploads(&world).len(), 1);
    }

    /// `claim` in an envelope that nobody verifies here.
    fn signed(claim: Claim) -> Envelope {
        let claim = claim.naming(&Origin::NONE, Some(&ComponentName::new("shop")));
        let signature = Signature {
            signer: SignerId::new("host"),
            keyid: "k1".into(),
            sig: vec![7, 7],
            material: None,
        };
        let envelope = Envelope::signed(IN_TOTO, claim.payload(), signature);
        let read = Claim::from_envelope(&envelope).expect("a claim");
        assert_eq!(read.kind, claim.kind);
        envelope
    }

    /// The index of the first version's proof.
    fn index_of(verified: &Verified) -> Digest {
        let proof = verified.proof().unwrap().unwrap();
        proof.indexes.keys().next().unwrap().clone()
    }

    /// `kind` on the first version's index, whose body is `body`.
    fn claim(verified: &Verified, kind: ClaimKind, body: Value) -> Envelope {
        signed(Claim {
            subject: index_of(verified),
            kind,
            revision: Revision::new(REVISION),
            build: None,
            body,
        })
    }

    /// The report that an apply of `installation` attaches beside the version.
    fn report(verified: &Verified, installation: &str) -> Envelope {
        let index = index_of(verified);
        let print = Fingerprint::new("hmac-sha256:53538d15");
        let report = Reported {
            installation: InstallationName::new(installation),
            component: ComponentName::new("shop"),
            channel: ChannelName::new("inner-ring"),
            version: Version::new("1.0.0"),
            index: index.clone(),
            runs: index,
            converged_at: "2026-12-22T00:00:30Z".into(),
            at: 1_798_000_000,
            credentials: BTreeMap::from([(CredentialName::of("CLOUD_KEY").unwrap(), print)]),
        };
        signed(report.claim(Revision::new(REVISION)))
    }

    /// `verified` with `more` beside its claims, as a later apply gathers them.
    fn with_claims(verified: &Verified, more: Vec<Envelope>) -> Verified {
        let mut proof = verified.proof().unwrap().unwrap().clone();
        proof.claims.extend(more);
        verified.clone().with_proof(Ok(proof))
    }

    /// The second apply finds the report that the first one attached, and so
    /// does the one that finds the version running.
    #[test]
    fn two_applies_of_one_move_upload_the_proof_once() {
        let world = World::new();
        let verified = first(&world, 1);
        let after = with_claims(&verified, vec![report(&verified, "github")]);
        world.target.apply(&proving(), &verified, &given()).unwrap();
        world.target.apply(&proving(), &after, &given()).unwrap();
        world
            .target
            .keep_moves(&proving(), &after, &given())
            .unwrap();
        assert_eq!(uploads(&world).len(), 1, "{:?}", uploads(&world));
    }

    #[test]
    fn a_second_apply_of_one_move_says_nothing_of_an_immutable_release() {
        let world = World::new();
        let verified = first(&world, 1);
        let after = with_claims(&verified, vec![report(&verified, "github")]);
        world.target.apply(&proving(), &verified, &given()).unwrap();
        world.github.locks("v1.0.0");
        world.target.apply(&proving(), &after, &given()).unwrap();
        assert_eq!(note(&world, &proving()), None);
        world
            .target
            .keep_moves(&proving(), &after, &given())
            .unwrap();
        assert_eq!(note(&world, &proving()), None);
        assert_eq!(uploads(&world).len(), 1);
    }

    /// Beside the version stand another installation's report, a test that ran
    /// on one, another channel's move, a record of each other kind that the
    /// guide does not list, and one of a kind that timber does not know.
    #[test]
    fn a_releases_proof_names_no_installation_and_no_credential() {
        let world = World::new();
        let verified = first(&world, 1);
        let tested = |suite: &str, installation: Option<&str>| {
            let result = TestResult {
                result: TestOutcome::Passed,
                suite: Some(timber_seams::Suite::new(suite)),
                installation: installation.map(InstallationName::new),
            };
            signed(result.claim(index_of(&verified), Revision::new(REVISION), None))
        };
        let rebuild = timber_seams::catalogue::rebuild(&timber_seams::catalogue::Rebuild {
            revision: Revision::new(REVISION),
            build: None,
            matched: true,
            at: 1_798_000_000,
            artifact: "pkg:generic/web.tar.gz@1.0.0".into(),
            provenances: vec![],
        });
        let listed = [
            tested("e2e", None),
            claim(&verified, ClaimKind::Rebuild, rebuild),
        ];
        let secret = json!({ "says": "inner-ring" });
        let link = json!({ "name": "publish", "materials": [
            { "name": "source", "digest": { "gitCommit": REVISION } },
        ] });
        let to_beta = moves().remove(0);
        let moved = to_beta.changed(|held| {
            let said = String::from_utf8(held.payload.clone()).unwrap();
            let said = said.replace(r#""channel":"beta""#, r#""channel":"inner-ring""#);
            held.payload = said.into_bytes();
        });
        assert_ne!(moved, to_beta);
        let unknown = Envelope::signed(
            IN_TOTO,
            br#"{"predicateType":"https://later.example","says":"inner-ring"}"#.to_vec(),
            moved.signatures[0].clone(),
        );
        let others = [
            report(&verified, "production-eu"),
            tested("smoke", Some("production-eu")),
            moved,
            claim(&verified, ClaimKind::LayoutPolicy, secret.clone()),
            claim(&verified, ClaimKind::PolicyChange, secret.clone()),
            claim(&verified, ClaimKind::PolicyLanding, secret.clone()),
            claim(&verified, ClaimKind::Fetch, secret),
            claim(&verified, ClaimKind::Link, link),
            unknown,
        ];
        let beside = with_claims(&verified, [&others[..], &listed[..]].concat());
        world.target.apply(&proving(), &beside, &given()).unwrap();

        let proof = held(&world, "v1.0.0");
        let built = verified.proof().unwrap().unwrap().claims.clone();
        assert_eq!(proof.claims, [&built[..], &listed[..]].concat());
        for envelope in proof.claims.iter().chain(&proof.moves) {
            let said = String::from_utf8_lossy(&envelope.payload);
            for name in ["production-eu", "inner-ring", "CLOUD_KEY", "53538d15"] {
                assert!(!said.contains(name), "{name} in {said}");
            }
        }
    }

    /// The version runs, and its table asks for the proof since.
    #[test]
    fn a_release_made_before_takes_the_proof_alone() {
        let world = World::new();
        let verified = first(&world, 1);
        let mut before = carrying(Held::of("v1.0.0", "edited by hand", false), "1.0.0");
        before.title = "Version 1.0.0".into();
        world.github.holds_release("v1.0.0", before.clone());
        world.github.marks_latest("v0.9.0");
        assert!(world.target.keeps_moves(&proving()).unwrap());
        world
            .target
            .keep_moves(&proving(), &verified, &given())
            .unwrap();
        assert_eq!(world.github.ran(), ["tag", "release", "upload"]);
        assert_eq!(uploads(&world), [[PROOF]]);
        let mut after = world.github.release_of("v1.0.0").unwrap();
        after.assets.remove(PROOF);
        assert_eq!(after, before);
        assert_eq!(world.github.latest_tag().as_deref(), Some("v0.9.0"));
    }

    #[test]
    fn an_upload_that_stopped_half_way_is_finished() {
        let world = World::new();
        let verified = first(&world, 1);
        world.target.apply(&proving(), &verified, &given()).unwrap();
        // The draft with one file, and the proof's upload not finished.
        let mut stopped = world.github.release_of("v1.0.0").unwrap();
        stopped.draft = true;
        for name in [DARWIN.to_string(), checksum_name(DARWIN)] {
            stopped.assets.remove(&name);
        }
        stopped.assets.get_mut(PROOF).unwrap().state = "starter".into();
        world.github.holds_release("v1.0.0", stopped);
        world.target.apply(&proving(), &verified, &given()).unwrap();
        let last = uploads(&world).pop().unwrap();
        assert_eq!(last, [DARWIN, &checksum_name(DARWIN), PROOF]);
        assert!(world.github.published("v1.0.0"));
    }

    /// The version that runs has a release that GitHub locked before its table
    /// asked for a proof.
    #[test]
    fn an_immutable_release_with_no_proof_is_said_to_have_none() {
        let world = World::new();
        let verified = first(&world, 1);
        let release = carrying(Held::of("v1.0.0", "", false), "1.0.0").locked();
        world.github.holds_release("v1.0.0", release);
        world.github.marks_latest("v1.0.0");
        world
            .target
            .keep_moves(&proving(), &verified, &given())
            .unwrap();
        assert_eq!(uploads(&world), Vec::<Vec<String>>::new());
        let said = note(&world, &proving()).unwrap();
        assert!(
            said.contains("v1.0.0") && said.contains("immutable"),
            "{said}"
        );
        assert!(said.contains(&format!("has no {PROOF}")), "{said}");
    }

    /// Of an Action's release that a person published, an apply writes the
    /// proof and `v1` alone.
    #[test]
    fn an_actions_release_a_person_published_takes_the_proof_alone() {
        let world = World::new();
        let verified = with_moves(world.version_at("1.4.0"), "one-file.json", &moves());
        // It lacks the files too, which stay the person's to add.
        let mut theirs = Held::of("v1.4.0", "a text of their own", false);
        theirs.title = "Version 1.4.0".into();
        world.github.holds_release("v1.4.0", theirs.clone());
        let mut settings = draft_table(&[LINUX, DARWIN]);
        settings["proof"] = json!(true);
        let action = installation("action", settings);
        world.target.apply(&action, &verified, &given()).unwrap();
        assert_eq!(
            world.github.ran(),
            ["tag", "release", "upload", "reference", "set"]
        );
        assert_eq!(uploads(&world), [[PROOF]]);
        assert_eq!(world.github.major("v1"), Some(commit("1.4.0")));
        let mut after = world.github.release_of("v1.4.0").unwrap();
        after.assets.remove(PROOF);
        assert_eq!(after, theirs);
        assert_eq!(world.github.latest_tag(), None);
    }

    /// Version `1.0.0` applied at the first move, `1.1.0` at the second, and
    /// `1.0.0` again at the third, its release locked at its publish where
    /// `locked`.
    fn went_back(world: &World, locked: bool) {
        let apply = |verified: &Verified| {
            world.target.apply(&proving(), verified, &given()).unwrap();
        };
        let [first, second] = ["1.0.0", "1.1.0"].map(|version| world.version_at(version));
        let moves = moves();
        apply(&with_moves(first.clone(), "one-file.json", &moves[..1]));
        if locked {
            world.github.locks("v1.0.0");
        }
        apply(&with_moves(second, "applied-again.json", &moves[..2]));
        apply(&with_moves(first, "one-file.json", &moves));
    }

    /// The reader last took `1.1.0`, and the release of `1.0.0` holds the move
    /// to it and the one back, which is not refused: a person's key made it, so
    /// the case's policy leaves it not checked.
    #[test]
    fn a_way_back_is_taken_from_a_release_that_takes_files() {
        let world = World::new();
        went_back(&world, false);
        let to_second = moves()[1].payload_digest();
        let proof = held(&world, "v1.0.0");
        let checked = read(&proof, &to_second).unwrap();
        let answer = &checked.last.answer;
        assert!(matches!(answer, Answer::NotChecked { .. }), "{answer:?}");
        assert_eq!(proof.moves, moves());
        assert_eq!(note(&world, &proving()), None);
        assert_eq!(world.github.latest_tag().as_deref(), Some("v1.0.0"));
    }

    /// The release keeps the file of the first move, so the same reader is
    /// refused, and the apply says why.
    #[test]
    fn a_way_back_is_refused_from_a_release_that_takes_none() {
        let world = World::new();
        went_back(&world, true);
        let to_second = moves()[1].payload_digest();
        let proof = held(&world, "v1.0.0");
        assert_eq!(proof.moves, moves()[..1]);
        match read(&proof, &to_second) {
            Err(SeamError::Refused(_)) => {}
            Ok(checked) => assert!(
                matches!(checked.last.answer, Answer::Refused { .. }),
                "{checked:?}"
            ),
            Err(other) => panic!("{other}"),
        }
        let said = note(&world, &proving()).unwrap();
        assert!(
            said.contains("v1.0.0") && said.contains("immutable"),
            "{said}"
        );
        assert!(
            said.contains("ends before the channel's last move"),
            "{said}"
        );
        assert_eq!(world.github.latest_tag().as_deref(), Some("v1.0.0"));
    }
}

mod checksums {
    //! Requirements: Each named file has its checksum file beside it; No
    //! two assets of a release have one name; Apply attaches each asset
    //! the release does not hold.

    use super::*;

    /// The names of the assets that each upload the scripted GitHub was
    /// asked for carried.
    fn uploads(world: &World) -> Vec<Vec<String>> {
        let asked = world.github.asked().into_iter();
        asked
            .filter_map(|asked| match asked {
                Asked::Upload { assets, .. } => Some(assets),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_draft_tables_release_holds_the_checksum_files() {
        let world = World::new();
        let verified = world.version_at("1.4.0");
        let action = installation("action", draft_table(&[LINUX]));
        world.target.apply(&action, &verified, &given()).unwrap();
        let release = world.github.release_of("v1.4.0").unwrap();
        assert!(release.draft, "{release:?}");
        let bytes = binary(LINUX, "1.4.0");
        let holding = Held::of("v1.4.0", "", true)
            .with(LINUX, &bytes)
            .with(&checksum_name(LINUX), &line(LINUX, &bytes));
        assert_eq!(release.assets, holding.assets);
    }

    #[test]
    fn a_table_with_no_files_attaches_none() {
        let world = World::new();
        let verified = world.version("0.31.0");
        let github = installation("github", json!({ "credential": CREDENTIAL }));
        world.target.apply(&github, &verified, &given()).unwrap();
        let release = world.github.release_of("v0.31.0").unwrap();
        assert!(release.assets.is_empty(), "{release:?}");
        assert!(uploads(&world).is_empty());
    }

    #[test]
    fn a_checksum_file_of_other_bytes_is_uploaded_alone() {
        let world = World::new();
        let verified = world.version("0.31.0");
        let right = carrying(Held::of("v0.31.0", &notes("0.31.0"), false), "0.31.0");
        let sum = checksum_name(LINUX);
        world
            .github
            .holds_release("v0.31.0", right.clone().with(&sum, b"other bytes"));
        world.target.apply(&github(), &verified, &given()).unwrap();
        assert_eq!(uploads(&world), [[sum]]);
        let release = world.github.release_of("v0.31.0").unwrap();
        assert_eq!(release.assets, right.assets);
    }

    #[test]
    fn a_release_made_before_checksum_files_takes_them_and_no_other_asset() {
        let world = World::new();
        let verified = world.version("0.31.0");
        let before = Held::of("v0.31.0", &notes("0.31.0"), false)
            .with(LINUX, &binary(LINUX, "0.31.0"))
            .with(DARWIN, &binary(DARWIN, "0.31.0"));
        world.github.holds_release("v0.31.0", before.clone());
        world.target.apply(&github(), &verified, &given()).unwrap();
        assert_eq!(
            uploads(&world),
            [[checksum_name(LINUX), checksum_name(DARWIN)]]
        );
        let release = world.github.release_of("v0.31.0").unwrap();
        assert_eq!(release.assets, carrying(before, "0.31.0").assets);
    }

    #[test]
    fn a_second_apply_uploads_nothing_and_leaves_the_release_as_it_was() {
        let world = World::new();
        let verified = world.version("0.31.0");
        world.target.apply(&github(), &verified, &given()).unwrap();
        let first = world.github.release_of("v0.31.0");
        assert_eq!(uploads(&world).len(), 1);
        world.target.apply(&github(), &verified, &given()).unwrap();
        assert_eq!(uploads(&world).len(), 1, "{:?}", world.github.asked());
        assert_eq!(world.github.release_of("v0.31.0"), first);
        assert_eq!(world.github.latest_tag().as_deref(), Some("v0.31.0"));
    }

    #[test]
    fn an_output_named_as_a_checksum_file_that_files_does_not_name_changes_nothing() {
        let world = World::new();
        let sum = checksum_name(LINUX);
        let bytes = binary(LINUX, "0.31.0");
        let verified = world.publish(Publishing {
            files: vec![
                ("file", LINUX, bytes.clone()),
                ("file", &sum, b"the output's own bytes".to_vec()),
            ],
            ..Publishing::of("0.31.0")
        });
        world.github.holds_tag(verified.tag(), REVISION);
        let github = installation("github", table(&[LINUX]));
        world.target.apply(&github, &verified, &given()).unwrap();
        let release = world.github.release_of("v0.31.0").unwrap();
        let holding = Held::of("v0.31.0", "", false)
            .with(LINUX, &bytes)
            .with(&sum, &line(LINUX, &bytes));
        assert_eq!(release.assets, holding.assets);
    }
}

mod draft_applies {
    //! Requirements: The table's draft holds an Action's release; A draft
    //! table's apply leaves the release as a person left it; A draft
    //! table's apply sets v<major> to the version's commit.

    use super::*;

    #[test]
    fn draft_apply_of_a_first_version_leaves_a_draft_with_its_assets_unmarked() {
        let world = World::new();
        let verified = world.version_at("1.4.0");
        assert_eq!(world.target.apply(&action(), &verified, &given()), Ok(()));
        let release = world.github.release_of("v1.4.0").unwrap();
        assert!(release.draft && !release.prerelease, "{release:?}");
        assert_eq!(release.title, "v1.4.0");
        assert_eq!(release.notes, notes("1.4.0"));
        assert_eq!(
            release.assets.keys().collect::<Vec<_>>(),
            [DARWIN, &checksum_name(DARWIN), LINUX, &checksum_name(LINUX)],
            "{release:?}"
        );
        assert!(!world.github.published("v1.4.0"));
        assert_eq!(world.github.latest_tag(), None);
    }

    #[test]
    fn draft_apply_leaves_a_release_a_person_published_as_they_left_it() {
        // Marked latest by the person, or another release marked latest.
        for latest in ["v1.4.0", "v1.3.0"] {
            let world = World::new();
            let verified = world.version_at("1.4.0");
            let mut theirs = carrying(Held::of("v1.4.0", "edited by hand", false), "1.4.0");
            theirs.title = "Version 1.4.0".into();
            world.github.holds_release("v1.4.0", theirs);
            world.github.marks_latest(latest);
            assert_eq!(
                world.target.apply(&action(), &verified, &given()),
                Ok(()),
                "{latest}"
            );
            let release = world.github.release_of("v1.4.0").unwrap();
            assert!(world.github.published("v1.4.0"), "{latest}: {release:?}");
            assert!(!release.prerelease, "{latest}: {release:?}");
            assert_eq!(world.github.latest_tag().as_deref(), Some(latest));
            assert_eq!(release.title, "Version 1.4.0", "{latest}");
            assert_eq!(release.notes, "edited by hand", "{latest}");
            assert_eq!(
                world.github.ran(),
                ["tag", "release", "reference", "set"],
                "{latest}"
            );
        }
    }

    #[test]
    fn draft_apply_makes_the_major_tag_where_github_holds_none() {
        let world = World::new();
        let verified = world.version_at("1.4.0");
        world.target.apply(&action(), &verified, &given()).unwrap();
        assert_eq!(world.github.major("v1"), Some(commit("1.4.0")));
        let asked = world.github.asked();
        assert_eq!(
            asked[asked.len() - 2..],
            [
                Asked::Reference("v1".into()),
                Asked::Set {
                    tag: "v1".into(),
                    before: None,
                    after: commit("1.4.0"),
                },
            ]
        );
    }

    #[test]
    fn draft_apply_moves_the_major_tag_back_within_a_major() {
        let world = World::new();
        let earlier = world.version_at("1.4.0");
        world.version_at("1.5.0");
        world.github.holds_major("v1", &commit("1.5.0"));
        world.target.apply(&action(), &earlier, &given()).unwrap();
        assert_eq!(world.github.major("v1"), Some(commit("1.4.0")));
        assert!(world.github.asked().contains(&Asked::Set {
            tag: "v1".into(),
            before: Some(commit("1.5.0")),
            after: commit("1.4.0"),
        }));
        // The versions' own tags stay where their publishes pushed them.
        assert_eq!(world.github.major("v1.4.0"), Some(commit("1.4.0")));
        assert_eq!(world.github.major("v1.5.0"), Some(commit("1.5.0")));
    }

    #[test]
    fn draft_apply_of_another_major_leaves_the_major_tag_where_it_is() {
        let world = World::new();
        world.version_at("1.5.0");
        world.github.holds_major("v1", &commit("1.5.0"));
        let next = world.version_at("2.0.0");
        world.target.apply(&action(), &next, &given()).unwrap();
        assert_eq!(world.github.major("v2"), Some(commit("2.0.0")));
        assert_eq!(world.github.major("v1"), Some(commit("1.5.0")));
        assert!(!world
            .github
            .asked()
            .contains(&Asked::Reference("v1".into())));
    }

    #[test]
    fn draft_apply_at_the_major_tags_commit_sets_nothing() {
        let world = World::new();
        let verified = world.version_at("1.4.0");
        world.github.holds_major("v1", &commit("1.4.0"));
        world.target.apply(&action(), &verified, &given()).unwrap();
        assert_eq!(world.github.ran().last(), Some(&"reference"));
        assert!(!world.github.ran().contains(&"set"));
        assert_eq!(world.github.major("v1"), Some(commit("1.4.0")));
    }

    #[test]
    fn draft_apply_whose_major_tag_moved_after_its_read_is_unreadable_and_tries_no_second_move() {
        let world = World::new();
        let verified = world.version_at("1.4.0");
        world.github.holds_major("v1", &commit("1.5.0"));
        world.github.moves_after_read("v1", &commit("1.6.0"));
        let (_, said) = unreadable(world.target.apply(&action(), &verified, &given()));
        assert_eq!(
            said,
            format!(
                "GraphQL: Expected refs/tags/v1 to point to {}, and it does not (updateRefs)",
                commit("1.5.0")
            )
        );
        let sets = world.github.ran().iter().filter(|op| **op == "set").count();
        assert_eq!(sets, 1, "{:?}", world.github.ran());
        assert_eq!(world.github.major("v1"), Some(commit("1.6.0")));
    }

    #[test]
    fn draft_apply_runs_its_steps_in_order() {
        let world = World::new();
        let verified = world.version_at("1.4.0");
        world.target.apply(&action(), &verified, &given()).unwrap();
        assert_eq!(
            world.github.ran(),
            [
                "tag",
                "release",
                "create",
                "upload",
                "write",
                "reference",
                "set"
            ]
        );
    }

    #[test]
    fn draft_apply_of_a_table_that_does_not_write_draft_publishes_marked_latest() {
        let unwritten = installation("github", table(&[LINUX, DARWIN]));
        let mut written = table(&[LINUX, DARWIN]);
        written["draft"] = json!(false);
        for installation in [unwritten, installation("github", written)] {
            let world = World::new();
            let verified = world.version_at("1.4.0");
            world
                .target
                .apply(&installation, &verified, &given())
                .unwrap();
            assert_eq!(
                world.github.ran(),
                ["tag", "release", "create", "upload", "publish"],
                "{installation:?}"
            );
            assert!(world.github.published("v1.4.0"));
            assert_eq!(world.github.latest_tag().as_deref(), Some("v1.4.0"));
            assert_eq!(world.github.major("v1"), None);
        }
    }

    #[test]
    fn draft_apply_failure_at_each_step_is_the_answer_and_nothing_runs_after() {
        let words = "HTTP 403: Resource not accessible by personal access token (https://api.github.com/graphql)";
        let steps = [
            "tag",
            "release",
            "create",
            "upload",
            "write",
            "reference",
            "set",
        ];
        for (at, step) in steps.iter().enumerate() {
            let world = World::new();
            let verified = world.version_at("1.4.0");
            world.github.fails(step, words);
            let (_, said) = unreadable(world.target.apply(&action(), &verified, &given()));
            assert_eq!(said, words, "{step}");
            assert_eq!(world.github.ran(), steps[..=at], "{step}");
            assert_eq!(world.github.major("v1"), None, "{step}");
            assert!(!world.github.published("v1.4.0"), "{step}");
        }
    }

    #[test]
    fn draft_apply_of_a_version_that_is_no_semantic_version_is_refused_with_nothing_run() {
        let world = World::new();
        let verified = world.version_at("nightly");
        let said = refused_said(world.target.apply(&action(), &verified, &given()));
        assert!(
            said.starts_with("version nightly is no semantic version"),
            "{said}"
        );
        assert_eq!(world.github.ran(), Vec::<&str>::new());
    }
}

mod group {
    //! Requirement: The profile passes the target group.

    use std::cell::Cell;

    use timber_conformance::seams::target::{self, TargetRig};
    use timber_conformance::Rig;

    use super::*;

    /// The token GitHub refuses every operation of, and its words.
    const REFUSED: &str = "ghp_revoked";
    const REVOKED: &str = "FLUME_REVOKED";
    const WORDS: &str = "HTTP 401: Bad credentials (https://api.github.com/repos/boomdrivedev/flume/releases/latest)";

    /// The target group's rig over the profile and the scripted GitHub,
    /// each installation's table written by `table`: the target holds a
    /// marker, the release GitHub marks latest, or `v<major>` for a table
    /// that sets `draft = true`; each installation is one of its own over
    /// the one repository, the unreadable one naming a credential whose
    /// token GitHub refuses, and the foreign settings add a `token`
    /// (timber-keeps-no-credential).
    struct GithubRig {
        world: World,
        table: fn(&[&str]) -> Value,
        installations: Cell<u32>,
    }

    impl GithubRig {
        fn new(table: fn(&[&str]) -> Value) -> GithubRig {
            let world = World::new();
            world.github.refuses(REFUSED, WORDS);
            GithubRig {
                world,
                table,
                installations: Cell::new(0),
            }
        }

        fn next(&self, settings: Value) -> Installation {
            self.installations.set(self.installations.get() + 1);
            installation(
                &format!("installation-{}", self.installations.get()),
                settings,
            )
        }
    }

    impl Rig for GithubRig {
        fn profile(&self) -> String {
            PROFILE.into()
        }
    }

    impl TargetRig for GithubRig {
        fn target(&self) -> &dyn Target {
            &self.world.target
        }

        /// A version published, its tag held by GitHub at its revision,
        /// and read at `digest` as a store holds an index at its own, the
        /// store resolving its version's name to `digest`: the suite
        /// stands in the core's place, which makes a `Verified` after its
        /// verify (a-reconciler-verifies-before-every-apply).
        fn verified(&self, digest: &Digest) -> Verified {
            let published = self.world.version("1.4.0");
            let store = &self.world.store;
            store
                .aliases
                .borrow_mut()
                .insert(digest.clone(), published.index().clone());
            let name = version_name(&ComponentName::new(COMPONENT), published.tag());
            store.name(&name, digest, Some(published.index())).unwrap();
            proven(Verified::new(
                digest.clone(),
                published.version().clone(),
                published.tag(),
                Source::new(Seam::Store, "fake"),
            ))
        }

        /// The target is pushed to, handed the head at desired, so `head`
        /// is left unread.
        fn installation(&self, _head: Option<&Digest>) -> Installation {
            self.next((self.table)(&[LINUX, DARWIN]))
        }

        fn unreadable_installation(&self) -> (Installation, String) {
            let mut settings = (self.table)(&[LINUX]);
            settings["credential"] = json!(REVOKED);
            (self.next(settings), WORDS.into())
        }

        fn foreign_settings(&self) -> (Installation, String) {
            let mut installation = self.next((self.table)(&[LINUX]));
            installation.settings["token"] = json!(TOKEN);
            (installation, "token".into())
        }

        /// The files to attach, which a table may leave out.
        fn output_settings(&self) -> (Installation, Vec<OutputSetting>) {
            let mut installation = self.next((self.table)(&[LINUX]));
            installation.settings["files"] = json!(["app-arm64.tar.gz", "app-x64.tar.gz"]);
            let setting = OutputSetting {
                key: "files".into(),
                required: false,
                names: vec![
                    OutputName::new("app-arm64.tar.gz"),
                    OutputName::new("app-x64.tar.gz"),
                ],
            };
            (installation, vec![setting])
        }

        fn given(&self, installation: &Installation) -> Given {
            match installation.settings["credential"] == REVOKED {
                true => handing(&[(REVOKED, REFUSED)]),
                false => handing(&[(CREDENTIAL, TOKEN)]),
            }
        }

        /// The one token every run was handed in `GH_TOKEN`.
        fn handed(&self) -> Option<BTreeMap<CredentialName, Secret>> {
            let mut tokens = self.world.github.tokens();
            tokens.dedup();
            let name = CredentialName::of(CREDENTIAL).unwrap();
            let handed = tokens
                .into_iter()
                .map(|token| Secret::new(token.into_bytes()));
            Some(handed.map(|token| (name.clone(), token)).collect())
        }

        /// GitHub Actions, whose job's own token is the credential.
        fn credentials_given_by(&self) -> Option<String> {
            Some("github-actions".into())
        }
    }

    #[test]
    fn the_target_group_passes_over_the_scripted_github_holding_a_marker() {
        let report = timber_conformance::run(target::GROUP, &target::scenarios(), &|| {
            Box::new(GithubRig::new(table)) as Box<dyn TargetRig>
        });
        report.assert();
        let inapplicable: Vec<&str> = report.not_applicable.iter().map(|n| n.scenario).collect();
        assert_eq!(
            inapplicable,
            ["applied where no marker is held"],
            "{report}"
        );
    }

    #[test]
    fn the_target_group_passes_over_the_scripted_github_holding_a_marker_for_a_draft_table() {
        let githubs: RefCell<Vec<Scripted>> = RefCell::default();
        let report = timber_conformance::run(target::GROUP, &target::scenarios(), &|| {
            let rig = GithubRig::new(draft_table);
            githubs.borrow_mut().push(rig.world.github.clone());
            Box::new(rig) as Box<dyn TargetRig>
        });
        report.assert();
        let inapplicable: Vec<&str> = report.not_applicable.iter().map(|n| n.scenario).collect();
        assert_eq!(
            inapplicable,
            ["applied where no marker is held"],
            "{report}"
        );
        let githubs = githubs.into_inner();
        assert!(!githubs.is_empty());
        for github in githubs {
            assert_eq!(github.published_tags(), Vec::<String>::new());
        }
    }
}

// Requirement: The definition holds the credential, the settings and the
// variables of every run

/// timber's own `github_release` definition.
fn own() -> adapter::definition::Definition {
    read_shipped(
        adapter::github_release::NAME,
        adapter::github_release::DEFINITION,
    )
    .unwrap()
}

/// Names GitHub keeps an asset under as they are given, each once, in an
/// order of their own, possibly none: letters, digits, `.`, `-` and `_`,
/// neither beginning nor ending with `.`.
fn kept_names() -> impl Strategy<Value = Vec<String>> {
    prop::collection::btree_set("[A-Za-z0-9_-]([A-Za-z0-9._-]{0,20}[A-Za-z0-9_-])?", 0..4)
        .prop_map(Vec::from_iter)
        .prop_shuffle()
}

proptest! {
    /// A table naming a credential and files GitHub keeps as they are
    /// named, none among them for a release of notes alone, reads against
    /// timber's own definition as each name was written, so the release
    /// carries each asset under its output's name and an apply finds it
    /// held again; its `draft` and its `proof` read as written, and false
    /// where they are not; and its credential stands in `GH_TOKEN`
    /// (a-github-release-target-runs-gh-with-a-token-read-at-use).
    #[test]
    fn a_table_reads_as_its_credential_files_draft_and_proof_were_written(
        credential in "[A-Za-z_][A-Za-z0-9_]{0,24}",
        files in kept_names(),
        draft in proptest::option::of(any::<bool>()),
        proof in proptest::option::of(any::<bool>()),
    ) {
        let mut settings = json!({ "credential": credential, "files": files });
        if let Some(draft) = draft {
            settings["draft"] = json!(draft);
        }
        if let Some(proof) = proof {
            settings["proof"] = json!(proof);
        }
        prop_assert_eq!(
            Table::read(&own(), &installation("github", settings), &source()),
            Ok(Table {
                settings: BTreeMap::from([
                    (
                        "files".to_string(),
                        Typed::Outputs(files.iter().map(|a| OutputName::new(a.as_str())).collect()),
                    ),
                    ("draft".to_string(), Typed::Boolean(draft.unwrap_or(false))),
                    ("proof".to_string(), Typed::Boolean(proof.unwrap_or(false))),
                ]),
                credentials: BTreeMap::from([(
                    "GH_TOKEN".to_string(),
                    CredentialName::of(credential).unwrap(),
                )]),
                pass_env: Vec::new(),
            })
        );
    }
}

/// A table that names no `files` reads as naming none, for a release of the
/// version's notes alone.
#[test]
fn a_table_with_no_files_reads_as_naming_none() {
    let read = |settings| Table::read(&own(), &installation("github", settings), &source());
    let unwritten = read(json!({ "credential": CREDENTIAL })).unwrap();
    assert_eq!(unwritten.settings["files"], Typed::Outputs(vec![]));
    assert_eq!(Ok(unwritten), read(table(&[])));
}

/// Each case of `wrong/`, a github_release table with one kind of
/// refusal, read for its installation against timber's own definition
/// and the answer compared with its snapshot
/// (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_wrong_table_answers_as_its_snapshot() {
    insta::with_settings!({ prepend_module_to_snapshot => false }, {
        insta::glob!("wrong/*.toml", |case| {
            let installation = installation("github", timber_fakes::wrong::settings(case));
            let read = Table::read(&own(), &installation, &source());
            insta::assert_snapshot!(timber_fakes::wrong::answers([("read".to_string(), read)]));
        });
    });
}

// Requirement: A target answers the credentials its installation names

/// The GitHub release target answers its table's `credential`, read as
/// its other operations read the table, and gh is never asked.
#[test]
fn credentials_are_the_tables_credential() {
    let world = World::new();
    let installation = installation("github", json!({ "credential": "GH_RELEASE", "files": [] }));
    assert_eq!(
        world.target.credentials(&installation),
        Ok(vec![CredentialName::of("GH_RELEASE").unwrap()])
    );
    assert_eq!(world.github.ran(), Vec::<&str>::new(), "gh was asked");
}

/// A table naming `token` beside its own keys is unreadable naming
/// `token`, as desired is, and its words hold no token's value
/// (timber-keeps-no-credential).
#[test]
fn credentials_of_a_key_the_target_does_not_read() {
    let world = World::new();
    let mut installation =
        installation("github", json!({ "credential": "GH_RELEASE", "files": [] }));
    installation.settings["token"] = json!("ghp_abc");
    let answer = world.target.credentials(&installation);
    let desired = world
        .target
        .desired(&installation, &|| Ok(Digest::of(b"head")));
    let (what, said) = unreadable(answer.clone());
    assert!(what.contains("token"), "{what}");
    assert_eq!((what, said), unreadable(desired));
    assert!(!words(&answer).contains("ghp_abc"), "{}", words(&answer));
}

mod stores {
    //! Requirement: Apply reads the notes and the assets by digest

    use super::*;

    #[test]
    fn apply_reads_the_version_in_the_store_it_is_handed_and_asks_the_bound_one_nothing() {
        let world = World::new();
        let published = world.version("0.31.0");
        let first = world.store.store.clone();
        let second = FakeStore::named("second");
        let stores = FakeStores::new(second.clone());
        stores.bind("first", first.clone());
        let target = over(
            &world.github,
            Reaching {
                stores: Box::new(stores),
                drive_store: Box::new(world.drive_store.clone()),
                store: Box::new(second.clone()),
            },
            Ok(repository()),
        );
        let handed = proven(Verified::new(
            published.index().clone(),
            published.version().clone(),
            published.tag(),
            Source::new(Seam::Store, "first"),
        ));
        let before = first.calls().len();
        target.apply(&github(), &handed, &given()).unwrap();
        let read: Vec<Value> = first.calls()[before..]
            .iter()
            .filter(|c| c.op == timber_fakes::StoreOp::Read)
            .map(|c| c.given["digest"].clone())
            .collect();
        assert!(
            read.contains(&json!(published.index())),
            "the index was not read in first: {read:?}"
        );
        assert!(
            read.len() >= 7,
            "the notes and both assets were not read in first: {read:?}"
        );
        assert!(
            second.calls().is_empty(),
            "the bound store was asked: {:?}",
            second.calls()
        );
    }
}
