//! A cache entry never an artifact: a pack that answers metadata is
//! refused before anything is put (only-a-publish-makes-an-artifact-of-a-cache-entry);
//! the revision a checkout syncs by default; and a sync rendering only
//! what a landed revision's passing verdicts name, over the fakes. The
//! write and the sync's main paths are the conformance suite's cache
//! scenarios.

use crate::common::Fixture;
use crate::computer::{self, Computer};
use crate::world;
use serde_json::json;
use timber_core::cache::Written;
use timber_core::{cache_name, cache_name_at, sync, write, Filled, SyncAsk, Synced, BOUND};
use timber_fakes::form::{ran, ran_for, signed_by};
use timber_fakes::{Call, Fakes, LandingOp, StoreOp};
use timber_seams::{
    result_name, Artifact, ArtifactMeta, Branch, BuildId, Check, ClaimKind, Contents, Digest,
    Ecosystem, EcosystemName, Fetched, LandedResult, LandedResults, Layout, Miss, NamedSigner,
    Outcome, Output, OutputName, PackAt, Packed, Pin, Pinned, Projection, Range, Rendered, Request,
    Requirement, Response, Revision, Seam, SeamError, SeamResult, SignerId, Store, Upstream,
    Verdict, Version, Why,
};
use timber_verify::profiles::signer::host_key::RESULT_NAMESPACE;

fn site() -> Output {
    Output {
        name: OutputName::new("site"),
        files: vec!["dist/site".into()],
    }
}

fn b7e1() -> BuildId {
    BuildId::new("b7e1")
}

/// The fakes with two projections bound, both packing cache entries.
fn fakes() -> Fakes {
    let mut fakes = Fakes::new();
    fakes.projection(&Ecosystem::new("eco-a"));
    fakes.projection(&Ecosystem::new("eco-b"));
    fakes
}

fn store_ops(fakes: &Fakes) -> Vec<StoreOp> {
    fakes.store.calls().into_iter().map(|c| c.op).collect()
}

fn written(answer: SeamResult<Written>) -> Written {
    answer.unwrap_or_else(|not| panic!("the write answered {not:?}"))
}

// Requirement: A cache entry is written under its build identity

/// A projection that answers metadata to a pack with no version.
struct Offering;

impl Projection for Offering {
    fn pack(&self, output: &Output, _: &BuildId, _: Option<&PackAt<'_>>) -> SeamResult<Packed> {
        Ok(Packed {
            bytes: output.name.as_str().as_bytes().to_vec(),
            meta: Some(
                ArtifactMeta::new(
                    Ecosystem::new("offering"),
                    EcosystemName::new("site"),
                    Version::new("1.0.0"),
                )
                .unwrap(),
            ),
            same_again: true,
        })
    }

    fn render(&self, _: Contents<'_>, _: &str) -> SeamResult<Rendered> {
        unreachable!("a write renders nothing")
    }

    fn serve(&self, _: &Layout, _: &Request, _: Miss<'_>) -> SeamResult<Response> {
        unreachable!("a write serves nothing")
    }

    fn pinned(&self, _: &str) -> SeamResult<Vec<Pin>> {
        unreachable!("a write reads no lockfile")
    }

    fn requires(&self, _: &Artifact) -> SeamResult<Vec<Requirement>> {
        Ok(Vec::new())
    }

    fn satisfying(&self, _: &Range, _: &[Version]) -> SeamResult<Vec<Version>> {
        Ok(Vec::new())
    }

    fn fetch(&self, _: &Upstream, _: &Pinned) -> SeamResult<Fetched> {
        unreachable!("a write fetches nothing")
    }
}

#[test]
fn a_pack_with_no_version_that_answers_metadata_is_refused_before_any_put() {
    let fakes = Fakes::new();
    let mut seams = fakes.seams();
    seams
        .projections
        .insert(Ecosystem::new("offering"), Box::new(Offering));
    match write(&seams, &site(), &b7e1()) {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.source.seam, Seam::Projection);
            assert_eq!(r.source.profile, "offering");
            assert_eq!(r.why, Why::Said);
            let said = r.said.unwrap();
            assert!(said.contains("names metadata"), "{said}");
        }
        other => panic!("answered {other:?}"),
    }
    assert_eq!(store_ops(&fakes), [], "the store was asked something");
}

