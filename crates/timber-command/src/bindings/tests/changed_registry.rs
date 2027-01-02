//! What an account's drive reads and writes once the account has named
//! another registry than timber's own, in a job and on an attached computer
//! alike: a version is read where its record names, at timber's own registry
//! with the sign-in of the job or the computer, and at the other with the
//! Docker configuration's login. Each registry is a stub that asks for a
//! token, each token service stands in the test's process, and the core runs
//! over the stores that the binding opens; every other seam is a fake.
//! (a-published-version-stays-where-it-was-published,
//! an-outside-registry-is-reached-with-the-callers-own-credential).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use timber_conformance::world::{build_of, FakeWorld, CHUCK, HOST, MAKER, STABLE, TARGET, WHEN};
use timber_core::{
    apply, cache_name, promote, publish, record_signed, Applied, ApplyAsk, Ask as PublishAsk,
    Mirrored, MovedEntry, Promoted, Publish, Published, RecordAsk, To,
};
use timber_seams::{
    channel_name, AgentRules, DeclaredInstallation, Digest, Held, InstallationName, Outcome,
    Revision, TargetProfile, TargetTable, Version,
};

use super::*;
use crate::profiles::loopback::Loopback;
use crate::profiles::store::registry::stand_ins::{
    audiences, basic, owns, passwords, realm, realm_giving, Realm,
};
use crate::profiles::store::registry::stub::Stub;
use crate::profiles::store::registry::under_docker_config;

/// The cloud's words for an upload into its own registry while the account
/// names another.
const REFUSED: &str = "the account names another registry";

/// What runs timber.
#[derive(Clone, Copy, Debug)]
enum Runs {
    Job,
    Computer,
}

/// An account's drive, whose registry was timber's own before the account
/// named another.
struct Drive {
    runs: Runs,
    host: Host,
    repo: PathBuf,
    accounts: PathBuf,
    world: FakeWorld,
    /// timber's own registry, the token service of its cloud, and what that
    /// was asked.
    own: Stub,
    cloud: u16,
    at_cloud: Realm,
    /// The other registry, and what its token service was asked.
    other: Stub,
    at_other: Realm,
    /// Whether the account's registry of now is timber's own.
    is_own: Arc<AtomicBool>,
    /// What gives a job its identity token.
    endpoint: Loopback,
    /// The Docker configuration: a password for the other registry alone.
    login: TempDir,
    /// The computer's serving process.
    _process: Option<serving::StandIn>,
}

impl Drive {
    fn new(runs: Runs) -> Drive {
        let host = Host::new();
        let (repo, _) = a_layout_host(&host);
        let is_own = Arc::new(AtomicBool::new(true));
        let now = is_own.clone();
        let (cloud, at_cloud) = realm_giving(move |ask| {
            let scope = ask.field("scope").unwrap();
            if ask.field("refresh_token").is_none() {
                return Err("no sign-in was given".into());
            }
            if scope.contains("push") && !now.load(Ordering::SeqCst) {
                return Err(REFUSED.into());
            }
            Ok(format!("of-the-cloud/{scope}"))
        });
        let (port, at_other) = realm();
        let (own, other) = (asking_a_token_of(cloud), asking_a_token_of(port));
        owns(cloud, &own);
        let named = [&own, &other].map(|stub| format!("127.0.0.1:{}/acme", stub.port));
        let now = is_own.clone();
        let process = matches!(runs, Runs::Computer).then(|| {
            a_serving_process(&host, move |line| {
                match serde_json::from_str::<Asked>(line).unwrap().ask {
                    Ask::Registry => {
                        let hosted = now.load(Ordering::SeqCst);
                        let name = &named[usize::from(!hosted)];
                        serving::ok(
                            serde_json::json!({ "name": name, "path": "shop", "hosted": hosted }),
                        )
                    }
                    Ask::RegistryStatement { .. } => serving::ok("the-statement".into()),
                    other => panic!("the process was asked {other:?}"),
                }
            })
        });
        let world = FakeWorld::new();
        world.channel_policy(STABLE, false, None);
        Drive {
            runs,
            accounts: accounts(&host, true),
            repo,
            world,
            login: passwords(&[&other]),
            own,
            cloud,
            at_cloud,
            other,
            at_other,
            is_own,
            endpoint: stand_ins::token_endpoint(),
            host,
            _process: process,
        }
    }

