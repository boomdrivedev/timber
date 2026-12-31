//! timber's own policy, as the tree holds it and this profile reads it,
//! governing a landing that makes a version of each of its two
//! components: `timber`, its two Linux archives, its macOS one and its rule of
//! when as WebAssembly, and `site`, its site's archive. Each version is followed to `beta` under
//! the policy's `[acceptance]`, which requires the pool's verdict of all
//! five tasks, and is asked its own tasks' verdicts alone
//! (the-policy-names-the-artifacts-each-claim-is-asked-of,
//! each-check-of-a-move-works-out-the-acceptance). Every seam but the
//! policy is a fake.

use timber_conformance::world::{build_of, FakeWorld, WHEN};
use timber_core::{follow_publish, publish, After, FollowPublish, Promoted, Published};
use timber_seams::{Outcome, Seams, SignerId, ToolTold, Verdict};

use super::*;

/// Each output of timber's policy with the task `[build.outputs]` names
/// for it, by component.
const OUTPUTS: [(&str, &str, &str); 5] = [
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
    ("timber", "timber-starts-wasm.tar.gz", "starts:dist-wasm"),
    ("site", "timber-site.tar.gz", "site:release"),
];

/// timber's own policy as this profile reads it from the tree's file,
/// answered at every revision the world asks it at.
struct TimbersOwn(Parsed);

impl TimbersOwn {
    fn new() -> TimbersOwn {
        TimbersOwn(read(TIMBERS_OWN, &Revision::new(OWN_AT)).expect("timber's own policy reads"))
    }
}

impl Policy for TimbersOwn {
    fn policy_for(&self, _: &Revision, audience: &Audience) -> SeamResult<Required> {
        self.0.policy_for(audience)
    }

    fn channels(&self, _: &Revision) -> SeamResult<PolicyChannels> {
        self.0.channels()
    }

    fn installations(&self, _: &Revision) -> SeamResult<Vec<DeclaredInstallation>> {
        self.0.installations()
    }

    fn cache_kept(&self, _: &Revision) -> SeamResult<Keeping> {
        self.0.cache_kept()
    }

    fn declarations(&self, _: &Revision) -> SeamResult<Declarations> {
        self.0.declarations()
    }

    fn signers(&self, _: &Revision) -> SeamResult<Vec<NamedSigner>> {
        Ok(self.0.signers())
    }

    fn domains(&self, _: &Revision) -> SeamResult<Vec<timber_seams::PinnedDomain>> {
        Ok(self.0.domains())
    }

    fn signed_over(&self, _: &Revision) -> SeamResult<SignedOver> {
        Ok(self.0.signed_over())
    }

    fn first_counted(&self, revision: &Revision) -> SeamResult<Option<Revision>> {
        let line = [revision.clone()];
        Ok(first_of(&line, &|at| read(TIMBERS_OWN, at)))
    }

    fn workflow_action(&self, _: &Revision) -> SeamResult<Option<ActionCommit>> {
        self.0.workflow_action()
    }

    fn written(&self, _: &Revision) -> SeamResult<Option<String>> {
        Ok(self.0.written().map(str::to_string))
    }

    fn written_for(
        &self,
        _: &Revision,
        channel: &ChannelId,
        installation: &InstallationName,
    ) -> SeamResult<String> {
        self.0.written_for(channel, installation)
    }

    /// timber's own policy holds no key that timber does not know.
    fn older(&self) -> Box<dyn Policy + '_> {
        Box::new(self)
    }

    fn unknown_keys(&self, _: &Revision) -> SeamResult<Vec<UnknownKey>> {
        self.0.unknown_keys(&Revision::new(OWN_AT))
    }

    fn workflow(&self) -> SeamResult<WorkflowPolicy> {
        read_from(ReadFrom::Checkout, TIMBERS_OWN)?.workflow()
    }

    fn secrets(&self, _: &Revision) -> SeamResult<Option<Secrets>> {
        self.0.secrets()
    }

    fn release(&self, _: &Revision) -> SeamResult<timber_seams::ReleaseBinding> {
        Ok(self.0.release())
    }

    fn tools_told(&self, _: &Revision) -> SeamResult<Vec<ToolTold>> {
        self.0.tools_told()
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