// Requirement: Sync defaults to the newest landed revision the checkout descends from

#[test]
fn a_checkout_ahead_of_the_branch_answers_the_revision_it_branched_from() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit("chore: start", &[("a", "a")]);
    let landed = repo.commit("feat: landed", &[("b", "b")]);
    repo.branch("work", None);
    repo.commit("feat: mine", &[("c", "c")]);
    repo.commit("feat: mine again", &[("d", "d")]);
    repo.checkout("main");
    let after = repo.commit("feat: landed after", &[("e", "e")]);
    repo.checkout("work");

    let history = repo.history();
    let main = Branch::new("main");
    assert_eq!(history.base(&main).unwrap(), landed);
    assert_ne!(history.head(&main).unwrap(), landed);
    assert_eq!(history.head(&main).unwrap(), after);

    repo.checkout("main");
    assert_eq!(repo.history().base(&main).unwrap(), after);
}

#[test]
fn sync_renders_into_the_working_trees_root_and_a_bare_repository_has_none() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit("chore: start", &[("a", "a")]);
    assert_eq!(
        repo.history().workdir(),
        Some(repo.path.canonicalize().unwrap())
    );
    let bare = fixture.bare("shared.git");
    assert_eq!(bare.history().workdir(), None);
}

#[test]
fn a_branch_the_checkout_shares_no_history_with_is_absent_naming_it() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit("chore: start", &[("a", "a")]);
    match repo.history().base(&Branch::new("elsewhere")) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source.seam, Seam::History);
            assert!(a.what.contains("elsewhere"), "{}", a.what);
        }
        other => panic!("a branch the repository lacks answered {other:?}"),
    }
    repo.orphan("apart");
    repo.commit("chore: apart", &[("z", "z")]);
    match repo.history().base(&Branch::new("main")) {
        Err(SeamError::Absent(a)) => assert!(a.what.contains("branch main"), "{}", a.what),
        other => panic!("a branch sharing no history answered {other:?}"),
    }
}

// Requirement: Sync renders the entries the landing's verdicts name

const LANDED: &str = "4f2a9c1";

fn landed() -> Revision {
    Revision::new(LANDED)
}

fn main() -> Branch {
    Branch::new("main")
}

fn ask() -> SyncAsk {
    SyncAsk {
        branch: main(),
        revision: landed(),
        at: "/srv/checkout".into(),
    }
}

/// A verdict of `test` on `build` at the landed revision, signed as the
/// landing signs.
fn verdict(build: &str, outcome: Outcome) -> Verdict {
    let run = ran(landed().as_str(), build, &[("test", outcome)]);
    Verdict {
        check: Check::new("test"),
        build: BuildId::new(build),
        outcome,
        signer: SignerId::new("landing"),
        envelope: signed_by("landing", run),
        found: format!("the fake landing's record of test on {build}"),
        files: Vec::new(),
        replays: Vec::new(),
    }
}

/// The fakes with the revision landed, the landing recording `verdicts`
/// for it, an entry written for each of `entries`, which each pass of its
/// build names, and the policy listing the landing's signer for `test`.
fn landed_with(verdicts: &[(&str, Outcome)], entries: &[&str]) -> Fakes {
    let fakes = fakes();
    fakes.landing.land(&main(), &landed());
    for (build, outcome) in verdicts {
        fakes.landing.verdict(&landed(), verdict(build, *outcome));
    }
    for build in entries {
        let build = BuildId::new(*build);
        let entry = written(write(&fakes.seams(), &site(), &build)).entry;
        fakes.landing.pushed(&build, &entry.digest);
    }
    let test = vec![Check::new("test")];
    let signers = [world::verdicts_by("landing", test)];
    fakes.policy.signers(&signers);
    fakes
}