    /// The account names timber's own registry from now on, or the other.
    fn names(&self, own: bool) {
        self.is_own.store(own, Ordering::SeqCst);
    }

    fn bind(&self, command: For) -> Binding {
        let bound = match self.runs {
            Runs::Job => {
                let hosted = self.is_own.load(Ordering::SeqCst);
                let named = if hosted { &self.own } else { &self.other };
                let job = a_job_of_the_registry_at(named, hosted, self.cloud, &self.endpoint);
                self.host.bind_job(&self.repo, command, job)
            }
            Runs::Computer => {
                let cloud = format!("http://127.0.0.1:{}", self.cloud);
                self.host.bind_attached_with(
                    &self.repo,
                    command,
                    &self.accounts,
                    Some(&cloud),
                    None,
                )
            }
        };
        bound.unwrap_or_else(|not| panic!("{:?} bound no {command:?}: {not}", self.runs))
    }

    /// The fakes, over the stores that `binding` opens and its reader of an
    /// installation's keys.
    fn seams(&self, binding: Binding) -> Seams {
        Seams {
            store: binding.seams.store,
            stores: binding.seams.stores,
            credentials: binding.seams.credentials,
            ..self.world.seams()
        }
    }

    /// `revision` landed, each output's file held in the registry of now
    /// under the cache entry of the build that made it.
    fn lands(&self, revision: &Revision) {
        let made = ["site", "server"].map(|output| {
            let (check, build) = (format!("{output}:make"), build_of(output, revision));
            let world = &self.world;
            world.verdict(revision, &check, &build, Outcome::Pass, MAKER)
        });
        self.world.land(revision, &made);
        let outputs = [("site", Outcome::Pass), ("server", Outcome::Pass)];
        self.world.outputs(revision, &outputs);
        let binding = self.bind(For::Publish);
        under_docker_config(self.login.path(), || {
            for verdict in &made {
                let bytes = format!("the archive of {}", verdict.build);
                let store = &binding.seams.store;
                let held = store.put_bytes(bytes.as_bytes()).unwrap().digest;
                store
                    .name(&cache_name(&verdict.build), &held, None)
                    .unwrap();
                self.world.names_file(&verdict.build, &held);
            }
        });
    }

    fn publishes(&self, revision: &Revision) -> SeamResult<Publish> {
        let binding = self.bind(For::Publish);
        let ask = PublishAsk {
            store: binding.store.clone(),
            ..self.world.ask(revision)
        };
        let seams = self.seams(binding);
        under_docker_config(self.login.path(), || {
            publish(&seams, &self.world.history(), &ask)
        })
    }

    /// The index that the publish of `revision` made, recorded in `stub`.
    fn published(&self, revision: &Revision, stub: &Stub) -> Digest {
        let mut answer = self.publishes(revision).unwrap();
        let Published::Version { index, .. } = answer.components.remove(0).1.unwrap() else {
            panic!("{revision} is a new version")
        };
        let recorded = self.world.fakes.drive_store.published(None).unwrap();
        let store = &recorded.last().unwrap().store;
        assert_eq!(*store, at(stub));
        index
    }

    /// `stable` moved to `version`: how the registries were brought to the
    /// move, which stands in the chain.
    fn promotes(&self, version: &str) -> SeamResult<Mirrored> {
        match self.promoted(version) {
            Promoted::Moved { store, .. } => store,
            other => panic!("{:?}: stable is there: {other:?}", self.runs),
        }
    }

    /// The answer of `stable` moved to `version`, which stands in the chain.
    fn promoted(&self, version: &str) -> Promoted {
        let seams = self.seams(self.bind(For::Promote));
        let ask = self
            .world
            .promote_ask(STABLE, To::Version(Version::new(version)));
        let moved = under_docker_config(self.login.path(), || {
            let asked = promote(&seams, &self.world.history(), &ask)?;
            let signed = RecordAsk {
                branch: self.world.main.clone(),
                envelope: self.world.signed_as(&asked, CHUCK),
                at: WHEN,
            };
            record_signed(&seams, &self.world.history(), &signed)
        });
        match moved {
            Ok(answer @ Promoted::Moved { .. }) => {
                let chain = self.world.fakes.drive_store.chain(&stable()).unwrap();
                let head = chain.claims.last().unwrap().digest();
                assert!(matches!(&answer, Promoted::Moved { claim, .. } if *claim == head));
                answer
            }
            other => panic!("{:?}: stable to {version} answered {other:?}", self.runs),
        }
    }

