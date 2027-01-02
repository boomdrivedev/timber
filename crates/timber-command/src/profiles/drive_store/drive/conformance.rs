//! The drive store's group over timber's store for a drive, opened alone in a
//! temporary state folder: over the drive `local`, which never syncs, and
//! over the drive `d1`, which a `host.toml` comes to name at an origin
//! whose sync answers no connection, so its store is read as last read
//! (timbers-store-is-read-from-its-source-only-while-its-sync-is-connected-with-nothing-waiting).
//! Each runs on the library's clock, set to one moment, and reads no real
//! clock (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::cell::RefCell;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use tempfile::TempDir;
use timber_conformance::seams::drive_store::{self, DriveStoreRig};
use timber_conformance::{not_applicable, run, Rig};
use timber_fakes::FakeSigner;
use timber_seams::domain::{Root, Tree};
use timber_seams::{
    ActId, ActRefused, AppliedTo, ApplyAnswer, ApplyEnd, ApplyRecord, Chain, ChannelId,
    ChannelName, ComponentName, DeclaredPolicy, Digest, DriveStore, Envelope, HeldReports,
    InstallationName, Moved, Promotion, Publish, Read, Record, RepositoryName, Revision, Satisfied,
    SeamError, SeamResult, Signer, SignerId, StoreSync, Version, Why,
};
use weir_attach::{CallLabels, HostKey, KeyError, KeyName, KeyStore};
use weir_bounded::Halt;
use weir_resident::health::{CloudSync, Heads, SyncFailure, SyncHealth};
use weir_resident::store::DriveId;
use weir_resident::sync::{Attached, AttachedTokens};

use super::alone::Alone;
use super::client::{Client, Starter};
use super::cloud::Cloud;
use super::events::{v1, Event};
use super::job::stand_ins::{standing_in_at, token_endpoint_of};
use super::live::{encoded, read_of, Keeping, Reading};
use super::open::{SyncBy, HOST_TOML, LOCAL};
use crate::clock::MOMENT;
use crate::commands::serve::drive_store::head;
use crate::profiles::loopback::Loopback;

const GATE: &str = "gate";

fn acme(name: &str) -> RepositoryName {
    RepositoryName {
        owner: "Acme".into(),
        name: name.into(),
    }
}

/// The `n`th promotion of `channel`: to version `0.<n>.0`, from the one
/// before, after the `n - 1`th promotion, at `at`, signed as the gate.
pub(crate) fn moved(
    channel: &ChannelId,
    to: u32,
    predecessor: Option<Digest>,
    at: u64,
) -> Envelope {
    let index = |n: u32| Moved {
        version: Version::new(format!("0.{n}.0")),
        index: Digest::of(format!("0.{n}.0's index").as_bytes()),
    };
    let body = Promotion {
        channel: channel.name.clone(),
        component: channel.component_name(),
        to: index(to),
        from: (to > 1).then(|| index(to - 1)),
        predecessor,
        asker: timber_seams::Asker::Ci,
        cause: None,
        executor: None,
        policy: Satisfied {
            revision: Revision::new(format!("{to:040x}")),
            claims: vec![],
        },
        at,
    };
    let signer = FakeSigner::new();
    signer.hold(&SignerId::new(GATE));
    signer
        .sign(
            &body.claim(Revision::new(format!("{to:040x}"))),
            &SignerId::new(GATE),
        )
        .unwrap()
}

pub(crate) fn nth(channel: &ChannelId, n: u32) -> Envelope {
    let predecessor = (n > 1).then(|| nth(channel, n - 1).digest());
    moved(channel, n, predecessor, 1_767_225_600 + u64::from(n))
}

/// A credential store that keeps no key and makes none, so each ask of a
/// sync token fails before anything is sent, in the same words each time.
struct NoKeys;

const NO_KEYS: &str = "the test's credential store keeps no key";

impl KeyStore for NoKeys {
    fn keep(&self, _: &KeyName, _: &HostKey) -> Result<(), KeyError> {
        Err(KeyError::NoStore(NO_KEYS.into()))
    }

    fn read<'a>(
        &'a self,
        _: &'a KeyName,
        _: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
        Box::pin(std::future::ready(Err(KeyError::NoStore(NO_KEYS.into()))))
    }
}

