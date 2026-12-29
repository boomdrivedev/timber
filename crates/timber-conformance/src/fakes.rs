//! The rigs over the fakes, one per seam's group: each a [`Fakes`] with
//! the fake's own scripting behind the rig's setup methods. Each answers
//! as the profile `fake`, as the fakes' sources name it, and makes its
//! source unreachable by faulting every operation of the seam unreadable,
//! with [`WORDS`], until healed.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::time::Duration;

use serde_json::json;
use timber_fakes::form::{ran, signed_by};
use timber_fakes::{
    BuildOp, DomainOp, DriveStoreOp, FakeAdapters, FakeDomainLedger, FakeDriveStore, FakeLanding,
    FakePolicy, FakeProjection, FakeSigner, FakeStore, FakeTarget, Fakes, Fault, PolicyOp,
    ProjectionOp, SignerOp, StoreOp, Times, PROFILE,
};
use timber_seams::{
    ActionCommit, Adapters, AppliedBy, Approvers, Artifact, ArtifactMeta, AskedCheck, AskedOf,
    Audience, Branch, Build, BuildId, BuildTask, CacheEntry, ChannelId, ChannelName,
    ChannelPattern, Checksum, Claim, ClaimKind, ComponentName, CredentialName, Declarations,
    DeclaredChannel, Digest, DriveStore, Ecosystem, EcosystemName, Envelope, Fingerprint, Given,
    HeldChannel, Installation, InstallationName, LandedResult, LandedResults, Landing, Left,
    Member, NamedSigner, Outcome, Output, OutputName, OutputSetting, Pinned, Policy, PolicyDigests,
    Projection, PromotionPolicy, Ran, RanCheck, Range, ReleaseBinding, Report, Required,
    RequiredClaim, Requirement, Revision, Root, RootFile, Seam, Seams, Secret, Signature,
    SignedOver, SignedResult, Signer, SignerId, SoakTime, Source, StartedBy, Store, Target,
    TargetProfile, ToolTold, UnknownKey, Upstream, Verdict, Verified, Version, WorkflowPolicy,
    IN_TOTO,
};

use timber_fakes::FakeKeys;
use timber_seams::keys::{HeldHead, LedgerKeys, Place};

use crate::seams::adapters::AdaptersRig;
use crate::seams::binding::BindingRig;
use crate::seams::build::{BuildRig, Made};
use crate::seams::domain::DomainRig;
use crate::seams::drive_store::DriveStoreRig;
use crate::seams::keys::{KeysRig, Registered, Written};
use crate::seams::landing::{LandingRig, Recorded};
use crate::seams::policy::{Declares, PolicyRig, AUTHORITY};
use crate::seams::projection::{ProjectionRig, RigUpstream, UPSTREAM_DOWN};
use crate::seams::signer::SignerRig;
use crate::seams::store::{StoreRig, BYTES};
use crate::seams::target::TargetRig;
use crate::Rig;

/// What a fake made unreachable answers, as its source's own words.
pub const WORDS: &str = "connection refused";

/// Each operation of the store that a rig over the fake makes unreachable, one
/// list for every such rig, so none answers one that it leaves out.
pub const STORE_OPS: [StoreOp; 9] = [
    StoreOp::PutBytes,
    StoreOp::PutArtifact,
    StoreOp::PutCopy,
    StoreOp::Attach,
    StoreOp::ClaimsOf,
    StoreOp::Name,
    StoreOp::Resolve,
    StoreOp::Read,
    StoreOp::BytesOf,
];

/// The branch the fake landing lands on.
pub const MAIN: &str = "main";

/// Faults every operation of `ops` unreadable with [`WORDS`] until
/// healed.
fn unreachable<Op: Copy + PartialEq>(fault: impl Fn(Op, Fault, Times), ops: &[Op]) -> String {
    for op in ops {
        fault(*op, Fault::Unreadable(WORDS.into()), Times::UntilHealed);
    }
    WORDS.into()
}

/// A new revision id for a rig, the `n`th it hands out.
fn revision(n: &Cell<u32>) -> Revision {
    n.set(n.get() + 1);
    Revision::new(format!("{:040x}", n.get()))
}

/// The fake store.
pub struct FakeStoreRig {
    pub fakes: Fakes,
}

impl FakeStoreRig {
    pub fn new() -> Self {
        FakeStoreRig {
            fakes: Fakes::new(),
        }
    }
}

impl Default for FakeStoreRig {
    fn default() -> Self {
        Self::new()
    }
}

impl Rig for FakeStoreRig {
    fn profile(&self) -> String {
        PROFILE.into()
    }
}

impl StoreRig for FakeStoreRig {
    fn store(&self) -> &dyn Store {
        &self.fakes.store
    }

    fn another(&self) -> Box<dyn Store> {
        Box::new(FakeStore::new())
    }

    fn unreachable(&self) -> String {
        let store = &self.fakes.store;
        unreachable(|op, f, t| store.fault(op, f, t), &STORE_OPS)
    }

    /// The fake store answers every read from its one state, so a read
    /// shows a move at once.
    fn settles_within(&self) -> Duration {
        Duration::ZERO
    }

    /// The fake store refuses a move unless the name is at the expected
    /// digest.
    fn names_conditional(&self) -> bool {
        true
    }

    fn now(&self) -> u64 {
        self.fakes.store.contents().now()
    }

    fn later(&self) {
        self.fakes.store.clock(self.now() + 1);
    }
}

/// The fake build, which a second host asks through another handle on
/// the same state.
pub struct FakeBuildRig {
    pub fakes: Fakes,
    second: timber_fakes::FakeBuild,
    revisions: Cell<u32>,
}

impl FakeBuildRig {
    pub fn new() -> Self {
        let fakes = Fakes::new();
        let second = fakes.build.clone();
        FakeBuildRig {
            fakes,
            second,
            revisions: Cell::new(0),
        }
    }
}

impl Default for FakeBuildRig {
    fn default() -> Self {
        Self::new()
    }
}

impl Rig for FakeBuildRig {
    fn profile(&self) -> String {
        PROFILE.into()
    }
}

impl BuildRig for FakeBuildRig {
    fn build(&self) -> &dyn Build {
        &self.fakes.build
    }

    fn second_host(&self) -> &dyn Build {
        &self.second
    }

