//! In-memory fakes of the eight seams, one per trait of `timber_seams`,
//! each implementing that trait and no other
//! (each-seam-is-reached-through-one-interface), so the core and the
//! conformance suite run with no registry, build, landing, key or target
//! on the host (every-profile-passes-the-one-conformance-suite).
//!
//! | seam | fake | holds |
//! |---|---|---|
//! | the store | [`FakeStore`] | bytes and manifests by digest, attestations, names |
//! | the build | [`FakeBuild`] | what each revision left of each output, what each checkout's run left |
//! | the landing | [`FakeLanding`] | revisions landed per branch, verdicts per revision |
//! | the signer | [`FakeSigner`] | the identity at hand, the identities expired |
//! | the policy | [`FakePolicy`] | what each audience requires, per revision, the channels that follow each publish, the environments each bound channel comes after, and the environments each revision declares |
//! | a projection | [`FakeProjection`] | its ecosystem, the name each output takes, whether it packs cache entries, the build identities it holds no archive for, each checkout's pins, each render of artifacts |
//! | a target | [`FakeTarget`] | per environment, what it runs or why it cannot be read; whether it holds a marker, and the settings keys it reads |
//! | the keeper | [`FakeKeeper`] | per channel and its component, a chain of promotion claims |
//!
//! Beside them, [`FakeRoots`] answers the binding's roots: the root a
//! test binds, none by default, and a store and a keeper per root left.
//!
//! Each fake is a [`Fake`] over its state and the one [`Script`] every
//! fake shares: every clone is a view of the same state, so a test keeps
//! one handle and binds another; a test sets what the fake holds with its
//! scripting methods, makes any operation refused or unreadable with
//! [`Fake::fault`], and reads every operation asked, in order, with
//! [`Fake::calls`]. [`Fakes`] keeps a handle on each and binds clones of
//! them as one [`Seams`] (the-host-binds-its-seams-in-one-file).
//!
//! The fakes are no profile of Part C: they bind no host, and count as
//! no seam's second profile
//! (a-seam-with-one-profile-says-why-one-is-enough).

use std::collections::BTreeMap;

use timber_seams::{Ecosystem, Seams, TargetProfile};

pub mod build;
pub mod keeper;
pub mod landing;
pub mod policy;
pub mod projection;
pub mod roots;
pub mod script;
pub mod shared;
pub mod signer;
pub mod store;
pub mod target;

pub use build::*;
pub use keeper::*;
pub use landing::*;
pub use policy::*;
pub use projection::*;
pub use roots::*;
pub use script::*;
pub use shared::*;
pub use signer::*;
pub use store::*;
pub use target::*;

/// A fake of every seam with a handle kept on each, ready to bind
/// (the-host-binds-its-seams-in-one-file).
pub struct Fakes {
    pub store: FakeStore,
    pub build: FakeBuild,
    pub landing: FakeLanding,
    pub signer: FakeSigner,
    pub policy: FakePolicy,
    pub keeper: FakeKeeper,
    pub projections: BTreeMap<Ecosystem, FakeProjection>,
    pub targets: BTreeMap<TargetProfile, FakeTarget>,
    pub roots: FakeRoots,
}

impl Default for Fakes {
    fn default() -> Self {
        Self::new()
    }
}

impl Fakes {
    /// One fake of each seam holding nothing, with no projection, no
    /// target and no root bound.
    pub fn new() -> Self {
        Fakes {
            store: FakeStore::new(),
            build: FakeBuild::new(),
            landing: FakeLanding::new(),
            signer: FakeSigner::new(),
            policy: FakePolicy::new(),
            keeper: FakeKeeper::new(),
            projections: BTreeMap::new(),
            targets: BTreeMap::new(),
            roots: FakeRoots::new(),
        }
    }

    /// The projection bound for `ecosystem`, bound now if none is.
    pub fn projection(&mut self, ecosystem: &Ecosystem) -> FakeProjection {
        self.projections
            .entry(ecosystem.clone())
            .or_insert_with(|| FakeProjection::new(ecosystem.clone()))
            .clone()
    }

    /// The target bound for `profile`, bound now if none is.
    pub fn target(&mut self, profile: &TargetProfile) -> FakeTarget {
        self.targets.entry(profile.clone()).or_default().clone()
    }

