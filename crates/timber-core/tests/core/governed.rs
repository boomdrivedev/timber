//! Which branch's policy governs a channel or an installation, and that each
//! act that goes by a branch asks it: `main`'s policy has `bolt/*` move
//! `alpha/*`, `live` follow `beta` and `preview` follow `alpha/*`, and
//! `bolt/x`'s names `beta` and `alpha/x` and has both follow the latter.

use crate::world::{casey, World, HOST};
use serde_json::json;
use timber_core::follow::{following, left_out};
use timber_core::{
    follow, in_force, overview, promote, setup, takes_a_bolts_version, verify, FollowAsk, Governed,
    InForceAsk, Landed, OverviewAsk, PromoteAsk, SetupAsk, To, VerifyAsk,
};
use timber_fakes::{LandingOp, PolicyOp, TargetOp};
use timber_seams::{
    AgentRules, Approvers, Audience, Branch, BranchPattern, ChannelId, ChannelName, ChannelPattern,
    ComponentName, DeclaredInstallation, InstallationName, Required, Revision, SeamError,
    SeamResult, SignerId, TargetProfile, TargetTable, Version, Why,
};

/// The moment each act is asked at.
const AT: u64 = 1_767_225_600;

fn lib() -> Option<ComponentName> {
    Some(ComponentName::new("lib"))
}

fn of(name: &str) -> ChannelId {
    ChannelId::new(lib(), ChannelName::new(name))
}

fn bolt() -> Branch {
    Branch::new("bolt/x")
}

/// `name` following `channel`, `at` its place on the target `fake`.
fn placed(name: &str, channel: &str, at: &str) -> DeclaredInstallation {
    DeclaredInstallation {
        name: InstallationName::new(name),
        channel: of(channel),
        waits: false,
        approvers: vec![],
        target: Some(TargetTable {
            profile: TargetProfile::new("fake"),
            settings: json!({ "at": at }),
            definition: None,
        }),
        applied_by: None,
        setup: vec![],
        address: None,
        agents: AgentRules::default(),
    }
}

/// The world, and the head of `bolt/x`, one commit after `main`.
fn world() -> (World, Revision) {
    let world = World::new();
    let (policy, landing) = (&world.fakes.policy, &world.fakes.landing);
    policy.pattern(ChannelPattern {
        component: lib(),
        name: "alpha/*".into(),
        branches: BranchPattern::new("bolt/*"),
    });
    for channel in ["alpha/x", "alpha/y", "beta"] {
        let required = Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![casey()]),
        };
        policy.require(Audience::Channel(of(channel)), required);
        policy.auto(&of(channel), true);
    }
    policy.declares_at(&world.head, placed("live", "beta", "live"));
    policy.declares_at(&world.head, placed("preview", "alpha/*", "previews"));

    world.repo.branch(bolt().as_str(), None);
    let head = world.repo.touch("feat: of the bolt", &["crates/lib"]);
    landing.land(&world.main, &world.start);
    landing.land(&world.main, &world.head);
    for landed in [&world.start, &world.head, &head] {
        landing.land(&bolt(), landed);
    }
    policy.declares_at(&head, placed("live", "alpha/x", "the bolt's"));
    policy.declares_at(&head, placed("preview", "alpha/x", "live"));
    (world, head)
}

fn landed(world: &World, branch: &Branch, revision: &Revision) -> Landed {
    Landed::check(&world.fakes.landing, branch, revision).unwrap()
}

/// The words of a refusal that names nothing beyond them.
fn said<T: std::fmt::Debug>(answer: SeamResult<T>) -> String {
    match answer {
        Err(SeamError::Refused(not)) if not.why == Why::Said => not.said.unwrap(),
        other => panic!("answered {other:?}"),
    }
}

const NOT_ITS_OWN: &str = "beta is main's channel. bolt/x may only put out its own preview.";

// Requirement: The default branch's policy governs all but a branch's own
// channel and preview

#[test]
fn the_default_branchs_policy_governs_every_channel_and_installation() {
    let (world, _) = world();
    let seams = world.fakes.seams();
    let governed = Governed::of(&seams, &world.main).unwrap();
    assert!(governed.is_the_default());
    assert!(["alpha/x", "beta"].iter().all(|c| governed.governs(&of(c))));
    let at_head = landed(&world, &world.main, &world.head);
    let installations = governed.installations(seams.policy.as_ref(), &at_head);
    let declared = [
        placed("live", "beta", "live"),
        placed("preview", "alpha/*", "previews"),
    ];
    assert_eq!(installations.unwrap(), declared);
}