/// Writes the account `acc-a`'s `host.toml` in `accounts`, attaching the
/// host for `drive` to the cloud at an origin that refuses every
/// connection, and answers what attaches the drive's store through it with
/// no key.
fn attach(accounts: &Path, drive: &str) -> Attached {
    let folder = accounts.join("acc-a");
    std::fs::create_dir_all(&folder).unwrap();
    let attachment = weir_attach::Attachment {
        host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
        account_id: "acc-a".into(),
        cloud_origin: weir_attach::Origin::of_address("http://127.0.0.1:9").unwrap(),
        drives: vec![weir_attach::Drive {
            id: drive.into(),
            name: None,
            stores: vec!["timber".into()],
        }],
        tools: Default::default(),
    };
    let host_toml = folder.join(HOST_TOML);
    weir_attach::write_attachment(&host_toml, &attachment).unwrap();
    let labels = CallLabels::new("boomdrive", "BoomdriveHost").unwrap();
    Attached {
        host_toml: host_toml.clone(),
        tokens: Arc::new(AttachedTokens::new(&host_toml, Arc::new(NoKeys), labels)),
    }
}

/// The drive's store opened alone in a temporary state folder, keeping
/// `acme/app`'s records, and the drive.
struct DriveRig {
    state: TempDir,
    drive: DriveId,
    alone: RefCell<Option<Alone>>,
}

impl DriveRig {
    fn new(drive: &str) -> DriveRig {
        let state = TempDir::new().unwrap();
        let drive = DriveId::new(drive).unwrap();
        let alone = Alone::open(
            state.path(),
            &drive,
            None,
            Keeping::new(&acme("App"), &[]),
            Reading::new(state.path(), &drive, false),
        )
        .unwrap();
        DriveRig {
            state,
            drive,
            alone: RefCell::new(Some(alone)),
        }
    }

    fn alone<T>(&self, act: impl FnOnce(&Alone) -> T) -> T {
        act(self.alone.borrow().as_ref().expect("the store is open"))
    }

    fn accounts(&self) -> PathBuf {
        self.state.path().join("accounts")
    }
}

impl Rig for DriveRig {
    fn profile(&self) -> String {
        format!("drive, timber_{}", self.drive.as_str())
    }
}

impl DriveStore for DriveRig {
    fn append(&self, c: &ChannelId, p: &Envelope, d: Option<&Digest>) -> SeamResult<Digest> {
        self.alone(|alone| alone.append(c, p, d))
    }
    fn chain(&self, c: &ChannelId) -> SeamResult<Chain> {
        self.alone(|alone| alone.chain(c))
    }
    fn record(&self, r: &Record) -> SeamResult<()> {
        self.alone(|alone| alone.record(r))
    }
    fn record_apply(&self, r: &timber_seams::ApplyRecord) -> SeamResult<timber_seams::Stood> {
        self.alone(|alone| alone.record_apply(r))
    }
    fn apply_events(
        &self,
        of: Option<&timber_seams::AppliedTo>,
    ) -> SeamResult<timber_seams::ApplyEvents> {
        self.alone(|alone| alone.apply_events(of))
    }
    fn published(&self, c: Option<&ComponentName>) -> SeamResult<Vec<Publish>> {
        self.alone(|alone| alone.published(c))
    }
    fn reports(&self, e: &InstallationName, c: &ComponentName) -> SeamResult<HeldReports> {
        self.alone(|alone| alone.reports(e, c))
    }
    fn refusals(&self) -> SeamResult<Vec<ActRefused>> {
        self.alone(|alone| alone.refusals())
    }
    fn taken(&self, repository: &RepositoryName) -> SeamResult<timber_seams::Taken> {
        self.alone(|alone| alone.taken(repository))
    }
    fn policies(&self) -> SeamResult<Vec<DeclaredPolicy>> {
        self.alone(|alone| alone.policies())
    }
    fn signed_policies(&self) -> SeamResult<timber_seams::HeldSignedPolicies> {
        self.alone(|alone| alone.signed_policies())
    }
    fn sync(&self) -> SeamResult<StoreSync> {
        self.alone(|alone| alone.sync())
    }
    fn place(&self, envelope: &Digest) -> SeamResult<timber_seams::Placed> {
        self.alone(|alone| alone.place(envelope))
    }
    fn read(&self) -> SeamResult<Read> {
        self.alone(|alone| alone.read())
    }
    fn tree(&self) -> SeamResult<Tree> {
        self.alone(|alone| alone.tree())
    }

    fn roots(&self, sizes: &[u64]) -> SeamResult<Vec<Option<Root>>> {
        self.alone(|alone| alone.roots(sizes))
    }
}

impl DriveStoreRig for DriveRig {
    fn drive_store(&self) -> &dyn DriveStore {
        self
    }

