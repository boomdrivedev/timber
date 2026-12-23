//! What this profile reads with git: the line of the revisions that change
//! the policy file, and timber's own policy as the tree holds it. git's
//! answers are held in memory, so no test starts git; the profile's
//! reading with git, and the policy seam's contract over the file, are the
//! contract test's, `tests/end_to_end/policy_file.rs`, and the reading of
//! the file's text is timber-verify's.

use std::collections::BTreeMap;

use timber_seams::{
    AgentRules, AppliedBy, BuildTask, ChannelId, ChannelName, ComponentName, DeclaredChannel,
    Ecosystem, InstallationName, OutputName, PromotionPolicy, SetupName, TargetProfile,
    TargetTable, Team,
};

use super::*;

/// The policy file `text` at `revision`, with the shipped fragment beneath
/// it and `acme`'s root at [`ACME`].
fn read(text: &str, revision: &Revision) -> SeamResult<AtRevision> {
    AtRevision::new(
        revision.clone(),
        Givens::shipped()?,
        Some(text.as_bytes().to_vec()),
        &|path| Ok((path == ACME).then(trusted_root)),
    )
}

/// `ci`, the signer of main's CI job, which may claim a promotion.
fn ci_table() -> String {
    "[signers.ci]\nssh = \"ssh-ed25519 CCCC\"\nkinds = [\"promotion\"]\n\n".into()
}

/// The channel `name` of `component`, or of none.
fn id(component: Option<&str>, name: &str) -> ChannelId {
    ChannelId::new(component.map(ComponentName::new), ChannelName::new(name))
}

/// `channel` of `policy`, bound to no channel, coming after no
/// installation and taking no prerelease.
fn declared(channel: ChannelId, policy: PromotionPolicy) -> DeclaredChannel {
    DeclaredChannel {
        channel,
        policy,
        bound_to: None,
        after: vec![],
        soak_time: None,
        prereleases: false,
        followers_see: vec![],
    }
}

fn auto(channel: ChannelId) -> DeclaredChannel {
    declared(channel, PromotionPolicy::Auto)
}

fn manual(channel: ChannelId) -> DeclaredChannel {
    declared(channel, PromotionPolicy::Manual)
}

/// `declared`, bound to `to` of its own component.
fn bound(declared: DeclaredChannel, to: &str) -> DeclaredChannel {
    DeclaredChannel {
        bound_to: Some(ChannelName::new(to)),
        ..declared
    }
}

/// `beta` and `stable` of `component`, as the shipped fragment gives
/// every component them.
fn givens(component: Option<&str>) -> Vec<DeclaredChannel> {
    vec![
        auto(id(component, "beta")),
        bound(manual(id(component, "stable")), "beta"),
    ]
}

/// `channels` sorted as the answer orders them, by name then component.
fn sorted(mut channels: Vec<DeclaredChannel>) -> Vec<DeclaredChannel> {
    channels.sort_by(|a, b| a.channel.cmp(&b.channel));
    channels
}

/// The installation `name` of `component`, following `channel`, waiting
/// on `approvers` where `waits`, with `target`, writing no rules for
/// agents' acts, so they wait as `manual` does on its `approvers`.
fn installation(
    component: Option<&str>,
    name: &str,
    channel: &str,
    waits: bool,
    approvers: &[&str],
    target: Option<(&str, serde_json::Value)>,
) -> DeclaredInstallation {
    DeclaredInstallation {
        name: InstallationName::new(name),
        channel: id(component, channel),
        waits,
        approvers: approvers.iter().map(|a| Team::new(*a)).collect(),
        target: target.map(|(profile, settings)| TargetTable {
            profile: TargetProfile::new(profile),
            settings,
            definition: None,
        }),
        applied_by: None,
        setup: vec![],
        address: None,
        agents: AgentRules {
            policy: PromotionPolicy::Manual,
            approvers: approvers.iter().map(|a| Team::new(*a)).collect(),
            access: None,
        },
    }
}

/// The path of `acme`'s root in the tests' repository.
const ACME: &str = ".config/timber/roots/acme.json";

/// A trusted root naming a certificate authority and a log: Sigstore's
/// public-good root, as the pinned crates carry it.
fn trusted_root() -> Vec<u8> {
    sigstore_trust_root::SIGSTORE_PRODUCTION_TRUSTED_ROOT
        .as_bytes()
        .to_vec()
}