#[test]
fn a_branchs_policy_governs_its_own_channel_and_main_places_its_preview() {
    let (world, head) = world();
    let seams = world.fakes.seams();
    let governed = Governed::of(&seams, &bolt()).unwrap();
    let governs = ["alpha/x", "alpha/y", "alpha/*", "beta"].map(|c| governed.governs(&of(c)));
    assert_eq!(governs, [true, false, false, false]);
    let web = ChannelId::new(Some(ComponentName::new("web")), of("alpha/x").name);
    assert!(!governed.governs(&web), "another component's");

    let at_head = landed(&world, &bolt(), &head);
    let installations = governed.installations(seams.policy.as_ref(), &at_head);
    let mains = placed("preview", "alpha/x", "previews");
    assert_eq!(installations.unwrap(), [mains]);
    assert_eq!(governed.placed_at(&at_head).revision(), &world.head);
}

/// `release` matches no pattern of `main`'s policy, whatever its own declares.
#[test]
fn a_branch_that_no_pattern_of_mains_policy_names_has_no_channel() {
    let (world, head) = world();
    let release = Branch::new("release");
    world.fakes.landing.land(&release, &head);
    let seams = world.fakes.seams();
    let governed = Governed::of(&seams, &release).unwrap();
    assert!(!["alpha/x", "beta"].iter().any(|c| governed.governs(&of(c))));
    let at_head = landed(&world, &release, &head);
    let installations = governed.installations(seams.policy.as_ref(), &at_head);
    assert_eq!(installations, Ok(vec![]));
}

/// Where the remote does not answer, a move goes on by `main`'s policy as last
/// read, and an apply does not.
#[test]
fn an_apply_of_a_bolt_needs_mains_newest_landing_from_its_source() {
    let (world, _) = world();
    let seams = world.fakes.seams();
    Governed::of(&seams, &bolt()).unwrap();
    world.fakes.landing.unreachable("no route");
    assert!(Governed::of(&seams, &bolt())
        .unwrap()
        .governs(&of("alpha/x")));
    let answer = Governed::of_an_apply(&seams, &bolt());
    let Err(SeamError::Unreadable(not)) = answer else {
        panic!("answered {answer:?}")
    };
    assert!(not.what.contains("main"), "{}", not.what);
    let asked = world.fakes.landing.calls();
    assert!(asked.iter().any(|c| c.op == LandingOp::DefaultBranch));
}

// Requirement: Every act that goes by a branch asks what the branch may reach

#[test]
fn a_bolts_publish_moves_its_own_channel_alone() {
    let (world, head) = world();
    let seams = world.fakes.seams();
    let moves = |branch: &Branch, revision: &Revision, version: &str| {
        let at_head = landed(&world, branch, revision);
        let (lib, version) = (ComponentName::new("lib"), Version::new(version));
        let channels = following(&seams, &at_head, &lib, &version).unwrap();
        let names = channels.into_iter().map(|c| c.channel.name.to_string());
        names.collect::<Vec<_>>()
    };
    let (mains, bolts) = ("0.3.0", "0.3.0-bolt.x.1");
    assert_eq!(moves(&bolt(), &head, bolts), ["alpha/x"]);
    assert!(moves(&world.main, &world.head, mains).contains(&"beta".into()));

    // A version of one branch moves no channel of another.
    let none: [&str; 0] = [];
    for version in [mains, "0.3.0-pre.1", "0.3.0-bolt.y.1"] {
        assert_eq!(moves(&bolt(), &head, version), none, "{version}");
    }
    assert!(moves(&world.main, &world.head, "0.3.0-pre.1").contains(&"beta".into()));
    assert_eq!(moves(&world.main, &world.head, bolts), none);

    // Its own takes each version of it, whatever it says of prereleases.
    world.fakes.policy.auto(&of("alpha/x"), false);
    assert_eq!(moves(&bolt(), &head, bolts), ["alpha/x"]);
}

/// `beta` waits on reports in the bolt's policy, and no chain is read for it.
#[test]
fn a_bolts_follow_leaves_mains_channels_alone() {
    let (world, _) = world();
    let bound = Required::Channel {
        claims: vec![],
        promotes_from: Some(ChannelName::new("alpha/x")),
        promoted_by: vec![],
        approvers: Approvers::NoneNamed(vec![casey()]),
    };
    let preview = [InstallationName::new("preview")];
    world.fakes.policy.after(&of("beta"), &preview, &[], bound);
    let ask = FollowAsk {
        branch: bolt(),
        component: lib(),
        signer: SignerId::new(HOST),
        at: AT,
    };
    let answer = follow(&world.fakes.seams(), &world.history(), &ask).unwrap();
    assert_eq!(answer.channels, vec![]);
}