    fn drive(&self) -> String {
        self.drive.as_str().to_string()
    }

    fn promotion(&self, channel: &ChannelId, n: u32) -> Envelope {
        nth(channel, n)
    }

    fn repository(&self) -> RepositoryName {
        acme("App")
    }

    fn record_beside(&self, repository: &RepositoryName, record: &Record) -> SeamResult<()> {
        self.alone(|alone| {
            alone.with_keeping(&Keeping::new(repository, &[]), |drive_store| {
                alone.block_on(drive_store.record(record))
            })
        })
    }

    /// A first promotion appended, then two claims naming it, each moving
    /// the channel to 0.2.0, committed as two gates syncing one drive
    /// leave them.
    fn fork(&self, channel: &ChannelId) -> [Envelope; 2] {
        let first = nth(channel, 1);
        self.append(channel, &first, None).unwrap();
        let [a, b] = [10, 20].map(|at| moved(channel, 2, Some(first.digest()), at));
        let events = [&a, &b]
            .map(|claim| {
                Event::Promoted(v1::Promoted {
                    repository: v1::Repository("acme/app".into()),
                    component: v1::Component(channel.component_name().to_string()),
                    channel: v1::Channel(channel.name.to_string()),
                    index: v1::Digest(Digest::of(b"0.2.0's index").to_string()),
                    digest: v1::Digest(claim.digest().to_string()),
                    predecessor: Some(first.digest().to_string()),
                    envelope: v1::Envelope(encoded(claim)),
                })
                .input()
                .unwrap()
            })
            .to_vec();
        self.alone(|alone| alone.block_on(alone.store().commit(events)))
            .unwrap();
        [a, b]
    }

    /// The drive `local` never syncs, so its store is read from its source
    /// always. Another drive's store is opened again, attached through a
    /// `host.toml` that names it at an origin its sync reaches with no
    /// key, and its sync's last failure is the words it answers with.
    fn unreachable(&self) -> String {
        if super::open::is_local(&self.drive) {
            not_applicable(
                "the drive local never syncs, so its store is always read from its source",
            );
        }
        drop(self.alone.borrow_mut().take());
        let attached = attach(&self.accounts(), self.drive.as_str());
        let alone = Alone::open(
            self.state.path(),
            &self.drive,
            Some(SyncBy::Host(attached)),
            Keeping::new(&acme("App"), &[]),
            Reading::new(self.state.path(), &self.drive, false),
        )
        .unwrap();
        let until = Instant::now() + Duration::from_secs(30);
        let words = loop {
            if let SyncHealth::Cloud(CloudSync {
                last_error: Some(failure),
                ..
            }) = alone.health()
            {
                break failure.words;
            }
            assert!(Instant::now() < until, "the store's sync never failed");
            alone.block_on(async { tokio::time::sleep(Duration::from_millis(10)).await });
        };
        *self.alone.borrow_mut() = Some(alone);
        words
    }

    fn now(&self) -> u64 {
        MOMENT
    }
}

#[test]
fn the_drive_stores_group_over_timber_local() {
    let report = run(drive_store::GROUP, &drive_store::scenarios(), &|| {
        Box::new(DriveRig::new(LOCAL))
    });
    assert_eq!(report.profile, "drive, timber_local");
    let inapplicable: Vec<&str> = report.not_applicable.iter().map(|n| n.scenario).collect();
    assert_eq!(
        inapplicable,
        [
            "a drive store that cannot be reached",
            "a chain read as last read",
            "an empty chain read as last read",
            "a drive store read from its source, then cut off",
            "a drive store never read from its source",
            "a policy recorded as last read",
            "signed policies as last read",
            "a begin that waits",
        ],
        "{report:?}"
    );
    report.assert();
}

#[test]
fn the_drive_stores_group_over_a_store_whose_sync_answers_no_connection() {
    let report = run(drive_store::GROUP, &drive_store::scenarios(), &|| {
        Box::new(DriveRig::new("d1"))
    });
    assert_eq!(report.profile, "drive, timber_d1");
    assert!(report.not_applicable.is_empty(), "{report:?}");
    report.assert();
}

fn beta() -> ChannelId {
    ChannelId::new(None, ChannelName::new("beta"))
}

/// A store of the drive `local` in `state`, keeping `repository`'s
/// records across `roots`.
fn drive_store(state: &Path, repository: &RepositoryName, roots: &[RepositoryName]) -> Alone {
    let drive = DriveId::new(LOCAL).unwrap();
    Alone::open(
        state,
        &drive,
        None,
        Keeping::new(repository, roots),
        Reading::new(state, &drive, false),
    )
    .unwrap()
}