    /// The installation that follows `stable`, deployed, its policy read at
    /// `revision`.
    fn deploys(&self, revision: &Revision) -> Applied {
        let installation = InstallationName::new("production");
        self.world.fakes.policy.declares_at(
            revision,
            DeclaredInstallation {
                name: installation.clone(),
                channel: stable(),
                waits: false,
                approvers: vec![],
                target: Some(TargetTable {
                    profile: TargetProfile::new(TARGET),
                    settings: serde_json::json!({}),
                    definition: None,
                }),
                applied_by: None,
                address: None,
                setup: vec![],
                agents: AgentRules::default(),
            },
        );
        self.world.fakes.targets[&TargetProfile::new(TARGET)].at("2026-11-05T09:00:00Z");
        let seams = self.seams(self.bind(For::Apply));
        let ask = ApplyAsk {
            branch: self.world.main.clone(),
            component: None,
            installation,
            signer: SignerId::new(HOST),
            at: WHEN,
        };
        let applied = under_docker_config(self.login.path(), || {
            apply(&seams, &self.world.history(), &ask)
        })
        .unwrap_or_else(|not| panic!("{:?} deployed nothing: {not}", self.runs));
        // The drive's store holds its report, whether or not the version's
        // registry took a copy.
        let recorded = self.world.fakes.drive_store.reports_recorded();
        let claim = applied.report.clone().unwrap();
        assert!(recorded.iter().any(|kept| kept.envelope.digest() == claim));
        applied
    }

    /// The manifest at `index`, as a target's store reads it in `stub`.
    fn reads(&self, command: For, stub: &Stub, index: &Digest) -> SeamResult<Held> {
        let binding = self.bind(command);
        under_docker_config(self.login.path(), || {
            binding.seams.stores.open(&at(stub))?.read(index)
        })
    }

    /// Each credential went to its own registry and token service alone.
    fn kept_each_sign_in_apart(&self) {
        let signs = match self.runs {
            Runs::Job => "id-",
            Runs::Computer => "the-statement",
        };
        for ask in self.at_cloud.lock().unwrap().iter() {
            assert_eq!(ask.authorization, None, "{ask:?}");
            assert!(
                ask.field("refresh_token").unwrap().starts_with(signs),
                "{ask:?}"
            );
        }
        let login = format!("Basic {}", basic());
        for ask in self.at_other.lock().unwrap().iter() {
            assert_eq!(ask.authorization.as_ref(), Some(&login), "{ask:?}");
            assert_eq!(ask.field("refresh_token"), None, "{ask:?}");
            assert_eq!(ask.body, "", "{ask:?}");
        }
        for (stub, of_the_cloud) in [(&self.own, true), (&self.other, false)] {
            for asked in stub.asked() {
                if let Some(sent) = &asked.authorization {
                    assert!(sent.starts_with("Bearer "), "{asked:?}");
                    assert_eq!(sent.contains("of-the-cloud/"), of_the_cloud, "{asked:?}");
                }
            }
        }
        let cloud = format!("http://127.0.0.1:{}", self.cloud);
        assert!(audiences(&self.endpoint).iter().all(|to| *to == cloud));
    }
}

/// The store that a record names for the drive's path in `stub`.
fn at(stub: &Stub) -> Source {
    Source::new(
        Seam::Store,
        format!("registry 127.0.0.1:{}/acme/shop", stub.port),
    )
}

/// The refusal that `mirrored` answers names timber's own registry of
/// `drive` and the cloud's words.
fn refused_by_the_cloud(drive: &Drive, mirrored: SeamResult<Mirrored>) {
    match mirrored {
        Err(SeamError::Refused(refused)) => {
            assert!(refused.source.profile.contains(&at(&drive.own).profile));
            let said = refused.said.unwrap();
            assert!(said.contains(REFUSED), "{said}");
        }
        other => panic!("{:?}: the cloud's refusal answered {other:?}", drive.runs),
    }
}

/// Every manifest that `stub` holds.
fn manifests(stub: &Stub) -> Vec<Digest> {
    let held = stub.repositories();
    let held = held.iter().filter_map(|repository| stub.held(repository));
    held.flat_map(|held| held.manifests.into_keys()).collect()
}

const BOTH: [Runs; 2] = [Runs::Job, Runs::Computer];

