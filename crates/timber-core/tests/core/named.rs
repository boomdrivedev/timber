//! Which cache entries each branch's newest landing names, over the fake
//! landing: each passing verdict of each branch's newest revision,
//! nothing of a failing verdict or of an older landing, and the first
//! answer that cannot be read, or was read as last fetched, the whole
//! answer
//! (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;

use crate::world;
use timber_core::{named_in, LostResult, NamedLanding};
use timber_fakes::{FakeLanding, FakeSigner, FakeStore, Fault, LandingOp, Times, NOW};
use timber_seams::{
    utc, Branch, BuildId, Check, Claim, ClaimKind, Digest, LandedResult, LandedResults, Outcome,
    Revision, Seam, SeamError, Signer, SignerId, Source, Verdict,
};

/// A verdict of `test` on `build` at `revision`, signed as the landing
/// signs.
fn verdict(revision: &Revision, build: &str, outcome: Outcome) -> Verdict {
    let id = SignerId::new("landing");
    let theirs = FakeSigner::new();
    theirs.hold(&id);
    let claim = Claim {
        subject: Digest::of(build.as_bytes()),
        kind: ClaimKind::Verdict,
        revision: revision.clone(),
        build: Some(BuildId::new(build)),
        body: json!({ "check": "test", "outcome": outcome }),
    };
    Verdict {
        check: Check::new("test"),
        build: BuildId::new(build),
        outcome,
        signer: id.clone(),
        envelope: theirs.sign(&claim, &id).unwrap(),
        found: format!("the fake landing's record of test on {build}"),
        files: Vec::new(),
        replays: vec![],
    }
}

/// Each build of `names`, no file named for it.
fn builds(names: &[&str]) -> BTreeMap<BuildId, BTreeSet<Digest>> {
    names
        .iter()
        .map(|n| (BuildId::new(*n), BTreeSet::new()))
        .collect()
}

/// `main`'s newest landing and `bolt/x`'s each name the builds of their
/// passing verdicts, by branch, read from the landing itself; a build
/// both name is named by both.
#[test]
fn named_takes_each_passing_verdict_of_each_branchs_newest_landing() {
    let landing = FakeLanding::new();
    let (main, bolt) = (Branch::new("main"), Branch::new("bolt/x"));
    let (m1, b1) = (Revision::new("m1"), Revision::new("b1"));
    landing.land(&main, &m1);
    landing.land(&bolt, &b1);
    landing.verdict(&m1, verdict(&m1, "aaaa", Outcome::Pass));
    landing.verdict(&m1, verdict(&m1, "shared", Outcome::Pass));
    landing.verdict(&b1, verdict(&b1, "bbbb", Outcome::Pass));
    landing.verdict(&b1, verdict(&b1, "shared", Outcome::Pass));

    let named = named_in(&landing, &FakeStore::new(), &Branch::new("main"), 0)
        .unwrap()
        .newest;

    assert_eq!(
        named.landings,
        [
            NamedLanding {
                branch: bolt.clone(),
                revision: b1.clone(),
                builds: builds(&["bbbb", "shared"]),
                results: BTreeSet::new(),
            },
            NamedLanding {
                branch: main.clone(),
                revision: m1.clone(),
                builds: builds(&["aaaa", "shared"]),
                results: BTreeSet::new(),
            },
        ]
    );
    assert_eq!(
        named.builds(&BuildId::new("shared")),
        [bolt.clone(), main.clone()]
    );
    assert_eq!(named.builds(&BuildId::new("aaaa")), [main]);
    assert_eq!(named.builds(&BuildId::new("none")), Vec::<Branch>::new());
    assert_eq!(named.every_build(), builds(&["aaaa", "bbbb", "shared"]));
    assert_eq!(
        landing.calls().iter().map(|c| c.op).collect::<Vec<_>>(),
        [
            LandingOp::Newest,
            LandingOp::NamingSince,
            LandingOp::ResultsOf,
            LandingOp::VerdictsOf,
            LandingOp::ResultsOf,
            LandingOp::VerdictsOf
        ]
    );
}