    /// Each output made at a new revision, and the checkout it ran in
    /// scripted as having left each one made, as its report says.
    fn revision(&self, outputs: &[(OutputName, Made)]) -> Revision {
        let at = revision(&self.revisions);
        let mut lefts = Vec::new();
        for (output, made) in outputs {
            let outcome = match made {
                Made::Pass => Outcome::Pass,
                Made::Fail => Outcome::Fail,
                Made::Unmade => continue,
            };
            let report = Report {
                build: BuildId::new(format!("{output}@{}", &at.as_str()[32..])),
                outcome,
                files: vec![format!("dist/{output}")],
            };
            lefts.push(Left {
                build: report.build.clone(),
                tasks: vec![format!("{output}:make")],
                outcome,
                files: report.files.clone(),
            });
            self.fakes.build.made(&at, output, report);
        }
        self.fakes.build.left_in(&self.ran_in(&at), lefts);
        at
    }

    /// Ensure alone faulted: the fake's other operations run no tool.
    fn unreachable(&self) -> String {
        let build = &self.fakes.build;
        unreachable(|op, f, t| build.fault(op, f, t), &[BuildOp::Ensure])
    }

    /// The output scripted made at the revision, a pass, as `revision`
    /// scripts it; the second host is the rig's own fake build, so its
    /// entry is where the rig's host finds it.
    fn rendered(&self, revision: &Revision, output: &OutputName) -> CacheEntry {
        let build = BuildId::new(format!("{output}@{}", &revision.as_str()[32..]));
        self.second.made(
            revision,
            output,
            Report {
                build: build.clone(),
                outcome: Outcome::Pass,
                files: vec![format!("dist/{output}")],
            },
        );
        CacheEntry {
            digest: Digest::of(format!("the archive of {build}").as_bytes()),
            build,
        }
    }

    /// The fake runs no task, so it is handed each output's own name.
    fn task(&self, output: &OutputName) -> Option<BuildTask> {
        Some(BuildTask::new(format!("{output}:make")))
    }

    fn ran_in(&self, revision: &Revision) -> String {
        format!("checkouts/{revision}")
    }

    /// A checkout no revision is scripted in.
    fn fresh_checkout(&self) -> String {
        "checkouts/fresh".into()
    }
}

/// The fake landing, landing on `main`, recording each verdict as a
/// landing does: it makes the signed claim, and the suite hands it only
/// what it records.
pub struct FakeLandingRig {
    pub fakes: Fakes,
    records: bool,
    revisions: Cell<u32>,
    named: RefCell<Option<Revision>>,
}

impl FakeLandingRig {
    /// The fake landing, recording verdicts.
    pub fn new() -> Self {
        FakeLandingRig {
            fakes: Fakes::new(),
            records: true,
            revisions: Cell::new(0),
            named: RefCell::new(None),
        }
    }

    /// The same fake, saying it records no verdicts and its landing names
    /// no judging revision and no signed result, as a plain branch does.
    pub fn recording_none() -> Self {
        FakeLandingRig {
            records: false,
            ..Self::new()
        }
    }
}

impl Default for FakeLandingRig {
    fn default() -> Self {
        Self::new()
    }
}

impl Rig for FakeLandingRig {
    fn profile(&self) -> String {
        PROFILE.into()
    }
}

/// `recorded` as the fake landing records it for `revision`: a merge
/// queue's statement of a run of its check on the build, signed by the
/// verdict's signer, which timber only carries
/// (timber-signs-only-what-its-own-party-observed).
fn signed(revision: &Revision, recorded: &Recorded) -> Verdict {
    let run = ran(
        revision.as_str(),
        recorded.build.as_str(),
        &[(recorded.check.as_str(), recorded.outcome)],
    );
    Verdict {
        check: recorded.check.clone(),
        build: recorded.build.clone(),
        outcome: recorded.outcome,
        signer: recorded.signer.clone(),
        envelope: signed_by(recorded.signer.as_str(), run),
        found: format!(
            "the fake landing's record of {} by {}",
            recorded.check, recorded.signer
        ),
        files: Vec::new(),
        replays: Vec::new(),
    }
}

impl LandingRig for FakeLandingRig {
    fn landing(&self) -> &dyn Landing {
        &self.fakes.landing
    }

    fn branch(&self) -> Branch {
        Branch::new(MAIN)
    }

    fn records_verdicts(&self) -> bool {
        self.records
    }

    /// The fake landing keeps a copy of what it last answered, as a
    /// landing reading a remote does.
    fn reads_a_remote(&self) -> bool {
        true
    }

    fn landed(&self, verdicts: &[Recorded]) -> Revision {
        self.landed_on(&self.branch(), verdicts)
    }

    fn landed_on(&self, branch: &Branch, verdicts: &[Recorded]) -> Revision {
        assert!(
            self.records || verdicts.is_empty(),
            "a landing that records no verdicts was handed {} to record",
            verdicts.len()
        );
        let at = revision(&self.revisions);
        self.fakes.landing.land(branch, &at);
        for recorded in verdicts {
            self.fakes.landing.verdict(&at, signed(&at, recorded));
        }
        at
    }

    fn delete(&self, branch: &Branch) {
        self.fakes.landing.delete(branch);
    }

    fn checked(&self, at: &Revision, results: &[Recorded]) {
        for result in results {
            self.fakes.landing.check(at, signed(at, result));
        }
    }

    /// The fake landing runs none for real: it answers each ask as staged.
    fn runs_checks(&self) -> bool {
        true
    }

    fn answers(&self, _: &Revision, answer: &[AskedCheck]) {
        for asked in answer {
            self.fakes.landing.asked(&asked.check, asked.state.clone());
        }
    }

    fn cannot_be_asked(&self) -> String {
        self.unreachable()
    }

