//! The surfaces' group: a surface answers what the one core answers,
//! value for value, as a program reads it
//! (every-surface-renders-the-one-cores-answer); below the marker, the
//! channels status shows on any machine, asked of the command line and of
//! the served page alike, each promotion's notes beside them, the bytes
//! each version's index names
//! (a-versions-notes-are-rendered-by-the-version-rules-tool), and every
//! installation with what it should run, what it runs and whether they
//! differ (status-reads-what-an-environment-runs-from-its-reports).

use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;
use timber_core::{answer_json, overview, OverviewAsk, NOTES};
use timber_seams::{
    utc_seconds, AskedOf, Audience, Branch, Check, ClaimKind, Digest, Held, Manifest, NamedSigner,
    Required, RequiredClaim, Revision, SeamError, SignerId, Store, Version,
};

use crate::core::publish::{one, passing, VERSION};
use crate::core::status::one_behind_and_one_not;
use crate::world::{FakeWorld, HOST, LANDING, STABLE};
use crate::{ok, Rig, Scenario};

pub const GROUP: &str = "surfaces";

/// A question every surface puts to the core.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Question {
    /// Publish `revision`, every component the landing touched.
    Publish { revision: Revision },
    /// Verify `version` of the one component, under the policy for
    /// acceptance.
    Verify { version: Version },
    /// Status, of every version the host published.
    Status,
    /// Status whole, the channels the policy at `branch`'s landed head
    /// declares beside the installations and the record.
    Channels { branch: Branch },
}

/// A surface over a world of fakes, made new for each scenario.
pub trait Surface {
    /// The surface, by name.
    fn name(&self) -> String;

    /// The world the surface asks over.
    fn world(&self) -> &FakeWorld;

    /// `question` asked through the surface, its answer as a program
    /// reads it.
    fn ask(&self, question: &Question) -> Value;
}

impl Rig for dyn Surface {
    fn profile(&self) -> String {
        self.name()
    }
}

pub fn scenarios() -> Vec<Scenario<dyn Surface>> {
    vec![
        Scenario {
            name: "the command line answers what the core answers",
            plays: None,
            cites: &[56, 57],
            run: the_command_line_answers_what_the_core_answers,
        },
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "the command line and the page answer the channels",
            plays: None,
            cites: &[36, 56, 57, 132],
            run: the_command_line_and_the_page_answer_the_channels,
        },
        Scenario {
            name: "the command line and the page answer each promotion's notes",
            plays: None,
            cites: &[56, 57, 132, 134],
            run: the_command_line_and_the_page_answer_each_promotions_notes,
        },
        Scenario {
            name: "S11 the command line and the page answer each installation",
            plays: Some("S11"),
            cites: &[56, 57, 98, 132],
            run: s11_the_command_line_and_the_page_answer_each_installation,
        },
    ]
}

fn named(id: &str, kind: ClaimKind, checks: &[&str]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: vec![kind],
        checks: checks.iter().map(|c| Check::new(*c)).collect(),
        root: None,
        installations: None,
        machines: None,
    }
}

/// `question` asked through `surface` and of the core, its answer the
/// same value for value.
fn alike(surface: &dyn Surface, question: &Question, core: Value) -> Value {
    let through = surface.ask(question);
    assert_eq!(
        through,
        core,
        "{question:?} asked through {} answered otherwise than the core",
        surface.name()
    );
    through
}