/// A passing verdict that names a file names the entry of its build at that
/// file's digest beside the build's own, and none at another digest.
#[test]
fn named_takes_each_file_that_a_passing_verdict_names() {
    let landing = FakeLanding::new();
    let (main, m1) = (Branch::new("main"), Revision::new("m1"));
    landing.land(&main, &m1);
    let (file, other) = (Digest::of(b"the file"), Digest::of(b"another run's"));
    landing.verdict(
        &m1,
        Verdict {
            files: vec![file.clone()],
            ..verdict(&m1, "aaaa", Outcome::Pass)
        },
    );

    let named = named_in(&landing, &FakeStore::new(), &Branch::new("main"), 0)
        .unwrap()
        .newest;

    let at = |digest: &Digest| BuildId::new(format!("aaaa-{}", &digest.hex()[..32]));
    assert_eq!(named.builds(&at(&file)), std::slice::from_ref(&main));
    assert_eq!(named.builds(&BuildId::new("aaaa")), [main]);
    assert_eq!(named.builds(&at(&other)), Vec::<Branch>::new());
}

/// A landing that names signed results names the build of each named check
/// and the files that its result gives for it, whoever signed it, and those
/// of another check of the same run too, and the result itself; and a landing
/// that names none names nothing, whatever verdicts it recorded.
#[test]
fn a_named_result_names_itself_and_the_files_of_each_of_its_checks() {
    let (landing, store) = (FakeLanding::new(), FakeStore::new());
    let (main, m1) = (Branch::new("main"), Revision::new("m1"));
    let (bolt, b1) = (Branch::new("bolt/x"), Revision::new("b1"));
    landing.land(&main, &m1);
    landing.land(&bolt, &b1);
    let files = [Digest::of(b"one"), Digest::of(b"two")];
    let dist = world::passed("web:dist", &BuildId::new("dist"), &files);
    let docs = world::passed("web:docs", &BuildId::new("docs"), &files[..1]);
    let run = world::signed_run(&[dist, docs], "a stranger");
    let line = world::line("web:dist", &world::result_in(&store, &run));
    landing.results(&m1, LandedResults::Named(vec![line]));
    landing.results(&b1, LandedResults::Named(vec![]));
    landing.verdict(&b1, verdict(&b1, "recorded", Outcome::Pass));

    let named = named_in(&landing, &store, &Branch::new("main"), 0)
        .unwrap()
        .newest;

    let result = Digest::of(&run);
    let of_dist = (BuildId::new("dist"), BTreeSet::from(files.clone()));
    let [one, _] = files;
    let of_docs = (BuildId::new("docs"), BTreeSet::from([one.clone()]));
    let [of_the_bolt, of_main] = &named.landings[..] else {
        panic!("{named:?}")
    };
    assert_eq!(of_the_bolt.builds, BTreeMap::new());
    assert_eq!(of_the_bolt.results, BTreeSet::new());
    assert_eq!(of_main.builds, BTreeMap::from([of_dist, of_docs]));
    assert_eq!(of_main.results, BTreeSet::from([result.clone()]));
    let entry = |name: String| named.builds(&BuildId::new(name));
    let by_main = [Branch::new("main")];
    assert_eq!(entry(format!("runs/sha256-{}", result.hex())), by_main);
    assert_eq!(entry(format!("docs-{}", &one.hex()[..32])), by_main);
    assert!(landing
        .calls()
        .iter()
        .all(|call| call.op != LandingOp::VerdictsOf));
}

/// The landing `revision` of `main` at the date `at`, naming `lines`.
fn dated(landing: &FakeLanding, revision: &str, at: u64, lines: &[LandedResult]) -> Revision {
    let revision = Revision::new(revision);
    landing.land(&Branch::new("main"), &revision);
    landing.results(&revision, LandedResults::Named(lines.to_vec()));
    landing.dated(&revision, at);
    revision
}

