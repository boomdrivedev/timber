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
//! Every operation answers a [`SeamResult`]: what was asked, or [`SeamError`],
//! which is absent, refused or unreadable, naming the seam and profile
//! that answered and carrying the source's own words verbatim where it
//! gave any (absent-refused-and-unreadable-are-three-answers). No
//! operation answers an error of any other kind, an empty value for a
//! failed read, or unknown.

/// A type for one kind of name, such as a revision's, a branch's or a
/// signer's, held as its text.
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

pub mod artifact;
pub mod bind;
pub mod build;
pub mod claim;
pub mod declarations;
pub mod digest;
pub mod error;
pub mod landing;
pub mod ledger;
pub mod policy;
pub mod projection;
pub mod root;
pub mod shared;
pub mod signer;
pub mod store;
pub mod target;

pub use artifact::*;
pub use bind::*;
pub use build::*;
pub use claim::*;
pub use declarations::*;
pub use digest::*;
pub use error::*;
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

    fn nothing<T>(seam: Seam, what: &str) -> SeamResult<T> {
        Err(SeamError::absent(&Source::new(seam, "nowhere"), what))
    }

    impl Store for Nowhere {
        fn put_bytes(&self, _: &[u8]) -> SeamResult<Put> {
            nothing(Seam::Store, "put-bytes")
        }
        fn put_artifact(&self, _: &Manifest) -> SeamResult<Put> {
            nothing(Seam::Store, "put-artifact")
        }
        fn attach(&self, _: &Digest, _: &Envelope) -> SeamResult<Put> {
            nothing(Seam::Store, "attach")
        }
        fn claims_of(&self, _: &Digest) -> SeamResult<Vec<Envelope>> {
            nothing(Seam::Store, "claims-of")
        }
        fn name(&self, _: &Name, _: &Digest, _: Option<&Digest>) -> SeamResult<()> {
            nothing(Seam::Store, "name")
        }
        fn resolve(&self, _: &Name) -> SeamResult<Digest> {
            nothing(Seam::Store, "resolve")
        }
        fn read(&self, _: &Digest) -> SeamResult<Held> {
            nothing(Seam::Store, "read")
        }
        fn versions(&self, _: &Ecosystem, _: &EcosystemName) -> SeamResult<Vec<Version>> {
            nothing(Seam::Store, "versions")
        }
        fn cache_entries(&self) -> SeamResult<Vec<(BuildId, SeamResult<Pushed>)>> {
            nothing(Seam::Store, "cache entries")
        }
        fn remove_cache_entry(&self, _: &BuildId, _: &Digest) -> SeamResult<()> {
            nothing(Seam::Store, "cache entries")
        }
    }

    impl Build for Nowhere {
        fn ensure(&self, _: &Revision, _: &[OutputTask]) -> SeamResult<()> {
            nothing(Seam::Build, "ensure")
        }
        fn report(&self, _: &Revision, _: &OutputTask) -> SeamResult<Report> {
            nothing(Seam::Build, "report")
        }
        fn left(&self, _: &str) -> SeamResult<Vec<Left>> {
            nothing(Seam::Build, "left")
        }
    }

    impl Landing for Nowhere {
        fn landed(&self, _: &Branch, _: &Revision) -> SeamResult<IsLanded> {
            nothing(Seam::Landing, "landed")
        }
        fn verdicts_of(&self, _: &Revision) -> SeamResult<Verdicts> {
            nothing(Seam::Landing, "verdicts-of")
        }
    }

    impl Signer for Nowhere {
        fn sign(&self, _: &Claim, _: &SignerId) -> SeamResult<Envelope> {
            nothing(Seam::Signer, "sign")
        }
        fn verify(&self, _: &Envelope, _: &[NamedSigner]) -> SeamResult<Made> {
            nothing(Seam::Signer, "verify")
        }
        fn reads(&self, _: &NamedSigner) -> bool {
            false
        }
    }

    impl Policy for Nowhere {
        fn policy_for(&self, _: &Revision, _: &Audience) -> SeamResult<Required> {
            nothing(Seam::Policy, "policy-for")
        }
        fn channels(&self, _: &Revision) -> SeamResult<PolicyChannels> {
            nothing(Seam::Policy, "channels")
        }
        fn installations(&self, _: &Revision) -> SeamResult<Vec<DeclaredInstallation>> {
            nothing(Seam::Policy, "installations")
        }
        fn cache_kept(&self, _: &Revision) -> SeamResult<Keeping> {
            nothing(Seam::Policy, "cache-kept")
        }
        fn declarations(&self, _: &Revision) -> SeamResult<Declarations> {
            nothing(Seam::Policy, "declarations")
        }
    }

    impl Projection for Nowhere {
        fn pack(&self, _: &Output, _: &BuildId, _: Option<&PackAt<'_>>) -> SeamResult<Packed> {
            nothing(Seam::Projection, "pack")
        }
        fn render(&self, _: Contents<'_>, _: &str) -> SeamResult<Rendered> {
            nothing(Seam::Projection, "render")
        }
        fn serve(&self, _: &Layout, _: &Request, _: Miss<'_>) -> SeamResult<Response> {
            nothing(Seam::Projection, "serve")
        }
        fn pinned(&self, _: &str) -> SeamResult<Vec<Pin>> {
            nothing(Seam::Projection, "pinned")
        }
        fn requires(&self, _: &Artifact) -> SeamResult<Vec<Requirement>> {
            nothing(Seam::Projection, "requires")
        }
        fn satisfying(&self, _: &Range, _: &[Version]) -> SeamResult<Vec<Version>> {
            nothing(Seam::Projection, "satisfying")
        }
    }

    impl Target for Nowhere {
        fn desired(&self, _: &Installation, _: Head<'_>) -> SeamResult<Digest> {
            nothing(Seam::Target, "desired")
        }
        fn current(&self, _: &Installation) -> SeamResult<Digest> {
            nothing(Seam::Target, "current")
        }
        fn apply(&self, _: &Installation, _: &Verified) -> SeamResult<()> {
            nothing(Seam::Target, "apply")
        }
        fn report(&self, _: &Installation) -> SeamResult<Running> {
            nothing(Seam::Target, "report")
        }
    }

    impl Adapters for Nowhere {
        fn defined(&self, _: &TargetProfile, _: &Value) -> SeamResult<Box<dyn Target>> {
            nothing(Seam::Target, "defined")
        }
    }

    impl Ledger for Nowhere {
        fn append(&self, _: &ChannelId, _: &Envelope, _: Option<&Digest>) -> SeamResult<Digest> {
            nothing(Seam::Ledger, "append")
        }
        fn chain(&self, _: &ChannelId) -> SeamResult<Chain> {
            nothing(Seam::Ledger, "chain")
        }
        fn record(&self, _: &Record) -> SeamResult<()> {
            nothing(Seam::Ledger, "record")
        }
        fn published(&self, _: Option<&ComponentName>) -> SeamResult<Vec<Publish>> {
            nothing(Seam::Ledger, "published")
        }
        fn reports(&self, _: &InstallationName, _: &ComponentName) -> SeamResult<HeldReports> {
            nothing(Seam::Ledger, "reports")
        }
        fn refusals(&self) -> SeamResult<Vec<ActRefused>> {
            nothing(Seam::Ledger, "refusals")
        }
        fn policies(&self) -> SeamResult<Vec<DeclaredPolicy>> {
            nothing(Seam::Ledger, "policies")
        }
        fn sync(&self) -> SeamResult<StoreSync> {
            nothing(Seam::Ledger, "sync")
        }
        fn read(&self) -> SeamResult<Read> {
            nothing(Seam::Ledger, "read")
        }
    }

    fn asked<T>(answer: SeamResult<T>) -> (Seam, String) {
        match answer {
            Err(SeamError::Absent(a)) => (a.source.seam, a.what),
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
                material: None,
            },
        );
        let meta = ArtifactMeta::new(
            Ecosystem::new("eco"),
            EcosystemName::new("pkg"),
            Version::new("1.0.0"),
        )
        .unwrap();
        let stable = ChannelId::new(None, ChannelName::new("stable"));
        let installation = Installation {
            name: InstallationName::new("production"),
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
        let adapters: Box<dyn Adapters> = Box::new(Nowhere);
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
            asked(policy.installations(&rev)),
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
            asked(target.desired(&installation, &|| Ok(d.clone()))),
            asked(target.current(&installation)),
            asked(target.apply(
                &installation,
                &Verified::new(d.clone(), Version::new("1.0.0"), "v1.0.0"),
            )),
            asked(target.report(&installation)),
            asked(adapters.defined(&TargetProfile::new("fly"), &Value::Null)),
            asked(ledger.append(&stable, &envelope, None)),
            asked(ledger.chain(&stable)),
            asked(ledger.record(&Record::Report(InstallationReport {
                installation: installation.name.clone(),
                component: component.name.clone(),
                channel: stable.name.clone(),
                index: d.clone(),
                envelope: envelope.clone(),
            }))),
            asked(ledger.published(Some(&component.name))),
            asked(ledger.reports(&installation.name, &component.name)),
            asked(ledger.refusals()),
            asked(ledger.policies()),
            asked(ledger.sync()),
            asked(ledger.read()),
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
                "installations",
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
            ["desired", "current", "apply", "report", "defined"]
        );
        assert_eq!(
            named(Seam::Ledger),
            [
                "append",
                "chain",
                "record",
                "published",
                "reports",
                "refusals",
                "policies",
                "sync",
                "read"
            ]
        );
    }

    /// A target answering every operation absent in its profile's name,
    /// so a binding is seen to hand back the one asked for.
    struct Profiled(&'static str);

    impl Profiled {
        fn nothing<T>(&self, what: &str) -> SeamResult<T> {
            Err(SeamError::absent(&Source::new(Seam::Target, self.0), what))
        }
    }

    impl Target for Profiled {
        fn desired(&self, _: &Installation, _: Head<'_>) -> SeamResult<Digest> {
            self.nothing("desired")
        }
        fn current(&self, _: &Installation) -> SeamResult<Digest> {
            self.nothing("current")
        }
        fn apply(&self, _: &Installation, _: &Verified) -> SeamResult<()> {
            self.nothing("apply")
        }
        fn report(&self, _: &Installation) -> SeamResult<Running> {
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
            adapters: Box::new(Nowhere),
            roots: Box::new(NoRoots),
        };
        let installation = |component: &str| Installation {
            name: InstallationName::new("cache"),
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
                match target.current(&installation(component)) {
                    Err(SeamError::Absent(a)) => assert_eq!(a.source.profile, profile.as_str()),
                    other => panic!("the target bound for {profile} answered {other:?}"),
                }
            }
        }
        assert!(seams.target(&TargetProfile::new("unbound")).is_none());
        assert_eq!(seams.targets.len(), 2);
    }
}