/// `main`'s pattern holds a gate, which makes the policy of each channel of it
/// unreadable. `bolt/x` was cut before and its own file lacks the gate, and still
/// no version moves the bolt's channel, by a publish or by a person.
#[test]
fn a_gate_on_mains_pattern_holds_for_a_bolt_whose_own_file_lacks_it() {
    let (world, head) = world();
    let words = "[channels.\"alpha/*\"] names policy";
    let audience = Audience::Channel(of("alpha/x"));
    world.fakes.policy.cannot_read(audience, words);
    let seams = world.fakes.seams();
    let at_head = landed(&world, &bolt(), &head);
    let version = Version::new("0.3.0-bolt.x.1");
    let answer = following(&seams, &at_head, &ComponentName::new("lib"), &version);
    let Err(SeamError::Unreadable(not)) = answer else {
        panic!("answered {answer:?}")
    };
    assert!(not.said.unwrap().contains(words));
    let by_a_person = promote(&seams, &world.history(), &to_x(&bolt(), version.as_str()));
    let Err(SeamError::Unreadable(not)) = by_a_person else {
        panic!("answered {by_a_person:?}")
    };
    assert!(not.said.unwrap().contains(words));
    let mains = policy_reads_at(&world, &world.head);
    assert!(mains > 0, "main's policy was not asked for the channel");
}

/// A person's move of `alpha/x` to `version`, by `branch`.
fn to_x(branch: &Branch, version: &str) -> PromoteAsk {
    PromoteAsk {
        branch: branch.clone(),
        component: lib(),
        channel: of("alpha/x").name,
        to: To::Version(Version::new(version)),
        from: None,
        at: AT,
    }
}

/// `main`'s policy writes `alpha/x` by hand, and its pattern makes it the own
/// channel of `bolt/x`: a person moves it to no version of `main`'s and to none of
/// another bolt's, whichever branch they go by.
#[test]
fn a_persons_move_of_a_bolts_channel_to_a_version_of_another_is_refused() {
    let (world, _) = world();
    let (seams, history) = (world.fakes.seams(), world.history());
    for branch in [&world.main, &bolt()] {
        for version in ["0.2.0", "0.3.0-bolt.y.1"] {
            let words = said(promote(&seams, &history, &to_x(branch, version)));
            let own = "alpha/x is bolt/x's own channel";
            assert!(words.contains(own) && words.contains(version), "{words}");
        }
        // Its own is refused for nothing but that none is published here.
        let own = promote(&seams, &history, &to_x(branch, "0.3.0-bolt.x.1"));
        assert!(!format!("{own:?}").contains("own channel"), "{own:?}");
    }
}

/// How often the policy at `revision` was asked for the bolt's channel.
fn policy_reads_at(world: &World, revision: &Revision) -> usize {
    let calls = world.fakes.policy.calls();
    let asked = calls.iter().filter(|call| {
        call.op == PolicyOp::PolicyFor
            && call.given["revision"] == json!(revision)
            && call.given.to_string().contains("alpha/x")
    });
    asked.count()
}

/// `main`'s policy writes `alpha/x` by hand and binds it to `beta`, on reports
/// and on its requirements: a plain `timber follow` on `main` would give the
/// bolt's channel `main`'s version, so it leaves that channel alone, though it
/// asks `stable`, bound alike.
#[test]
fn mains_follow_leaves_a_channel_that_a_pattern_makes_alone() {
    for on_reports in [true, false] {
        let (world, _) = world();
        let policy = &world.fakes.policy;
        for channel in ["alpha/x", "stable"] {
            let bound = Required::Channel {
                claims: vec![],
                promotes_from: Some(ChannelName::new("beta")),
                promoted_by: vec![],
                approvers: Approvers::NoneNamed(vec![casey()]),
            };
            if on_reports {
                let live = [InstallationName::new("live")];
                policy.after(&of(channel), &live, &[], bound);
            } else {
                policy.require(Audience::Channel(of(channel)), bound);
                policy.auto(&of(channel), true);
            }
        }
        let ask = FollowAsk {
            branch: world.main.clone(),
            component: lib(),
            signer: SignerId::new(HOST),
            at: AT,
        };
        let answer = follow(&world.fakes.seams(), &world.history(), &ask).unwrap();
        let asked: Vec<&ChannelId> = answer.channels.iter().map(|(id, _)| id).collect();
        assert_eq!(asked, [&of("stable")], "on reports: {on_reports}");
    }
}

