//! The seams of timber: exactly eight, one trait each
//! (each-seam-is-reached-through-one-interface).
//!
//! | seam | trait | claims |
//! |---|---|---|
//! | the store | [`Store`] | |
//! | the build | [`Build`] | a-host-pushes-only-the-cache-entries-of-its-own-tasks |
//! | the landing | [`Landing`] | |
//! | the signer | [`Signer`] | a-lapsed-signers-signature-is-made-and-expired |
//! | the policy | [`Policy`] | a-version-belongs-to-a-declared-component, a-channel-is-its-component-and-its-name |
//! | a projection | [`Projection`] | sync-renders-each-ecosystems-own-layout-under-the-policy, the-core-closes-a-layout-through-the-projection-and-the-store |
//! | a target | [`Target`] | |
//! | the ledger | [`Ledger`] | |
//!
//! The core is handed them as one [`Seams`]
//! (the-host-binds-its-seams-in-one-file). A profile implements one of
//! these traits and nothing of the core, and the core reaches every seam
//! through these traits alone, so the types that cross a seam are defined
//! here and nowhere else, each readable by a program.
//!
//! Every operation answers an [`Answer`]: what was asked, or [`Not`],
//! which is absent, refused or unreadable, naming the seam and profile
//! that answered and carrying the source's own words verbatim where it
//! gave any (absent-refused-and-unreadable-are-three-answers). No
//! operation answers an error of any other kind, an empty value for a
//! failed read, or unknown.