    /// A revision landed naming the one landed before it.
    fn judged(&self) -> Result<(Revision, Revision), &'static str> {
        if !self.records {
            return Err("the landing names no judging revision");
        }
        let (judging, at) = (self.landed(&[]), revision(&self.revisions));
        self.fakes
            .landing
            .land_judged(&self.branch(), &at, &judging);
        Ok((at, judging))
    }

    fn landed_by(&self, results: &[LandedResult]) -> Result<Revision, &'static str> {
        if !self.records {
            return Err("the landing names no signed result");
        }
        let at = self.landed(&[]);
        let named = LandedResults::Named(results.to_vec());
        self.fakes.landing.results(&at, named);
        *self.named.borrow_mut() = Some(at.clone());
        Ok(at)
    }

    fn landed_at(
        &self,
        branch: &Branch,
        at: u64,
        results: &[LandedResult],
    ) -> Result<Revision, &'static str> {
        if !self.records {
            return Err("the landing names no signed result");
        }
        let landed = self.landed_on(branch, &[]);
        let named = LandedResults::Named(results.to_vec());
        self.fakes.landing.results(&landed, named);
        self.fakes.landing.dated(&landed, at);
        Ok(landed)
    }

    /// The fake keeps no history, so it is told that `landed` is reached.
    fn lands(&self, _: &Branch, landed: &Revision) {
        self.fakes.landing.reached(landed);
    }

    /// A revision landed, scripted as saying nothing after the last one that
    /// the rig landed by named results, where there is one.
    fn landed_silent(&self) -> Revision {
        let at = self.landed(&[]);
        if let Some(earlier) = self.named.borrow().clone() {
            let silent = LandedResults::Silent { earlier };
            self.fakes.landing.results(&at, silent);
        }
        at
    }

    fn signed_result(&self, system: &str, checks: &[RanCheck]) -> Result<Vec<u8>, &'static str> {
        if !self.records {
            return Err("the landing names no signed result");
        }
        let payload = json!({ "system": system }).to_string().into_bytes();
        let signature = Signature {
            signer: SignerId::new("landing"),
            keyid: String::new(),
            sig: Digest::of(&payload).as_str().as_bytes().to_vec(),
            material: None,
        };
        Ok(FakeLanding::written(&SignedResult {
            envelope: Envelope::signed(IN_TOTO, payload, signature),
            system: system.into(),
            checks: checks.to_vec(),
        }))
    }

    fn not_landed(&self) -> Revision {
        revision(&self.revisions)
    }

    /// The fake landing made unreachable with [`WORDS`], answering from
    /// what it last answered.
    fn unreachable(&self) -> String {
        self.fakes.landing.unreachable(WORDS);
        WORDS.into()
    }

    fn now(&self) -> u64 {
        timber_fakes::NOW
    }
}

/// The fake signer, holding the host's identity, scripted as a CI job's
/// signing in a run on `main`, or as a member under a root signing in no
/// run, and reading every listing but `hello`, which no profile's form
/// is.
pub struct FakeSignerRig {
    pub fakes: Fakes,
    member: Option<(Member, Root)>,
}

impl FakeSignerRig {
    /// The identity the rig's signer holds.
    pub const HOST: &'static str = "host";

    /// The branch the rig's identity signs in a run on.
    pub const BRANCH: &'static str = "main";

    /// The principal's id the member rig's identity signs as.
    pub const MEMBER: &'static str =
        "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f";

    /// The root whose domain the member rig's identity is listed under.
    pub const ROOT: &'static str = "acme";

    pub fn new() -> Self {
        let fakes = Fakes::new();
        fakes.signer.hold(&SignerId::new(Self::HOST));
        fakes
            .signer
            .in_run(&SignerId::new(Self::HOST), Some(&Branch::new(Self::BRANCH)));
        fakes.signer.not_read(crate::seams::signer::OF_NO_FORM);
        fakes.signer.note_with(timber_fakes::SoftKey::new(
            timber_fakes::SoftType::Plain,
            21,
        ));
        FakeSignerRig {
            fakes,
            member: None,
        }
    }

    /// The rig with its identity scripted as the member [`Self::MEMBER`]
    /// under the root [`Self::ROOT`], signing in no run, and named by a
    /// listing that carries that root.
    pub fn member() -> Self {
        let fakes = Fakes::new();
        let host = SignerId::new(Self::HOST);
        let (member, root) = (timber_fakes::person(Self::MEMBER), root(Self::ROOT));
        fakes.signer.hold(&host);
        fakes.member(&host, &member, &root);
        fakes.signer.not_read(crate::seams::signer::OF_NO_FORM);
        fakes.signer.note_with(timber_fakes::SoftKey::new(
            timber_fakes::SoftType::Plain,
            21,
        ));
        FakeSignerRig {
            fakes,
            member: Some((member, root)),
        }
    }
}

/// Why the signer group's scenarios of a pinned domain are not ones the
/// fake signer plays.
pub const NO_DOMAIN: &str = "the fake signer verifies under no domain: it tells a scripted member \
                             by the name of the root its listing carries, and asks no ledger";

/// The root named `name` as a policy holds it, pinning a trust domain of
/// its own.
pub fn root(name: &str) -> Root {
    Root {
        name: name.into(),
        domain: Digest::of(format!("{name}'s first entry").as_bytes()),
    }
}

/// `id` as a policy names it, a member under `root`, who may claim a
/// promotion.
pub fn member(id: &SignerId, member: &Member, root: &Root) -> NamedSigner {
    NamedSigner {
        id: id.clone(),
        verified_by: format!("{}@{}", member.principal, root.name),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: Some(root.clone()),
        installations: None,
        machines: None,
    }
}

impl Default for FakeSignerRig {
    fn default() -> Self {
        Self::new()
    }
}

impl Rig for FakeSignerRig {
    fn profile(&self) -> String {
        PROFILE.into()
    }
}