/// `[roots.acme]` naming [`ACME`], and `[signers.chuck]` listing the
/// member `mbr_7Q2` under it, who may claim a promotion.
fn chuck_under_acme() -> String {
    format!(
        "[roots.acme]\ntrusted_root = \"{ACME}\"\n\n\
         [signers.chuck]\npasskey = \"mbr_7Q2@acme\"\nkinds = [\"promotion\"]\n\n"
    )
}

// Requirement: The profile answers the first policy along the first-parent line

/// The first commit lists `ci`, a workflow's key, alone, and a later
/// one lists `chuck` as a member that may claim a promotion: the first
/// policy reached from the head is the later commit, and from the first
/// commit there is none.
#[test]
fn members_added_by_a_later_commit_count_from_that_commit() {
    let (first, members) = (Revision::new("a1"), Revision::new("b2"));
    let at = |revision: &Revision| {
        let text = if *revision == first {
            ci_table()
        } else {
            format!("{}{}", ci_table(), chuck_under_acme())
        };
        read(&text, revision)
    };
    let line = [first.clone(), members.clone()];
    assert_eq!(first_of(&line, &at), Some(members));
    assert_eq!(first_of(&line[..1], &at), None);
}

/// A commit on the line whose file cannot be parsed lets no member claim
/// a promotion, and the first policy is the later commit that lists one.
#[test]
fn a_malformed_file_before_the_first_member_is_passed_over() {
    let (malformed, members) = (Revision::new("a1"), Revision::new("b2"));
    let at = |revision: &Revision| {
        if *revision == malformed {
            return read("[signers.chuck\npasskey = ", revision);
        }
        read(&chuck_under_acme(), revision)
    };
    let line = [malformed.clone(), members.clone()];
    assert_eq!(first_of(&line, &at), Some(members));
}

/// A commit on a side branch lists the first member, and its merge brings
/// it onto the first-parent line: the profile lists the line with git's
/// `--first-parent`, oldest first, and answers the merge commit, never
/// reading the side branch's commit.
#[test]
fn a_member_added_on_a_merged_branch_counts_from_the_merge_commit() {
    use crate::profiles::run::stand_in::StandIn;

    let first = "a".repeat(40);
    let side = "b".repeat(40);
    let merge = "e".repeat(40);
    let with_chuck = format!("{}{}", ci_table(), chuck_under_acme());
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    files.insert(format!("{first}:{POLICY_FILE}"), ci_table().into_bytes());
    for commit in [&side, &merge] {
        files.insert(
            format!("{commit}:{POLICY_FILE}"),
            with_chuck.clone().into_bytes(),
        );
        files.insert(format!("{commit}:{ACME}"), trusted_root());
    }
    let line = format!("{first}\n{merge}\n");
    let git = StandIn::new("git", move |call| {
        let args = call.args_text();
        Ok(match args[2].as_str() {
            "rev-parse" => Ran::exited(0, args[5].replace("^{commit}", "\n"), ""),
            "rev-list" => Ran::exited(0, line.clone(), ""),
            "ls-tree" => {
                let id = format!("{}:{}", args[4], args[6]);
                match files.contains_key(&id) {
                    true => Ran::exited(0, format!("100644 blob {id}\t{}\0", args[6]), ""),
                    false => Ran::exited(0, "", ""),
                }
            }
            "cat-file" => Ran::exited(0, files[&args[4]].clone(), ""),
            other => panic!("git {other} asked"),
        })
    });
    let profile = PolicyFile::new("/nowhere");
    assert_eq!(
        Policy::first_counted(&profile, &Revision::new(&merge)).unwrap(),
        Some(Revision::new(&merge))
    );
    let calls: Vec<Vec<String>> = git.calls().iter().map(|c| c.args_text()).collect();
    assert!(
        calls.iter().any(|args| args[2..]
            == [
                "rev-list",
                "--first-parent",
                "--reverse",
                &merge,
                "--",
                POLICY_FILE
            ]),
        "{calls:?}"
    );
    assert!(
        !calls.iter().any(|args| args.contains(&side)),
        "the side branch's commit was read: {calls:?}"
    );
}

// Requirement (releases): timber and its site are the components of
// timber's policy

/// timber's own policy, `.config/timber.toml`, as the tree holds it: the
/// file that the publish in timber.yml's job reads at each landing.
const TIMBERS_OWN: &str = include_str!("../../../../../../.config/timber.toml");

/// The revision timber's own policy is read at.
const OWN_AT: &str = "c0ffee0000000000000000000000000000000000";

mod timbers_own;