// Requirement: A version in timber's own registry is read whatever the account names now
// Requirement: A job signs in at the registry that its account left
// Requirement: An attached host's writer signs in at the registry that its account left
// Requirement: An attached host's reader signs in to the hosted registry
// Requirement: A later claim is attached only in its version's store
// Requirement: An earlier move's refused claim holds back no other store
// Requirement: A recorded report whose copy the store does not take is a success

#[test]
fn an_older_version_deploys_after_a_change_of_the_registry() {
    for runs in BOTH {
        let drive = Drive::new(runs);
        drive.lands(&drive.world.start);
        let index = drive.published(&drive.world.start, &drive.own);
        drive.lands(&drive.world.head);
        drive.promotes("0.1.0").unwrap();
        drive.names(false);

        let applied = drive.deploys(&drive.world.head);
        assert!(applied.applied, "{applied:?}");
        assert_eq!(applied.index, index);
        for command in [For::Apply, For::Verify, For::Status] {
            let read = drive.reads(command, &drive.own, &index);
            assert!(
                matches!(read, Ok(Held::Manifest(_))),
                "{runs:?}, {command:?}: {read:?}"
            );
        }
        assert!(drive.other.asked().is_empty());
        drive.kept_each_sign_in_apart();
    }
}

/// The sign-in at the older registry is the job's own, so a job whose action can
/// mask no key, as this test's process, deploys from there: timber's reader of an
/// installation's keys never runs.
#[test]
fn a_job_signs_in_at_the_older_registry_with_no_key_and_no_mask() {
    let program = std::env::current_exe().unwrap();
    let reader = StandIn::quiet(program);
    let drive = Drive::new(Runs::Job);
    drive.lands(&drive.world.start);
    let index = drive.published(&drive.world.start, &drive.own);
    drive.lands(&drive.world.head);
    drive.promotes("0.1.0").unwrap();
    drive.names(false);

    assert_eq!(drive.deploys(&drive.world.head).index, index);
    assert!(!drive.at_cloud.lock().unwrap().is_empty());
    assert!(reader.calls().is_empty(), "a key was read");
    drive.kept_each_sign_in_apart();
}

#[test]
fn an_older_version_is_promoted_and_gone_back_to_and_the_answer_names_the_clouds_refusal() {
    for runs in BOTH {
        let drive = Drive::new(runs);
        drive.lands(&drive.world.start);
        let older = drive.published(&drive.world.start, &drive.own);
        drive.lands(&drive.world.head);
        drive.names(false);
        let held = manifests(&drive.own);

        // The promotion stands, though its claim is written nowhere.
        refused_by_the_cloud(&drive, drive.promotes("0.1.0"));
        assert_eq!(drive.deploys(&drive.world.head).index, older);

        let newer = drive.published(&drive.world.head, &drive.other);
        let answer = drive.promoted("0.2.0");
        let mut said = Vec::new();
        crate::commands::promote::text(&mut said, &Ok(answer)).unwrap();
        let said = String::from_utf8(said).unwrap();
        assert!(said.contains("; the store followed, attaching "), "{said}");
        assert!(!said.contains("did not follow"), "{said}");
        let line = "  the store of an earlier version took no copy of its move:";
        assert!(said.lines().any(|l| l == line), "{said}");
        for named in [REFUSED, &at(&drive.own).profile] {
            assert!(said.contains(named), "no {named} in {said}");
        }
        assert_eq!(drive.deploys(&drive.world.head).index, newer);
        // The claim of the older version that is written nowhere holds back
        // nothing of the newer one's registry.
        let name = channel_name(&stable());
        let seams = drive.seams(drive.bind(For::Apply));
        let other = seams.stores.open(&at(&drive.other)).unwrap();
        let (names, claims) = under_docker_config(drive.login.path(), || {
            (other.resolve(&name), other.claims_of(&newer).unwrap())
        });
        assert_eq!(names, Ok(newer));
        let of_a_move = |envelope: &timber_seams::Envelope| {
            timber_seams::Claim::from_envelope(envelope)
                .is_some_and(|claim| claim.kind == timber_seams::ClaimKind::Promotion)
        };
        assert!(claims.iter().any(of_a_move), "{claims:?}");

        refused_by_the_cloud(&drive, drive.promotes("0.1.0"));
        assert_eq!(drive.deploys(&drive.world.head).index, older);
        assert_eq!(
            manifests(&drive.own),
            held,
            "timber's own registry was written"
        );
        drive.kept_each_sign_in_apart();
    }
}