/// Two recent landings name one result, and the older one another too: each
/// entry is named by the newest that names it, each result is read once, and
/// a landing at the moment names nothing.
#[test]
fn the_newest_recent_landing_that_names_an_entry_is_answered() {
    let (landing, store) = (FakeLanding::new(), FakeStore::new());
    let result = |build: &str| {
        let file = Digest::of(build.as_bytes());
        let ran = world::passed("web:dist", &BuildId::new(build), &[file]);
        let run = world::signed_run(&[ran], "anyone");
        world::line("web:dist", &world::result_in(&store, &run))
    };
    let (shared, older, past) = (result("shared"), result("older"), result("past"));
    dated(&landing, "m0", 100, &[past]);
    let m1 = dated(&landing, "m1", 101, &[shared.clone(), older.clone()]);
    let m2 = dated(&landing, "m2", 102, std::slice::from_ref(&shared));
    dated(&landing, "m3", 99, &[]);

    let kept = named_in(&landing, &store, &Branch::new("main"), 100).unwrap();

    let entries = |build: &str, line: &LandedResult, by: &Revision| {
        let file = Digest::of(build.as_bytes());
        [
            build.to_string(),
            format!("{build}-{}", &file.hex()[..32]),
            format!("runs/sha256-{}", line.digest.hex()),
        ]
        .map(|entry| (BuildId::new(entry), by.clone()))
    };
    let mut recent = BTreeMap::from(entries("shared", &shared, &m2));
    recent.extend(entries("older", &older, &m1));
    assert_eq!(kept.recent, recent);
    assert_eq!(kept.lost, []);
    let calls = landing.calls();
    let read = calls.iter().filter(|c| c.op == LandingOp::ReadResult);
    assert_eq!(read.count(), 2, "{calls:?}");
}

/// A result that the store lacks is lost once, by the newest landing that
/// names it, a recent one before a branch's newest that is older; and it is
/// named all the same.
#[test]
fn a_lost_result_is_answered_once_with_its_newest_landing() {
    let (landing, store) = (FakeLanding::new(), FakeStore::new());
    let [gone, old] = ["gone", "old"].map(|n| world::line("web:dist", &Digest::of(n.as_bytes())));
    dated(&landing, "m1", 101, std::slice::from_ref(&gone));
    let m2 = dated(&landing, "m2", 102, std::slice::from_ref(&gone));
    let bolt = Revision::new("b1");
    landing.land(&Branch::new("bolt/x"), &bolt);
    let lines = vec![gone.clone(), old.clone()];
    landing.results(&bolt, LandedResults::Named(lines));

    let kept = named_in(&landing, &store, &Branch::new("main"), 100).unwrap();

    let lost = |line: &LandedResult, landing: &Revision| LostResult {
        check: line.check.clone(),
        system: line.system.clone(),
        result: line.digest.clone(),
        landing: landing.clone(),
    };
    assert_eq!(kept.lost, [lost(&gone, &m2), lost(&old, &bolt)]);
    let entry = BuildId::new(format!("runs/sha256-{}", gone.digest.hex()));
    assert_eq!(kept.recent.get(&entry), Some(&m2));
}

/// A failing verdict of `main`'s newest landing names nothing, and
/// neither does a passing verdict of the landing before it.
#[test]
fn named_takes_no_failing_verdict_and_no_older_landing() {
    let landing = FakeLanding::new();
    let main = Branch::new("main");
    let (older, newest) = (Revision::new("m1"), Revision::new("m2"));
    landing.land(&main, &older);
    landing.land(&main, &newest);
    landing.verdict(&older, verdict(&older, "older", Outcome::Pass));
    landing.verdict(&newest, verdict(&newest, "failed", Outcome::Fail));
    landing.verdict(&newest, verdict(&newest, "passed", Outcome::Pass));

    let named = named_in(&landing, &FakeStore::new(), &Branch::new("main"), 0)
        .unwrap()
        .newest;

    assert_eq!(
        named.landings,
        [NamedLanding {
            branch: main,
            revision: newest,
            builds: builds(&["passed"]),
            results: BTreeSet::new(),
        }]
    );
}