/// timber's own policy reads whole: every question the seam is asked of
/// it answers, and it declares the component `timber` with its three
/// archives, each packed as `file` and made by its dist task, the
/// component `site` with its archive made by `site:release`, the bump
/// keys it names read, the installation `github` of `timber` on `beta`,
/// applied by GitHub Actions through the target `github_release`, the
/// installation `live` of `site`, applied by GitHub Actions under proto
/// through `cloudflare_workers`, `beta` and `stable` as given for each
/// component, and no `[workflow]`, so timber.yml names timber's action
/// at its release (the change timbers-github-release-follows-beta,
/// a-site-is-a-component-that-timber-publishes-and-applies,
/// a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build). The publish
/// runs a released timber, and this holds the tree's timber to the same
/// file, so a key that timber refuses fails before it lands.
#[test]
fn timbers_own_policy_reads() {
    let at = Revision::new(OWN_AT);
    let policy = read(TIMBERS_OWN, &at).unwrap();
    for audience in [Audience::Acceptance, Audience::Layout] {
        if let Err(e) = policy.policy_for(&audience) {
            panic!("{audience:?}: {e:?}");
        }
    }
    let channels = policy.channels().unwrap().in_force;
    let mut given = givens(Some("site"));
    given.extend(givens(Some("timber")));
    assert_eq!(channels, sorted(given));
    for channel in &channels {
        if let Err(e) = policy.policy_for(&Audience::Channel(channel.channel.clone())) {
            panic!("{}: {e:?}", channel.channel);
        }
    }
    policy.cache_kept().unwrap();

    let declared = policy.declarations().unwrap();
    let names: Vec<&str> = declared
        .components
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(names, ["timber", "site"], "timber's components");
    let timber = &declared.components[0];
    let site = &declared.components[1];
    let archives = [
        "timber-x86_64-linux.tar.gz",
        "timber-aarch64-linux.tar.gz",
        "timber-aarch64-darwin.tar.gz",
    ];
    assert_eq!(
        timber.outputs,
        archives.map(OutputName::new).to_vec(),
        "timber's outputs"
    );
    assert_eq!(timber.prefix, "v");
    assert_eq!(
        site.outputs,
        [OutputName::new("timber-site.tar.gz")],
        "the site's outputs"
    );
    assert_eq!(site.prefix, "site-v");
    for (component, archive, task) in [
        (timber, archives[0], "cli:dist-x86_64-linux"),
        (timber, archives[1], "cli:dist-aarch64-linux"),
        (timber, archives[2], "cli:dist-aarch64-darwin"),
        (site, "timber-site.tar.gz", "site:release"),
    ] {
        let output = OutputName::new(archive);
        assert_eq!(
            declared.task_of(&output).task,
            Some(BuildTask::new(task)),
            "{archive}'s task"
        );
        assert_eq!(
            declared
                .projection_of(&component.name, &output)
                .map(Ecosystem::as_str),
            Some("file"),
            "{archive}'s ecosystem"
        );
    }

    let mut live = installation(
        Some("site"),
        "live",
        "beta",
        false,
        &[],
        Some((
            "cloudflare_workers",
            serde_json::json!({
                "folder": "site",
                "archive": "timber-site.tar.gz",
                "credentials": { "CLOUDFLARE_API_TOKEN": "CLOUDFLARE_SITES" },
            }),
        )),
    );
    live.applied_by = Some(AppliedBy::Ci("github-actions".into()));
    live.setup = vec![SetupName::new("proto")];
    let mut github = installation(
        Some("timber"),
        "github",
        "beta",
        false,
        &[],
        Some((
            "github_release",
            serde_json::json!({ "credential": "TIMBER_RELEASES", "assets": archives }),
        )),
    );
    github.applied_by = Some(AppliedBy::Ci("github-actions".into()));
    let installations = policy.installations().unwrap();
    let github_at = installations
        .iter()
        .find(|i| i.name.as_str() == "github")
        .expect("timber's policy declares github");
    let live_at = installations
        .iter()
        .find(|i| i.name.as_str() == "live")
        .expect("timber's policy declares live");
    assert_eq!(installations.len(), 2, "{installations:?}");
    assert_eq!(
        (
            &live_at.name,
            &live_at.channel,
            &live_at.target,
            &live_at.applied_by,
            &live_at.setup
        ),
        (
            &live.name,
            &live.channel,
            &live.target,
            &live.applied_by,
            &live.setup
        )
    );
    assert_eq!(
        (&github_at.name, &github_at.target, &github_at.applied_by),
        (&github.name, &github.target, &github.applied_by)
    );
    assert_eq!(
        policy.workflow_action(),
        Ok(None),
        "timber's [workflow] action"
    );
}