    /// Clones of every fake as the one binding the core is handed: what
    /// the core asks through it, the handles kept here see.
    pub fn seams(&self) -> Seams {
        Seams {
            store: Box::new(self.store.clone()),
            build: Box::new(self.build.clone()),
            landing: Box::new(self.landing.clone()),
            policy: Box::new(self.policy.clone()),
            keeper: Box::new(self.keeper.clone()),
            signers: vec![Box::new(self.signer.clone())],
            projections: self
                .projections
                .iter()
                .map(|(e, p)| (e.clone(), Box::new(p.clone()) as _))
                .collect(),
            targets: self
                .targets
                .iter()
                .map(|(p, t)| (p.clone(), Box::new(t.clone()) as _))
                .collect(),
            roots: Box::new(self.roots.clone()),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;
    use timber_seams::{
        Artifact, Audience, Branch, BuildId, ChannelId, ChannelName, Claim, ClaimKind, Contents,
        Environment, EnvironmentName, IsLanded, Layout, Manifest, Name, NamedSigner, Output,
        OutputName, Read, Request, Required, Revision, Seam, SeamError, SignerId, Source, Verdicts,
        Verified, Version,
    };

    use super::*;

    #[test]
    fn the_core_bound_to_fakes_alone_reaches_each_through_the_binding() {
        let mut fakes = Fakes::new();
        let (eco_a, eco_b) = (Ecosystem::new("eco-a"), Ecosystem::new("eco-b"));
        let production = Environment {
            name: EnvironmentName::new("production"),
            channel: ChannelId::new(None, ChannelName::new("stable")),
            waits: false,
            settings: serde_json::json!({}),
        };
        let projection_a = fakes.projection(&eco_a);
        let projection_b = fakes.projection(&eco_b);
        let pushed = TargetProfile::new("pushed");
        let target = fakes.target(&pushed);

        let rev = Revision::new("4f2a9c1");
        let gate = SignerId::new("gate");
        fakes.landing.land(&Branch::new("main"), &rev);
        fakes.signer.hold(&gate);
        fakes.policy.require(
            Audience::Acceptance,
            Required::Acceptance { claims: vec![] },
        );

        let seams = fakes.seams();
        assert!(seams.projection(&Ecosystem::new("eco-c")).is_none());
        assert!(seams.target(&TargetProfile::new("pulled")).is_none());
        assert_eq!(seams.signers.len(), 1);

        let digest = seams.store.put_bytes(b"site").unwrap().digest;
        let packed = seams
            .projection(&eco_a)
            .expect("eco-a is bound")
            .pack(
                &Output {
                    name: OutputName::new("site"),
                    files: vec![],
                },
                &BuildId::new("b7e1"),
                Some(
                    &Alone::new(
                        &Output {
                            name: OutputName::new("site"),
                            files: vec![],
                        },
                        "1.0.0",
                    )
                    .at(),
                ),
            )
            .unwrap();
        let meta = packed.meta.expect("a versioned pack names metadata");
        assert_eq!(meta.ecosystem(), &eco_a);
        let artifact = Artifact {
            digest: digest.clone(),
            meta: meta.clone(),
        };
        let index = seams
            .store
            .put_artifact(&Manifest::Artifact {
                meta,
                layers: vec![digest.clone()],
            })
            .unwrap()
            .digest;
        let claim = Claim {
            subject: index.clone(),
            kind: ClaimKind::Acceptance,
            revision: rev.clone(),
            build: None,
            body: Value::Null,
        };
        let signer = &seams.signers[0];
        let envelope = signer.sign(&claim, &gate).unwrap();
        let named = NamedSigner {
            id: gate.clone(),
            verified_by: "gate's key".into(),
            kinds: vec![ClaimKind::Acceptance],
            checks: vec![],
        };
        assert_eq!(signer.verify(&envelope, &[named]).unwrap().signer, gate);
        seams.store.attach(&index, &envelope).unwrap();
        assert_eq!(
            seams.store.claims_of(&index).unwrap(),
            vec![envelope.clone()]
        );
        let name = Name::new("site-v1.0.0");
        seams.store.name(&name, &index, None).unwrap();
        assert_eq!(seams.store.resolve(&name), Ok(index.clone()));
        assert!(seams.store.read(&digest).is_ok());

        let site = timber_seams::OutputTask {
            output: OutputName::new("site"),
            task: None,
        };
        assert!(seams
            .build
            .ensure(&rev, std::slice::from_ref(&site))
            .is_err());
        assert!(seams.build.report(&rev, &site).is_err());
        assert_eq!(
            seams.landing.landed(&Branch::new("main"), &rev),
            Ok(IsLanded {
                landed: true,
                read: Read::Source
            })
        );
        assert_eq!(
            seams.landing.verdicts_of(&rev),
            Ok(Verdicts {
                verdicts: vec![],
                read: Read::Source
            })
        );
        assert!(seams.policy.policy_for(&rev, &Audience::Acceptance).is_ok());

        let projection = seams.projection(&eco_b).expect("eco-b is bound");
        assert!(projection
            .pack(
                &Output {
                    name: OutputName::new("cli"),
                    files: vec![],
                },
                &BuildId::new("b7e1"),
                Some(
                    &Alone::new(
                        &Output {
                            name: OutputName::new("cli"),
                            files: vec![],
                        },
                        "1.0.0",
                    )
                    .at()
                ),
            )
            .is_ok());
        let request = Request {
            method: "GET".into(),
            path: format!("{}/{}", artifact.meta.name(), artifact.meta.version()),
            base: "http://127.0.0.1:7420/o/r/eco-b".into(),
        };
        let rendered = projection
            .render(Contents::Artifacts(&[artifact]), "layouts/eco-b")
            .unwrap();
        assert_eq!(
            projection
                .serve(&rendered.layout, &request, &|_| panic!("asked the core"))
                .unwrap()
                .status,
            200
        );
        let projection = seams.projection(&eco_a).unwrap();
        assert!(projection
            .render(Contents::Artifacts(&[]), "layouts/eco-a")
            .is_ok());
        assert!(projection
            .serve(
                &Layout {
                    at: "layouts/eco-a".into()
                },
                &request,
                &|_| Ok(())
            )
            .is_ok_and(|served| served.status == 200));

        let bound = seams.target(&pushed).expect("pushed is bound");
        let empty = || {
            Err(SeamError::absent(
                &Source::new(Seam::Keeper, "fake"),
                "the head of channel stable",
            ))
        };
        assert!(bound.desired(&production, &empty).is_err());
        assert!(bound.current(&production).is_err());
        bound
            .apply(
                &production,
                &Verified::new(index.clone(), Version::new("1.0.0"), "v1.0.0"),
            )
            .unwrap();
        assert_eq!(bound.report(&production).unwrap().digest, index);

        let stable = ChannelId::new(None, ChannelName::new("stable"));
        assert_eq!(
            seams.keeper.append(&stable, &envelope, None),
            Ok(envelope.digest())
        );
        assert_eq!(
            seams.keeper.chain(&stable).map(|c| c.claims),
            Ok(vec![envelope])
        );

        let ops = |calls: Vec<Call<StoreOp>>| calls.into_iter().map(|c| c.op).collect::<Vec<_>>();
        assert_eq!(
            ops(fakes.store.calls()),
            [
                StoreOp::PutBytes,
                StoreOp::PutArtifact,
                StoreOp::Attach,
                StoreOp::ClaimsOf,
                StoreOp::Name,
                StoreOp::Resolve,
                StoreOp::Read
            ]
        );
        let ops = |calls: Vec<Call<BuildOp>>| calls.into_iter().map(|c| c.op).collect::<Vec<_>>();
        assert_eq!(ops(fakes.build.calls()), [BuildOp::Ensure, BuildOp::Report]);
        let ops = |calls: Vec<Call<LandingOp>>| calls.into_iter().map(|c| c.op).collect::<Vec<_>>();
        assert_eq!(
            ops(fakes.landing.calls()),
            [LandingOp::Landed, LandingOp::VerdictsOf]
        );
        let ops = |calls: Vec<Call<SignerOp>>| calls.into_iter().map(|c| c.op).collect::<Vec<_>>();
        assert_eq!(
            ops(fakes.signer.calls()),
            [SignerOp::Sign, SignerOp::Verify]
        );
        let ops = |calls: Vec<Call<PolicyOp>>| calls.into_iter().map(|c| c.op).collect::<Vec<_>>();
        assert_eq!(ops(fakes.policy.calls()), [PolicyOp::PolicyFor]);
        let ops =
            |calls: Vec<Call<ProjectionOp>>| calls.into_iter().map(|c| c.op).collect::<Vec<_>>();
        assert_eq!(
            ops(projection_a.calls()),
            [
                ProjectionOp::Pack,
                ProjectionOp::Render,
                ProjectionOp::Serve
            ]
        );
        assert_eq!(
            ops(projection_b.calls()),
            [
                ProjectionOp::Pack,
                ProjectionOp::Render,
                ProjectionOp::Serve
            ]
        );
        let ops = |calls: Vec<Call<TargetOp>>| calls.into_iter().map(|c| c.op).collect::<Vec<_>>();
        assert_eq!(
            ops(target.calls()),
            [
                TargetOp::Desired,
                TargetOp::Current,
                TargetOp::Apply,
                TargetOp::Report
            ]
        );
        let ops = |calls: Vec<Call<KeeperOp>>| calls.into_iter().map(|c| c.op).collect::<Vec<_>>();
        assert_eq!(
            ops(fakes.keeper.calls()),
            [KeeperOp::Append, KeeperOp::Chain]
        );
        assert!(fakes.store.contents().held.contains_key(&index));
        assert_eq!(fakes.store.contents().names.get(&name), Some(&index));
    }

    #[test]
    fn a_projection_or_target_bound_twice_is_the_one_bound() {
        let mut fakes = Fakes::new();
        let eco = Ecosystem::new("eco");
        let first = fakes.projection(&eco);
        fakes.projection(&eco).unsteady();
        assert_eq!(fakes.projections.len(), 1);
        assert!(
            !timber_seams::Projection::pack(
                &first,
                &Output {
                    name: OutputName::new("site"),
                    files: vec![],
                },
                &BuildId::new("b7e1"),
                Some(
                    &Alone::new(
                        &Output {
                            name: OutputName::new("site"),
                            files: vec![],
                        },
                        "1.0.0",
                    )
                    .at()
                ),
            )
            .unwrap()
            .same_again
        );
        let pushed = TargetProfile::new("pushed");
        fakes.target(&pushed);
        fakes.target(&pushed);
        assert_eq!(fakes.targets.len(), 1);
    }
}