/// The store's calls after the first `since`.
fn store_since(fakes: &Fakes, since: usize) -> Vec<Call<StoreOp>> {
    fakes.store.calls().split_off(since)
}

/// A sync over `fakes`, in a repository that holds no commit.
fn asked(fakes: &Fakes) -> SeamResult<Synced> {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    sync(&fakes.seams(), &repo.history(), &ask())
}

/// [`synced`], `studio`'s signatures told by the real host key half.
fn synced_with_a_computer(fakes: &Fakes) -> Synced {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    sync(&computer::seams(fakes), &repo.history(), &ask()).unwrap()
}

fn synced(fakes: &Fakes) -> Synced {
    asked(fakes).unwrap_or_else(|not| panic!("the sync answered {not:?}"))
}

fn filled(answer: &SeamResult<Filled>) -> &Filled {
    answer
        .as_ref()
        .unwrap_or_else(|not| panic!("the entry answered {not:?}"))
}

#[test]
fn a_revision_the_branch_has_not_landed_is_refused_and_the_store_is_asked_nothing() {
    let fakes = fakes();
    match asked(&fakes) {
        Err(SeamError::Refused(r)) => {
            assert_eq!(
                r.why,
                Why::NotLanded {
                    branch: main(),
                    revision: landed(),
                }
            );
            assert_eq!(r.source.profile, BOUND);
        }
        other => panic!("answered {other:?}"),
    }
    assert_eq!(store_ops(&fakes), []);
    let landing: Vec<LandingOp> = fakes.landing.calls().into_iter().map(|c| c.op).collect();
    assert_eq!(landing, [LandingOp::Landed], "the verdicts were read");
    for projection in fakes.projections.values() {
        assert_eq!(projection.calls(), []);
    }
}

#[test]
fn every_passing_verdicts_entry_is_rendered_and_a_failed_ones_never_asked_for() {
    let fakes = landed_with(
        &[
            ("b7e1", Outcome::Pass),
            ("c3d4", Outcome::Fail),
            ("d5f6", Outcome::Pass),
        ],
        &["b7e1", "c3d4", "d5f6"],
    );
    let since = fakes.store.calls().len();
    let answer = synced(&fakes);

    let builds: Vec<&str> = answer.entries.iter().map(|(b, _)| b.as_str()).collect();
    assert_eq!(builds, ["b7e1", "d5f6"]);
    let names = fakes.store.contents().names;
    for (build, entry) in &answer.entries {
        let entry = filled(entry);
        assert_eq!(Some(&entry.digest), names.get(&cache_name(build)));
        assert_eq!(
            entry.rendered,
            [Ecosystem::new("eco-a"), Ecosystem::new("eco-b")]
        );
    }
    let resolved: Vec<String> = store_since(&fakes, since)
        .into_iter()
        .map(|c| c.given["name"].as_str().unwrap().to_string())
        .collect();
    let asked = answer.entries.iter().flat_map(|(build, entry)| {
        let digest = &filled(entry).digest;
        [cache_name_at(build, digest), cache_name(build)]
    });
    let asked: Vec<String> = asked.map(|name| name.to_string()).collect();
    assert_eq!(resolved, asked, "a failed build was asked for");
}

/// Another run left its bytes under the build's own name, and no trusted pass
/// names a file: the pass names none, or its signer is not listed. The entry
/// is absent, and the store is asked nothing.
#[test]
fn bytes_under_a_builds_own_name_that_no_trusted_pass_names_are_never_synced() {
    for names in [false, true] {
        let fakes = landed_with(&[("b7e1", Outcome::Pass)], &[]);
        let theirs = written(write(&fakes.seams(), &site(), &b7e1())).entry;
        if names {
            fakes.landing.pushed(&b7e1(), &theirs.digest);
            fakes.policy.signers(&[]);
        }
        let since = fakes.store.calls().len();
        let answer = synced(&fakes);
        let [(_, Err(SeamError::Absent(absent)))] = answer.entries.as_slice() else {
            panic!("{names}: {answer:?}")
        };
        assert_eq!(absent.source.seam, Seam::Landing, "{names}");
        assert_eq!(
            absent.what, "a trusted result of test on b7e1 that names the file it made",
            "{names}"
        );
        assert_eq!(store_since(&fakes, since), [], "{names}");
    }
}