/// The repository each `Promoted` event of the store names, in commit
/// order.
fn promoted_repositories(alone: &Alone) -> Vec<String> {
    alone
        .store()
        .tables()
        .unwrap()
        .rows("select repository from promotions order by seq", &[])
        .unwrap()
        .into_iter()
        .map(|row| row["repository"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn two_repositories_in_one_drive_keep_their_chains_apart() {
    let state = TempDir::new().unwrap();
    let (ours, theirs) = (nth(&beta(), 1), moved(&beta(), 1, None, 1_767_225_700));
    {
        let app = drive_store(state.path(), &acme("App"), &[]);
        app.append(&beta(), &ours, None).unwrap();
    }
    let site = drive_store(state.path(), &acme("Site"), &[]);
    assert!(matches!(site.chain(&beta()), Err(SeamError::Absent(_))));
    site.append(&beta(), &theirs, None).unwrap();
    assert_eq!(site.chain(&beta()).unwrap().claims, [theirs]);
    assert_eq!(promoted_repositories(&site), ["acme/app", "acme/site"]);
    drop(site);
    let app = drive_store(state.path(), &acme("App"), &[]);
    assert_eq!(app.chain(&beta()).unwrap().claims, [ours]);
}

#[test]
fn a_moved_repositorys_chain_is_read_across_its_roots_and_appended_under_the_bound_one() {
    let state = TempDir::new().unwrap();
    let (first, second) = (nth(&beta(), 1), nth(&beta(), 2));
    {
        let old = drive_store(state.path(), &acme("Old"), &[]);
        old.append(&beta(), &first, None).unwrap();
    }
    let moved_to = drive_store(state.path(), &acme("App"), &[acme("Old"), acme("App")]);
    assert_eq!(
        moved_to.chain(&beta()).unwrap().claims,
        std::slice::from_ref(&first)
    );
    match moved_to.append(&beta(), &second, None) {
        Err(SeamError::Refused(r)) => {
            assert_eq!(
                r.why,
                Why::NotHead {
                    head: Some(first.digest()),
                    promotion: second.digest(),
                }
            )
        }
        other => panic!("an append after no head answered {other:?}"),
    }
    moved_to
        .append(&beta(), &second, Some(&first.digest()))
        .unwrap();
    assert_eq!(
        moved_to.chain(&beta()).unwrap().claims,
        [first.clone(), second]
    );
    assert_eq!(promoted_repositories(&moved_to), ["acme/old", "acme/app"]);
    drop(moved_to);
    let left = drive_store(state.path(), &acme("Old"), &[]);
    assert_eq!(left.chain(&beta()).unwrap().claims, [first]);
}

#[test]
fn a_promotion_back_keeps_every_event_of_the_chain() {
    let state = TempDir::new().unwrap();
    let app = drive_store(state.path(), &acme("App"), &[]);
    let (first, second) = (nth(&beta(), 1), nth(&beta(), 2));
    app.append(&beta(), &first, None).unwrap();
    app.append(&beta(), &second, Some(&first.digest())).unwrap();
    let back = moved(&beta(), 1, Some(second.digest()), 1_767_225_900);
    app.append(&beta(), &back, Some(&second.digest())).unwrap();
    assert_eq!(app.chain(&beta()).unwrap().claims, [first, second, back]);
    assert_eq!(promoted_repositories(&app).len(), 3);
}

#[test]
fn a_claim_naming_another_predecessor_than_the_one_given_is_refused() {
    let state = TempDir::new().unwrap();
    let app = drive_store(state.path(), &acme("App"), &[]);
    let first = nth(&beta(), 1);
    app.append(&beta(), &first, None).unwrap();
    let names_none = moved(&beta(), 2, None, 1_767_225_900);
    match app.append(&beta(), &names_none, Some(&first.digest())) {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.why, Why::Said);
            assert!(r.said.unwrap().contains("as the promotion it follows"));
        }
        other => panic!("a claim naming no predecessor answered {other:?}"),
    }
    assert_eq!(app.chain(&beta()).unwrap().claims, [first]);
}

#[test]
fn a_repository_the_binding_names_no_owner_of_is_unreadable_naming_its_remote() {
    let named: SeamResult<RepositoryName> = Err(SeamError::unreadable(
        &timber_seams::Source::history("origin"),
        "an owner and a name in the address of the remote origin, /srv/app.git",
        None,
    ));
    match Keeping::of(&named, &[]) {
        Err(SeamError::Unreadable(u)) => {
            assert!(u.said.unwrap().contains("the remote origin"));
        }
        other => panic!("a repository with no owner answered {other:?}"),
    }
    assert_eq!(
        Keeping::of(&Ok(acme("App")), &[acme("Old")]).unwrap(),
        Keeping::new(&acme("App"), &[acme("Old")])
    );
    assert_eq!(
        Keeping::new(&acme("App"), &[acme("Old")]).roots(),
        ["acme/old", "acme/app"]
    );
}

/// A store's sync, connected or not, with `waiting` events, its copy at
/// `heads`, and its last error `last_error`.
fn behind(connected: bool, waiting: usize, heads: Heads, last_error: Option<&str>) -> SyncHealth {
    SyncHealth::Cloud(CloudSync {
        connected,
        waiting,
        caught_up: heads.caught_up(),
        heads,
        last_error: last_error.map(|words| SyncFailure {
            words: words.into(),
            at: time::OffsetDateTime::UNIX_EPOCH,
        }),
        token_refusal: None,
        push_refusal: None,
        last_answer: None,
        facts_refusal: None,
        head_refusal: None,
        proof: None,
    })
}

#[test]
fn a_store_is_read_from_its_source_only_while_its_sync_is_connected_with_nothing_waiting() {
    let caught_up = Heads {
        object: Some(3),
        copy: 3,
    };
    let cloud = |connected, waiting, last_error: Option<&str>| {
        behind(connected, waiting, caught_up, last_error)
    };
    let id = "timber_d1";
    assert_eq!(
        read_of(&SyncHealth::NoBackend, false, id, None),
        Ok(Read::Source)
    );
    assert_eq!(
        read_of(&cloud(true, 0, None), false, id, None),
        Ok(Read::Source)
    );
    assert_eq!(
        read_of(&cloud(true, 2, None), false, id, Some(7)),
        Ok(Read::Kept {
            at: 7,
            said: "the store timber_d1 holds 2 events that its object has not taken".into(),
        })
    );
    assert_eq!(
        read_of(
            &cloud(false, 0, Some("connection refused")),
            false,
            id,
            Some(7)
        ),
        Ok(Read::Kept {
            at: 7,
            said: "connection refused".into(),
        })
    );
    assert_eq!(
        read_of(&cloud(false, 0, None), false, id, None),
        Err("the store timber_d1 is not connected to its object".into())
    );
    assert_eq!(
        read_of(&SyncHealth::NoBackend, true, id, Some(7)),
        Ok(Read::Kept {
            at: 7,
            said: "no serving process syncs the store timber_d1, which this command holds alone"
                .into(),
        })
    );
}

#[test]
fn a_store_connected_with_nothing_waiting_is_read_from_its_source_only_once_its_copy_has_caught_up()
{
    let id = "timber_d1";
    let fresh = Heads {
        object: None,
        copy: 0,
    };
    let said = read_of(&behind(true, 0, fresh, None), false, id, None)
        .expect_err("a fresh copy was read from its source");
    assert_eq!(
        said,
        "the copy of the store timber_d1 has not caught up with its object: no pull of the \
         sync has had the object's answer, and the copy holds none of its events"
    );
    let partly = Heads {
        object: Some(3),
        copy: 1,
    };
    assert_eq!(
        read_of(
            &behind(true, 0, partly, Some("a pull failed")),
            false,
            id,
            Some(7)
        ),
        Ok(Read::Kept {
            at: 7,
            said: "the copy of the store timber_d1 has not caught up with its object: the \
                   object's head was event 3 when the sync connected, and the copy holds its \
                   events up to event 1; the sync's last error, at 1970-01-01T00:00:00Z: a pull \
                   failed"
                .into(),
        })
    );
    for heads in [
        Heads {
            object: Some(3),
            copy: 3,
        },
        Heads {
            object: Some(0),
            copy: 0,
        },
    ] {
        assert_eq!(
            read_of(&behind(true, 0, heads, None), false, id, None),
            Ok(Read::Source)
        );
    }
}

#[test]
fn a_read_from_the_source_keeps_its_moment_beside_weirs_folder() {
    let state = TempDir::new().unwrap();
    let app = drive_store(state.path(), &acme("App"), &[]);
    assert!(app.chain(&beta()).is_err());
    let kept = std::fs::read_to_string(state.path().join("read/timber_local")).unwrap();
    assert_eq!(kept.trim(), MOMENT.to_string());
    assert!(!state.path().join("stores/timber_local/read").exists());
}

// Requirement: A job's command reaches its store before it acts
// Requirement: A job's write waits until its object takes it

/// How long a job's command of these cases waits for its sync.
const SYNCING: Duration = Duration::from_secs(20);

/// The command of a job of the repository `7` over the drive `d1`'s
/// store in its own state folder `state`, as a job on its own runner:
/// its identity tokens asked of `endpoint`, and its store synced with the
/// stand-in `cloud`, waiting up to `syncing` for its sync.
fn on_a_runner(state: &Path, endpoint: &Loopback, cloud: &Cloud, syncing: Duration) -> Client {
    let job = standing_in_at(endpoint, cloud.address());
    let start: Starter = Arc::new(|| panic!("a job's command started the serving process"));
    Client::new(
        state,
        &DriveId::new("d1").unwrap(),
        &acme("App"),
        &[],
        None,
        Some(job),
        start,
    )
    .syncing(syncing)
}

/// A push job's follow on a runner of its own: `beta` moved to its first
/// claim in the store that `cloud` holds, and that claim. The follow
/// answers only once the cloud holds its move
/// (a-ci-jobs-command-answers-after-its-writes-reach-the-cloud).
fn followed(cloud: &Cloud) -> Envelope {
    let (runner, endpoint) = (TempDir::new().unwrap(), token_endpoint_of("push"));
    let follow = on_a_runner(runner.path(), &endpoint, cloud, SYNCING);
    let moved = nth(&beta(), 1);
    follow.append(&beta(), &moved, None).unwrap();
    assert!(
        cloud.log().iter().any(|name| name.ends_with(".Promoted")),
        "the follow answered before the cloud held its move: {:?}",
        cloud.log()
    );
    moved
}

#[test]
fn a_second_jobs_apply_on_its_own_runner_reads_the_head_that_a_first_jobs_follow_wrote() {
    let cloud = Cloud::start();
    let moved = followed(&cloud);

    let (runner, endpoint) = (TempDir::new().unwrap(), token_endpoint_of("apply"));
    let apply = on_a_runner(runner.path(), &endpoint, &cloud, SYNCING);
    let chain = apply.chain(&beta()).unwrap();
    assert_eq!(chain.claims, [moved]);
    assert_eq!(chain.read, Read::Source);
}

#[test]
fn a_second_jobs_copy_behind_the_cloud_waits_for_its_pull_and_never_reads_beta_empty() {
    let cloud = Arc::new(Cloud::start());
    let moved = followed(&cloud);

    cloud.hold_pulls_of("apply");
    let let_go = Arc::new(AtomicBool::new(false));
    let letting = {
        let (cloud, let_go) = (cloud.clone(), let_go.clone());
        std::thread::spawn(move || {
            let until = Instant::now() + SYNCING;
            while cloud.pulls_of("apply") == 0 && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(10));
            }
            // The copy's socket is open with nothing waiting, and its first
            // pull has no answer: a new runner's copy, behind its object.
            std::thread::sleep(Duration::from_millis(500));
            let_go.store(true, Ordering::SeqCst);
            cloud.let_pulls_go("apply");
        })
    };
    let (runner, endpoint) = (TempDir::new().unwrap(), token_endpoint_of("apply"));
    let apply = on_a_runner(runner.path(), &endpoint, &cloud, SYNCING);
    let chain = apply.chain(&beta());
    let read_after_its_pull = let_go.load(Ordering::SeqCst);
    letting.join().unwrap();
    assert!(
        read_after_its_pull,
        "the apply read beta before its pull landed: {chain:?}"
    );
    let chain = chain.unwrap();
    assert_eq!(chain.claims, [moved]);
    assert_eq!(chain.read, Read::Source);
}

