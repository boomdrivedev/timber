//! timber's own policy, as the tree holds it and this profile reads it,
//! governing a landing that makes a version of each of its two
//! components: `timber`, its two Linux archives and its macOS one, and
//! `site`, its site's archive. Each version is followed to `beta` under
//! the policy's `[acceptance]`, which requires the pool's verdict of all
//! four tasks,
//! and is asked its own tasks' verdicts alone
//! (the-policy-names-the-artifacts-each-claim-is-asked-of,
//! each-check-of-a-move-works-out-the-acceptance). Every seam but the
//! policy is a fake.

use timber_conformance::world::{build_of, FakeWorld, WHEN};
use timber_core::{follow_publish, publish, After, FollowPublish, Promoted, Published};
use timber_seams::{Outcome, Seams, Verdict};

use super::*;

/// Each output of timber's policy with the task `[build.outputs]` names
/// for it, by component.
const OUTPUTS: [(&str, &str, &str); 4] = [
    (
        "timber",
        "timber-x86_64-linux.tar.gz",
        "cli:dist-x86_64-linux",
    ),
    (
        "timber",
        "timber-aarch64-linux.tar.gz",
        "cli:dist-aarch64-linux",
    ),
    (
        "timber",
        "timber-aarch64-darwin.tar.gz",
        "cli:dist-aarch64-darwin",
    ),
    ("site", "timber-site.tar.gz", "site:release"),
];

/// timber's own policy as this profile reads it from the tree's file,
/// answered at every revision the world asks it at.
struct TimbersOwn {
    repo: Repo,
    at: Revision,
}

impl TimbersOwn {
    fn new() -> TimbersOwn {
        let repo = Repo::new();
        let at = repo.at(TIMBERS_OWN);
        TimbersOwn { repo, at }
    }
}

impl Policy for TimbersOwn {
    fn policy_for(&self, _: &Revision, audience: &Audience) -> SeamResult<Required> {
        self.repo.policy().policy_for(&self.at, audience)
    }

    fn channels(&self, _: &Revision) -> SeamResult<PolicyChannels> {
        self.repo.policy().channels(&self.at)
    }

    fn installations(&self, _: &Revision) -> SeamResult<Vec<DeclaredInstallation>> {
        self.repo.policy().installations(&self.at)
    }

    fn cache_kept(&self, _: &Revision) -> SeamResult<Keeping> {
        self.repo.policy().cache_kept(&self.at)
    }

    fn declarations(&self, _: &Revision) -> SeamResult<Declarations> {
        self.repo.policy().declarations(&self.at)
    }

    fn domains(&self, _: &Revision) -> SeamResult<Vec<timber_seams::PinnedDomain>> {
        self.repo.policy().domains(&self.at)
    }

    fn signed_over(&self, _: &Revision) -> SeamResult<SignedOver> {
        self.repo.policy().signed_over(&self.at)
    }

    fn first_counted(&self, _: &Revision) -> SeamResult<Option<Revision>> {
        self.repo.policy().first_counted(&self.at)
    }

    fn workflow_action(&self, _: &Revision) -> SeamResult<Option<ActionCommit>> {
        self.repo.policy().workflow_action(&self.at)
    }
}

/// A landing on the world's `main` that grows timber and its site, with
/// the pool's passing verdict of each output's task signed by `forge`,
/// each output built and its cache entry pushed, published by `main`,
/// the identity of timber.yml's job, in a run on `main`, under timber's
/// own policy; each component's version, `timber`'s first.
fn published(world: &FakeWorld, seams: &Seams) -> Vec<(String, String)> {
    let head = world.repo().commit(
        &[
            ("crates/timber/src/lib.rs", "timber grows"),
            ("site/index.html", "<p>the site grows</p>"),
        ],
        "feat: timber and its site grow",
    );
    world.repo().push();
    let verdicts: Vec<Verdict> = OUTPUTS
        .iter()
        .map(|(_, output, task)| {
            world.verdict(
                &head,
                task,
                &build_of(output, &head),
                Outcome::Pass,
                "forge",
            )
        })
        .collect();
    world.land(&head, &verdicts);
    world.pushed(&verdicts);
    world.outputs(
        &head,
        &OUTPUTS.map(|(_, output, _)| (output, Outcome::Pass)),
    );
    let ask = timber_core::Ask {
        signer: SignerId::new("main"),
        ..world.ask(&head)
    };
    publish(seams, &world.history(), &ask)
        .expect("the publish")
        .components
        .into_iter()
        .map(|(component, published)| match published {
            Ok(Published::Version { version, .. }) => {
                (component.as_str().to_string(), version.as_str().to_string())
            }
            other => panic!("{component} was not published: {other:?}"),
        })
        .collect()
}

/// Under timber's own policy, a version of each component moves to its
/// `beta`: the archives' version is asked no verdict of `site:release`,
/// and the site's none of any archive's task. Run 50246070085 refused
/// timber 0.22.0 at a212b63 wanting the verdict of `site:release`, the
/// policy declaring the site a component of its own since 30925059d.
#[test]
fn each_component_of_timbers_own_policy_moves_to_beta_on_its_own_verdicts() {
    let world = FakeWorld::new();
    let main = SignerId::new("main");
    world.fakes.signer.hold(&main);
    world.in_run("main");
    let mut seams = world.seams();
    seams.policy = Box::new(TimbersOwn::new());

    let versions = published(&world, &seams);
    let components: Vec<&str> = versions.iter().map(|(c, _)| c.as_str()).collect();
    assert_eq!(components, ["timber", "site"]);
    for (component, version) in &versions {
        let ask = FollowPublish {
            branch: world.main.clone(),
            component: Some(ComponentName::new(component)),
            version: timber_seams::Version::new(version),
            signer: main.clone(),
            at: WHEN,
        };
        let followed = follow_publish(&seams, &world.history(), &ask)
            .unwrap_or_else(|e| panic!("{component} {version} was not followed: {e:?}"));
        let beta = ChannelId::new(
            Some(ComponentName::new(component)),
            ChannelName::new("beta"),
        );
        let after = followed
            .channels
            .iter()
            .find(|(channel, _)| *channel == beta)
            .map(|(_, after)| after);
        assert!(
            matches!(after, Some(Ok(After::Promoted(Promoted::Moved { .. })))),
            "{component} {version}: {after:?}"
        );
    }
}