#[test]
fn a_build_whose_run_pushed_its_files_is_synced_only_at_a_digest_that_its_pass_names() {
    let fakes = fakes();
    fakes.landing.land(&main(), &landed());
    let named = Digest::of(b"the run's");
    let mut pass = verdict("b7e1", Outcome::Pass);
    pass.files = vec![named.clone()];
    fakes.landing.verdict(&landed(), pass);
    fakes.policy.signers(&[NamedSigner {
        id: SignerId::new("landing"),
        verified_by: "landing's key".into(),
        kinds: vec![ClaimKind::Verdict],
        checks: vec![Check::new("test")],
        root: None,
        installations: None,
        machines: None,
    }]);
    // Another run's bytes under the build's own name are no entry of it.
    written(write(&fakes.seams(), &site(), &b7e1()));
    assert!(matches!(
        synced(&fakes).entries[0].1,
        Err(SeamError::Absent(_))
    ));

    let store = &fakes.store;
    store.put_bytes(b"the run's").unwrap();
    let name = cache_name_at(&b7e1(), &named);
    store.name(&name, &named, None).unwrap();
    assert_eq!(filled(&synced(&fakes).entries[0].1).digest, named);
}

// Requirement: Sync takes the passes that a landing names

/// The fakes with the revision landed, naming a result of `web:dist` and
/// one of `web:docs`, each of a run signed by `landing` that made one file;
/// the policy listing `signers`; and the two lines.
fn landed_naming(signers: &[NamedSigner]) -> (Fakes, Vec<LandedResult>) {
    let fakes = fakes();
    fakes.landing.land(&main(), &landed());
    let lines: Vec<LandedResult> = ["web:dist", "web:docs"]
        .iter()
        .map(|check| {
            let build = BuildId::new(format!("{check}'s build"));
            let file = world::file_in(&fakes.store, &build, &format!("{check}'s file"));
            let ran = world::passed(check, &build, &[file]);
            let bytes = world::signed_run(&[ran], "landing");
            world::line(check, &world::result_in(&fakes.store, &bytes))
        })
        .collect();
    let named = LandedResults::Named(lines.clone());
    fakes.landing.results(&landed(), named);
    fakes.policy.signers(signers);
    (fakes, lines)
}

/// The one entry of `answer`, the file of `web:dist`, is rendered.
fn dist_alone_is_rendered(answer: &Synced) {
    let [(build, entry)] = answer.entries.as_slice() else {
        panic!("{answer:?}")
    };
    assert_eq!(*build, BuildId::new("web:dist's build"));
    assert_eq!(filled(entry).digest, Digest::of(b"web:dist's file"));
}

#[test]
fn a_result_that_is_gone_is_answered_and_stops_no_other() {
    let both = ["web:dist", "web:docs"].map(Check::new).to_vec();
    let (fakes, lines) = landed_naming(&[world::verdicts_by("landing", both)]);
    let gone = &lines[1].digest;
    fakes.store.forget(&result_name(gone));
    let since = fakes.store.calls().len();
    let answer = synced(&fakes);
    dist_alone_is_rendered(&answer);
    let [(check, SeamError::Refused(refusal))] = answer.not_taken.as_slice() else {
        panic!("{answer:?}")
    };
    assert_eq!(*check, Check::new("web:docs"));
    assert_eq!(
        refusal.why,
        Why::ResultNotStored {
            check: check.clone(),
            result: gone.clone(),
            file: None,
            again: format!("fake again main {LANDED} web:docs"),
        }
    );
    let json = serde_json::to_value(&answer).unwrap();
    assert_eq!(json["not_taken"][0]["check"], json!("web:docs"), "{json}");
    let ops: Vec<StoreOp> = store_since(&fakes, since).iter().map(|c| c.op).collect();
    let reads = |op: &StoreOp| matches!(op, StoreOp::Resolve | StoreOp::Read);
    assert!(ops.iter().all(reads), "{ops:?}");
}