#[test]
fn a_second_jobs_copy_still_behind_past_its_wait_is_unreadable_and_never_absent() {
    let cloud = Cloud::start();
    followed(&cloud);

    cloud.hold_pulls_of("apply");
    let (runner, endpoint) = (TempDir::new().unwrap(), token_endpoint_of("apply"));
    let apply = on_a_runner(runner.path(), &endpoint, &cloud, Duration::from_secs(2));
    match apply.chain(&beta()) {
        Err(SeamError::Unreadable(unreadable)) => {
            assert!(unreadable.what.contains("timber_d1"), "{unreadable:?}");
            let said = unreadable.said.unwrap_or_default();
            assert!(
                said.starts_with(
                    "the copy of the store timber_d1 has not caught up with its object: \
                     no pull of the sync has had the object's answer"
                ),
                "{said}"
            );
            assert!(said.contains("timber waited 2 seconds"), "{said}");
        }
        other => panic!("a copy behind its object answered {other:?}"),
    }
    cloud.let_pulls_go("apply");
}

/// The object is slow to take the end of a job's deploy, so the write's own
/// wait runs out. The job sleeps between two looks at its store, as an apply
/// does while it waits for the cloud, and its sync goes on meanwhile, so the end
/// reaches the object before the job goes.
#[test]
fn a_jobs_sync_goes_on_while_the_job_sleeps() {
    let cloud = Cloud::start();
    let (runner, endpoint) = (TempDir::new().unwrap(), token_endpoint_of("apply"));
    let apply = on_a_runner(runner.path(), &endpoint, &cloud, SYNCING);
    apply.reach().unwrap();
    cloud.hold_pushes_of("apply");

    let id = |n: u32| ActId::parse(&format!("019b2f1e-7c40-7a11-9e2d-{n:012x}")).unwrap();
    let end = ApplyRecord::End {
        end: ApplyEnd {
            of: AppliedTo {
                component: ComponentName::new("lib"),
                installation: InstallationName::new("live"),
            },
            start: id(1),
            run: id(2),
            answer: ApplyAnswer::Converged {
                index: Digest::of(b"0.2.0's index"),
            },
            at: MOMENT,
        },
        with: None,
    };
    let impatient = apply.clone().syncing(Duration::from_millis(100));
    match impatient.record_apply(&end) {
        Err(SeamError::Unreadable(_)) => {}
        other => panic!("a write that the object holds answered {other:?}"),
    }
    assert_eq!(cloud.log(), Vec::<String>::new());

    cloud.let_pushes_go("apply");
    let until = Instant::now() + SYNCING;
    let mut read = apply.apply_events(None).unwrap().read;
    while read != Read::Source && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
        read = apply.apply_events(None).unwrap().read;
    }
    assert_eq!(
        read,
        Read::Source,
        "the sync stood still while the job slept"
    );
    assert_eq!(cloud.log(), ["v1.ApplyFinished"]);
}