#[test]
fn a_bolts_promote_of_mains_channel_is_refused() {
    let (world, _) = world();
    let ask = PromoteAsk {
        branch: bolt(),
        component: lib(),
        channel: of("beta").name,
        to: To::Version(Version::new("0.2.0")),
        from: None,
        at: AT,
    };
    let answer = promote(&world.fakes.seams(), &world.history(), &ask);
    assert_eq!(said(answer), NOT_ITS_OWN);
}

/// `main`'s policy gives each bolt `alpha/*`, so a bolt's version is at home on
/// one of those, and on any other channel of `main`'s it is said.
#[test]
fn a_bolts_version_on_a_channel_of_mains_is_told_before_it_moves() {
    let (world, head) = world();
    let seams = world.fakes.seams();
    let mains = landed(&world, &world.main, &world.head);
    let told = |at: &Landed, channel: &str, version: &str| {
        takes_a_bolts_version(&seams, at, &of(channel), &Version::new(version))
    };
    let bolts = "0.3.0-bolt.x.1";
    let words = told(&mains, "beta", bolts).unwrap();
    assert!(words.contains("a version of the bolt x"), "{words}");
    assert!(words.contains("beta is main's channel"), "{words}");
    assert_eq!(words.lines().count(), 1, "{words}");
    for (channel, version) in [
        ("beta", "0.3.0"),
        ("beta", "0.3.0-pre.1"),
        ("alpha/x", bolts),
    ] {
        assert_eq!(told(&mains, channel, version), None, "{channel} {version}");
    }
    let at_bolt = landed(&world, &bolt(), &head);
    assert_eq!(told(&at_bolt, "alpha/x", bolts), None);
}

/// The remote's default branch is `develop`, and the team publishes from
/// `main`: what is left out is named, with the branch that decides.
#[test]
fn a_branch_that_is_not_the_remotes_default_one_is_told_which_decides() {
    let (world, _) = world();
    let develop = Branch::new("develop");
    let told = |branch: &Branch| left_out(&world.fakes.seams(), &world.history(), branch);
    assert_eq!(told(&world.main), None);

    world.fakes.landing.land(&develop, &world.head);
    world.fakes.landing.defaults_to(&develop);
    let advice = "develop is the remote's default branch, so its policy decides. To release \
                  from main, make main the remote's default branch.";
    let words = told(&world.main).unwrap();
    assert!(words.contains("beta") && words.ends_with(advice), "{words}");
    assert_eq!(told(&bolt()), None);

    let ask = PromoteAsk {
        branch: world.main.clone(),
        component: lib(),
        channel: of("beta").name,
        to: To::Version(Version::new("0.2.0")),
        from: None,
        at: AT,
    };
    let answer = promote(&world.fakes.seams(), &world.history(), &ask);
    let whose = "beta is develop's channel. main may only put out its own preview.";
    assert_eq!(said(answer), format!("{whose} {advice}"));
}

// Requirement: A pattern makes a branch's own channel

/// `bolt/z`, whose channel no policy names: it is
/// the pattern's, which each version of the bolt moves and no other branch's.
#[test]
fn a_bolt_that_no_table_names_moves_the_channel_that_the_pattern_makes() {
    let (world, _) = world();
    let bolt = Branch::new("bolt/z");
    world.repo.branch(bolt.as_str(), None);
    let head = world.repo.touch("feat: of another bolt", &["crates/lib"]);
    world.fakes.landing.land(&bolt, &head);
    let at_bolt = landed(&world, &bolt, &head);
    let moves = |at: &Landed, version: &str| {
        let lib = ComponentName::new("lib");
        let moved = following(&world.fakes.seams(), at, &lib, &Version::new(version));
        moved.unwrap()
    };
    let made = ChannelPattern::made(of("alpha/z"));
    assert_eq!(moves(&at_bolt, "0.3.0-bolt.z.1"), [made]);
    assert_eq!(moves(&at_bolt, "0.3.0"), []);
    let mains = moves(&landed(&world, &world.main, &world.head), "0.3.0");
    let mains: Vec<&str> = mains.iter().map(|c| c.channel.name.as_str()).collect();
    assert_eq!(mains, ["beta"], "main's version moves a bolt's channel");
}

// Requirement: A branch whose name a shell could run gets no channel