/// `id` as a policy names it, for every kind of claim.
pub fn named(id: &SignerId) -> NamedSigner {
    NamedSigner {
        id: id.clone(),
        verified_by: format!("{id}'s key"),
        kinds: vec![
            ClaimKind::Provenance,
            ClaimKind::Verdict,
            ClaimKind::Test,
            ClaimKind::Review,
            ClaimKind::Rebuild,
            ClaimKind::Promotion,
        ],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

impl SignerRig for FakeSignerRig {
    fn signer(&self) -> &dyn Signer {
        &self.fakes.signer
    }

    fn identity(&self) -> SignerId {
        SignerId::new(Self::HOST)
    }

    fn named(&self, identity: &SignerId) -> NamedSigner {
        match &self.member {
            Some((_, root)) => NamedSigner {
                root: Some(root.clone()),
                ..named(identity)
            },
            None => named(identity),
        }
    }

    fn ran(&self) -> Option<Ran> {
        self.member.is_none().then(|| Ran {
            branch: Some(Branch::new(Self::BRANCH)),
            revision: Revision::new(crate::seams::signer::REVISION),
        })
    }

    fn member(&self) -> Option<Member> {
        self.member.as_ref().map(|(member, _)| member.clone())
    }

    fn stranger(&self) -> NamedSigner {
        named(&SignerId::new("a stranger"))
    }

    fn signs_notes(&self) -> bool {
        true
    }

    fn no_identity(&self) {
        // A signer holding another identity has none of the host's at
        // hand.
        self.fakes.signer.hold(&SignerId::new("nobody here"));
    }

    fn expire(&self, identity: &SignerId) {
        self.fakes.signer.expire(identity);
    }

    fn unreachable(&self) -> String {
        let signer = &self.fakes.signer;
        unreachable(
            |op, f, t| signer.fault(op, f, t),
            &[SignerOp::Sign, SignerOp::Verify],
        )
    }

    /// Signing taken away: the fake's verify reaches nothing.
    fn offline(&self) {
        let signer = &self.fakes.signer;
        unreachable(|op, f, t| signer.fault(op, f, t), &[SignerOp::Sign]);
    }

    fn signed_elsewhere(&self, _: &Claim) -> Envelope {
        crate::not_applicable(NO_DOMAIN)
    }

    fn revoke(&self) {
        crate::not_applicable(NO_DOMAIN)
    }
}

/// The fake policy.
pub struct FakePolicyRig {
    pub policy: FakePolicy,
    revisions: Cell<u32>,
}

impl FakePolicyRig {
    pub fn new() -> Self {
        FakePolicyRig {
            policy: Fakes::new().policy,
            revisions: Cell::new(0),
        }
    }
}

impl Default for FakePolicyRig {
    fn default() -> Self {
        Self::new()
    }
}

impl Rig for FakePolicyRig {
    fn profile(&self) -> String {
        PROFILE.into()
    }
}

impl PolicyRig for FakePolicyRig {
    /// `edge` declared at a new revision, whose table names `aprovers`.
    fn unknown_key(&self) -> (Revision, UnknownKey) {
        let edge = Audience::Channel(ChannelId::new(None, ChannelName::new("edge")));
        let at = self.at(&[(
            edge,
            Required::Channel {
                claims: vec![],
                promotes_from: None,
                promoted_by: vec![],
                approvers: Approvers::NoneNamed(vec![]),
            },
        )]);
        let key = UnknownKey {
            revision: at.clone(),
            table: Some("[channels.edge]".into()),
            key: "aprovers".into(),
            instead: Some("approvers".into()),
        };
        self.policy.unknown_at(
            &at,
            &[(key.table.as_deref(), &key.key, key.instead.as_deref())],
        );
        (at, key)
    }

    fn no_policy(&self) -> Revision {
        revision(&self.revisions)
    }

    fn policy(&self) -> &dyn Policy {
        &self.policy
    }

    fn at(&self, policies: &[(Audience, Required)]) -> Revision {
        let at = revision(&self.revisions);
        for (audience, required) in policies {
            self.policy
                .require_at(&at, audience.clone(), required.clone());
        }
        at
    }

    fn declaring(&self, _: &[ComponentName], channels: &[DeclaredChannel]) -> Revision {
        let at = revision(&self.revisions);
        for channel in channels {
            self.policy.require_at(
                &at,
                Audience::Channel(channel.channel.clone()),
                Required::Channel {
                    claims: vec![],
                    promotes_from: channel.promotes_from.clone(),
                    promoted_by: vec![],
                    approvers: Approvers::NoneNamed(vec![]),
                },
            );
            if channel.policy == PromotionPolicy::Auto {
                self.policy
                    .auto_at(&at, &channel.channel, channel.prereleases);
            }
        }
        at
    }

    /// The fake gives no channel a test did not script: the givens are
    /// the policy file's.
    fn given(&self, _: &[ComponentName]) -> Vec<DeclaredChannel> {
        Vec::new()
    }

    fn held(&self, _: &[ComponentName]) -> Vec<HeldChannel> {
        Vec::new()
    }

    fn declares(&self, declarations: &Declarations) -> Revision {
        let at = revision(&self.revisions);
        self.policy.declares_at_revision(&at, declarations.clone());
        at
    }

    /// Each of `installations` scripted as a policy declaring it answers
    /// it; the fake keeps no channel an installation names.
    fn installations(&self, installations: &[Declares]) -> Revision {
        let at = revision(&self.revisions);
        for installation in installations {
            self.policy.declares_at(&at, installation.answered());
        }
        at
    }

    /// `tool` set at a new revision and for the checkout, told of the
    /// installations that it names.
    fn telling(&self, _: &ComponentName, _: &[InstallationName], tool: &ToolTold) -> Revision {
        let at = revision(&self.revisions);
        self.policy.tells_at(&at, vec![tool.clone()]);
        self.policy
            .in_checkout(|checkout| checkout.tools = vec![tool.clone()]);
        at
    }

    /// `release` set at a new revision.
    fn releases(&self, release: &ReleaseBinding) -> Revision {
        let at = revision(&self.revisions);
        self.policy.releases_at(&at, release.clone());
        at
    }

    /// The four set for the checkout alone.
    fn checkout_declares(
        &self,
        publish: &StartedBy,
        pattern: &ChannelPattern,
        installation: &Declares,
        action: &ActionCommit,
    ) {
        self.policy.in_checkout(|checkout| {
            *checkout = WorkflowPolicy {
                publish: Some(publish.clone()),
                patterns: vec![pattern.clone()],
                installations: vec![installation.answered()],
                tools: vec![],
                action: Some(action.clone()),
                secrets: None,
            }
        });
    }

    /// Each of `installations` scripted as [`PolicyRig::installations`]
    /// scripts it, each channel they name and `channel` held at the
    /// revision, requiring nothing, and `seen` scripted as the
    /// installations `channel`'s followers see.
    fn followed(
        &self,
        installations: &[Declares],
        channel: &ChannelName,
        seen: &[InstallationName],
    ) -> Revision {
        let at = self.installations(installations);
        let mut named: Vec<&ChannelName> = installations.iter().map(|i| &i.channel).collect();
        named.push(channel);
        for name in named {
            self.policy.require_at(
                &at,
                Audience::Channel(ChannelId::new(None, name.clone())),
                Required::Channel {
                    claims: vec![],
                    promotes_from: None,
                    promoted_by: vec![],
                    approvers: Approvers::NoneNamed(vec![]),
                },
            );
        }
        self.policy
            .followers_see_at(&at, &ChannelId::new(None, channel.clone()), seen);
        at
    }

    fn unreachable(&self) -> String {
        let policy = &self.policy;
        unreachable(
            |op, f, t| policy.fault(op, f, t),
            &[
                PolicyOp::PolicyFor,
                PolicyOp::Channels,
                PolicyOp::Installations,
                PolicyOp::CacheKept,
                PolicyOp::Declarations,
                PolicyOp::Signers,
                PolicyOp::SignedOver,
                PolicyOp::FirstCounted,
                PolicyOp::WorkflowAction,
                PolicyOp::Release,
                PolicyOp::UnknownKeys,
                PolicyOp::Workflow,
            ],
        )
    }

    /// The fake set to answer, at a new revision, what a policy file
    /// naming a trusted root's file and listing `member` would: a digest
    /// of the rig's own, the file's root with a path and a digest, and
    /// the member.
    fn signed_at(&self, member: &NamedSigner) -> (Revision, PolicyDigests) {
        let at = revision(&self.revisions);
        let written = PolicyDigests {
            policy: Digest::of(format!("the policy at {at}").as_bytes()),
            roots: vec![RootFile {
                name: AUTHORITY.into(),
                path: format!(".config/timber/roots/{AUTHORITY}.json"),
                digest: Digest::of(AUTHORITY.as_bytes()),
            }],
        };
        self.policy.signs_over(
            &at,
            SignedOver {
                policy: written.policy.clone(),
                roots: written.roots.clone(),
                members: vec![member.clone()],
            },
        );
        (at, written)
    }

    /// Two new revisions, the second set as the first policy reached
    /// from it, and none set from the first.
    fn line(&self, member: &NamedSigner) -> (Revision, Revision) {
        let first = revision(&self.revisions);
        let (second, _) = self.signed_at(member);
        self.policy.first_policy_from(&first, None);
        self.policy.first_policy_from(&second, Some(second.clone()));
        (first, second)
    }

    /// A new revision naming `ci`, which may claim a fetch, and `laptop`,
    /// which may claim a provenance, set to require a fetch by `ci` of
    /// upstream packages.
    fn upstream_written(&self) -> (Revision, Vec<NamedSigner>) {
        let at = revision(&self.revisions);
        let signers = vec![
            listed("ci", ClaimKind::Fetch),
            listed("laptop", ClaimKind::Provenance),
        ];
        self.policy.signers_at(&at, &signers);
        self.policy.require_at(
            &at,
            Audience::Upstream,
            Required::Upstream {
                claims: vec![RequiredClaim {
                    kind: ClaimKind::Fetch,
                    check: None,
                    installation: None,
                    suite: None,
                    soak_time: None,
                    signers: signers[..1].to_vec(),
                    asked_of: AskedOf::Every,
                }],
                given: false,
                signers: signers.clone(),
            },
        );
        (at, signers)
    }

    /// A new revision naming `box`, which may claim a fetch, and `ci`,
    /// which may claim a promotion, set no policy for upstream packages.
    fn upstream_given(&self) -> (Revision, Vec<NamedSigner>) {
        let at = revision(&self.revisions);
        let signers = vec![
            listed("box", ClaimKind::Fetch),
            listed("ci", ClaimKind::Promotion),
        ];
        self.policy.signers_at(&at, &signers);
        (at, signers)
    }

    /// `second`'s channel scripted coming after `first`, bound to
    /// `stable` and soaking for `soak_time`, its soaks by `reporters`; and
    /// `stable` held, requiring nothing. The fake keeps them for every
    /// revision, the rig being new for each scenario.
    fn soaking(
        &self,
        first: &InstallationName,
        second: &InstallationName,
        soak_time: &SoakTime,
        reporters: &[NamedSigner],
    ) -> Revision {
        let at = revision(&self.revisions);
        let stable = ChannelName::new("stable");
        self.policy.require_at(
            &at,
            Audience::Channel(ChannelId::new(None, stable.clone())),
            Required::Channel {
                claims: vec![],
                promotes_from: None,
                promoted_by: vec![],
                approvers: Approvers::NoneNamed(vec![]),
            },
        );
        self.policy.after_soaking(
            &ChannelId::new(None, ChannelName::new(second.as_str())),
            std::slice::from_ref(first),
            soak_time,
            reporters,
            Required::Channel {
                claims: vec![],
                promotes_from: Some(stable),
                promoted_by: vec![],
                approvers: Approvers::NoneNamed(vec![]),
            },
        );
        at
    }
}

/// `id` listed by its key, may claim `kind` alone.
fn listed(id: &str, kind: ClaimKind) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: vec![kind],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

/// The fake projection of the ecosystem `file`, whose clients the group
/// treats as reading no files, so it serves; it packs cache entries
/// unless made with [`FakeProjectionRig::packing_no_cache_entries`].
pub struct FakeProjectionRig {
    pub projection: FakeProjection,
}

impl FakeProjectionRig {
    /// The ecosystem the rig's projection packs in.
    pub const ECOSYSTEM: &'static str = "file";

    /// The upstream the rig's projection fetches from.
    pub const UPSTREAM: &'static str = "https://upstream.test/registry";

    pub fn new() -> Self {
        FakeProjectionRig {
            projection: FakeProjection::new(Ecosystem::new(Self::ECOSYSTEM)),
        }
    }

    /// The fake projection scripted to pack no cache entries.
    pub fn packing_no_cache_entries() -> Self {
        let rig = Self::new();
        rig.projection.packs_no_cache_entries();
        rig
    }
}

impl Default for FakeProjectionRig {
    fn default() -> Self {
        Self::new()
    }
}

impl Rig for FakeProjectionRig {
    fn profile(&self) -> String {
        PROFILE.into()
    }
}

impl ProjectionRig for FakeProjectionRig {
    fn projection(&self) -> &dyn Projection {
        &self.projection
    }

    fn output(&self) -> Output {
        Output {
            name: OutputName::new("site"),
            files: vec!["dist/site/index.html".into()],
        }
    }

    fn artifacts(&self, n: usize) -> Vec<Artifact> {
        (0..n)
            .map(|i| {
                let meta = ArtifactMeta::new(
                    Ecosystem::new(Self::ECOSYSTEM),
                    EcosystemName::new("site"),
                    Version::new(format!("1.{i}.0")),
                )
                .expect("the metadata names all three");
                Artifact {
                    digest: Digest::of(format!("site 1.{i}.0").as_bytes()),
                    meta,
                }
            })
            .collect()
    }

    fn serves(&self) -> bool {
        true
    }

    /// The fake projection's own request for a version,
    /// `<name>/<version>`.
    fn request(&self, meta: &ArtifactMeta) -> String {
        format!("{}/{}", meta.name(), meta.version())
    }

    fn caches(&self) -> bool {
        self.projection.caches()
    }

    fn has_lockfile(&self) -> bool {
        true
    }

    /// The checkout `checkouts/with-lockfile`, its lockfile set to pin a
    /// scoped name and a prerelease as a lockfile spells them, or
    /// `checkouts/without`, which holds none.
    fn checkout(&self, lockfile: bool) -> (String, Vec<Pinned>) {
        if !lockfile {
            return ("checkouts/without".into(), Vec::new());
        }
        let at = "checkouts/with-lockfile";
        let pins = vec![
            Pinned {
                name: EcosystemName::new("@scope/site"),
                version: Version::new("1.2.0-rc.1"),
            },
            Pinned {
                name: EcosystemName::new("left-pad"),
                version: Version::new("1.3.0"),
            },
        ];
        self.projection.lockfile(at, &pins);
        (at.into(), pins)
    }

    fn has_manifest(&self) -> bool {
        true
    }

    /// The second of [`ProjectionRig::artifacts`], its manifest set to
    /// require a scoped name with a caret range and a plain name with a
    /// range carrying a prerelease, as a manifest spells them.
    fn held(&self) -> (Artifact, Vec<Requirement>) {
        let held = self.artifacts(2).remove(1);
        let requirements = vec![
            Requirement {
                name: EcosystemName::new("@scope/lib"),
                range: Range::new("^1.2.0"),
            },
            Requirement {
                name: EcosystemName::new("left-pad"),
                range: Range::new(">=1.2.0-rc.1 <2"),
            },
        ];
        self.projection.manifest(&held.digest, &requirements);
        (held, requirements)
    }

    /// `^1.2` over versions listed out of order, which Semantic
    /// Versioning orders `1.10.0` above `1.9.0` and spelling below it.
    fn ranged(&self) -> (Range, Vec<Version>, Vec<Version>) {
        let versions = |spelled: &[&str]| spelled.iter().map(|v| Version::new(*v)).collect();
        (
            Range::new("^1.2"),
            versions(&["1.9.0", "2.0.0", "1.10.0", "1.2.0", "1.1.9"]),
            versions(&["1.10.0", "1.9.0", "1.2.0"]),
        )
    }

    fn unreachable(&self) -> String {
        let projection = &self.projection;
        unreachable(
            |op, f, t| projection.fault(op, f, t),
            &[
                ProjectionOp::Pack,
                ProjectionOp::Render,
                ProjectionOp::Serve,
                ProjectionOp::Pinned,
                ProjectionOp::Requires,
                ProjectionOp::Satisfying,
                ProjectionOp::Fetch,
            ],
        )
    }

    fn fetches(&self) -> bool {
        true
    }

    /// The upstream `https://upstream.test/registry`, set to serve
    /// `left-pad` 1.3.0 with the sha256 of its bytes, and lacking 9.9.9.
    fn upstream(&self) -> RigUpstream {
        let upstream = Upstream::new(Self::UPSTREAM);
        let held = Pinned {
            name: EcosystemName::new("left-pad"),
            version: Version::new("1.3.0"),
        };
        let bytes = b"left-pad 1.3.0 as the upstream served it".to_vec();
        let checksum = Checksum::Sha256(Digest::of(&bytes).hex().to_string());
        let address = format!("{}/left-pad/1.3.0", Self::UPSTREAM);
        self.projection
            .upstream_serves(&upstream, &held, &bytes, &address, checksum.clone());
        RigUpstream {
            upstream,
            ecosystem: Ecosystem::new(Self::ECOSYSTEM),
            held,
            bytes,
            address,
            checksum,
            lacked: Pinned {
                name: EcosystemName::new("left-pad"),
                version: Version::new("9.9.9"),
            },
        }
    }

    fn upstream_down(&self) {
        self.projection.fault(
            ProjectionOp::Fetch,
            Fault::Unreadable(UPSTREAM_DOWN.into()),
            Times::UntilHealed,
        );
    }
}

/// The fake target, which reads `at`, `archive` and `files` of an
/// installation's settings and no other key, the last two naming outputs,
/// and holds a marker of what it applied or holds none.
pub struct FakeTargetRig {
    pub target: FakeTarget,
    marker: bool,
    installations: Cell<u32>,
}

impl FakeTargetRig {
    /// What the fake target says of an installation whose state it cannot
    /// read.
    pub const REASON: &'static str = "the marker of what was applied is gone";

    /// The settings keys the fake target reads: `at`, the place that each
    /// installation of the rig gives, and `archive` and `files`, which name
    /// outputs, `files` required. And the key the rig's foreign settings
    /// add, which it does not read.
    pub const READS: [&'static str; 3] = ["at", "archive", "files"];
    pub const FOREIGN: &'static str = "token";

    /// The CI service that gives the fake target's credentials.
    pub const SERVICE: &'static str = "builds";

    /// A fake target that holds a marker of what it applied.
    pub fn new() -> Self {
        let target = FakeTarget::new();
        target.reads(Self::READS);
        target.names_outputs("archive", false);
        target.names_outputs("files", true);
        target.credentials_given_by(AppliedBy::Ci(Self::SERVICE.into()));
        FakeTargetRig {
            target,
            marker: true,
            installations: Cell::new(0),
        }
    }

    /// A fake target that holds no marker of what it applied, the rig
    /// telling the fake so.
    pub fn holding_no_marker() -> Self {
        let rig = Self::new();
        rig.target.holds_no_marker();
        FakeTargetRig {
            marker: false,
            ..rig
        }
    }

    fn next(&self) -> Installation {
        self.installations.set(self.installations.get() + 1);
        let n = self.installations.get();
        let name = InstallationName::new(format!("installation-{n}"));
        self.target
            .credentials(&name, ["AWS_STAGING", "CF_PRODUCTION"]);
        Installation {
            name,
            channel: ChannelId::new(None, ChannelName::new(format!("channel-{n}"))),
            waits: false,
            settings: json!({ "at": format!("place-{n}") }),
        }
    }
}

impl Default for FakeTargetRig {
    fn default() -> Self {
        Self::new()
    }
}

impl Rig for FakeTargetRig {
    fn profile(&self) -> String {
        PROFILE.into()
    }
}

impl TargetRig for FakeTargetRig {
    fn target(&self) -> &dyn Target {
        &self.target
    }

    fn verified(&self, digest: &Digest) -> Verified {
        // The suite stands in the core's place here, which makes a
        // `Verified` after its verify
        // (a-reconciler-verifies-before-every-apply); no profile makes
        // one.
        Verified::new(
            digest.clone(),
            Version::new("1.0.0"),
            "v1.0.0",
            Source::new(Seam::Store, timber_fakes::PROFILE),
        )
    }

    /// The fake answers desired with the head the suite hands it, so the
    /// rig tells it nothing of `head`.
    fn installation(&self, _head: Option<&Digest>) -> Installation {
        self.next()
    }

    /// Where the fake holds no marker, no installation's state can be read,
    /// and the reason is that it holds none.
    fn unreadable_installation(&self) -> (Installation, String) {
        let installation = self.next();
        if !self.marker {
            return (installation, timber_fakes::NO_MARKER.into());
        }
        self.target.unreadable(&installation.name, Self::REASON);
        (installation, Self::REASON.into())
    }

    fn holds_marker(&self) -> bool {
        self.marker
    }

    fn foreign_settings(&self) -> (Installation, String) {
        let mut installation = self.next();
        installation.settings[Self::FOREIGN] = json!("a credential");
        (installation, Self::FOREIGN.into())
    }

    fn output_settings(&self) -> (Installation, Vec<OutputSetting>) {
        let mut installation = self.next();
        installation.settings["files"] = json!(["app-arm64.tar.gz", "app-x64.tar.gz"]);
        installation.settings["archive"] = json!("site.tar.gz");
        let setting = |key: &str, required, names: &[&str]| OutputSetting {
            key: key.into(),
            required,
            names: names.iter().map(|name| OutputName::new(*name)).collect(),
        };
        (
            installation,
            vec![
                setting("archive", false, &["site.tar.gz"]),
                setting("files", true, &["app-arm64.tar.gz", "app-x64.tar.gz"]),
            ],
        )
    }

    fn given(&self, _installation: &Installation) -> Given {
        [
            ("AWS_STAGING", "staging-9a8b7c"),
            ("CF_PRODUCTION", "production-9a8b7c"),
        ]
        .into_iter()
        .fold(Given::none(), |given, (name, value)| {
            given.with(
                CredentialName::of(name).expect("a credential's name"),
                Secret::new(value.as_bytes().to_vec()),
                Fingerprint::new(format!("hmac-sha256:{name}")),
            )
        })
    }

    fn handed(&self) -> Option<BTreeMap<CredentialName, Secret>> {
        Some(self.target.handed())
    }

    fn credentials_given_by(&self) -> Option<String> {
        Some(Self::SERVICE.into())
    }
}

/// The fake trust domain's ledger.
#[derive(Default)]
pub struct FakeDomainRig {
    pub ledger: FakeDomainLedger,
}

impl FakeDomainRig {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Rig for FakeDomainRig {
    fn profile(&self) -> String {
        PROFILE.into()
    }
}

impl DomainRig for FakeDomainRig {
    fn ledger(&self) -> &dyn timber_seams::domain::Ledger {
        &self.ledger
    }

    fn unreachable(&self) -> String {
        let ledger = &self.ledger;
        unreachable(
            |op, f, t| ledger.fault(op, f, t),
            &[DomainOp::Entries, DomainOp::Append],
        )
    }
}

/// The fake keys, whose host holds one ledger: `chuck`'s key registered at
/// entry 1 and `dana`'s at 2, a head of the fake drive store at size 5 at
/// entry 3, and the revocation of `dana`'s key at 4.
pub struct FakeKeysRig {
    pub keys: FakeKeys,
    written: Written,
}

impl FakeKeysRig {
    pub fn new() -> Self {
        let keys = FakeKeys::new(&FakeDriveStore::new());
        let domain = Digest::of(b"the fake ledger's first entry");
        let (chuck, dana) = (
            timber_fakes::person(domain.as_str()),
            timber_fakes::person(Digest::of(b"dana's first key event").as_str()),
        );
        keys.holds(&domain, &chuck, 1);
        keys.holds(&domain, &dana, 2);
        keys.revokes(&domain, &dana.key, 4);
        let place = |number| Place {
            store: "timber".into(),
            drive: "local".into(),
            host: PROFILE.into(),
            number,
        };
        let registered = |member: &timber_seams::Member, entry| Registered {
            key: member.key.clone(),
            principal: member.principal.clone(),
            kind: timber_seams::keys::PrincipalKind::Member,
            entry,
        };
        let written = Written {
            domain,
            stands: registered(&chuck, 1),
            revoked: registered(&dana, 2),
            revocation: Some(4),
            head: 3,
            held: place(5),
            waiting: place(6),
            late: place(7),
        };
        let head = HeldHead {
            entry: written.head,
            size: 5,
            root: timber_fakes::fake_root(5),
            unlisted: None,
        };
        keys.holds_heads(&written.domain, vec![head]);
        FakeKeysRig { keys, written }
    }
}

impl Default for FakeKeysRig {
    fn default() -> Self {
        Self::new()
    }
}

impl Rig for FakeKeysRig {
    fn profile(&self) -> String {
        PROFILE.into()
    }
}

impl KeysRig for FakeKeysRig {
    fn keys(&self) -> &dyn LedgerKeys {
        &self.keys
    }

    fn written(&self) -> Written {
        self.written.clone()
    }
}

/// The fake drive store, its promotions signed by a fake signer as the gate.
pub struct FakeDriveStoreRig {
    pub drive_store: FakeDriveStore,
    gate: FakeSigner,
}

impl FakeDriveStoreRig {
    /// The identity the rig's promotions are signed in.
    pub const GATE: &'static str = "gate";

    pub fn new() -> Self {
        let gate = FakeSigner::new();
        gate.hold(&SignerId::new(Self::GATE));
        FakeDriveStoreRig {
            drive_store: FakeDriveStore::new(),
            gate,
        }
    }
}

impl Default for FakeDriveStoreRig {
    fn default() -> Self {
        Self::new()
    }
}

impl Rig for FakeDriveStoreRig {
    fn profile(&self) -> String {
        PROFILE.into()
    }
}

impl DriveStoreRig for FakeDriveStoreRig {
    fn drive_store(&self) -> &dyn DriveStore {
        &self.drive_store
    }

    fn promotion(&self, channel: &ChannelId, n: u32) -> Envelope {
        let claim = Claim {
            subject: Digest::of(format!("the index {channel} moves to, {n}").as_bytes()),
            kind: ClaimKind::Promotion,
            revision: Revision::new(format!("{n:040x}")),
            build: None,
            body: json!({ "channel": channel, "n": n }),
        };
        self.gate
            .sign(&claim, &SignerId::new(Self::GATE))
            .expect("the gate's identity is at hand")
    }

    fn fork(&self, channel: &ChannelId) -> [Envelope; 2] {
        let (a, b) = (self.promotion(channel, 1), self.promotion(channel, 2));
        self.drive_store.fork(channel, &a, &b);
        [a, b]
    }

    fn unreachable(&self) -> String {
        let drive_store = &self.drive_store;
        unreachable(
            |op, f, t| drive_store.fault(op, f, t),
            &[DriveStoreOp::Append, DriveStoreOp::Chain],
        )
    }

    fn repository(&self) -> timber_seams::RepositoryName {
        timber_seams::RepositoryName {
            owner: "acme".into(),
            name: "app".into(),
        }
    }

    fn record_beside(
        &self,
        repository: &timber_seams::RepositoryName,
        record: &timber_seams::Record,
    ) -> timber_seams::SeamResult<()> {
        self.drive_store.record_beside(repository, record);
        Ok(())
    }

    fn now(&self) -> u64 {
        timber_fakes::NOW
    }
}

/// The fake store, scripted to hold other bytes under the digest of the
/// bytes the store's group puts, so it breaks the store's contract
/// (bytes-are-written-only-under-their-own-digest); it answers as the
/// profile it is named.
pub struct OtherBytesRig {
    pub fakes: Fakes,
    name: String,
}

impl OtherBytesRig {
    /// The bytes it holds under the digest of [`BYTES`].
    pub const OTHER: &'static [u8] = b"other bytes under that digest";

    pub fn named(name: impl Into<String>) -> Self {
        let fakes = Fakes::new();
        fakes.store.corrupt(&Digest::of(BYTES), Self::OTHER);
        OtherBytesRig {
            fakes,
            name: name.into(),
        }
    }
}

impl Rig for OtherBytesRig {
    fn profile(&self) -> String {
        self.name.clone()
    }
}

impl StoreRig for OtherBytesRig {
    fn store(&self) -> &dyn Store {
        &self.fakes.store
    }

    fn another(&self) -> Box<dyn Store> {
        Box::new(FakeStore::new())
    }

    fn unreachable(&self) -> String {
        let store = &self.fakes.store;
        unreachable(|op, f, t| store.fault(op, f, t), &STORE_OPS)
    }

    /// The fake store answers every read from its one state, so a read
    /// shows a move at once.
    fn settles_within(&self) -> Duration {
        Duration::ZERO
    }

    /// The fake store refuses a move unless the name is at the expected
    /// digest.
    fn names_conditional(&self) -> bool {
        true
    }

    fn now(&self) -> u64 {
        self.fakes.store.contents().now()
    }

    fn later(&self) {
        self.fakes.store.clock(self.now() + 1);
    }
}

/// The fakes bound as one binding, a fake signer holding each identity
/// given.
pub struct FakeBindingRig;

impl FakeBindingRig {
    /// The profile its broken store answers as.
    pub const BROKEN: &'static str = "fake, holding other bytes under a digest";

    pub fn new() -> Self {
        FakeBindingRig
    }
}

impl Default for FakeBindingRig {
    fn default() -> Self {
        Self::new()
    }
}

impl Rig for FakeBindingRig {
    fn profile(&self) -> String {
        PROFILE.into()
    }
}

impl BindingRig for FakeBindingRig {
    fn bind(
        &self,
        ecosystems: &[Ecosystem],
        targets: &[TargetProfile],
        signers: &[SignerId],
    ) -> Seams {
        let mut fakes = Fakes::new();
        for ecosystem in ecosystems {
            fakes.projection(ecosystem);
        }
        for profile in targets {
            fakes.target(profile);
        }
        let mut seams = fakes.seams();
        seams.signers = signers
            .iter()
            .map(|id| {
                let signer = FakeSigner::new();
                signer.hold(id);
                Box::new(signer) as Box<dyn Signer>
            })
            .collect();
        seams
    }

    fn broken_store(&self) -> Box<dyn StoreRig> {
        Box::new(OtherBytesRig::named(Self::BROKEN))
    }
}

/// The fake maker, which makes a fake target for the adapter `fly` and,
/// once the rig hands a definition holding a foreign key, refuses `fly`
/// in words naming its table and that key.
pub struct FakeAdaptersRig {
    pub adapters: FakeAdapters,
    pub target: FakeTarget,
}

impl FakeAdaptersRig {
    /// The adapter the rig's definitions are of.
    pub const NAME: &'static str = "fly";

    /// The key the rig's foreign definition holds, which no definition
    /// holds.
    pub const FOREIGN: &'static str = "command";

    /// A fake maker that makes a fake target for [`Self::NAME`].
    pub fn new() -> Self {
        let adapters = FakeAdapters::new();
        let target = FakeTarget::new();
        adapters.makes(&TargetProfile::new(Self::NAME), &target);
        FakeAdaptersRig { adapters, target }
    }
}

impl Default for FakeAdaptersRig {
    fn default() -> Self {
        Self::new()
    }
}

impl Rig for FakeAdaptersRig {
    fn profile(&self) -> String {
        PROFILE.into()
    }
}

impl AdaptersRig for FakeAdaptersRig {
    fn adapters(&self) -> &dyn Adapters {
        &self.adapters
    }

    fn definition(&self) -> (TargetProfile, serde_json::Value) {
        let definition = json!({
            "settings": { "app": {} },
            "apply": [["flyctl", "deploy", "--app", "{{app}}"]],
        });
        (TargetProfile::new(Self::NAME), definition)
    }

    /// The fake reads no definition, so the rig tells it the words it
    /// answers this one with.
    fn foreign_definition(&self) -> (TargetProfile, serde_json::Value, String) {
        let name = TargetProfile::new(Self::NAME);
        let (_, mut definition) = self.definition();
        definition[Self::FOREIGN] = json!("flyctl deploy");
        self.adapters.refuses(
            &name,
            format!(
                "[adapters.{}] holds the key {}, which no definition holds",
                Self::NAME,
                Self::FOREIGN
            ),
        );
        (name, definition, Self::FOREIGN.into())
    }

    fn installation(&self) -> Installation {
        Installation {
            name: InstallationName::new("production"),
            channel: ChannelId::new(Some(ComponentName::new("web")), ChannelName::new("stable")),
            waits: false,
            settings: json!({ "app": "acme-web" }),
        }
    }

    fn verified(&self, digest: &Digest) -> Verified {
        // The suite stands in the core's place here, as the target rig's
        // does (a-reconciler-verifies-before-every-apply).
        Verified::new(
            digest.clone(),
            Version::new("1.0.0"),
            "web-v1.0.0",
            Source::new(Seam::Store, timber_fakes::PROFILE),
        )
    }
}