/// A job reaches its store, which reads it from its source, and the object is slow
/// to take the job's first event. The store is then read as it was when the job
/// reached it, with the sync's words, and never as one that was never read.
#[test]
fn a_jobs_read_while_its_first_event_is_on_its_way_is_as_the_job_reached_its_store() {
    let cloud = Cloud::start();
    let (runner, endpoint) = (TempDir::new().unwrap(), token_endpoint_of("publish"));
    let publish = on_a_runner(runner.path(), &endpoint, &cloud, SYNCING);
    publish.reach().unwrap();
    cloud.hold_pushes_of("publish");

    let refused = Record::Refusal(ActRefused {
        act: timber_seams::Act::Promote,
        branch: None,
        revision: None,
        component: None,
        version: None,
        channel: None,
        installation: None,
        index: None,
        source: timber_seams::Source::new(timber_seams::Seam::Policy, "file"),
        words: "refused: the claim `acceptance` is wanting".into(),
        at: MOMENT,
    });
    let impatient = publish.clone().syncing(Duration::from_millis(100));
    match impatient.record(&refused) {
        Err(SeamError::Unreadable(_)) => {}
        other => panic!("a write that the object holds answered {other:?}"),
    }
    let read = publish.read();
    cloud.let_pushes_go("publish");
    assert_eq!(
        read.unwrap(),
        Read::Kept {
            at: MOMENT,
            said: "the store timber_d1 holds 1 events that its object has not taken".into(),
        }
    );
}