fn the_command_line_answers_what_the_core_answers(surface: &dyn Surface) {
    let world = surface.world();
    passing(world, &world.head);
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![
                RequiredClaim {
                    kind: ClaimKind::Provenance,
                    check: None,
                    installation: None,
                    suite: None,
                    soak_time: None,
                    signers: vec![named(HOST, ClaimKind::Provenance, &[])],
                    asked_of: AskedOf::Every,
                },
                RequiredClaim {
                    kind: ClaimKind::Verdict,
                    check: Some(Check::new("test")),
                    installation: None,
                    suite: None,
                    soak_time: None,
                    signers: vec![named(LANDING, ClaimKind::Verdict, &["test"])],
                    asked_of: AskedOf::Every,
                },
            ],
        },
    );

    // Publish through the surface first: the core's answer is then a
    // repeat, which ends where the first did.
    let question = Question::Publish {
        revision: world.head.clone(),
    };
    let through = surface.ask(&question);
    let core = answer_json(&world.publish(&world.ask(&world.head)));
    assert_eq!(
        through,
        core,
        "{question:?} asked through {} answered otherwise than the core",
        surface.name()
    );
    let published = &through["value"]["components"][0]["value"];
    assert_eq!(published["version"], VERSION, "{through}");
    let index = published["index"].as_str().expect("the index, by digest");
    assert!(Digest::parse(index).is_ok(), "{index} is no digest");

    let verified = alike(
        surface,
        &Question::Verify {
            version: Version::new(VERSION),
        },
        answer_json(&world.verify(&world.verify_ask(VERSION, Audience::Acceptance))),
    );
    let kinds: Vec<&str> = verified["value"]["claims"]
        .as_array()
        .expect("the claims told")
        .iter()
        .filter_map(|t| t["kind"].as_str())
        .collect();
    assert!(
        kinds.contains(&"provenance") && kinds.contains(&"verdict"),
        "verify's answer names no provenance or verdict as the statement does: {kinds:?}"
    );

    // The record's part of the whole of status, each version with the
    // installations that run it, as the command line answers it
    // (a-follow-carries-where-the-publisher-runs-each-version).
    let whole = overview(
        &world.seams(),
        &world.history(),
        &OverviewAsk {
            branch: world.main.clone(),
            component: None,
            revision: None,
            at: now(),
        },
    );
    alike(surface, &Question::Status, answer_json(&whole.published));
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn the_command_line_and_the_page_answer_the_channels(surface: &dyn Surface) {
    let world = surface.world();
    passing(world, &world.head);
    ok(one(world.publish(&world.ask(&world.head))), "the publish");
    world.declare_channels(&[("beta", None), (STABLE, Some("beta"))]);
    world.promote_fake(STABLE, VERSION);

    let before = now();
    let through = surface.ask(&Question::Channels {
        branch: world.main.clone(),
    });
    let after = now();
    let asked = through["value"]["asked_at"]
        .as_str()
        .and_then(utc_seconds)
        .unwrap_or_else(|| panic!("{} answered no moment asked: {through}", surface.name()));
    assert!(
        (before..=after).contains(&asked),
        "{} asked at {asked}, not between {before} and {after}",
        surface.name()
    );
    let history = world.history();
    let core = overview(
        &world.seams(),
        &history,
        &OverviewAsk {
            branch: world.main.clone(),
            component: None,
            revision: None,
            at: asked,
        },
    );
    assert_eq!(
        through,
        answer_json(&Ok::<_, SeamError>(core)),
        "the channels asked through {} answered otherwise than the core",
        surface.name()
    );
    let channels = &through["value"]["channels"]["value"]["channels"];
    assert_eq!(
        channels[1]["at"]["value"]["head"]["to"]["version"], VERSION,
        "stable is not at the version promoted: {through}"
    );
}

/// The version a feature on the site after the head takes.
const GROWN: &str = "0.3.0";

/// The text of the notes the index at `index` names, as the fake store
/// holds their bytes.
pub(crate) fn notes_held(world: &FakeWorld, index: &Digest) -> String {
    let store = &world.fakes.store;
    let Ok(Held::Manifest(Manifest::Index(meta))) = store.read(index) else {
        panic!("{index} holds no index")
    };
    let notes = meta
        .artifacts()
        .iter()
        .find(|a| a.meta.ecosystem().as_str() == NOTES)
        .unwrap_or_else(|| panic!("the index {index} names no notes"));
    let Ok(Held::Manifest(Manifest::Artifact { layers, .. })) = store.read(&notes.digest) else {
        panic!("{} holds no artifact", notes.digest)
    };
    let Ok(Held::Bytes(bytes)) = store.read(&layers[0]) else {
        panic!("{} holds no bytes", layers[0])
    };
    String::from_utf8(bytes).expect("the notes are text")
}