/// A name the statement gives a thing, held as its text.
macro_rules! text {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(
            Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl $name {
            pub fn new(text: impl Into<String>) -> Self {
                $name(text.into())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

pub mod answer;
pub mod artifact;
pub mod bind;
pub mod build;
pub mod claim;
pub mod declarations;
pub mod digest;
pub mod landing;
pub mod ledger;
pub mod policy;
pub mod projection;
pub mod root;
pub mod shared;
pub mod signer;
pub mod store;
pub mod target;

pub use answer::*;
pub use artifact::*;
pub use bind::*;
pub use build::*;
pub use claim::*;
pub use declarations::*;
pub use digest::*;
pub use landing::*;
pub use ledger::*;
pub use policy::*;
pub use projection::*;
pub use root::*;
pub use shared::*;
pub use signer::*;
pub use store::*;
pub use target::*;

/// A value written in its machine-readable form and read back is the same
/// value.
#[cfg(test)]
pub(crate) fn round_trip<T>(value: T)
where
    T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let json = serde_json::to_string(&value).unwrap();
    assert_eq!(serde_json::from_str::<T>(&json).unwrap(), value, "{json}");
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    /// A profile of every seam that holds nothing, so each trait is seen
    /// boxed as the binding holds it.
    struct Nowhere;

    fn nothing<T>(seam: Seam, what: &str) -> Answer<T> {
        Err(Not::absent(&Source::new(seam, "nowhere"), what))
    }

    impl Store for Nowhere {
        fn put_bytes(&self, _: &[u8]) -> Answer<Put> {
            nothing(Seam::Store, "put-bytes")
        }
        fn put_artifact(&self, _: &Manifest) -> Answer<Put> {
            nothing(Seam::Store, "put-artifact")
        }
        fn attach(&self, _: &Digest, _: &Envelope) -> Answer<Put> {
            nothing(Seam::Store, "attach")
        }
        fn claims_of(&self, _: &Digest) -> Answer<Vec<Envelope>> {
            nothing(Seam::Store, "claims-of")
        }
        fn name(&self, _: &Name, _: &Digest, _: Option<&Digest>) -> Answer<()> {
            nothing(Seam::Store, "name")
        }
        fn resolve(&self, _: &Name) -> Answer<Digest> {
            nothing(Seam::Store, "resolve")
        }
        fn read(&self, _: &Digest) -> Answer<Held> {
            nothing(Seam::Store, "read")
        }
        fn versions(&self, _: &Ecosystem, _: &EcosystemName) -> Answer<Vec<Version>> {
            nothing(Seam::Store, "versions")
        }
        fn cache_entries(&self) -> Answer<Vec<(BuildId, Answer<Pushed>)>> {
            nothing(Seam::Store, "cache entries")
        }
        fn remove_cache_entry(&self, _: &BuildId, _: &Digest) -> Answer<()> {
            nothing(Seam::Store, "cache entries")
        }
    }

    impl Build for Nowhere {
        fn ensure(&self, _: &Revision, _: &[OutputTask]) -> Answer<()> {
            nothing(Seam::Build, "ensure")
        }
        fn report(&self, _: &Revision, _: &OutputTask) -> Answer<Report> {
            nothing(Seam::Build, "report")
        }
        fn left(&self, _: &str) -> Answer<Vec<Left>> {
            nothing(Seam::Build, "left")
        }
    }

    impl Landing for Nowhere {
        fn landed(&self, _: &Branch, _: &Revision) -> Answer<IsLanded> {
            nothing(Seam::Landing, "landed")
        }
        fn verdicts_of(&self, _: &Revision) -> Answer<Verdicts> {
            nothing(Seam::Landing, "verdicts-of")
        }
    }

    impl Signer for Nowhere {
        fn sign(&self, _: &Claim, _: &SignerId) -> Answer<Envelope> {
            nothing(Seam::Signer, "sign")
        }
        fn verify(&self, _: &Envelope, _: &[NamedSigner]) -> Answer<Made> {
            nothing(Seam::Signer, "verify")
        }
        fn reads(&self, _: &NamedSigner) -> bool {
            false
        }
    }

    impl Policy for Nowhere {
        fn policy_for(&self, _: &Revision, _: &Audience) -> Answer<Required> {
            nothing(Seam::Policy, "policy-for")
        }
        fn channels(&self, _: &Revision) -> Answer<PolicyChannels> {
            nothing(Seam::Policy, "channels")
        }
        fn environments(&self, _: &Revision) -> Answer<Vec<DeclaredEnvironment>> {
            nothing(Seam::Policy, "environments")
        }
        fn cache_kept(&self, _: &Revision) -> Answer<Keeping> {
            nothing(Seam::Policy, "cache-kept")
        }
        fn declarations(&self, _: &Revision) -> Answer<Declarations> {
            nothing(Seam::Policy, "declarations")
        }
    }

    impl Projection for Nowhere {
        fn pack(&self, _: &Output, _: &BuildId, _: Option<&PackAt<'_>>) -> Answer<Packed> {
            nothing(Seam::Projection, "pack")
        }
        fn render(&self, _: Contents<'_>, _: &str) -> Answer<Rendered> {
            nothing(Seam::Projection, "render")
        }
        fn serve(&self, _: &Layout, _: &Request, _: Miss<'_>) -> Answer<Response> {
            nothing(Seam::Projection, "serve")
        }
        fn pinned(&self, _: &str) -> Answer<Vec<Pin>> {
            nothing(Seam::Projection, "pinned")
        }
        fn requires(&self, _: &Artifact) -> Answer<Vec<Requirement>> {
            nothing(Seam::Projection, "requires")
        }
        fn satisfying(&self, _: &Range, _: &[Version]) -> Answer<Vec<Version>> {
            nothing(Seam::Projection, "satisfying")
        }
    }

    impl Target for Nowhere {
        fn desired(&self, _: &Environment, _: Head<'_>) -> Answer<Digest> {
            nothing(Seam::Target, "desired")
        }
        fn current(&self, _: &Environment) -> Answer<Digest> {
            nothing(Seam::Target, "current")
        }
        fn apply(&self, _: &Environment, _: &Verified) -> Answer<()> {
            nothing(Seam::Target, "apply")
        }
        fn report(&self, _: &Environment) -> Answer<Running> {
            nothing(Seam::Target, "report")
        }
    }

    impl Ledger for Nowhere {
        fn append(&self, _: &ChannelId, _: &Envelope, _: Option<&Digest>) -> Answer<Digest> {
            nothing(Seam::Ledger, "append")
        }
        fn chain(&self, _: &ChannelId) -> Answer<Chain> {
            nothing(Seam::Ledger, "chain")
        }
    }

    fn asked<T>(answer: Answer<T>) -> (Seam, String) {
        match answer {
            Err(Not::Absent(a)) => (a.source.seam, a.what),
            _ => panic!("nowhere answered something"),
        }
    }

    #[test]
    fn each_seam_is_one_trait_boxed_as_the_binding_holds_it() {
        let d = Digest::of(b"x");
        let rev = Revision::new("4f2a9c1");
        let site_task = OutputTask {
            output: OutputName::new("site"),
            task: Some(BuildTask::new("web:build")),
        };
        let envelope = Envelope::signed(
            IN_TOTO,
            vec![],
            Signature {
                signer: SignerId::new("host"),
                keyid: String::new(),
                sig: vec![],
            },
        );
        let meta = ArtifactMeta::new(
            Ecosystem::new("eco"),
            EcosystemName::new("pkg"),
            Version::new("1.0.0"),
        )
        .unwrap();
        let stable = ChannelId::new(None, ChannelName::new("stable"));
        let environment = Environment {
            name: EnvironmentName::new("production"),
            channel: stable.clone(),
            waits: false,
            settings: Value::Null,
        };
        let claim = Claim {
            subject: d.clone(),
            kind: ClaimKind::Provenance,
            revision: rev.clone(),
            build: None,
            body: Value::Null,
        };
        let site = Output {
            name: OutputName::new("site"),
            files: vec![],
        };
        let component = Component {
            name: ComponentName::new("web"),
            outputs: vec![site.name.clone()],
            paths: vec!["**".into()],
            prefix: "web-v".into(),
        };

        let store: Box<dyn Store> = Box::new(Nowhere);
        let build: Box<dyn Build> = Box::new(Nowhere);
        let landing: Box<dyn Landing> = Box::new(Nowhere);
        let signer: Box<dyn Signer> = Box::new(Nowhere);
        let policy: Box<dyn Policy> = Box::new(Nowhere);
        let projection: Box<dyn Projection> = Box::new(Nowhere);
        let target: Box<dyn Target> = Box::new(Nowhere);
        let ledger: Box<dyn Ledger> = Box::new(Nowhere);

        let operations = [
            asked(store.put_bytes(b"x")),
            asked(store.put_artifact(&Manifest::Artifact {
                meta: meta.clone(),
                layers: vec![d.clone()],
            })),
            asked(store.attach(&d, &envelope)),
            asked(store.claims_of(&d)),
            asked(store.name(&Name::new("n"), &d, None)),
            asked(store.resolve(&Name::new("n"))),
            asked(store.read(&d)),
            asked(store.versions(&Ecosystem::new("eco"), &EcosystemName::new("pkg"))),
            asked(build.ensure(&rev, std::slice::from_ref(&site_task))),
            asked(build.report(&rev, &site_task)),
            asked(build.left("checkout")),
            asked(landing.landed(&Branch::new("main"), &rev)),
            asked(landing.verdicts_of(&rev)),
            asked(signer.sign(&claim, &SignerId::new("host"))),
            asked(signer.verify(&envelope, &[])),
            asked(policy.policy_for(&rev, &Audience::Acceptance)),
            asked(policy.channels(&rev)),
            asked(policy.environments(&rev)),
            asked(policy.cache_kept(&rev)),
            asked(policy.declarations(&rev)),
            asked(projection.pack(
                &site,
                &BuildId::new("b7e1"),
                Some(&PackAt {
                    version: &Version::new("1.0.0"),
                    component: &component,
                    outputs: std::slice::from_ref(&site),
                    holds: &|_| true,
                }),
            )),
            asked(projection.render(
                Contents::Artifacts(&[Artifact {
                    digest: d.clone(),
                    meta: meta.clone(),
                }]),
                "at",
            )),
            asked(projection.serve(
                &Layout { at: "at".into() },
                &Request {
                    method: "GET".into(),
                    path: String::new(),
                    base: "http://127.0.0.1:7420/o/r/eco".into(),
                },
                &|_| nothing(Seam::Projection, "miss"),
            )),
            asked(projection.pinned("checkout")),
            asked(projection.requires(&Artifact {
                digest: d.clone(),
                meta,
            })),
            asked(projection.satisfying(&Range::new("^1"), &[Version::new("1.0.0")])),
            asked(target.desired(&environment, &|| Ok(d.clone()))),
            asked(target.current(&environment)),
            asked(target.apply(
                &environment,
                &Verified::new(d.clone(), Version::new("1.0.0"), "v1.0.0"),
            )),
            asked(target.report(&environment)),
            asked(ledger.append(&stable, &envelope, None)),
            asked(ledger.chain(&stable)),
        ];
        let named = |seam| {
            operations
                .iter()
                .filter(|(s, _)| *s == seam)
                .map(|(_, op)| op.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            named(Seam::Store),
            [
                "put-bytes",
                "put-artifact",
                "attach",
                "claims-of",
                "name",
                "resolve",
                "read",
                "versions"
            ]
        );
        assert_eq!(named(Seam::Build), ["ensure", "report", "left"]);
        assert_eq!(named(Seam::Landing), ["landed", "verdicts-of"]);
        assert_eq!(named(Seam::Signer), ["sign", "verify"]);
        // reads answers whether, not an answer: nowhere reads no listing.
        assert!(!signer.reads(&NamedSigner {
            id: SignerId::new("host"),
            verified_by: "hello".into(),
            kinds: vec![],
            checks: vec![],
        }));
        assert_eq!(
            named(Seam::Policy),
            [
                "policy-for",
                "channels",
                "environments",
                "cache-kept",
                "declarations"
            ]
        );
        assert_eq!(
            named(Seam::Projection),
            [
                "pack",
                "render",
                "serve",
                "pinned",
                "requires",
                "satisfying"
            ]
        );
        assert_eq!(
            named(Seam::Target),
            ["desired", "current", "apply", "report"]
        );
        assert_eq!(named(Seam::Ledger), ["append", "chain"]);
    }

    /// A target answering every operation absent in its profile's name,
    /// so a binding is seen to hand back the one asked for.
    struct Profiled(&'static str);

    impl Profiled {
        fn nothing<T>(&self, what: &str) -> Answer<T> {
            Err(Not::absent(&Source::new(Seam::Target, self.0), what))
        }
    }

    impl Target for Profiled {
        fn desired(&self, _: &Environment, _: Head<'_>) -> Answer<Digest> {
            self.nothing("desired")
        }
        fn current(&self, _: &Environment) -> Answer<Digest> {
            self.nothing("current")
        }
        fn apply(&self, _: &Environment, _: &Verified) -> Answer<()> {
            self.nothing("apply")
        }
        fn report(&self, _: &Environment) -> Answer<Running> {
            self.nothing("report")
        }
    }

    #[test]
    fn a_binding_with_two_targets_finds_each_by_its_profile() {
        let profiles = [TargetProfile::new("pushed"), TargetProfile::new("pulled")];
        let seams = Seams {
            store: Box::new(Nowhere),
            build: Box::new(Nowhere),
            landing: Box::new(Nowhere),
            policy: Box::new(Nowhere),
            ledger: Box::new(Nowhere),
            signers: vec![],
            projections: std::collections::BTreeMap::new(),
            targets: [
                (
                    profiles[0].clone(),
                    Box::new(Profiled("pushed")) as Box<dyn Target>,
                ),
                (profiles[1].clone(), Box::new(Profiled("pulled")) as _),
            ]
            .into_iter()
            .collect(),
            roots: Box::new(NoRoots),
        };
        let environment = |component: &str| Environment {
            name: EnvironmentName::new("cache"),
            channel: ChannelId::new(
                Some(ComponentName::new(component)),
                ChannelName::new("beta"),
            ),
            waits: false,
            settings: serde_json::json!({ "of": component }),
        };
        for profile in &profiles {
            let target = seams
                .target(profile)
                .unwrap_or_else(|| panic!("no target is bound for {profile}"));
            for component in ["web", "api"] {
                match target.current(&environment(component)) {
                    Err(Not::Absent(a)) => assert_eq!(a.source.profile, profile.as_str()),
                    other => panic!("the target bound for {profile} answered {other:?}"),
                }
            }
        }
        assert!(seams.target(&TargetProfile::new("unbound")).is_none());
        assert_eq!(seams.targets.len(), 2);
    }
}