/// A copy whose pull has no answer yet holds none of the object's events,
/// so its head stays before the number of a move that another copy brought
/// to the object, and reaches it once the pull is answered.
#[test]
fn a_copys_head_reaches_an_event_only_once_its_pull_brings_it() {
    let cloud = Cloud::start();
    cloud.hold_pulls_of("apply");
    let (runner, endpoint) = (TempDir::new().unwrap(), token_endpoint_of("apply"));
    let drive = DriveId::new("d1").unwrap();
    let second = Alone::open(
        runner.path(),
        &drive,
        Some(SyncBy::Job(standing_in_at(&endpoint, cloud.address()))),
        Keeping::new(&acme("App"), &[]),
        Reading::new(runner.path(), &drive, false),
    )
    .unwrap();
    // The second copy's sync runs until `done`, or for as long as a test
    // waits for a sync.
    let until = |done: &dyn Fn() -> bool| {
        let end = Instant::now() + SYNCING;
        while !done() {
            assert!(
                Instant::now() < end,
                "the second copy's sync went no further"
            );
            second.block_on(async { tokio::time::sleep(Duration::from_millis(10)).await });
        }
    };
    until(&|| cloud.pulls_of("apply") > 0);
    followed(&cloud);
    let number = u64::try_from(cloud.log().len()).unwrap();
    for _ in 0..20 {
        second.block_on(async { tokio::time::sleep(Duration::from_millis(10)).await });
        assert!(
            head(second.store()) < number,
            "a copy with no pull answered holds event {number}"
        );
    }
    cloud.let_pulls_go("apply");
    until(&|| head(second.store()) >= number);
    assert_eq!(head(second.store()), number);
}