#[test]
fn a_strangers_result_renders_nothing() {
    let (fakes, lines) = landed_naming(&[
        world::verdicts_by("landing", vec![Check::new("web:dist")]),
        world::verdicts_by("stranger", vec![Check::new("web:docs")]),
    ]);
    let answer = synced(&fakes);
    dist_alone_is_rendered(&answer);
    let [(check, not @ SeamError::Refused(_))] = answer.not_taken.as_slice() else {
        panic!("{answer:?}")
    };
    assert_eq!(*check, Check::new("web:docs"));
    assert!(not.to_string().contains(lines[1].digest.as_str()), "{not}");
}

#[test]
fn a_sync_of_an_entry_before_the_last_of_its_push_is_refused() {
    let fakes = landed_with(&[("b7e1", Outcome::Pass)], &["b7e1"]);
    let said = LandedResults::LaterEntry { later: None };
    fakes.landing.results(&landed(), said);
    let answer = asked(&fakes);
    let landing = landed();
    assert!(
        matches!(&answer, Err(SeamError::Refused(r))
            if r.why == Why::LaterEntry { landing, later: None }),
        "{answer:?}"
    );
}

#[test]
fn a_sync_of_a_landing_that_says_nothing_after_one_that_does_is_refused() {
    let fakes = landed_with(&[("b7e1", Outcome::Pass)], &["b7e1"]);
    let earlier = Revision::new("0a1b2c3");
    let silent = LandedResults::Silent {
        earlier: earlier.clone(),
    };
    fakes.landing.results(&landed(), silent);
    match asked(&fakes) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::NoResults {
                landing: landed(),
                earlier,
            }
        ),
        other => panic!("answered {other:?}"),
    }
}

#[test]
fn a_sync_of_an_older_sluices_landing_says_why_it_has_no_entry() {
    let fakes = landed_with(&[], &["b7e1"]);
    assert_eq!(synced(&fakes).lacking, None);
    fakes.landing.older(&landed());
    let answer = synced(&fakes);
    assert_eq!(answer.entries, []);
    let landing = landed();
    assert!(
        matches!(&answer.lacking, Some(SeamError::Refused(r))
            if r.why == Why::OlderSluice { landing }),
        "{answer:?}"
    );
    let json = serde_json::to_value(&answer).unwrap();
    let why = &json["lacking"]["error"]["why"];
    assert_eq!(why["older_sluice"]["landing"], json!(landed()), "{json}");

    fakes
        .landing
        .verdict(&landed(), verdict("b7e1", Outcome::Pass));
    let answer = synced(&fakes);
    assert_eq!((answer.entries.len(), answer.lacking), (1, None));
}

// Requirement: Each reader of a signed result asks its repository

/// Where the landing names no result, a sync takes no build from one that it
/// recorded for another repository, nor from a pass of another commit that
/// only another repository's run answers with.
#[test]
fn a_sync_takes_no_build_of_another_repositorys_result() {
    let fakes = landed_with(
        &[("b7e1", Outcome::Pass)],
        &["b7e1", "d5f6", "c3a9", "e2b8"],
    );
    let earlier = Revision::new("0a1b2c3");
    let pass = |address: &str, at: &Revision, build: &str| {
        world::passed_at(address, at, ("test", &BuildId::new(build)), "landing")
    };
    let answered = |address: &str, build: &str| {
        let of = BuildId::new(build);
        let replay = world::replayed_at(address, &landed(), ("test", &of), "landing");
        Verdict {
            replays: vec![replay],
            ..pass(world::APP, &earlier, build)
        }
    };
    let foreign = pass(world::SITE, &landed(), "d5f6");
    let (by_site, by_app) = (answered(world::SITE, "c3a9"), answered(world::APP, "e2b8"));
    for verdict in [foreign, by_site, by_app] {
        fakes.landing.verdict(&landed(), verdict);
    }

    let answer = synced(&fakes);
    let builds: Vec<&str> = answer.entries.iter().map(|(b, _)| b.as_str()).collect();
    assert_eq!(builds, ["b7e1", "e2b8"]);
    assert!(answer.entries.iter().all(|(_, e)| e.is_ok()), "{answer:?}");
    assert_eq!(answer.not_taken.len(), 2, "{answer:?}");
    for (check, not) in &answer.not_taken {
        assert_eq!(*check, Check::new("test"));
        for address in [world::APP, world::SITE] {
            assert!(not.to_string().contains(address), "{not}");
        }
    }
}