/// Where the verdicts of the first branch's newest landing cannot be
/// read, that answer is the whole answer, and no later branch's verdicts
/// are asked; where the newest landings cannot be read, no verdicts are.
#[test]
fn named_answers_the_first_verdicts_that_cannot_be_read() {
    let landing = FakeLanding::new();
    let (main, bolt) = (Branch::new("main"), Branch::new("bolt/x"));
    landing.land(&main, &Revision::new("m1"));
    landing.land(&bolt, &Revision::new("b1"));
    landing.fault(
        LandingOp::VerdictsOf,
        Fault::Unreadable("the run records of b1 are gone".into()),
        Times::Once,
    );

    let answer = named_in(&landing, &FakeStore::new(), &Branch::new("main"), 0);

    assert!(
        matches!(&answer, Err(SeamError::Unreadable(u))
            if u.said.as_deref() == Some("the run records of b1 are gone")),
        "{answer:?}"
    );
    assert_eq!(
        landing.calls().iter().map(|c| c.op).collect::<Vec<_>>(),
        [
            LandingOp::Newest,
            LandingOp::NamingSince,
            LandingOp::ResultsOf,
            LandingOp::VerdictsOf
        ]
    );

    let unread = FakeLanding::new();
    unread.land(&main, &Revision::new("m1"));
    unread.fault(
        LandingOp::Newest,
        Fault::Unreadable("connection refused".into()),
        Times::Once,
    );
    assert!(matches!(
        named_in(&unread, &FakeStore::new(), &Branch::new("main"), 0),
        Err(SeamError::Unreadable(_))
    ));
    assert_eq!(
        unread.calls().iter().map(|c| c.op).collect::<Vec<_>>(),
        [LandingOp::Newest]
    );
}

/// Newest landings read as last fetched, and the verdicts of one revision
/// read so after the newest landings came from the remote, are each
/// unreadable with the remote's words and the time of the copy, and
/// nothing is asked after either.
#[test]
fn named_answers_nothing_read_as_last_fetched() {
    let landing = FakeLanding::new();
    landing.land(&Branch::new("main"), &Revision::new("m1"));
    landing.land(&Branch::new("bolt/x"), &Revision::new("b1"));
    named_in(&landing, &FakeStore::new(), &Branch::new("main"), 0).unwrap();
    let refused = |what: &str, asked: &[LandingOp]| {
        let since = landing.calls().len();
        assert_eq!(
            named_in(&landing, &FakeStore::new(), &Branch::new("main"), 0),
            Err(SeamError::unreadable(
                &Source::new(Seam::Landing, "bound"),
                format!(
                    "{what}, which the landing answers as last fetched at {}",
                    utc(NOW)
                ),
                Some("remote hung up".into()),
            ))
        );
        let calls = landing.calls();
        let ops: Vec<LandingOp> = calls[since..].iter().map(|c| c.op).collect();
        assert_eq!(ops, asked);
    };

    landing.unreachable("remote hung up");
    refused("each branch's newest landing", &[LandingOp::Newest]);

    landing.reachable();
    landing.unreachable_after(LandingOp::VerdictsOf, "remote hung up");
    refused(
        "the verdicts of m1",
        &[
            LandingOp::Newest,
            LandingOp::NamingSince,
            LandingOp::ResultsOf,
            LandingOp::VerdictsOf,
            LandingOp::ResultsOf,
            LandingOp::VerdictsOf,
        ],
    );
}