/// The tree of a store holding a publish and a refusal is the store
/// `timber` of the drive `local` at size 2, its root the root that the
/// check of a drive's export gives at size 2 over the same two events as
/// the store's log records them; a store that holds none answers absent,
/// naming it (seam-contracts: The drive store answers its tree).
#[test]
fn the_tree_of_a_publish_and_a_refusal_is_the_export_checks_root_over_its_log() {
    let state = TempDir::new().unwrap();
    let alone = drive_store(state.path(), &acme("App"), &[]);
    match alone.tree() {
        Err(SeamError::Absent(a)) => assert!(a.what.contains("timber_local"), "{a:?}"),
        other => panic!("the tree of an empty store answered {other:?}"),
    }
    let publish = Publish {
        component: ComponentName::new("lib"),
        version: Version::new("0.2.0"),
        tag: "lib-v0.2.0".into(),
        revision: Revision::new("4f2a9c1"),
        branch: timber_seams::Branch::new("main"),
        index: Digest::of(b"0.2.0's index"),
        store: timber_seams::Source::new(timber_seams::Seam::Store, "layout, /srv/timber"),
        notes: None,
        link: None,
        outputs: vec![],
    };
    let refused = ActRefused {
        act: timber_seams::Act::Promote,
        branch: Some(timber_seams::Branch::new("main")),
        revision: Some(Revision::new("4f2a9c1")),
        component: Some(ComponentName::new("lib")),
        version: Some(Version::new("0.2.0")),
        channel: Some(ChannelName::new("stable")),
        installation: None,
        index: Some(Digest::of(b"0.2.0's index")),
        source: timber_seams::Source::new(timber_seams::Seam::Policy, "file"),
        words: "refused: the claim `acceptance` is wanting".into(),
        at: MOMENT,
    };
    alone.record(&Record::Publish(publish)).unwrap();
    alone.record(&Record::Refusal(refused)).unwrap();
    let tree = alone.tree().unwrap();
    assert_eq!(
        (tree.store.as_str(), tree.drive.as_str(), tree.size),
        ("timber", "local", 2)
    );
    let logged = alone
        .store()
        .log()
        .unwrap()
        .events(&livestore_sqlite::EventQuery::default())
        .unwrap();
    let events: Vec<timber_verify::export::Event> = logged
        .iter()
        .map(|event| timber_verify::export::Event {
            number: u64::try_from(event.seq_num.global).unwrap(),
            parent: u64::try_from(event.parent_seq_num.global).unwrap(),
            name: event.name.clone(),
            args: event.args.clone(),
            client: event.client_id.clone(),
            session: event.session_id.clone(),
        })
        .collect();
    assert_eq!(
        events.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(),
        ["v1.Published", "v1.Refused"]
    );
    let chained = timber_verify::export::chain_of(&timber_verify::export::Document {
        store: "timber_local".into(),
        class: "TimberStore".into(),
        events,
        heads: Vec::new(),
        before: Vec::new(),
        consistency: Vec::new(),
        included: Vec::new(),
    });
    assert!(chained.chain.answer.holds(), "{:?}", chained.chain);
    use base64::Engine as _;
    assert_eq!(
        tree.root.as_str(),
        base64::engine::general_purpose::STANDARD.encode(chained.roots[&2].0)
    );
    let root = |size: u64| {
        timber_seams::domain::Root::new(
            base64::engine::general_purpose::STANDARD.encode(chained.roots[&size].0),
        )
    };
    assert_eq!(
        alone.roots(&[2, 1, 3]),
        Ok(vec![Some(root(2)), Some(root(1)), None]),
        "the store's own roots, and none past its log"
    );
    assert_eq!(alone.roots(&[7]), Ok(vec![None]));
}