// Requirement: A merge queue's result counts for its own repository alone

/// In a repository with no address, a result that has none gives its build
/// where this computer's own merge queue signed it, and none where another
/// computer's did, whether the landing names it or recorded it.
#[test]
fn a_result_with_no_address_counts_by_this_computers_own_key_alone() {
    let run = |build: &str| ran_for(None, LANDED, build, &[("test", Outcome::Pass)]);
    for own in [Some("the key of landing"), Some("another key"), None] {
        let fakes = landed_with(&[], &["b7e1"]);
        fakes.roots.set_address(None);
        fakes.roots.signs_results_by(own);
        let signer = SignerId::new("landing");
        fakes.signer.lists(&signer, "the key of landing");
        let pass = Verdict {
            envelope: signed_by("landing", run("b7e1")),
            ..verdict("b7e1", Outcome::Pass)
        };
        fakes.landing.verdict(&landed(), pass);
        let answer = synced(&fakes);
        if own == Some("the key of landing") {
            assert_eq!(answer.entries.len(), 1, "{answer:?}");
            assert!(answer.not_taken.is_empty(), "{answer:?}");
            continue;
        }
        assert!(answer.entries.is_empty(), "{answer:?}");
        let [(_, not)] = answer.not_taken.as_slice() else {
            panic!("{answer:?}")
        };
        let words = "another key than this computer's own signed it";
        assert!(not.to_string().contains(words), "{not}");
    }
}

// Requirement: A computer's pass gives the digests of the files a publish
// takes

/// The fakes with the revision landed, `studio`'s signed pass of `test` on
/// `b7e1` naming the file its run pushed, and the store holding that file
/// under the build identity and its digest; and the digest.
fn a_computers_files(studio: &Computer) -> (Fakes, Digest) {
    let fakes = fakes();
    fakes.landing.land(&main(), &landed());
    let named = fakes.store.put_bytes(b"the run's").unwrap().digest;
    let mut pass = studio.pass(RESULT_NAMESPACE, &landed(), "test", "b7e1");
    pass.files = vec![named.clone()];
    fakes.landing.verdict(&landed(), pass);
    let name = cache_name_at(&b7e1(), &named);
    fakes.store.name(&name, &named, None).unwrap();
    (fakes, named)
}

#[test]
fn a_computers_files_are_found_at_the_digests_its_listed_key_signed() {
    let studio = Computer::new();
    let (fakes, named) = a_computers_files(&studio);
    let listed = studio.listed(&[ClaimKind::Verdict], &["test"]);
    fakes.policy.signers(&[listed]);
    let synced = synced_with_a_computer(&fakes);
    assert_eq!(filled(&synced.entries[0].1).digest, named);
}

/// The landing itself lists `studio`, and its judging revision does not.
#[test]
fn a_computers_files_give_no_digest_where_the_judging_revision_lists_no_key() {
    let studio = Computer::new();
    let (fakes, _) = a_computers_files(&studio);
    let judging = Revision::new("0a1b2c3");
    fakes.landing.land_judged(&main(), &landed(), &judging);
    fakes.policy.signers_at(&judging, &[]);
    let listed = studio.listed(&[ClaimKind::Verdict], &["test"]);
    fakes.policy.signers_at(&landed(), &[listed]);
    match &synced_with_a_computer(&fakes).entries[0].1 {
        Err(SeamError::Absent(a)) => {
            let words = "a trusted result of test on b7e1";
            assert!(a.what.contains(words), "{}", a.what)
        }
        other => panic!("answered {other:?}, and no result of it counts"),
    }
}
