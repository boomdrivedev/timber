//! The verdicts and the version of one signed run in five forms: sluice's
//! example of a run that names its files, that example in a pool's bundle,
//! that example saying that it did not push them, that run naming no file,
//! and that run as in-toto's Test Result. Each is read by the reader that a
//! publish reads its landing with, and published over fakes, so a file
//! named, a word of its push, or the type that the run is signed under,
//! changes no verdict and no version.

use std::collections::BTreeMap;

use serde_json::{json, Value};
use timber_conformance::world::{one_component_declared, FakeWorld, FILE};
use timber_core::{cache_name, publish, Published};
use timber_seams::{
    BuildId, BuildTask, ComponentName, Declarations, Digest, Ecosystem, Outcome, OutputName, Seam,
    Source, Store, Verdict, REPOSITORY_COMPONENT,
};

use super::fixtures::{NAMED, NAMED_STATEMENT, TEST_RESULT_STATEMENT};
use super::records::{self, tests::in_a_pools_bundle, tests::signed};

/// The combination that the example's run names.
const COMBINATION: &str = "f0b4e0048365b49a1ca11509b749ce04bbb4170e";

/// The signer whose ref holds each record.
const SIGNER: &str = "box";

/// The one output that the landing publishes, and the check that makes it.
const OUTPUT: (&str, &str) = ("timber.tar.gz", "cli:build");

/// The example's keys of its `cli:build`, `cli:lint` and `cli:test`.
const BUILD: &str = "8819760256c2c828f9a1c02b8f9777612e7213963d15f36459b93c95df283a0d";
const LINT: &str = "6b88148335eb09484dfc9b4a994a543a984b85e3e8debd076b6e27bcbe859667";
const TEST: &str = "422ef5165bdbf037b64a247f9ee6c72b526651410c2f2491eb9b232e5fb4fc7f";

/// The example's statement, decoded.
fn example() -> Value {
    serde_json::from_str(NAMED_STATEMENT).unwrap()
}

/// The example's run saying that it did not push its files.
fn not_pushed() -> Vec<u8> {
    let mut statement = example();
    statement["predicate"]["pushed"] = json!(false);
    signed(&statement, "k")
}

/// The example's run with no `files` and no `pushed`, its subjects those
/// of its results alone.
fn naming_no_file() -> Vec<u8> {
    let mut statement = example();
    let run = statement["predicate"].as_object_mut().unwrap();
    run.remove("pushed").unwrap();
    let built = run["results"][0].as_object_mut().unwrap();
    built.remove("files").unwrap();
    statement["subject"].as_array_mut().unwrap().remove(1);
    signed(&statement, "k")
}

/// The run as in-toto's Test Result.
fn as_a_test_result() -> Vec<u8> {
    signed(&serde_json::from_str(TEST_RESULT_STATEMENT).unwrap(), "k")
}

/// Each form of the run, as the record that holds it.
fn landings() -> [(&'static str, records::Held); 5] {
    [
        ("the example", NAMED.as_bytes().to_vec()),
        ("its bundle", in_a_pools_bundle(NAMED)),
        ("not pushed", not_pushed()),
        ("naming no file", naming_no_file()),
        ("a Test Result", as_a_test_result()),
    ]
    .map(|(form, bytes)| {
        let path = format!("{COMBINATION}/linux-x64/0123456789abcdef.json");
        let source = Source::new(Seam::Landing, "sluice");
        let record = records::record(&source, "origin", SIGNER, &path, &bytes).expect(form);
        let held = records::Held {
            signer: SIGNER.into(),
            path,
            record,
        };
        (form, held)
    })
}

/// The verdicts of a landing whose one record is `held`.
fn verdicts(held: &records::Held) -> Vec<Verdict> {
    let under = std::slice::from_ref(held);
    records::verdicts("origin", COMBINATION, under, || Ok(under.to_vec())).unwrap()
}

/// The repository's one component with the one output that `cli:build`
/// makes, packed as `file`.
fn one_output() -> Declarations {
    let output = OutputName::new(OUTPUT.0);
    let mut declared = one_component_declared();
    declared.components[0].outputs = vec![output.clone()];
    declared.tasks = BTreeMap::from([(output.clone(), BuildTask::new(OUTPUT.1))]);
    declared.projections.insert(
        ComponentName::new(REPOSITORY_COMPONENT),
        BTreeMap::from([(output, Ecosystem::new(FILE))]),
    );
    declared
}

#[test]
fn a_run_that_names_its_files_gives_the_same_verdicts() {
    for (form, held) in landings() {
        let verdicts = verdicts(&held);
        let read: Vec<_> = verdicts
            .iter()
            .map(|v| {
                (
                    v.check.as_str(),
                    v.build.as_str(),
                    v.outcome,
                    v.signer.as_str(),
                )
            })
            .collect();
        assert_eq!(
            read,
            [
                ("cli:build", BUILD, Outcome::Pass, SIGNER),
                ("cli:lint", LINT, Outcome::Pass, SIGNER),
                ("cli:test", TEST, Outcome::Fail, SIGNER),
            ],
            "{form}"
        );
        for verdict in &verdicts {
            assert_eq!(verdict.envelope, held.record.envelope, "{form}");
        }
    }
}

#[test]
fn a_landing_whose_runs_name_their_files_publishes_the_same_version() {
    let named = example()["subject"][1]["digest"]["sha256"].clone();
    let versions = landings().map(|(form, held)| {
        let verdicts = verdicts(&held);
        let world = FakeWorld::new();
        world.fakes.policy.declares(one_output());
        world.land(&world.head, &verdicts);
        world.pushed(&verdicts);
        world.outputs(&world.head, &[(OUTPUT.0, Outcome::Pass)]);

        // The store's entry is not the file that the run names, and the
        // publish takes it by its build identity all the same.
        let entry: Digest = world
            .fakes
            .store
            .resolve(&cache_name(&BuildId::new(BUILD)))
            .expect(form);
        assert_ne!(json!(entry.hex()), named, "{form}");

        let mut answered = publish(&world.seams(), &world.history(), &world.ask(&world.head))
            .expect(form)
            .components;
        assert_eq!(answered.len(), 1, "{form}: {answered:?}");
        let Published::Version {
            version,
            tag,
            index,
            artifacts,
            ..
        } = answered.remove(0).1.expect(form)
        else {
            panic!("{form}: the head is a new version")
        };
        let [artifact] = <[_; 1]>::try_from(artifacts).expect("one artifact");
        assert_eq!(artifact.build, BuildId::new(BUILD), "{form}");
        let same = (
            version,
            tag,
            index,
            artifact.digest,
            artifact.bytes,
            artifact.build,
        );
        (form, same)
    });
    let (_, first) = &versions[0];
    for (form, version) in &versions {
        assert_eq!(version, first, "{form}");
    }
}