#[test]
fn the_first_publish_after_a_change_reads_the_older_registry() {
    for runs in BOTH {
        let drive = Drive::new(runs);
        drive.lands(&drive.world.start);
        drive.published(&drive.world.start, &drive.own);
        // Its builds' files are in the older registry alone.
        drive.lands(&drive.world.head);
        drive.names(false);

        let answer = drive
            .publishes(&drive.world.head)
            .unwrap_or_else(|not| panic!("{runs:?} published nothing: {not}"));
        let moved = answer.moved.unwrap();
        assert_eq!((moved.from, moved.to), (at(&drive.own), at(&drive.other)));
        assert!(
            moved
                .entries
                .iter()
                .any(|(_, entry)| matches!(entry, MovedEntry::Carried { .. })),
            "{:?}",
            moved.entries
        );
        let published = answer.components.into_iter().next().unwrap().1;
        assert!(
            matches!(published, Ok(Published::Version { .. })),
            "{published:?}"
        );
        drive.kept_each_sign_in_apart();
    }
}

#[test]
fn each_version_is_read_where_it_is_after_a_change_back() {
    for runs in BOTH {
        let drive = Drive::new(runs);
        drive.lands(&drive.world.start);
        let first = drive.published(&drive.world.start, &drive.own);
        drive.names(false);
        drive.lands(&drive.world.head);
        let second = drive.published(&drive.world.head, &drive.other);
        drive.names(true);

        drive.promotes("0.2.0").unwrap();
        assert_eq!(drive.deploys(&drive.world.head).index, second);
        drive.promotes("0.1.0").unwrap();
        assert_eq!(drive.deploys(&drive.world.head).index, first);

        let third = drive.world.grow();
        drive.lands(&third);
        drive.published(&third, &drive.own);
        drive.kept_each_sign_in_apart();
    }
}

/// An account that names no registry any more, and one whose registry of now
/// does not read, read what timber's own registry holds all the same.
#[test]
fn an_older_version_is_read_whatever_the_cloud_answers_of_now() {
    for answer in [
        serde_json::Value::Null,
        serde_json::json!("of a later form"),
    ] {
        let host = Host::new();
        let (repo, _) = a_layout_host(&host);
        let (cloud, _) = realm();
        let own = asking_a_token_of(cloud);
        owns(cloud, &own);
        let login = passwords(&[&own]);
        let _process = a_serving_process(&host, move |line| {
            match serde_json::from_str::<Asked>(line).unwrap().ask {
                Ask::Registry => serving::ok(answer.clone()),
                _ => serving::ok("the-statement".into()),
            }
        });
        let cloud = format!("http://127.0.0.1:{cloud}");
        let accounts = accounts(&host, true);
        let apply = host
            .bind_attached_with(&repo, For::Apply, &accounts, Some(&cloud), None)
            .unwrap();
        let read = read_at(
            &apply,
            &format!("127.0.0.1:{}/acme/shop", own.port),
            login.path(),
        );
        assert!(matches!(read, Err(SeamError::Absent(_))), "{read:?}");
        let basic = |sent: &str| sent.starts_with("Basic ");
        let asked = own.asked();
        assert!(!asked
            .iter()
            .any(|a| a.authorization.as_deref().is_some_and(basic)));
        assert_eq!(statements_asked(&_process).len(), 1);
    }
}

// Requirement: A job's read before any trade signs in at the cloud's own registry

/// A job that is given no identity token reads with its Docker login, as it
/// did, where nothing of its command reached the cloud.
#[test]
fn a_job_with_no_identity_token_verifies_with_its_docker_login() {
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let (cloud, asked) = realm();
    let own = asking_a_token_of(cloud);
    owns(cloud, &own);
    let login = passwords(&[&own]);
    let address = format!("http://127.0.0.1:{cloud}");
    let job = JobSync::answered(acme_shop(), &[(job::TIMBER_CLOUD, address.as_str())]);
    let verify = host.bind_job(&repo, For::Verify, job).unwrap();
    let root = format!("127.0.0.1:{}/acme/shop", own.port);
    let read = read_at(&verify, &root, login.path());
    assert!(matches!(read, Err(SeamError::Absent(_))), "{read:?}");
    let asked = asked.lock().unwrap();
    let login = format!("Basic {}", basic());
    assert_eq!(asked[0].authorization.as_ref(), Some(&login));
}