/// git takes each of these names for a branch, and an adapter's run may hand the
/// channel to a shell, so no act goes on by a channel of such a name.
#[test]
fn a_branch_whose_name_a_shell_could_run_gets_no_channel() {
    let (world, head) = world();
    let seams = world.fakes.seams();
    for name in [
        "bolt/x$(id);id|sh",
        "bolt/x`id`",
        "bolt/x&id",
        "bolt/x'id'",
        "bolt/x\"id\"",
        "bolt/\u{fc}",
    ] {
        let branch = Branch::new(name);
        world.fakes.landing.land(&branch, &head);
        let at_head = landed(&world, &branch, &head);
        let (lib, version) = (ComponentName::new("lib"), Version::new("0.3.0-bolt.x.1"));
        for words in [
            said(Governed::of(&seams, &branch)),
            said(Governed::of_an_apply(&seams, &branch)),
            said(following(&seams, &at_head, &lib, &version)),
        ] {
            for named in [name, "letters, digits, ., _, - and /", "Rename the branch"] {
                assert!(words.contains(named), "{named} is not in {words}");
            }
        }
    }

    let plain = Branch::new("bolt/Reads_its-store/1.2");
    let governed = Governed::of(&seams, &plain).unwrap();
    assert!(governed.governs(&of("alpha/Reads_its-store/1.2")));
}

/// The bolt was cut before `main` landed the pattern: nothing moves, and the
/// person is told what does.
#[test]
fn a_bolt_whose_policy_lacks_the_pattern_is_told_to_take_main_in() {
    let (world, _) = world();
    let bolt = Branch::new("bolt/z");
    world.repo.branch(bolt.as_str(), None);
    let head = world.repo.touch("feat: of an older bolt", &["crates/lib"]);
    world.fakes.landing.land(&bolt, &head);
    let told = || left_out(&world.fakes.seams(), &world.history(), &bolt);
    assert_eq!(told(), None);
    world.fakes.policy.lacks_patterns_at(&head);
    let words = told().unwrap();
    for said in ["alpha/z", "alpha/*", "Merge main into bolt/z."] {
        assert!(words.contains(said), "{said} is not in {words}");
    }
}

#[test]
fn a_bolts_status_and_policy_show_its_own_channel_and_preview() {
    let (mut world, _) = world();
    world.fakes.target(&TargetProfile::new("fake"));
    let (seams, history) = (world.fakes.seams(), world.history());
    let ask = InForceAsk { branch: bolt() };
    let channels = in_force(&seams, &history, &ask).unwrap().channels.unwrap();
    let names = channels.in_force.iter().map(|c| c.channel.channel.clone());
    assert_eq!(names.collect::<Vec<_>>(), [of("alpha/x")]);

    let ask = OverviewAsk {
        branch: bolt(),
        component: None,
        revision: None,
        at: AT,
    };
    let shown = serde_json::to_value(overview(&seams, &history, &ask)).unwrap();
    let installations = &shown["installations"]["value"]["installations"];
    assert_eq!(installations.as_array().map(Vec::len), Some(1), "{shown}");
    assert_eq!(installations[0]["installation"], "preview", "{shown}");
    assert_eq!(installations[0]["channel"], "alpha/x", "{shown}");
    let words = shown.to_string();
    let mains = ["\"beta\"", "\"live\""];
    assert!(!mains.iter().any(|name| words.contains(name)), "{shown}");
}

#[test]
fn a_bolts_verify_for_mains_channel_is_refused() {
    let (world, _) = world();
    world.repo.checkout("main");
    world.publish_one(&world.ask_for("lib")).unwrap();
    let ask = VerifyAsk {
        branch: bolt(),
        component: lib(),
        version: Version::new("0.2.0"),
        audience: Audience::Channel(of("beta")),
    };
    let answer = verify(&world.fakes.seams(), &world.history(), &ask);
    assert_eq!(said(answer), NOT_ITS_OWN);
}

/// Setting up makes the place of each installation, which `main`'s policy
/// names, so a bolt's is refused with no target asked.
#[test]
fn a_bolts_setup_is_refused() {
    let (mut world, _) = world();
    let target = world.fakes.target(&TargetProfile::new("fake"));
    let ask = SetupAsk { branch: bolt() };
    let answer = setup(&world.fakes.seams(), &world.history(), &ask);
    assert_eq!(
        said(answer),
        "main's policy names each installation. bolt/x may only put out its own preview."
    );
    let asked = target.calls();
    assert!(!asked.iter().any(|c| c.op == TargetOp::Credentials));
}