fn the_command_line_and_the_page_answer_each_promotions_notes(surface: &dyn Surface) {
    let world = surface.world();
    passing(world, &world.head);
    ok(one(world.publish(&world.ask(&world.head))), "the publish");
    let grown = world.grow();
    passing(world, &grown);
    ok(one(world.publish(&world.ask(&grown))), "the second publish");
    world.declare_channels(&[(STABLE, None)]);
    for version in [VERSION, GROWN] {
        world.promote_fake(STABLE, version);
    }

    let through = surface.ask(&Question::Channels {
        branch: world.main.clone(),
    });
    let asked = through["value"]["asked_at"]
        .as_str()
        .and_then(utc_seconds)
        .unwrap_or_else(|| panic!("{} answered no moment asked: {through}", surface.name()));
    let history = world.history();
    let core = overview(
        &world.seams(),
        &history,
        &OverviewAsk {
            branch: world.main.clone(),
            component: None,
            revision: None,
            at: asked,
        },
    );
    assert_eq!(
        through,
        answer_json(&Ok::<_, SeamError>(core.clone())),
        "the channels asked through {} answered otherwise than the core",
        surface.name()
    );
    let channels = core.channels.expect("the channels answered");
    let stable = &channels.channels[0];
    let versions: Vec<&str> = stable.notes.iter().map(|l| l.version.as_str()).collect();
    assert_eq!(
        versions,
        [VERSION, GROWN],
        "stable's notes are not one per version its chain moved it to, oldest first"
    );
    for logged in &stable.notes {
        assert_eq!(
            logged.notes,
            Ok(notes_held(world, &logged.index)),
            "the notes of {} are not the bytes its index names",
            logged.version
        );
    }
}

/// The whole of status asked through `surface` and of the core at the
/// moment the surface answered, the same value for value: the surface's
/// answer.
fn alike_at_the_moment_asked(surface: &dyn Surface) -> Value {
    let world = surface.world();
    let through = surface.ask(&Question::Channels {
        branch: world.main.clone(),
    });
    let asked = through["value"]["asked_at"]
        .as_str()
        .and_then(utc_seconds)
        .unwrap_or_else(|| panic!("{} answered no moment asked: {through}", surface.name()));
    let history = world.history();
    let core = overview(
        &world.seams(),
        &history,
        &OverviewAsk {
            branch: world.main.clone(),
            component: None,
            revision: None,
            at: asked,
        },
    );
    assert_eq!(
        through,
        answer_json(&Ok::<_, SeamError>(core)),
        "status asked through {} answered otherwise than the core",
        surface.name()
    );
    through
}

fn s11_the_command_line_and_the_page_answer_each_installation(surface: &dyn Surface) {
    let world = surface.world();
    let [first, _, third] = one_behind_and_one_not(world);

    let through = alike_at_the_moment_asked(surface);
    let installations = &through["value"]["installations"];
    assert_eq!(installations["answer"], "ok", "{through}");
    let shown: Vec<(&Value, &Value, &Value, &Value)> = installations["value"]["installations"]
        .as_array()
        .unwrap_or_else(|| panic!("{} named no installations: {through}", surface.name()))
        .iter()
        .map(|e| {
            (
                &e["installation"],
                &e["should"]["value"]["index"],
                &e["runs"]["value"]["index"],
                &e["state"]["value"],
            )
        })
        .collect();
    let (eu, srv, should, runs) = (
        Value::from("eu"),
        Value::from("srv"),
        Value::from(third.index.as_str()),
        Value::from(first.index.as_str()),
    );
    let (converged, behind) = (Value::from("converged"), Value::from("behind"));
    assert_eq!(
        shown,
        [
            (&eu, &should, &should, &converged),
            (&srv, &should, &runs, &behind),
        ],
        "{} does not name each installation with what it should run, what it runs \
         and whether they differ",
        surface.name()
    );
    for (key, n) in [
        ("converged", 1),
        ("behind", 1),
        ("waiting", 0),
        ("unreadable", 0),
    ] {
        assert_eq!(installations["value"][key], n, "{through}");
    }
}
