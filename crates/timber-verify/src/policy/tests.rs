//! The policy judged from the policy file's text at a revision, with the
//! fragment beneath it, the text and each root file held in memory; the
//! binary's reading of them with git, and the policy seam's contract over
//! the file, are the binary's tests',
//! `crates/timber-command/tests/end_to_end/policy_file.rs`. What these tests hold is what the
//! seam's suite does not ask: who may sign a move of a channel over every
//! file, the given layout, a revision with no file, the givens and a line
//! under one, the installations' words and the keeping time, and each wrong
//! file's answer.

use std::cell::RefCell;

use proptest::prelude::*;

use super::*;
use crate::trust::KEY;
use timber_seams::{Approvers, BuildTask, Component, Ecosystem, Root, VersionRule};

/// A host key's listing, as a policy names one.
const LAPTOP_KEY: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv host@laptop";

/// Two givens held off, laid after the shipped fragment for the tests of
/// a held given: `canary`, auto, prereleases too, and `extended`, manual
/// and bound to stable. The shipped fragment holds none off
/// (a-channel-is-its-component-and-its-name).
const HELD: &str = "\n[channels.canary]\nheld = true\npolicy = \"auto\"\nprereleases = true\n\n\
                    [channels.extended]\nheld = true\npolicy = \"manual\"\npromotes_from = \"stable\"\n";

/// The policy file's text at each revision made, as git answers it, and
/// the text written and not yet committed; and every other file of each
/// revision, by its path, and those written and not yet committed, `acme`'s
/// root at [`ACME`] among them from the first.
pub(super) struct Repo {
    revisions: RefCell<Vec<Option<String>>>,
    written: RefCell<Option<String>>,
    trees: RefCell<Vec<BTreeMap<String, Vec<u8>>>>,
    checkout: RefCell<BTreeMap<String, Vec<u8>>>,
}

impl Repo {
    pub(super) fn new() -> Repo {
        Repo {
            revisions: RefCell::new(Vec::new()),
            written: RefCell::new(None),
            trees: RefCell::new(Vec::new()),
            checkout: RefCell::new(BTreeMap::from([(ACME.to_string(), trusted_root())])),
        }
    }

    /// `bytes` written at `path`, nothing committed.
    fn put(&self, path: &str, bytes: &[u8]) {
        self.checkout
            .borrow_mut()
            .insert(path.to_string(), bytes.to_vec());
    }

    /// The file at `path` in `revision`'s tree, as git answers it.
    fn file(&self, revision: &Revision, path: &str) -> Option<Vec<u8>> {
        let made = usize::from_str_radix(revision.as_str(), 16).unwrap() - 0xc0_0001;
        self.trees.borrow()[made].get(path).cloned()
    }

    /// The policy file written, nothing committed.
    pub(super) fn write(&self, text: &str) {
        *self.written.borrow_mut() = Some(text.to_string());
    }

    /// Everything written, committed; answers the commit.
    fn commit(&self) -> Revision {
        let mut revisions = self.revisions.borrow_mut();
        revisions.push(self.written.borrow().clone());
        self.trees.borrow_mut().push(self.checkout.borrow().clone());
        Revision::new(format!("{:040x}", 0xc0_0000 + revisions.len()))
    }

    /// `text` as the policy file of a new commit.
    pub(super) fn at(&self, text: &str) -> Revision {
        self.write(text);
        self.commit()
    }

    /// The file's text at `revision`, as git answers it.
    fn text(&self, revision: &Revision) -> Option<Vec<u8>> {
        let made = usize::from_str_radix(revision.as_str(), 16).unwrap() - 0xc0_0001;
        self.revisions.borrow()[made]
            .as_ref()
            .map(|text| text.as_bytes().to_vec())
    }

    /// The profile over this repository, with the fragment it ships.
    pub(super) fn policy(&self) -> Judged<'_> {
        self.with_givens(GIVENS)
    }

    /// The profile over this repository with the fragment it ships and
    /// [`HELD`]'s two givens held off.
    fn holding(&self) -> Judged<'_> {
        self.with_givens(&format!("{GIVENS}{HELD}"))
    }

    /// The profile over this repository with the fragment `givens`.
    fn with_givens(&self, givens: &str) -> Judged<'_> {
        Judged {
            repo: self,
            givens: Givens::read(givens),
            older: false,
        }
    }
}

/// The policy file judged at each revision of the repository, as the
/// binary's profile judges the text that git answers.
#[derive(Clone)]
pub(super) struct Judged<'a> {
    repo: &'a Repo,
    givens: SeamResult<Givens>,
    older: bool,
}

impl Judged<'_> {
    fn at(&self, revision: &Revision) -> SeamResult<Parsed> {
        let givens = self.givens.clone()?;
        let text = self.repo.text(revision);
        let read = if self.older {
            Parsed::older
        } else {
            Parsed::new
        };
        read(
            ReadFrom::Revision(revision.clone()),
            givens,
            text,
            &|path| Ok(self.repo.file(revision, path)),
        )
    }
}

impl Policy for Judged<'_> {
    fn policy_for(&self, revision: &Revision, audience: &Audience) -> SeamResult<Required> {
        self.at(revision)?.policy_for(audience)
    }

    fn channels(&self, revision: &Revision) -> SeamResult<PolicyChannels> {
        self.at(revision)?.channels()
    }

    fn installations(&self, revision: &Revision) -> SeamResult<Vec<DeclaredInstallation>> {
        self.at(revision)?.installations()
    }

    fn cache_kept(&self, revision: &Revision) -> SeamResult<Keeping> {
        self.at(revision)?.cache_kept()
    }

    fn declarations(&self, revision: &Revision) -> SeamResult<Declarations> {
        self.at(revision)?.declarations()
    }

    fn signers(&self, revision: &Revision) -> SeamResult<Vec<NamedSigner>> {
        Ok(self.at(revision)?.signers())
    }

    fn domains(&self, revision: &Revision) -> SeamResult<Vec<timber_seams::PinnedDomain>> {
        Ok(self.at(revision)?.domains())
    }

    fn signed_over(&self, revision: &Revision) -> SeamResult<SignedOver> {
        Ok(self.at(revision)?.signed_over())
    }

    /// git's line, which the binary's profile alone reads.
    fn first_counted(&self, revision: &Revision) -> SeamResult<Option<Revision>> {
        unreachable!("the first policy before {revision} asked of the reader")
    }

    fn workflow_action(&self, revision: &Revision) -> SeamResult<Option<ActionCommit>> {
        self.at(revision)?.workflow_action()
    }

    fn secrets(&self, revision: &Revision) -> SeamResult<Option<Secrets>> {
        self.at(revision)?.secrets()
    }

    fn release(&self, revision: &Revision) -> SeamResult<ReleaseBinding> {
        Ok(self.at(revision)?.release())
    }

    fn tools_told(&self, revision: &Revision) -> SeamResult<Vec<ToolTold>> {
        self.at(revision)?.tools_told()
    }

    fn written(&self, revision: &Revision) -> SeamResult<Option<String>> {
        Ok(self.at(revision)?.written().map(str::to_string))
    }

    fn written_for(
        &self,
        revision: &Revision,
        channel: &ChannelId,
        installation: &InstallationName,
    ) -> SeamResult<String> {
        self.at(revision)?.written_for(channel, installation)
    }

    fn older(&self) -> Box<dyn Policy + '_> {
        Box::new(Judged {
            older: true,
            ..self.clone()
        })
    }

    fn unknown_keys(&self, revision: &Revision) -> SeamResult<Vec<UnknownKey>> {
        let at = Judged {
            older: true,
            ..self.clone()
        }
        .at(revision)?;
        at.unknown_keys(revision)
    }

    /// The text written and not committed, read as the binary's profile
    /// reads the working tree's.
    fn workflow(&self) -> SeamResult<WorkflowPolicy> {
        let text = self.repo.written.borrow().clone().map(String::into_bytes);
        Parsed::new(ReadFrom::Checkout, self.givens.clone()?, text, &|path| {
            Ok(self.repo.checkout.borrow().get(path).cloned())
        })?
        .workflow()
    }
}

fn laptop() -> NamedSigner {
    NamedSigner {
        id: SignerId::new("laptop"),
        verified_by: LAPTOP_KEY.into(),
        kinds: vec![ClaimKind::Provenance],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

/// The two signers, the laptop's key and the box's.
fn signers() -> String {
    format!(
        "[signers.laptop]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"provenance\"]\n\n\
         [signers.box]\nssh = \"ssh-ed25519 BBBB\"\nkinds = [\"verdict\"]\nchecks = [\"cli:test\", \"core:test\"]\n\n"
    )
}

/// The box's signer as `signers()` names it.
fn the_box() -> NamedSigner {
    NamedSigner {
        id: SignerId::new("box"),
        verified_by: "ssh-ed25519 BBBB".into(),
        kinds: vec![ClaimKind::Verdict],
        checks: vec![Check::new("cli:test"), Check::new("core:test")],
        root: None,
        installations: None,
        machines: None,
    }
}

/// That `answer` is absent from this profile, naming `audience`.
fn absent(answer: SeamResult<Required>, audience: &str) {
    match answer {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source, source());
            assert!(a.what.contains(audience), "{a:?} names no {audience}");
        }
        other => panic!("answered {other:?}, not absent"),
    }
}

/// A `[[component]]` table with every key the core requires.
pub(super) fn component(name: &str) -> String {
    format!(
        "[[component]]\nname = \"{name}\"\noutputs = []\npaths = [\"{name}/**\"]\nprefix = \"{name}-v\"\n\n"
    )
}

/// `ci`, the signer of main's CI job, which may claim a promotion.
fn ci_table() -> String {
    "[signers.ci]\nssh = \"ssh-ed25519 CCCC\"\nkinds = [\"promotion\"]\n\n".into()
}

fn ci() -> NamedSigner {
    NamedSigner {
        id: SignerId::new("ci"),
        verified_by: "ssh-ed25519 CCCC".into(),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

/// The channel `name` of `component`, or of none.
pub(super) fn id(component: Option<&str>, name: &str) -> ChannelId {
    ChannelId::new(component.map(ComponentName::new), ChannelName::new(name))
}

/// `channel` of `policy`, bound to no channel, coming after no
/// installation and taking no prerelease.
fn declared(channel: ChannelId, policy: PromotionPolicy) -> DeclaredChannel {
    DeclaredChannel {
        channel,
        policy,
        promotes_from: None,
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
        promotes_from: Some(ChannelName::new(to)),
        ..declared
    }
}

/// `declared`, taking prereleases.
fn with_prereleases(declared: DeclaredChannel) -> DeclaredChannel {
    DeclaredChannel {
        prereleases: true,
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

/// The channels in force a policy answers at a revision.
trait Listed {
    fn listed(&self, at: &Revision) -> SeamResult<Vec<DeclaredChannel>>;
}

impl Listed for Judged<'_> {
    fn listed(&self, at: &Revision) -> SeamResult<Vec<DeclaredChannel>> {
        self.channels(at).map(|channels| channels.in_force)
    }
}

/// `channels` sorted as the answer orders them, by name then component.
fn sorted(mut channels: Vec<DeclaredChannel>) -> Vec<DeclaredChannel> {
    channels.sort_by(|a, b| a.channel.cmp(&b.channel));
    channels
}

/// The policy `policy` answers for `channel` at `at`.
fn channel_policy(policy: &Judged, at: &Revision, channel: &ChannelId) -> SeamResult<Required> {
    policy.policy_for(at, &Audience::Channel(channel.clone()))
}

// Who may sign a move of a channel, over every policy file

/// The kinds a generated signer may be let claim.
const KINDS: [ClaimKind; 5] = [
    ClaimKind::Provenance,
    ClaimKind::Promotion,
    ClaimKind::Report,
    ClaimKind::Rebuild,
    ClaimKind::Verdict,
];

/// The kinds a generated line may require; a report is required by an
/// `after` alone.
const REQUIRED: [ClaimKind; 4] = [
    ClaimKind::Provenance,
    ClaimKind::Promotion,
    ClaimKind::Rebuild,
    ClaimKind::Verdict,
];

/// A generated `[signers.<name>]`: its name, the one key that verifies
/// it, and the kinds it may claim; a member where its key is `key`,
/// listed under `acme`, which pins a trust domain.
#[derive(Clone, Debug)]
struct GeneratedSigner {
    name: String,
    key: &'static str,
    kinds: Vec<ClaimKind>,
}

impl GeneratedSigner {
    /// The text its key holds, which the policy hands on whole: a
    /// member's `<principal id>@acme`.
    fn verifier(&self) -> String {
        if self.member() {
            format!("{}@acme", Digest::of(self.name.as_bytes()))
        } else {
            format!("{} of {}", self.key, self.name)
        }
    }

    /// Whether it is a member, listed by `key`.
    fn member(&self) -> bool {
        self.key == KEY
    }

    /// The signer as the policy answers it, a member with `acme`'s domain.
    fn named(&self) -> NamedSigner {
        NamedSigner {
            id: SignerId::new(&self.name),
            verified_by: self.verifier(),
            kinds: self.kinds.clone(),
            checks: vec![],
            root: self.member().then(acme),
            installations: None,
            machines: None,
        }
    }

    fn table(&self) -> String {
        format!(
            "[signers.{}]\n{} = \"{}\"\nkinds = {}\n\n",
            self.name,
            self.key,
            self.verifier(),
            quoted(self.kinds.iter().map(|k| k.name()))
        )
    }
}

/// `items` as a TOML list of strings.
fn quoted<'a>(items: impl IntoIterator<Item = &'a str>) -> String {
    let items: Vec<String> = items.into_iter().map(|i| format!("\"{i}\"")).collect();
    format!("[{}]", items.join(", "))
}

/// One to four signers, `s0` and on, each verified by a key of its own
/// name, a member's `key` among them, and let claim any of [`KINDS`],
/// written in any order.
fn generated_signers() -> impl Strategy<Value = Vec<GeneratedSigner>> {
    prop::collection::vec(
        (
            prop::sample::select(vec!["ssh", "workflow", "kms", KEY]),
            prop::sample::subsequence(KINDS.to_vec(), 0..=KINDS.len()),
        ),
        1..=4,
    )
    .prop_map(|tables| {
        tables
            .into_iter()
            .enumerate()
            .map(|(at, (key, kinds))| GeneratedSigner {
                name: format!("s{at}"),
                key,
                kinds,
            })
            .collect::<Vec<_>>()
    })
    .prop_shuffle()
}

/// The channel a generated line is written under.
#[derive(Clone, Copy, Debug)]
enum Under {
    /// A given channel, `beta` or `stable`; a line under `beta`, an auto
    /// channel, names no approvers, since only a manual channel waits for
    /// an approval.
    Given(&'static str),
    /// `prod`, the channel a manual installation makes, following
    /// `stable`; its approvers are written on the installation.
    Manual,
    /// `eu`, the channel the installation after `us` makes, `us` a manual
    /// installation following `stable`; it names no approvers, since only
    /// a manual installation waits on a yes.
    After,
    /// `edge`, a channel declared by hand.
    Declared,
}

/// A policy file of generated signers with one line under one channel:
/// the claims it requires, each a kind and the signers it names, and the
/// approvers it names, each a team or, wrongly, a signer the file holds;
/// in `lib` of the two
/// components `lib` and `web` where `components`, of none otherwise.
#[derive(Clone, Debug)]
struct Generated {
    signers: Vec<GeneratedSigner>,
    components: bool,
    under: Under,
    require: Vec<(ClaimKind, Vec<String>)>,
    approvers: Option<Vec<String>>,
    /// The soak time `eu`'s installation names, under an `after` alone.
    soak: Option<&'static str>,
}

fn generated() -> impl Strategy<Value = Generated> {
    generated_signers()
        .prop_flat_map(|signers| {
            let names: Vec<String> = signers.iter().map(|s| s.name.clone()).collect();
            let entry = (
                prop::sample::select(REQUIRED.to_vec()),
                prop::sample::subsequence(names.clone(), 0..=names.len()),
            );
            (
                Just(signers),
                any::<bool>(),
                prop_oneof![
                    Just(Under::Given("beta")),
                    Just(Under::Given("stable")),
                    Just(Under::Manual),
                    Just(Under::After),
                    Just(Under::Declared),
                ],
                prop::collection::vec(entry, 0..=2),
                prop::option::of(prop::collection::vec(
                    prop_oneof![
                        3 => "@[a-z][a-z0-9-]{0,5}".prop_map(String::from),
                        1 => prop::sample::select(names.clone()),
                    ],
                    1..=3,
                )),
                prop::option::of(prop::sample::select(vec!["45m", "1h", "2d"])),
            )
        })
        .prop_map(
            |(signers, components, under, require, approvers, soak)| Generated {
                approvers: approvers
                    .filter(|_| !matches!(under, Under::After | Under::Given("beta"))),
                soak: soak.filter(|_| matches!(under, Under::After)),
                signers,
                components,
                under,
                require,
            },
        )
}

impl Generated {
    /// The component the line is under, `lib` where components are
    /// declared.
    fn component(&self) -> Option<&'static str> {
        self.components.then_some("lib")
    }

    /// The channel the line is under.
    fn channel(&self) -> ChannelId {
        let name = match self.under {
            Under::Given(name) => name,
            Under::Manual => "prod",
            Under::After => "eu",
            Under::Declared => "edge",
        };
        id(self.component(), name)
    }

    fn signer(&self, name: &str) -> &GeneratedSigner {
        self.signers.iter().find(|s| s.name == name).unwrap()
    }

    /// Every signer the file lets claim `kind`, by name.
    fn may_claim(&self, kind: ClaimKind) -> Vec<NamedSigner> {
        let mut named: Vec<NamedSigner> = self
            .signers
            .iter()
            .filter(|s| s.kinds.contains(&kind))
            .map(GeneratedSigner::named)
            .collect();
        named.sort_by(|a, b| a.id.cmp(&b.id));
        named
    }

    /// Every signer but a member the file lets claim a promotion, by
    /// name: a member promotes nothing.
    fn promoters(&self) -> Vec<NamedSigner> {
        let mut promoters = self.may_claim(ClaimKind::Promotion);
        promoters.retain(|s| s.root.is_none());
        promoters
    }

    /// Every member the file lets claim a promotion, by name.
    fn members(&self) -> Vec<NamedSigner> {
        let mut members = self.may_claim(ClaimKind::Promotion);
        members.retain(|s| s.root.is_some());
        members
    }

    /// The claims the line requires as the policy answers them, each
    /// asked of the artifacts its kind is asked of: a build's claims of a
    /// built artifact alone, since a rendered artifact has no build.
    fn claims(&self) -> Vec<RequiredClaim> {
        self.require
            .iter()
            .map(|(kind, signers)| RequiredClaim {
                kind: *kind,
                check: None,
                installation: None,
                suite: None,
                soak_time: None,
                signers: signers.iter().map(|s| self.signer(s).named()).collect(),
                asked_of: match kind {
                    ClaimKind::Rebuild | ClaimKind::Verdict => AskedOf::Built,
                    _ => AskedOf::Every,
                },
            })
            .collect()
    }

    /// The policy file, with the line where `line` and without it
    /// otherwise.
    fn file(&self, line: bool) -> String {
        let mut text = String::new();
        if self.components {
            text.push_str(&component("lib"));
            text.push_str(&component("web"));
        }
        if self.signers.iter().any(GeneratedSigner::member) {
            text.push_str(&acme_pinned());
        }
        for signer in &self.signers {
            text.push_str(&signer.table());
        }
        let scope = if self.components { "lib." } else { "" };
        let approvers = match (&self.approvers, line) {
            (Some(names), true) => {
                format!("approvers = {}\n", quoted(names.iter().map(String::as_str)))
            }
            _ => String::new(),
        };
        match self.under {
            Under::Manual => text.push_str(&format!(
                "[installations.{scope}prod]\nchannel = \"stable\"\npolicy = \"manual\"\n{approvers}\n"
            )),
            Under::After => {
                let soak = self
                    .soak
                    .map(|time| format!("soak_time = \"{time}\"\n"))
                    .unwrap_or_default();
                text.push_str(&format!(
                    "[installations.{scope}us]\nchannel = \"stable\"\npolicy = \"manual\"\n\n\
                     [installations.{scope}eu]\nchannel = \"stable\"\nafter = [\"us\"]\n{soak}\n"
                ));
            }
            Under::Given(_) | Under::Declared => {}
        }
        if line {
            let entries: Vec<String> = self
                .require
                .iter()
                .map(|(kind, signers)| {
                    format!(
                        "{{ kind = \"{}\", signers = {} }}",
                        kind.name(),
                        quoted(signers.iter().map(String::as_str))
                    )
                })
                .collect();
            let approvers = match self.under {
                Under::Manual => "",
                _ => &approvers,
            };
            // A channel declared by hand is manual, so its approvers
            // mean something.
            let policy = match self.under {
                Under::Declared => "policy = \"manual\"\n",
                _ => "",
            };
            text.push_str(&format!(
                "[channels.{scope}{}]\nrequire = [{}]\n{policy}{approvers}\n",
                self.channel().name,
                entries.join(", ")
            ));
        }
        text
    }
}

proptest! {
    /// A line under a channel narrows who may sign a move of it, or adds
    /// a claim that its versions must carry, and never widens who signs
    /// (a-channels-line-narrows-who-asks-and-never-widens-who-signs,
    /// a-channel-move-is-signed-by-whoever-makes-it), whatever signers
    /// the file holds and whatever the line names: a given or made
    /// channel is promoted by every signer but a member the file lets
    /// claim a promotion, as with no line; one declared by hand by those
    /// of them its line names; its approvers are the teams it names, and
    /// where it names none every member that may claim a promotion signs a
    /// person's move, and a line naming an approver that is no team is
    /// unreadable, since a file names a gate's approvers as teams and never
    /// a person (every-gate-names-its-approvers-as-members), and a member
    /// promotes nothing (only-the-gate-accepts-or-promotes); the
    /// line's claims are the channel's, beside a report of each
    /// installation an `after` names, a soak for its soak time where its
    /// installation names one, by every signer that may claim one
    /// (a-claim-counts-only-through-a-signer-the-policy-names); and no
    /// channel moves otherwise, nor is any other channel's policy
    /// changed, the line being its channel's alone.
    #[test]
    fn a_line_under_a_channel_narrows_who_signs_its_move_and_never_widens_it(file in generated()) {
        let repo = Repo::new();
        let with = repo.at(&file.file(true));
        let without = repo.at(&file.file(false));
        let policy = repo.policy();
        let channel = file.channel();
        let answer = channel_policy(&policy, &with, &channel);
        let promoters = file.promoters();
        let refused = file
            .approvers
            .iter()
            .flatten()
            .any(|name| Team::parse(name).is_none());
        if refused {
            prop_assert!(
                matches!(answer, Err(SeamError::Unreadable(_))),
                "an approver that is no team was answered: {answer:?}"
            );
            prop_assert!(policy.channels(&with).is_err());
            return Ok(());
        }
        let answer = answer.unwrap();
        let approvers = answer.approvers().expect("a channel's policy answers its approvers");
        for signer in answer.promoted_by().iter().chain(approvers.signers()) {
            prop_assert!(
                signer.kinds.contains(&ClaimKind::Promotion),
                "{} signs a move of {channel} and may claim no promotion",
                signer.id
            );
        }
        prop_assert!(answer.promoted_by().iter().all(|s| s.root.is_none()), "a member promotes {channel}");
        prop_assert!(approvers.signers().iter().all(|s| s.root.is_some()), "an approver of {channel} is no member");
        match &file.approvers {
            Some(names) => prop_assert_eq!(
                approvers,
                &Approvers::Named(names.iter().map(Team::new).collect())
            ),
            None => prop_assert_eq!(approvers, &Approvers::NoneNamed(file.members())),
        }
        let mut claims = file.claims();
        if let Under::Declared = file.under {
            let named: Vec<&NamedSigner> = answer.claims().iter().flat_map(|c| &c.signers).collect();
            let mut by: Vec<NamedSigner> = Vec::new();
            for signer in named {
                if signer.kinds.contains(&ClaimKind::Promotion)
                    && signer.root.is_none()
                    && !by.contains(signer)
                {
                    by.push(signer.clone());
                }
            }
            prop_assert_eq!(answer.promoted_by(), by.as_slice());
            prop_assert_eq!(answer.claims(), claims.as_slice());
            prop_assert_eq!(answer.promotes_from(), None);
        } else {
            let before = channel_policy(&policy, &without, &channel).unwrap();
            prop_assert_eq!(answer.promoted_by(), promoters.as_slice());
            prop_assert_eq!(answer.promoted_by(), before.promoted_by());
            prop_assert_eq!(answer.promotes_from(), before.promotes_from());
            if let Under::After = file.under {
                claims.push(RequiredClaim { suite: None,
                    soak_time: file.soak.map(|time| SoakTime::parse(time).unwrap()),
                    kind: ClaimKind::Report,
                    check: None,
                    installation: Some(InstallationName::new("us")),
                    signers: file.may_claim(ClaimKind::Report),
                    asked_of: AskedOf::Every,
                });
            }
            prop_assert_eq!(answer.claims(), claims.as_slice());
        }
        let listed = policy.listed(&with).unwrap();
        if let Under::After = file.under {
            let eu = listed.iter().find(|c| c.channel == channel).unwrap();
            prop_assert_eq!(eu.soak_time.as_ref().map(SoakTime::as_str), file.soak);
            prop_assert_eq!(eu.moves_on_requirements(), file.soak.is_some());
        }
        let mut before = policy.listed(&without).unwrap();
        if let Under::Declared = file.under {
            before = sorted([before, vec![manual(channel.clone())]].concat());
        }
        prop_assert_eq!(&listed, &before);
        for other in listed.iter().filter(|c| c.channel != channel) {
            prop_assert_eq!(
                channel_policy(&policy, &with, &other.channel),
                channel_policy(&policy, &without, &other.channel),
                "the line under {} changed {}'s policy", channel, other.channel
            );
        }
    }

    /// A file with no `[layout]` answers for a layout the given policy,
    /// marked so: a promotion by every signer the file lets claim one, in
    /// the file's order, and by no other, so a consumer counts a
    /// promotion through no signer the file does not let make one, and
    /// every signer the file names, in its order
    /// (a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim,
    /// the-host-binds-its-seams-in-one-file).
    #[test]
    fn the_given_layout_counts_a_promotion_by_each_signer_that_may_claim_one(signers in generated_signers()) {
        let repo = Repo::new();
        let text: String = acme_pinned()
            + &signers.iter().map(GeneratedSigner::table).collect::<String>();
        let at = repo.at(&text);
        let written: Vec<NamedSigner> = signers.iter().map(GeneratedSigner::named).collect();
        prop_assert_eq!(
            repo.policy().policy_for(&at, &Audience::Layout),
            Ok(Required::Layout {
                claims: vec![RequiredClaim { suite: None, soak_time: None,
                    kind: ClaimKind::Promotion,
                    check: None,
                    installation: None,
                    signers: written
                        .iter()
                        .filter(|s| s.kinds.contains(&ClaimKind::Promotion))
                        .cloned()
                        .collect(),
                    asked_of: AskedOf::Every,
                }],
                given: true,
                signers: written,
            })
        );
    }
}

// What a revision answers

/// A revision with no policy file is absent for acceptance and for a
/// layout, and answers the shipped fragment for the rest: `beta` auto,
/// taking releases alone, and `stable` manual and bound to it, none held
/// off, moved by no signer; no installation; thirty days' keeping,
/// given; and the one component under the given rule, naming the file the
/// revision lacks.
#[test]
fn a_revision_with_no_file_answers_the_givens_alone() {
    let repo = Repo::new();
    let none = repo.commit();
    let policy = repo.policy();
    absent(
        policy.policy_for(&none, &Audience::Acceptance),
        "acceptance",
    );
    absent(policy.policy_for(&none, &Audience::Layout), "layout");
    assert_eq!(
        policy.channels(&none),
        Ok(PolicyChannels {
            in_force: givens(None),
            held: vec![],
            patterns: vec![],
        })
    );
    assert_eq!(
        channel_policy(&policy, &none, &id(None, "stable")),
        Ok(Required::Channel {
            claims: vec![],
            promotes_from: Some(ChannelName::new("beta")),
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![]),
        })
    );
    assert_eq!(policy.installations(&none), Ok(vec![]));
    assert_eq!(
        policy.cache_kept(&none),
        Ok(Keeping {
            seconds: THIRTY_DAYS,
            given: true
        })
    );
    assert_eq!(
        policy.declarations(&none),
        Ok(Declarations {
            lacks: Some(".config/timber.toml".into()),
            ..Declarations::one_component()
        })
    );
}

/// A revision whose tree holds the policy file names no file it lacks,
/// whether the file declares a component or none.
#[test]
fn a_revision_with_a_file_names_no_file_it_lacks() {
    let repo = Repo::new();
    for text in [
        "",
        "[[component]]\nname = \"lib\"\noutputs = []\npaths = [\"lib/**\"]\nprefix = \"lib-v\"\n",
    ] {
        let at = repo.at(text);
        assert_eq!(
            repo.policy().declarations(&at).map(|d| d.lacks),
            Ok(None),
            "{text:?}"
        );
    }
}

/// A `[layout]` written is answered as written, not marked given, with
/// nothing of the given beneath it, each claim asked of every artifact,
/// since a layout holds one ecosystem's artifact and judges none by how it
/// was made, and every signer the file names, in its order.
#[test]
fn a_layout_line_written_is_answered_with_nothing_of_the_given_beneath_it() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[layout]\nrequire = [\n  {{ kind = \"provenance\", signers = [\"laptop\"] }},\n  \
         {{ kind = \"verdict\", check = \"cli:test\", signers = [\"box\"] }},\n]\n",
        signers(),
        ci_table(),
    ));
    assert_eq!(
        repo.policy().policy_for(&at, &Audience::Layout),
        Ok(Required::Layout {
            claims: vec![
                RequiredClaim {
                    kind: ClaimKind::Provenance,
                    check: None,
                    installation: None,
                    suite: None,
                    soak_time: None,
                    signers: vec![laptop()],
                    asked_of: AskedOf::Every,
                },
                RequiredClaim {
                    kind: ClaimKind::Verdict,
                    check: Some(Check::new("cli:test")),
                    installation: None,
                    suite: None,
                    soak_time: None,
                    signers: vec![the_box()],
                    asked_of: AskedOf::Every,
                },
            ],
            given: false,
            signers: vec![laptop(), the_box(), ci()],
        })
    );
}

// Requirement: `[upstream]` lists the claims a public package requires

/// `ci` listed by its key, may claim `kinds`.
fn ci_claiming(kinds: &[ClaimKind]) -> NamedSigner {
    NamedSigner {
        kinds: kinds.to_vec(),
        ..ci()
    }
}

/// `ci`'s table, may claim `kinds`, as the file writes it.
fn ci_table_claiming(kinds: &[&str]) -> String {
    let kinds: Vec<String> = kinds.iter().map(|k| format!("\"{k}\"")).collect();
    format!(
        "[signers.ci]\nssh = \"ssh-ed25519 CCCC\"\nkinds = [{}]\n\n",
        kinds.join(", ")
    )
}

/// A fetch asked of the package's artifact, by `signers`.
fn a_fetch_by(signers: Vec<NamedSigner>) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Fetch,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers,
        asked_of: AskedOf::Every,
    }
}

/// `[upstream]` requiring a fetch by `ci`, who may claim one, is answered
/// as written, that fetch alone asked of the package's artifact, not
/// marked as given
/// (timber-reads-public-packages-through-a-pull-through-cache).
#[test]
fn an_upstream_line_requires_a_fetch_by_ci() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[upstream]\nrequire = [{{ kind = \"fetch\", signers = [\"ci\"] }}]\n",
        ci_table_claiming(&["fetch"]),
    ));
    let ci = ci_claiming(&[ClaimKind::Fetch]);
    assert_eq!(
        repo.policy().policy_for(&at, &Audience::Upstream),
        Ok(Required::Upstream {
            claims: vec![a_fetch_by(vec![ci.clone()])],
            given: false,
            signers: vec![ci],
        })
    );
}

// Requirement: The given policy for upstream packages requires a fetch

/// A file writing no `[upstream]` answers the given: one fetch by every
/// signer it lets claim one, in the file's order, marked as given.
#[test]
fn no_upstream_line_gives_a_fetch_by_each_signer_that_may_claim_one() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[signers.relay]\nssh = \"ssh-ed25519 RRRR\"\nkinds = [\"fetch\"]\n",
        ci_table_claiming(&["promotion", "fetch"]),
        signers(),
    ));
    let ci = ci_claiming(&[ClaimKind::Promotion, ClaimKind::Fetch]);
    let relay = NamedSigner {
        id: SignerId::new("relay"),
        verified_by: "ssh-ed25519 RRRR".into(),
        kinds: vec![ClaimKind::Fetch],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    };
    assert_eq!(
        repo.policy().policy_for(&at, &Audience::Upstream),
        Ok(Required::Upstream {
            claims: vec![a_fetch_by(vec![ci.clone(), relay.clone()])],
            given: true,
            signers: vec![ci, laptop(), the_box(), relay],
        })
    );
}

/// A file letting no signer claim a fetch, and writing no `[upstream]`,
/// answers a fetch naming no signer, marked as given, never absent and
/// never unreadable; a revision with no policy file answers absent naming
/// the audience, as for a layout.
#[test]
fn no_upstream_line_and_no_fetching_signer_gives_a_fetch_naming_no_signer() {
    let repo = Repo::new();
    let at = repo.at(&ci_table_claiming(&["promotion"]));
    assert_eq!(
        repo.policy().policy_for(&at, &Audience::Upstream),
        Ok(Required::Upstream {
            claims: vec![a_fetch_by(vec![])],
            given: true,
            signers: vec![ci()],
        })
    );
    let empty = Repo::new();
    let none = empty.commit();
    absent(
        empty.policy().policy_for(&none, &Audience::Upstream),
        "upstream packages",
    );
}

// Requirement: The policy for upstream packages carries the file's signers

/// The policy for upstream packages, written or given, carries every
/// signer `[signers]` names, in the file's order, each with its verifier
/// and the kinds the file lets it claim.
#[test]
fn an_upstream_policy_carries_the_files_signers() {
    let repo = Repo::new();
    let tables = format!(
        "{}[signers.laptop]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"provenance\"]\n\n",
        ci_table_claiming(&["fetch"]),
    );
    let upstream = "[upstream]\nrequire = [{ kind = \"fetch\", signers = [\"ci\"] }]\n";
    for text in [tables.clone(), format!("{tables}{upstream}")] {
        let at = repo.at(&text);
        let answer = repo.policy().policy_for(&at, &Audience::Upstream).unwrap();
        let Required::Upstream { signers, .. } = answer else {
            panic!("the policy for upstream packages answered {answer:?}");
        };
        assert_eq!(
            signers,
            vec![ci_claiming(&[ClaimKind::Fetch]), laptop()],
            "{text}"
        );
    }
}

// Requirement: fetch is a kind a signer may claim

/// `[signers.box]` naming `kinds = ["fetch"]` lets `box` claim a fetch
/// and nothing else, and a policy requiring a fetch names it as a signer
/// that may claim one.
#[test]
fn a_signer_may_claim_a_fetch() {
    let repo = Repo::new();
    let at = repo.at(
        "[signers.box]\nssh = \"ssh-ed25519 BBBB\"\nkinds = [\"fetch\"]\n\n\
         [upstream]\nrequire = [{ kind = \"fetch\", signers = [\"box\"] }]\n",
    );
    let answer = repo.policy().policy_for(&at, &Audience::Upstream).unwrap();
    let [fetch] = answer.claims() else {
        panic!("the policy for upstream packages answered {answer:?}");
    };
    let [signer] = fetch.signers.as_slice() else {
        panic!("the fetch names {:?}", fetch.signers);
    };
    assert_eq!(
        (signer.id.as_str(), signer.kinds.as_slice()),
        ("box", [ClaimKind::Fetch].as_slice())
    );
}

/// A line under a given that writes how it moves replaces the
/// fragment's key, keeping its other keys: `beta` taking prereleases, and
/// `stable` rebound to a channel declared by hand, which is auto where its
/// table writes no `policy`
/// (a-channel-is-its-component-and-its-name).
#[test]
fn a_line_under_a_given_changes_how_it_moves() {
    let repo = Repo::new();
    for (line, moved) in [
        (
            "[channels.beta]\nprereleases = true\n",
            vec![
                with_prereleases(auto(id(None, "beta"))),
                bound(manual(id(None, "stable")), "beta"),
            ],
        ),
        (
            "[channels.edge]\nrequire = []\n\n[channels.stable]\npromotes_from = \"edge\"\n",
            vec![
                auto(id(None, "beta")),
                auto(id(None, "edge")),
                bound(manual(id(None, "stable")), "edge"),
            ],
        ),
    ] {
        let at = repo.at(line);
        assert_eq!(repo.policy().listed(&at), Ok(moved), "{line}");
    }
}

// Requirement: A key the repository writes replaces the fragment's

/// Each key the repository writes under a given replaces the fragment's
/// alone: `stable` made auto stays bound to `beta`, so it moves at each
/// `timber follow` that moves `beta`, and `beta` made manual is bound to
/// no channel
/// (every-tools-policy-spells-a-gate-with-require-policy-and-approvers).
#[test]
fn a_key_the_repository_writes_replaces_the_fragments_alone() {
    let repo = Repo::new();
    for (line, moved) in [
        (
            "[channels.stable]\npolicy = \"auto\"\n",
            vec![
                auto(id(None, "beta")),
                bound(auto(id(None, "stable")), "beta"),
            ],
        ),
        (
            "[channels.beta]\npolicy = \"manual\"\n",
            vec![
                manual(id(None, "beta")),
                bound(manual(id(None, "stable")), "beta"),
            ],
        ),
    ] {
        let at = repo.at(line);
        assert_eq!(repo.policy().listed(&at), Ok(moved), "{line}");
    }
}

/// A held given, auto and taking prereleases, that the repository binds
/// is read auto and bound with no prereleases, the fragment's left out;
/// and where the repository writes its own `prereleases` beside
/// `promotes_from`, its table is unreadable naming the table and the key (37,
/// C.10).
#[test]
fn a_given_the_repository_binds_takes_no_prereleases_of_the_fragments() {
    let repo = Repo::new();
    let at = repo.at("[channels.canary]\npromotes_from = \"beta\"\n");
    let listed = repo.holding().listed(&at);
    let mut in_force = givens(None);
    in_force.push(bound(auto(id(None, "canary")), "beta"));
    assert_eq!(listed, Ok(sorted(in_force)));

    for line in [
        "[channels.canary]\npromotes_from = \"beta\"\nprereleases = true\n",
        "[channels.next]\npromotes_from = \"beta\"\nprereleases = true\n",
    ] {
        let at = repo.at(line);
        let Err(SeamError::Unreadable(u)) = repo.holding().channels(&at) else {
            panic!("{line} was read");
        };
        let said = u.said.unwrap_or_default();
        let table = line.lines().next().unwrap();
        assert!(
            said.starts_with(&format!("{table} names prereleases,")),
            "{line}: {said}"
        );
    }
}

// Requirement: The profile lists the channels the file declares

/// Two components' channels, each with its component and its gate, by
/// name and then component: each component's givens, `edge` of `web`
/// auto and `next` of `lib` manual and bound to `beta`
/// (a-channel-is-its-component-and-its-name).
#[test]
fn two_components_channels_are_listed_by_name_then_component() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.lib.next]\npromotes_from = \"beta\"\npolicy = \"manual\"\n\n\
         [channels.web.edge]\npolicy = \"auto\"\n",
        component("lib"),
        component("web"),
    ));
    let mut in_force = [givens(Some("lib")), givens(Some("web"))].concat();
    in_force.push(auto(id(Some("web"), "edge")));
    in_force.push(bound(manual(id(Some("lib"), "next")), "beta"));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(in_force)));
}

// Requirement: How a declared channel moves is read from its table

/// A hand-declared channel's table is read in the gate's words: its
/// `policy`, `auto` where it writes none, its binding where it names
/// `promotes_from`, and its prereleases where it is auto and bound to none
/// (every-tools-policy-spells-a-gate-with-require-policy-and-approvers,
/// a-channel-is-its-component-and-its-name).
#[test]
fn a_hand_declared_channel_is_read_in_the_gates_words() {
    let repo = Repo::new();
    for (line, channel) in [
        (
            "[channels.edge]\npolicy = \"auto\"\n",
            auto(id(None, "edge")),
        ),
        ("[channels.edge]\nrequire = []\n", auto(id(None, "edge"))),
        (
            "[channels.edge]\npolicy = \"manual\"\n",
            manual(id(None, "edge")),
        ),
        (
            "[channels.next]\npolicy = \"manual\"\npromotes_from = \"beta\"\n",
            bound(manual(id(None, "next")), "beta"),
        ),
        (
            "[channels.next]\npromotes_from = \"beta\"\n",
            bound(auto(id(None, "next")), "beta"),
        ),
        (
            "[channels.edge]\npolicy = \"auto\"\nprereleases = true\n",
            with_prereleases(auto(id(None, "edge"))),
        ),
    ] {
        let at = repo.at(line);
        let mut in_force = givens(None);
        in_force.push(channel);
        assert_eq!(repo.policy().listed(&at), Ok(sorted(in_force)), "{line}");
    }
}

/// The words the channels at the file `line` are unreadable with, and
/// those of the policy for `channel` there.
fn unreadable_with(line: &str, channel: &str) -> (String, String) {
    let repo = Repo::new();
    let at = repo.at(line);
    let said = |answer: SeamError| match answer {
        SeamError::Unreadable(u) => u.said.unwrap_or_default(),
        other => panic!("{line} was answered {other:?}, not unreadable"),
    };
    (
        said(repo.policy().channels(&at).map(drop).unwrap_err()),
        said(
            channel_policy(&repo.policy(), &at, &id(None, channel))
                .map(drop)
                .unwrap_err(),
        ),
    )
}

/// A policy word other than `auto` or `manual` is unreadable naming the
/// table and the word (every-tools-policy-spells-a-gate-with-require-policy-and-approvers).
#[test]
fn a_policy_word_there_is_not_is_unreadable() {
    let (channels, policy) = unreadable_with("[channels.edge]\npolicy = \"sometimes\"\n", "edge");
    assert!(
        channels.starts_with("[channels.edge] names the policy sometimes,"),
        "{channels}"
    );
    assert_eq!(policy, channels);
}

// Requirement: A following channel's prereleases are read from its table

/// `prereleases` is read on an auto channel bound to none alone: on a
/// bound given, on a manual channel bound to none and on an auto channel
/// bound to another it is unreadable naming the table and the key (37,
/// C.10).
#[test]
fn prereleases_on_a_channel_that_takes_no_publish_of_its_own_is_unreadable() {
    for (line, table) in [
        (
            "[channels.stable]\nprereleases = true\n",
            "[channels.stable]",
        ),
        (
            "[channels.edge]\npolicy = \"manual\"\nprereleases = true\n",
            "[channels.edge]",
        ),
        (
            "[channels.next]\npromotes_from = \"beta\"\npolicy = \"auto\"\nprereleases = true\n",
            "[channels.next]",
        ),
    ] {
        let (channels, _) = unreadable_with(line, "beta");
        assert!(
            channels.starts_with(&format!("{table} names prereleases,")),
            "{line}: {channels}"
        );
    }
}

// Requirement: approvers under an auto channel is unreadable

/// `[signers.ci]` a workflow that may claim a promotion, and `chuck` and
/// `dana`, members under `acme` that may claim one.
fn ci_chuck_and_dana() -> String {
    format!(
        "{}{}[signers.dana]\nkey = \"sha256:9d1a0a2585dc7406589a3724f0027811506e0f133726303a15d6779d532a2573@acme\"\nkinds = [\"promotion\"]\n\n",
        ci_table(),
        chuck_under_acme()
    )
}

/// `approvers` under `beta`, auto as given, and under `stable` made auto
/// by its line, is unreadable naming the table and the key and saying
/// that only a manual channel waits for an approval
/// (every-tools-policy-spells-a-gate-with-require-policy-and-approvers).
#[test]
fn approvers_under_an_auto_channel_are_unreadable() {
    for (line, channel) in [
        ("[channels.beta]\napprovers = [\"@release\"]\n", "beta"),
        (
            "[channels.stable]\npolicy = \"auto\"\napprovers = [\"@release\"]\n",
            "stable",
        ),
    ] {
        let (channels, policy) =
            unreadable_with(&format!("{}{line}", ci_chuck_and_dana()), channel);
        assert!(
            channels.starts_with(&format!(
                "[channels.{channel}] names approvers, and only a manual channel waits for an approval"
            )),
            "{line}: {channels}"
        );
        assert_eq!(policy, channels, "{line}");
    }
}

// Requirement: approvers names who may ask

/// The policy for `beta`, auto with no line, names no approvers, and
/// `chuck` and `dana`, the members that may claim a promotion, as who may
/// sign a person's move of it, the way a wrong move is undone (34); its
/// promoters are `ci` alone
/// (a-channel-move-is-signed-by-whoever-makes-it).
#[test]
fn an_auto_channels_person_move_is_signed_by_any_member() {
    let repo = Repo::new();
    let at = repo.at(&ci_chuck_and_dana());
    let dana = NamedSigner {
        id: SignerId::new("dana"),
        verified_by: "sha256:9d1a0a2585dc7406589a3724f0027811506e0f133726303a15d6779d532a2573@acme"
            .into(),
        ..chuck()
    };
    assert_eq!(
        channel_policy(&repo.policy(), &at, &id(None, "beta")),
        Ok(Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![ci()],
            approvers: Approvers::NoneNamed(vec![chuck(), dana]),
        })
    );
}

// Requirement: The given channels the fragment holds

/// The shipped fragment parses, declares `beta` auto with releases alone
/// and `stable` manual and bound to `beta`, gives thirty days' keeping,
/// and holds no channel off
/// (beta-takes-each-landing-and-stable-waits-where-others-take-it).
#[test]
fn the_shipped_fragment_gives_beta_auto_and_stable_manual() {
    let shipped = Givens::read(GIVENS).unwrap();
    assert_eq!(shipped.expire_after, Some(THIRTY_DAYS));
    assert!(shipped.channels.keys().all(|name| !shipped.holds_off(name)));
    let repo = Repo::new();
    let none = repo.commit();
    let at = repo.at("[acceptance]\nrequire = []\n");
    for revision in [none, at] {
        assert_eq!(
            repo.policy().channels(&revision),
            Ok(PolicyChannels {
                in_force: givens(None),
                held: vec![],
                patterns: vec![],
            })
        );
    }
}

/// A given the fragment holds off is in force only in the component whose
/// table the file writes, an empty table switching it on, moving as the
/// fragment says and promoted as a given; elsewhere it is no channel, and
/// the channels answer it held off with the line that switches it on
/// (a-channel-is-its-component-and-its-name).
#[test]
fn a_held_given_is_in_force_only_where_its_table_is_written() {
    let repo = Repo::new();
    let policy = repo.holding();
    let at = repo.at(&format!(
        "{}{}{}[channels.lib.canary]\n",
        component("lib"),
        component("web"),
        ci_table()
    ));
    let held = |channel: DeclaredChannel, switch: &str| HeldChannel {
        channel,
        switch: switch.into(),
    };
    let canary = |component: &str| with_prereleases(auto(id(Some(component), "canary")));
    let mut in_force = [givens(Some("lib")), givens(Some("web"))].concat();
    in_force.push(canary("lib"));
    assert_eq!(
        policy.channels(&at),
        Ok(PolicyChannels {
            in_force: sorted(in_force),
            held: vec![
                held(canary("web"), "[channels.web.canary]"),
                held(
                    bound(manual(id(Some("lib"), "extended")), "stable"),
                    "[channels.lib.extended]"
                ),
                held(
                    bound(manual(id(Some("web"), "extended")), "stable"),
                    "[channels.web.extended]"
                ),
            ],
            patterns: vec![],
        })
    );
    assert_eq!(
        channel_policy(&policy, &at, &id(Some("lib"), "canary")),
        Ok(Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![ci()],
            approvers: Approvers::NoneNamed(vec![]),
        })
    );
    absent(
        channel_policy(&policy, &at, &id(Some("web"), "canary")),
        "the channel web/canary",
    );
}

// Requirement: A channel pattern names the branches whose merges move it

/// The channel pattern `name` of `component`, naming `branches`.
fn pattern(component: Option<&str>, name: &str, branches: &str) -> ChannelPattern {
    ChannelPattern {
        component: component.map(ComponentName::new),
        name: name.into(),
        branches: BranchPattern::new(branches),
    }
}

/// `[channels."alpha/*"]` naming `bolt/*` in a file of no component is
/// the pattern `alpha/*`, its `prereleases` unread, and no channel
/// `alpha/*` (each-bolt-moves-an-alpha-channel-of-its-own).
#[test]
fn channel_pattern_for_each_bolt() {
    let repo = Repo::new();
    let at = repo.at("[channels.\"alpha/*\"]\nbranches = \"bolt/*\"\nprereleases = true\n");
    let channels = repo.policy().channels(&at).unwrap();
    assert_eq!(channels.patterns, vec![pattern(None, "alpha/*", "bolt/*")]);
    assert!(
        channels
            .in_force
            .iter()
            .chain(channels.held.iter().map(|h| &h.channel))
            .all(|c| c.channel.name.as_str() != "alpha/*"),
        "{channels:?}"
    );
    assert_eq!(channels.patterns[0].branches.prefix(), "bolt");
}

/// `[channels.site."alpha/*"]` where `site` and `api` are declared is the
/// pattern `alpha/*` of `site`, and `api` has none
/// (each-bolt-moves-an-alpha-channel-of-its-own,
/// a-channel-is-its-component-and-its-name).
#[test]
fn channel_pattern_of_a_component() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.site.\"alpha/*\"]\nbranches = \"bolt/*\"\n",
        component("site"),
        component("api"),
    ));
    let channels = repo.policy().channels(&at).unwrap();
    assert_eq!(
        channels.patterns,
        vec![pattern(Some("site"), "alpha/*", "bolt/*")]
    );
    assert_eq!(
        channels.in_force,
        sorted([givens(Some("site")), givens(Some("api"))].concat())
    );
}

// Requirement: A channel pattern is no channel in force

/// A file whose one channel table is the pattern `alpha/*` has `beta`
/// and `stable` in force, holds no given off, and carries `alpha/*`
/// alone among its patterns; patterns of two components and two names
/// are ordered by name and then component.
#[test]
fn channel_pattern_beside_beta_and_stable() {
    let repo = Repo::new();
    let at = repo.at("[channels.\"alpha/*\"]\nbranches = \"bolt/*\"\n");
    assert_eq!(
        repo.policy().channels(&at),
        Ok(PolicyChannels {
            in_force: givens(None),
            held: vec![],
            patterns: vec![pattern(None, "alpha/*", "bolt/*")],
        })
    );
    let at = repo.at(&format!(
        "{}{}[channels.web.\"lts/*\"]\nbranches = \"release/v1.x/*\"\n\n\
         [channels.web.\"alpha/*\"]\nbranches = \"bolt/*\"\n\n\
         [channels.lib.\"alpha/*\"]\nbranches = \"bolt/*\"\n",
        component("lib"),
        component("web"),
    ));
    assert_eq!(
        repo.policy().channels(&at).map(|c| c.patterns),
        Ok(vec![
            pattern(Some("lib"), "alpha/*", "bolt/*"),
            pattern(Some("web"), "alpha/*", "bolt/*"),
            pattern(Some("web"), "lts/*", "release/v1.x/*"),
        ])
    );
}

/// A file that declares no channel pattern, and a revision with no
/// file, carry no pattern.
#[test]
fn channel_pattern_none_declared() {
    let repo = Repo::new();
    let none = repo.commit();
    let at = repo.at("[channels.edge]\npolicy = \"auto\"\n");
    for revision in [none, at] {
        assert_eq!(
            repo.policy().channels(&revision).map(|c| c.patterns),
            Ok(vec![]),
            "{revision}"
        );
    }
}

// Requirement: A pattern makes a branch's own channel

/// Two signers and a file of the one pattern `alpha/*`, `keys` its other keys.
fn patterned(keys: &str) -> String {
    format!(
        "[signers.laptop]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"provenance\", \"promotion\"]\n\n\
         [channels.\"alpha/*\"]\nbranches = \"bolt/*\"\n{keys}"
    )
}

/// No table names `alpha/x`: the pattern makes it, it asks no claim of its own,
/// and the signers that move a given channel move it.
#[test]
fn a_channel_that_a_pattern_makes_is_moved_as_a_given_one_is() {
    let repo = Repo::new();
    let at = repo.at(&patterned("policy = \"auto\"\nprereleases = true\n"));
    let required = |name: &str| {
        repo.policy()
            .policy_for(&at, &Audience::Channel(id(None, name)))
    };
    let made = required("alpha/x").unwrap();
    assert_eq!(made, required("beta").unwrap());
    assert!(made.claims().is_empty(), "{made:?}");
    assert_eq!(made.promoted_by().len(), 1, "{made:?}");
    for none in ["alpha/*", "alpha", "lts/x"] {
        let answer = required(none);
        assert!(matches!(answer, Err(SeamError::Absent(_))), "{answer:?}");
    }
}

/// A gate in the pattern's table is held by nothing, so it is told and no
/// channel of the pattern moves; the rest of the file is read as before.
#[test]
fn a_gate_that_a_patterns_table_writes_is_never_passed_over() {
    let repo = Repo::new();
    for (key, line) in [
        (
            "require",
            "require = [{ kind = \"provenance\", signers = [\"laptop\"] }]\n",
        ),
        ("policy", "policy = \"manual\"\n"),
        ("promotes_from", "promotes_from = \"beta\"\n"),
        ("approvers", "approvers = [\"@leads\"]\n"),
        ("prereleases = false", "prereleases = false\n"),
    ] {
        let at = repo.at(&patterned(line));
        let channel = Audience::Channel(id(None, "alpha/x"));
        let refused = repo.policy().policy_for(&at, &channel);
        let Err(SeamError::Unreadable(not)) = refused else {
            panic!("{key}: answered {refused:?}")
        };
        let said = not.said.unwrap();
        let named = format!("[channels.\"alpha/*\"] names {key}");
        assert!(said.contains(&named), "{said}");
        assert_eq!(repo.policy().channels(&at).unwrap().patterns.len(), 1);
    }
}

// The installations' words

/// The installation `name` of `component`, following `channel`, waiting
/// on `approvers` where `waits`, with `target`, writing no rules for
/// agents' acts, so they wait as `manual` does on its `approvers`.
pub(super) fn installation(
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

/// Where components are declared, each installation is of one, written
/// `[installations.<component>.<name>]`, follows a channel of its own
/// component, a manual one the channel made for it there, and the
/// installations are answered by component and then name.
#[test]
fn installations_of_components_are_answered_by_component_then_name() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}{}{}[installations.web.staging]\nchannel = \"beta\"\n\n\
         [installations.web.prod]\nchannel = \"stable\"\npolicy = \"manual\"\napprovers = [\"@release\"]\n\n\
         [installations.lib.docs]\nchannel = \"stable\"\n",
        component("web"),
        component("lib"),
        ci_table(),
        chuck_under_acme()
    ));
    assert_eq!(
        repo.policy().installations(&at),
        Ok(vec![
            installation(Some("lib"), "docs", "stable", false, &[], None),
            installation(Some("web"), "prod", "prod", true, &["@release"], None),
            installation(Some("web"), "staging", "beta", false, &[], None),
        ])
    );
    let mut in_force = [givens(Some("lib")), givens(Some("web"))].concat();
    in_force.push(bound(manual(id(Some("web"), "prod")), "stable"));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(in_force)));
}

// Requirement: A made channel takes its installation's policy

/// A manual installation's channel is manual and bound to the channel it
/// names, and an `after`'s channel is auto, bound to the installation's
/// channel and coming after it (an-environment-that-waits-converges-only-by-a-promotion,
/// an-after-channel-moves-only-to-what-every-environment-last-reported).
#[test]
fn a_made_channel_takes_its_installations_policy() {
    let repo = Repo::new();
    let at = repo.at(
        "[installations.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n\n\
         [installations.us]\nchannel = \"stable\"\npolicy = \"manual\"\n\n\
         [installations.eu]\nchannel = \"stable\"\nafter = [\"us\"]\n",
    );
    let mut in_force = givens(None);
    in_force.push(bound(manual(id(None, "prod")), "stable"));
    in_force.push(bound(manual(id(None, "us")), "stable"));
    in_force.push(DeclaredChannel {
        after: vec![InstallationName::new("us")],
        ..bound(auto(id(None, "eu")), "us")
    });
    assert_eq!(repo.policy().listed(&at), Ok(sorted(in_force)));
}

/// A line under `prod`, a manual installation's channel, may restate its
/// policy and its binding and adds its claims; one naming another policy
/// is unreadable naming the table and `policy`, since a line under a
/// channel an installation makes never changes how it moves (C.10).
#[test]
fn a_line_under_a_made_channel_restates_its_policy_and_never_changes_it() {
    let repo = Repo::new();
    let prod = "[installations.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n\n";
    let at = repo.at(&format!(
        "{}{prod}[channels.prod]\npromotes_from = \"stable\"\npolicy = \"manual\"\n\
         require = [{{ kind = \"verdict\", check = \"cli:test\", signers = [\"box\"] }}]\n",
        signers()
    ));
    let mut in_force = givens(None);
    in_force.push(bound(manual(id(None, "prod")), "stable"));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(in_force)));
    assert_eq!(
        channel_policy(&repo.policy(), &at, &id(None, "prod")).map(|r| r.claims().to_vec()),
        Ok(vec![RequiredClaim {
            kind: ClaimKind::Verdict,
            check: Some(Check::new("cli:test")),
            installation: None,
            suite: None,
            soak_time: None,
            signers: vec![the_box()],
            asked_of: AskedOf::Built,
        }])
    );

    let (channels, policy) = unreadable_with(
        &format!("{prod}[channels.prod]\npolicy = \"auto\"\n"),
        "prod",
    );
    assert!(
        channels.starts_with("[channels.prod] names the policy auto, and prod is manual"),
        "{channels}"
    );
    assert_eq!(policy, channels);
}

/// An installation after others follows a channel made for it, bound to
/// the one they follow and coming after them in `after`'s order, which
/// requires a report of each, in that order
/// (an-installation-that-waits-converges-only-by-a-promotion).
#[test]
fn a_channel_an_after_makes_requires_a_report_of_each_installation_in_order() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[signers.deployer]\nssh = \"ssh-ed25519 DDDD\"\nkinds = [\"report\"]\n\n\
         [installations.us]\nchannel = \"stable\"\n\n[installations.ca]\nchannel = \"stable\"\n\n\
         [installations.eu]\nchannel = \"stable\"\nafter = [\"us\", \"ca\"]\n",
        ci_table()
    ));
    let mut in_force = givens(None);
    in_force.push(DeclaredChannel {
        after: vec![InstallationName::new("us"), InstallationName::new("ca")],
        ..bound(auto(id(None, "eu")), "stable")
    });
    assert_eq!(repo.policy().listed(&at), Ok(sorted(in_force)));
    assert_eq!(
        repo.policy().installations(&at).map(|e| e
            .into_iter()
            .map(|e| (e.name.to_string(), e.channel.to_string()))
            .collect::<Vec<_>>()),
        Ok(vec![
            ("ca".into(), "stable".into()),
            ("eu".into(), "eu".into()),
            ("us".into(), "stable".into()),
        ])
    );
    let deployer = NamedSigner {
        id: SignerId::new("deployer"),
        verified_by: "ssh-ed25519 DDDD".into(),
        kinds: vec![ClaimKind::Report],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    };
    let report = |installation: &str| RequiredClaim {
        kind: ClaimKind::Report,
        check: None,
        installation: Some(InstallationName::new(installation)),
        suite: None,
        soak_time: None,
        signers: vec![deployer.clone()],
        asked_of: AskedOf::Every,
    };
    assert_eq!(
        channel_policy(&repo.policy(), &at, &id(None, "eu")).map(|r| r.claims().to_vec()),
        Ok(vec![report("us"), report("ca")])
    );
}

/// eu, after us naming `soak_time = "1h"`, requires a soak of us for 1h by
/// the signers that may claim a report, and is promoted by the signers
/// `[signers]` lets claim a promotion, as eu naming no soak time is
/// (channel-movement: The policy of a channel an after makes that soaks).
#[test]
fn the_policy_of_a_channel_an_after_makes_that_soaks() {
    let repo = Repo::new();
    let text = |words: &str| {
        format!(
            "{}[signers.deployer]\nssh = \"ssh-ed25519 DDDD\"\nkinds = [\"report\"]\n\n\
             [installations.us]\nchannel = \"stable\"\n\n\
             [installations.eu]\nchannel = \"stable\"\nafter = [\"us\"]\n{words}",
            ci_table()
        )
    };
    let soaking = repo.at(&text("soak_time = \"1h\"\n"));
    let plain = repo.at(&text(""));
    let eu = channel_policy(&repo.policy(), &soaking, &id(None, "eu")).unwrap();
    assert_eq!(
        eu.claims(),
        [RequiredClaim {
            kind: ClaimKind::Report,
            check: None,
            installation: Some(InstallationName::new("us")),
            suite: None,
            soak_time: Some(SoakTime::parse("1h").unwrap()),
            signers: vec![NamedSigner {
                id: SignerId::new("deployer"),
                verified_by: "ssh-ed25519 DDDD".into(),
                kinds: vec![ClaimKind::Report],
                checks: vec![],
                root: None,
                installations: None,
                machines: None,
            }],
            asked_of: AskedOf::Every,
        }]
    );
    assert_eq!(eu.promoted_by(), [ci()]);
    assert_eq!(
        channel_policy(&repo.policy(), &plain, &id(None, "eu"))
            .unwrap()
            .promoted_by(),
        eu.promoted_by()
    );
}

/// What runs an installation's apply is its `runs`' one key, its name as
/// written: the repository's CI, a kind, a scheduler, or what runs a preview, whatever
/// its name; and nothing where
/// it writes none (an-apply-runs-wherever-the-operator-binds-it).
#[test]
fn each_binding_of_what_runs_an_apply_is_answered_as_written() {
    let repo = Repo::new();
    let at = repo.at("[channels.\"alpha/*\"]\nbranches = \"bolt/*\"\n\n\
         [installations.a]\nchannel = \"stable\"\nruns = { ci = \"github-actions\" }\n\n\
         [installations.b]\nchannel = \"stable\"\nruns = { kind = \"acme/apply@2\" }\n\n\
         [installations.c]\nchannel = \"stable\"\nruns = { schedule = \"dagu\" }\n\n\
         [installations.d]\nchannel = \"alpha/*\"\nruns = { preview = \"sluice\" }\n\n\
         [installations.e]\nchannel = \"alpha/*\"\nruns = { preview = \"another\" }\n\n\
         [installations.f]\nchannel = \"stable\"\n");
    assert_eq!(
        repo.policy()
            .installations(&at)
            .map(|e| e.into_iter().map(|e| e.applied_by).collect::<Vec<_>>()),
        Ok(vec![
            Some(AppliedBy::Ci("github-actions".into())),
            Some(AppliedBy::Kind("acme/apply@2".into())),
            Some(AppliedBy::Schedule("dagu".into())),
            Some(AppliedBy::Preview("sluice".into())),
            Some(AppliedBy::Preview("another".into())),
            None,
        ])
    );
}

/// An installation follows a pattern of its own component alone: one that no
/// table declares is no channel to follow.
#[test]
fn a_preview_follows_a_pattern_that_its_component_declares() {
    let repo = Repo::new();
    let follows = "[installations.a]\nchannel = \"alpha/*\"\nruns = { preview = \"sluice\" }\n";
    let pattern = "[channels.\"alpha/*\"]\nbranches = \"bolt/*\"\n\n";
    let declared = repo.at(&format!("{pattern}{follows}"));
    let installations = repo.policy().installations(&declared).unwrap();
    assert_eq!(installations[0].channel, id(None, "alpha/*"));
    let refused = repo.policy().installations(&repo.at(follows));
    let words = refused.expect_err("a pattern of no table").to_string();
    assert!(words.contains("follows alpha/*"), "{words}");
}

/// `[installations.web.production]` of `web` following `stable`, its
/// target `fly` with `app`, beside `adapters`, the file's `[adapters]`
/// tables as written.
fn fly_production(adapters: &str) -> String {
    format!(
        "{}{adapters}\n[installations.web.production]\nchannel = \"stable\"\n\
         target.fly = {{ app = \"acme-web\" }}\n",
        component("web")
    )
}

/// The target of the one installation the file at `at` declares.
fn the_target(repo: &Repo, at: &Revision) -> TargetTable {
    let installations = repo.policy().installations(at).unwrap();
    let [one] = installations.as_slice() else {
        panic!("the file declares {installations:?}")
    };
    one.target.clone().expect("production names a target")
}

/// An installation's target carries the repository's definition of its
/// adapter, `[adapters.<name>]`, as written and judged in no part, and no
/// definition where the file writes none for it
/// (timber-meets-each-system-through-an-adapter).
#[test]
fn an_installation_carries_the_repositorys_definition_of_its_adapter() {
    let repo = Repo::new();
    let at = repo.at(&fly_production(
        "[adapters.fly]\ncredentials = \"value\"\n\
         apply = [[\"flyctl\", \"deploy\", \"--app\", \"{{app}}\"]]\n\n\
         [adapters.fly.settings]\napp = {}\n\n\
         [adapters.other]\napply = [[\"other\"]]\n",
    ));
    let target = the_target(&repo, &at);
    assert_eq!(target.profile, TargetProfile::new("fly"));
    assert_eq!(target.settings, serde_json::json!({ "app": "acme-web" }));
    assert_eq!(
        target.definition,
        Some(serde_json::json!({
            "credentials": "value",
            "apply": [["flyctl", "deploy", "--app", "{{app}}"]],
            "settings": { "app": {} },
        }))
    );
    let at = repo.at(&fly_production(
        "[adapters.alchemy]\napply = [[\"alchemy\"]]\n",
    ));
    assert_eq!(the_target(&repo, &at).definition, None);
}

/// A target's settings are carried as written, each value as its JSON
/// one and a date or a time as its text, for the target alone to read
/// (timber-keeps-no-credential).
#[test]
fn a_targets_settings_are_carried_as_written() {
    let repo = Repo::new();
    let at = repo.at(
        "[installations.site]\nchannel = \"stable\"\n\n\
         [installations.site.target.pushed]\nat = \"a place\"\ntries = 3\nshare = 0.5\non = true\n\
         since = 2026-01-01T00:00:00Z\noutputs = [\"site\", \"docs\"]\nnested = { deeper = { key = \"value\" } }\n",
    );
    let settings = serde_json::json!({
        "at": "a place",
        "tries": 3,
        "share": 0.5,
        "on": true,
        "since": "2026-01-01T00:00:00Z",
        "outputs": ["site", "docs"],
        "nested": { "deeper": { "key": "value" } },
    });
    assert_eq!(
        repo.policy().installations(&at),
        Ok(vec![installation(
            None,
            "site",
            "stable",
            false,
            &[],
            Some(("pushed", settings))
        )])
    );
}

// The keeping time and the declarations

// Requirement: An installation's `address` is one https URL, carried as
// written

/// `installation`, answering at `address`.
fn at_address(installation: DeclaredInstallation, address: &str) -> DeclaredInstallation {
    DeclaredInstallation {
        address: Some(InstallationAddress::new(address)),
        ..installation
    }
}

#[test]
fn an_address_is_carried_as_written() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[installations.web.staging]\nchannel = \"beta\"\n\
         address = \"https://staging.acme.example\"\n",
        component("web")
    ));
    assert_eq!(
        repo.policy().listed(&at),
        Ok(sorted(givens(Some("web")))),
        "staging makes no channel"
    );
    let answered = repo.policy().installations(&at).unwrap();
    assert_eq!(
        answered,
        vec![at_address(
            installation(Some("web"), "staging", "beta", false, &[], None),
            "https://staging.acme.example",
        )]
    );
    assert_eq!(
        answered[0]
            .address
            .as_ref()
            .map(InstallationAddress::as_str),
        Some("https://staging.acme.example"),
        "no `/` added"
    );
}

#[test]
fn an_address_with_a_port_a_path_and_a_query_is_carried_as_written() {
    let written = "https://acme.example:8443/app?tenant=demo";
    let repo = Repo::new();
    let at = repo.at(&format!(
        "[installations.site]\nchannel = \"stable\"\naddress = \"{written}\"\n"
    ));
    assert_eq!(
        repo.policy().installations(&at),
        Ok(vec![at_address(
            installation(None, "site", "stable", false, &[], None),
            written,
        )])
    );
}

#[test]
fn an_address_for_each_of_two_installations_of_one_component() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[installations.web.staging]\nchannel = \"beta\"\n\
         address = \"https://staging.acme.example\"\n\n\
         [installations.web.demo]\nchannel = \"stable\"\n\
         address = \"https://demo.acme.example\"\n",
        component("web")
    ));
    assert_eq!(
        repo.policy().installations(&at),
        Ok(vec![
            at_address(
                installation(Some("web"), "demo", "stable", false, &[], None),
                "https://demo.acme.example",
            ),
            at_address(
                installation(Some("web"), "staging", "beta", false, &[], None),
                "https://staging.acme.example",
            ),
        ])
    );
}

// Requirement: An installation that writes no `address` has none

#[test]
fn an_address_unwritten_is_none() {
    let repo = Repo::new();
    let at = repo.at("[installations.site]\nchannel = \"stable\"\n\
         target.nix_cache = { attic = \"fleet:site\" }\n");
    let answered = repo.policy().installations(&at).unwrap();
    assert_eq!(
        answered,
        vec![installation(
            None,
            "site",
            "stable",
            false,
            &[],
            Some(("nix_cache", serde_json::json!({ "attic": "fleet:site" }))),
        )]
    );
    assert_eq!(answered[0].address, None);
}

// Requirement: An `address` outside its form is unreadable

#[test]
fn an_address_refused_never_holds_its_text() {
    let repo = Repo::new();
    let at = repo.at("[installations.site]\nchannel = \"stable\"\n\
         address = \"https://deploy:hunter2@site.acme.example\"\n");
    for refused in [
        repo.policy().installations(&at).map(drop).unwrap_err(),
        repo.policy().channels(&at).map(drop).unwrap_err(),
    ] {
        let SeamError::Unreadable(unreadable) = &refused else {
            panic!("the address is refused as unreadable: {refused:?}");
        };
        let said = unreadable.said.as_deref().unwrap_or_default();
        assert!(
            said.starts_with("[installations.site] names address,"),
            "{unreadable:?}"
        );
        assert!(said.ends_with(ADDRESS_FORM), "{unreadable:?}");
        assert!(!format!("{refused:?}").contains("hunter2"), "{refused:?}");
        assert!(!refused.to_string().contains("hunter2"), "{refused}");
    }
}

#[test]
fn an_address_beside_a_key_of_no_installation_refuses_that_key() {
    let repo = Repo::new();
    let at = repo.at("[installations.site]\nchannel = \"stable\"\n\
         address = \"https://site.acme.example\"\ndomain = \"site.acme.example\"\n");
    let refused = repo.policy().channels(&at).map(drop).unwrap_err();
    let SeamError::Unreadable(unreadable) = &refused else {
        panic!("the key is refused as unreadable: {refused:?}");
    };
    assert!(
        unreadable
            .said
            .as_deref()
            .is_some_and(|said| said.starts_with("[installations.site] names domain,")),
        "{unreadable:?}"
    );
}

// Requirement: An installation applied in CI names its setup

/// `installation`, applied by the CI service `github-actions`, with the
/// setup `names` in the order of their install
/// (an-installation-applied-in-ci-names-its-setup).
fn in_ci(installation: DeclaredInstallation, names: &[&str]) -> DeclaredInstallation {
    DeclaredInstallation {
        applied_by: Some(AppliedBy::Ci("github-actions".into())),
        setup: names.iter().map(|n| SetupName::new(*n)).collect(),
        ..installation
    }
}

#[test]
fn setup_one_for_staging_of_a_component() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[installations.control-plane.staging]\nchannel = \"beta\"\n\
         runs = {{ ci = \"github-actions\" }}\nsetup = \"proto\"\n",
        component("control-plane")
    ));
    assert_eq!(
        repo.policy().installations(&at),
        Ok(vec![in_ci(
            installation(Some("control-plane"), "staging", "beta", false, &[], None),
            &["proto"],
        )])
    );
}

#[test]
fn setup_two_in_the_order_of_their_install() {
    let repo = Repo::new();
    let at = repo.at("[installations.site]\nchannel = \"stable\"\n\
         runs = { ci = \"github-actions\" }\nsetup = [\"mise\", \"proto\"]\n");
    assert_eq!(
        repo.policy().installations(&at),
        Ok(vec![in_ci(
            installation(None, "site", "stable", false, &[], None),
            &["mise", "proto"],
        )])
    );
}

#[test]
fn setup_a_name_the_profile_does_not_know_is_carried_as_written() {
    let repo = Repo::new();
    let at = repo.at("[installations.site]\nchannel = \"stable\"\n\
         runs = { ci = \"github-actions\" }\nsetup = \"acme-tools\"\n");
    assert_eq!(
        repo.policy().installations(&at),
        Ok(vec![in_ci(
            installation(None, "site", "stable", false, &[], None),
            &["acme-tools"],
        )])
    );
}

// Requirement: An installation that writes no `setup` names none

#[test]
fn setup_unwritten_names_none() {
    let repo = Repo::new();
    let at = repo.at("[installations.site]\nchannel = \"stable\"\n\
         runs = { ci = \"github-actions\" }\n");
    let answered = repo.policy().installations(&at).unwrap();
    assert_eq!(
        answered,
        vec![in_ci(
            installation(None, "site", "stable", false, &[], None),
            &[]
        )]
    );
    assert_eq!(answered[0].setup, Vec::<SetupName>::new());
}

#[test]
fn setup_an_empty_list_names_none() {
    let repo = Repo::new();
    let at = repo.at("[installations.site]\nchannel = \"stable\"\n\
         runs = { ci = \"github-actions\" }\nsetup = []\n");
    assert_eq!(
        repo.policy().installations(&at),
        Ok(vec![in_ci(
            installation(None, "site", "stable", false, &[], None),
            &[]
        )])
    );
}

// Requirement: Only an installation applied in CI names a setup

#[test]
fn setup_an_empty_list_on_a_schedulers_installation_names_none() {
    let repo = Repo::new();
    let at = repo.at("[installations.close]\nchannel = \"stable\"\n\
         runs = { schedule = \"dagu\" }\nsetup = []\n");
    assert_eq!(
        repo.policy().installations(&at),
        Ok(vec![DeclaredInstallation {
            applied_by: Some(AppliedBy::Schedule("dagu".into())),
            ..installation(None, "close", "stable", false, &[], None)
        }])
    );
}

/// Only the repository's own CI installs a setup: names on an installation
/// that anything else applies, or nothing, are refused, a build in AWS
/// among them.
#[test]
fn setup_is_refused_where_github_actions_does_not_apply() {
    for runs in [
        "runs = { kind = \"timber/apply\" }\n",
        "runs = { schedule = \"dagu\" }\n",
        "runs = { ci = \"codebuild\" }\n",
        "",
    ] {
        let repo = Repo::new();
        let at = repo.at(&format!(
            "[installations.site]\nchannel = \"stable\"\n{runs}setup = \"proto\"\n\n{BUILD}"
        ));
        let Err(SeamError::Unreadable(u)) = repo.policy().installations(&at) else {
            panic!("{runs}: answered")
        };
        assert_eq!(
            u.said.as_deref(),
            Some(
                "[installations.site] names setup, and only an installation that github-actions \
                 applies names a setup: a kind's host and a scheduler's machine keep their own \
                 tools, and a build's image holds its own"
            ),
            "{runs}"
        );
    }
}

/// An empty list names none, on a build's installation as on a scheduler's.
#[test]
fn setup_an_empty_list_on_a_builds_installation_names_none() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "[installations.site]\nchannel = \"stable\"\nruns = {{ ci = \"codebuild\" }}\n\
         setup = []\n\n{BUILD}"
    ));
    assert_eq!(
        repo.policy().installations(&at).unwrap()[0].setup,
        Vec::<SetupName>::new()
    );
}

// Requirement: The installations' words are read

#[test]
fn setup_beside_ci_makes_no_channel() {
    let repo = Repo::new();
    let at = repo.at("[installations.site]\nchannel = \"stable\"\n\
         runs = { ci = \"github-actions\" }\nsetup = \"proto\"\n");
    assert_eq!(
        repo.policy().listed(&at),
        Ok(sorted(givens(None))),
        "site makes no channel"
    );
}

// Requirement: An installation's `agents` holds its rules for agents'
// acts

/// `installation`, its agents' acts `policy`, waiting on `approvers`,
/// with `access` (an-agents-act-passes-its-installations-rules).
fn acting(
    installation: DeclaredInstallation,
    policy: PromotionPolicy,
    approvers: &[&str],
    access: Option<&str>,
) -> DeclaredInstallation {
    DeclaredInstallation {
        agents: AgentRules {
            policy,
            approvers: approvers.iter().map(|a| Team::new(*a)).collect(),
            access: access.map(|a| AccessTime::parse(a).unwrap()),
        },
        ..installation
    }
}

#[test]
fn agents_auto_for_staging_of_a_component() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[installations.control-plane.staging]\nchannel = \"beta\"\n\n\
         [installations.control-plane.staging.agents]\npolicy = \"auto\"\n",
        component("control-plane")
    ));
    assert_eq!(
        repo.policy().installations(&at),
        Ok(vec![acting(
            installation(Some("control-plane"), "staging", "beta", false, &[], None),
            PromotionPolicy::Auto,
            &[],
            None,
        )])
    );
    assert_eq!(
        repo.policy().listed(&at),
        Ok(sorted(givens(Some("control-plane")))),
        "staging makes no channel"
    );
}

#[test]
fn agents_waiting_on_a_team_of_their_own() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[installations.control-plane.production]\nchannel = \"stable\"\n\
         policy = \"manual\"\napprovers = [\"@release\"]\n\n\
         [installations.control-plane.production.agents]\npolicy = \"manual\"\n\
         approvers = [\"@ops\"]\naccess = \"1h\"\n",
        component("control-plane")
    ));
    assert_eq!(
        repo.policy().installations(&at),
        Ok(vec![acting(
            installation(
                Some("control-plane"),
                "production",
                "production",
                true,
                &["@release"],
                None
            ),
            PromotionPolicy::Manual,
            &["@ops"],
            Some("1h"),
        )])
    );
}

#[test]
fn agents_written_inline_read_as_a_table() {
    let repo = Repo::new();
    let inline =
        repo.at("[installations.site]\nchannel = \"stable\"\nagents = { policy = \"auto\" }\n");
    let table = repo.at("[installations.site]\nchannel = \"stable\"\n\n\
         [installations.site.agents]\npolicy = \"auto\"\n");
    let answered = repo.policy().installations(&inline);
    assert_eq!(
        answered,
        Ok(vec![acting(
            installation(None, "site", "stable", false, &[], None),
            PromotionPolicy::Auto,
            &[],
            None,
        )])
    );
    assert_eq!(answered, repo.policy().installations(&table));
}

#[test]
fn agents_waiting_on_an_installation_that_moves_on_its_own() {
    let repo = Repo::new();
    let at = repo.at("[installations.site]\nchannel = \"beta\"\n\n\
         [installations.site.agents]\npolicy = \"manual\"\napprovers = [\"@ops\"]\n");
    assert_eq!(
        repo.policy().installations(&at),
        Ok(vec![acting(
            installation(None, "site", "beta", false, &[], None),
            PromotionPolicy::Manual,
            &["@ops"],
            None,
        )])
    );
    assert_eq!(
        repo.policy().listed(&at),
        Ok(sorted(givens(None))),
        "site makes no channel"
    );
}

// Requirement: An installation that writes no rules for agents' acts
// waits as manual does

#[test]
fn agents_unwritten_on_a_manual_installation_wait_on_its_approvers() {
    let repo = Repo::new();
    let at = repo.at(
        "[installations.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n\
         approvers = [\"@release\"]\n",
    );
    let answered = repo.policy().installations(&at).unwrap();
    assert_eq!(
        answered,
        vec![acting(
            installation(None, "prod", "prod", true, &["@release"], None),
            PromotionPolicy::Manual,
            &["@release"],
            None,
        )]
    );
}

#[test]
fn agents_unwritten_on_an_installation_that_moves_on_its_own_name_no_approver() {
    let repo = Repo::new();
    let at = repo.at("[installations.site]\nchannel = \"beta\"\n");
    let answered = repo.policy().installations(&at).unwrap();
    assert_eq!(answered[0].agents, AgentRules::default());
    assert_eq!(
        answered,
        vec![acting(
            installation(None, "site", "beta", false, &[], None),
            PromotionPolicy::Manual,
            &[],
            None,
        )]
    );
}

#[test]
fn agents_with_no_policy_are_manual() {
    let repo = Repo::new();
    let at = repo.at("[installations.site]\nchannel = \"beta\"\n\n\
         [installations.site.agents]\naccess = \"30m\"\n");
    assert_eq!(
        repo.policy().installations(&at),
        Ok(vec![acting(
            installation(None, "site", "beta", false, &[], None),
            PromotionPolicy::Manual,
            &[],
            Some("30m"),
        )])
    );
}

#[test]
fn agents_with_no_approver_take_the_installations() {
    let repo = Repo::new();
    let at = repo.at(
        "[installations.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n\
         approvers = [\"@release\"]\n\n\
         [installations.prod.agents]\npolicy = \"manual\"\naccess = \"15m\"\n",
    );
    assert_eq!(
        repo.policy().installations(&at),
        Ok(vec![acting(
            installation(None, "prod", "prod", true, &["@release"], None),
            PromotionPolicy::Manual,
            &["@release"],
            Some("15m"),
        )])
    );
}

// Requirement: An `access` is one hour or less, carried as written

/// The file declaring `prod`, manual on `@release`, its agents' acts
/// `manual` with the access `access`.
fn prod_with_access(access: &str) -> String {
    format!(
        "[installations.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n\
         approvers = [\"@release\"]\n\n\
         [installations.prod.agents]\npolicy = \"manual\"\naccess = \"{access}\"\n"
    )
}

/// An access in whole minutes, up to the hour, is carried as written,
/// whatever its unit: `60m` never reads as `1h`.
#[test]
fn length_of_time_access_is_carried_as_written() {
    let repo = Repo::new();
    for (written, minutes) in [("30m", 30), ("60m", 60), ("120s", 2)] {
        let at = repo.at(&prod_with_access(written));
        let answered = repo.policy().installations(&at).unwrap();
        let access = answered[0].agents.access.as_ref().unwrap();
        assert_eq!((access.as_str(), access.minutes()), (written, minutes));
    }
}

/// Any other access makes the channels and the installations unreadable
/// naming the table and the key, with what to write.
#[test]
fn length_of_time_access_of_another_form_is_unreadable() {
    const PAST: &str = "is over the greatest time, `1h`: write a time from `1m` to `1h`, \
                        since a yes grants temporary access for at most one hour";
    for (written, words) in [
        ("\"2h\"", format!("`2h` {PAST}")),
        ("\"61m\"", format!("`61m` {PAST}")),
        ("\"1d\"", format!("`1d` {PAST}")),
        (
            "60",
            "`60` has no unit: write `60s` or `60m`, in quotes".into(),
        ),
        (
            "\"0m\"",
            "`0m` is under the least time, `1m`: write a time from `1m` to `1h`".into(),
        ),
        (
            "\"90s\"",
            "`90s` is not in whole minutes: write `1m` or `2m`".into(),
        ),
    ] {
        let repo = Repo::new();
        let text = prod_with_access("%").replace("\"%\"", written);
        let at = repo.at(&text);
        let words = format!("[installations.prod.agents] access: {words}");
        assert_eq!(said(repo.policy().channels(&at)), words, "{written}");
        assert_eq!(said(repo.policy().installations(&at)), words, "{written}");
    }
}

#[test]
fn agents_access_unwritten_is_none() {
    let repo = Repo::new();
    let at = repo.at(
        "[installations.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n\
         approvers = [\"@release\"]\n\n\
         [installations.prod.agents]\npolicy = \"manual\"\n",
    );
    let answered = repo.policy().installations(&at).unwrap();
    assert_eq!(answered[0].agents.access, None);
    assert_eq!(answered[0].agents.policy, PromotionPolicy::Manual);
}

// Requirement: A channel names the installations its followers see

/// `declared`, its followers seeing `installations`, in that order.
fn seeing(declared: DeclaredChannel, installations: &[&str]) -> DeclaredChannel {
    DeclaredChannel {
        followers_see: installations
            .iter()
            .map(|i| InstallationName::new(*i))
            .collect(),
        ..declared
    }
}

/// `production` on `stable` and `staging` on `beta`, ahead of `line`.
fn production_and_staging(line: &str) -> String {
    format!(
        "[installations.production]\nchannel = \"stable\"\n\n\
         [installations.staging]\nchannel = \"beta\"\n\n{line}"
    )
}

/// A channel's followers see the installations its table names in
/// `followers_see`, in the order written, whichever channel each follows,
/// and a channel that names none is answered with none
/// (a-follow-carries-where-the-publisher-runs-each-version).
#[test]
fn followers_see_names_installations_in_the_order_written() {
    let repo = Repo::new();
    for seen in [["production", "staging"], ["staging", "production"]] {
        let at = repo.at(&production_and_staging(&format!(
            "[channels.stable]\nfollowers_see = {}\n",
            quoted(seen)
        )));
        assert_eq!(
            repo.policy().listed(&at),
            Ok(vec![
                auto(id(None, "beta")),
                seeing(bound(manual(id(None, "stable")), "beta"), &seen),
            ]),
            "{seen:?}"
        );
    }
}

/// A channel whose table names no `followers_see`, or an empty one, is
/// answered with no installation its followers see.
#[test]
fn followers_see_unwritten_or_empty_shows_none() {
    let repo = Repo::new();
    for line in ["", "[channels.stable]\nfollowers_see = []\n"] {
        let at = repo.at(&production_and_staging(line));
        assert_eq!(repo.policy().listed(&at), Ok(givens(None)), "{line}");
    }
}

/// A name written twice in `followers_see` is answered once, a repeat
/// saying nothing more.
#[test]
fn followers_see_takes_a_name_written_twice_once() {
    let repo = Repo::new();
    let at = repo.at(&production_and_staging(
        "[channels.stable]\nfollowers_see = [\"production\", \"staging\", \"production\"]\n",
    ));
    assert_eq!(
        repo.policy().listed(&at),
        Ok(vec![
            auto(id(None, "beta")),
            seeing(
                bound(manual(id(None, "stable")), "beta"),
                &["production", "staging"]
            ),
        ])
    );
}

/// A component's channel names an installation of its own component, and
/// the same channel of another component sees none
/// (a-channel-is-its-component-and-its-name).
#[test]
fn followers_see_on_a_components_channel_names_its_installation() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[installations.web.site]\nchannel = \"stable\"\n\n\
         [channels.web.stable]\nfollowers_see = [\"site\"]\n",
        component("lib"),
        component("web"),
    ));
    let in_force = vec![
        auto(id(Some("lib"), "beta")),
        auto(id(Some("web"), "beta")),
        bound(manual(id(Some("lib"), "stable")), "beta"),
        seeing(bound(manual(id(Some("web"), "stable")), "beta"), &["site"]),
    ];
    assert_eq!(repo.policy().listed(&at), Ok(sorted(in_force)));
}

/// A line under a manual installation's channel may name the
/// installations its followers see, which changes nothing of how the
/// channel moves (C.10).
#[test]
fn followers_see_under_a_manual_installations_channel_is_carried() {
    let repo = Repo::new();
    let at = repo.at(
        "[installations.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n\n\
         [channels.prod]\nfollowers_see = [\"prod\"]\n",
    );
    let mut in_force = givens(None);
    in_force.push(seeing(bound(manual(id(None, "prod")), "stable"), &["prod"]));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(in_force)));
    assert_eq!(
        repo.policy().installations(&at),
        Ok(vec![installation(None, "prod", "prod", true, &[], None)])
    );
}

/// A table that names only `followers_see` is a channel's own: `edge`,
/// auto and bound to none, its followers seeing `production`.
#[test]
fn followers_see_alone_makes_a_channels_table() {
    let repo = Repo::new();
    let at = repo.at("[installations.production]\nchannel = \"beta\"\n\n\
         [channels.edge]\nfollowers_see = [\"production\"]\n");
    let mut in_force = givens(None);
    in_force.push(seeing(auto(id(None, "edge")), &["production"]));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(in_force)));
}

/// The givens as shipped show their followers none, at a revision with
/// no file and at one whose file holds `[acceptance]` and no `[channels]`:
/// a fragment knows no repository's installations.
#[test]
fn followers_see_the_givens_shipped_show_none() {
    let repo = Repo::new();
    let none = repo.commit();
    let at = repo.at("[acceptance]\nrequire = []\n");
    for revision in [none, at] {
        let listed = repo.policy().listed(&revision).unwrap();
        assert_eq!(listed, givens(None));
        assert!(
            listed.iter().all(|c| c.followers_see.is_empty()),
            "{listed:?}"
        );
    }
}

/// The givens' keeping time, in seconds.
const THIRTY_DAYS: u64 = 2_592_000;

/// How long the repository keeps its cache entries is `[cache]`'s
/// `expire_after` as written, in seconds and from none at all, and the
/// fragment's thirty days, given, where it writes none
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
#[test]
fn length_of_time_keeping_is_the_files_or_else_the_givens() {
    let repo = Repo::new();
    for (text, seconds, given) in [
        ("[cache]\nexpire_after = \"14d\"\n", 1_209_600, false),
        ("[cache]\nexpire_after = \"36h\"\n", 129_600, false),
        ("[cache]\nexpire_after = \"0s\"\n", 0, false),
        ("[cache]\n", THIRTY_DAYS, true),
        ("outputs = []\n", THIRTY_DAYS, true),
    ] {
        let at = repo.at(text);
        assert_eq!(
            repo.policy().cache_kept(&at),
            Ok(Keeping { seconds, given }),
            "{text}"
        );
    }
}

/// An `expire_after` of another form is unreadable naming the key, with
/// what to write.
#[test]
fn length_of_time_keeping_of_another_form_is_unreadable() {
    for (written, words) in [
        ("\"1d12h\"", "`1d12h` has more than one part: write `36h`"),
        (
            "30",
            "`30` has no unit: write `30s`, `30m`, `30h`, `30d` or `30w`, in quotes",
        ),
    ] {
        let repo = Repo::new();
        let at = repo.at(&format!("[cache]\nexpire_after = {written}\n"));
        assert_eq!(
            said(repo.policy().cache_kept(&at)),
            format!("[cache] expire_after: {words}")
        );
    }
}

// Requirement: `[workflow] action` names timber's action's commit while
// timber's release is stuck

/// The commit of timber's action that names timber's fix build
/// `timber-07afabc`.
const FIX_BUILD: &str = "fabbb83656819180dfba44bc2a50f23e4aa0e7ed";

/// `[workflow] action` is the commit the file names by its full hash,
/// and none where the file names no `[workflow]`
/// (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build).
#[test]
fn the_workflows_action_is_the_commit_the_file_names() {
    let repo = Repo::new();
    let named = repo.at(&format!("[workflow]\naction = \"{FIX_BUILD}\"\n"));
    assert_eq!(
        repo.policy().workflow_action(&named),
        Ok(Some(ActionCommit::new(FIX_BUILD)))
    );
    let none = repo.at("outputs = []\n");
    assert_eq!(repo.policy().workflow_action(&none), Ok(None));
}

/// A `[workflow]` outside its form is unreadable naming the file, the
/// revision, `[workflow]` and what breaks it: a short hash, a hash in
/// capitals, a key besides `action`, no `action`, and a table that is
/// none.
#[test]
fn a_workflow_table_outside_its_form_is_unreadable() {
    let repo = Repo::new();
    let upper = FIX_BUILD.to_uppercase();
    for (text, named) in [
        ("[workflow]\naction = \"ac1f566\"\n".to_string(), "ac1f566"),
        (
            format!("[workflow]\naction = \"{upper}\"\n"),
            upper.as_str(),
        ),
        (
            format!("[workflow]\naction = \"{FIX_BUILD}\"\nrelease = \"v1\"\n"),
            "release",
        ),
        ("[workflow]\n".to_string(), "names no action"),
        (
            "workflow = \"v1\"\n".to_string(),
            "it is a table that names action",
        ),
    ] {
        let at = repo.at(&text);
        match repo.policy().workflow_action(&at) {
            Err(SeamError::Unreadable(u)) => {
                let said = u.said.clone().unwrap_or_default();
                assert!(u.what.contains(POLICY_FILE), "{text}: {u:?}");
                assert!(u.what.contains(at.as_str()), "{text}: {u:?}");
                assert!(said.contains("[workflow]"), "{text}: {said}");
                assert!(said.contains(named), "{text}: {said}");
            }
            other => panic!("{text}: {other:?}"),
        }
    }
}

/// The workflow's policy of a checkout whose policy file is `text`, not
/// committed, which is unreadable naming the file and the checkout: the
/// words said of it.
fn unreadable_checkout(text: &str) -> String {
    let repo = Repo::new();
    repo.write(text);
    match repo.policy().workflow() {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.what, format!("{POLICY_FILE} in the checkout"), "{text}");
            u.said.unwrap_or_default()
        }
        other => panic!("{text}: answered {other:?}, not unreadable"),
    }
}

/// `[workflow] action` is the commit the checkout's file names by its
/// full hash, and none where the file names no `[workflow]`
/// (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build).
#[test]
fn the_workflows_policy_action_is_the_commit_the_file_names() {
    let named = format!("[workflow]\naction = \"{FIX_BUILD}\"\n");
    let repo = Repo::new();
    repo.write(&named);
    assert_eq!(
        repo.policy().workflow().unwrap().action,
        Some(ActionCommit::new(FIX_BUILD))
    );
    repo.write("outputs = []\n");
    assert_eq!(repo.policy().workflow().unwrap().action, None);
}

/// A `[workflow]` outside its form is unreadable naming the file, the
/// checkout, `[workflow]` and what breaks it: a short hash, a hash in
/// capitals, a key besides `action`, no `action`, and a table that is
/// none.
#[test]
fn the_workflows_policy_action_outside_its_form_is_unreadable() {
    let upper = FIX_BUILD.to_uppercase();
    for (text, named) in [
        ("[workflow]\naction = \"ac1f566\"\n".to_string(), "ac1f566"),
        (
            format!("[workflow]\naction = \"{upper}\"\n"),
            upper.as_str(),
        ),
        (
            format!("[workflow]\naction = \"{FIX_BUILD}\"\nrelease = \"v1\"\n"),
            "release",
        ),
        ("[workflow]\n".to_string(), "names no action"),
        (
            "workflow = \"v1\"\n".to_string(),
            "it is a table that names action",
        ),
    ] {
        let said = unreadable_checkout(&text);
        assert!(said.contains("[workflow]"), "{text}: {said}");
        assert!(said.contains(named), "{text}: {said}");
    }
}

// Requirement: `[publish]` names what starts a publish

/// The table of a build in AWS.
const BUILD: &str = "[ci.codebuild]\nproject = \"acme-pool-release\"\nregion = \"us-west-2\"\n";

/// The build that [`BUILD`] names.
fn the_build() -> CodeBuild {
    CodeBuild {
        project: "acme-pool-release".into(),
        region: "us-west-2".into(),
    }
}

/// Each binding of a publish is answered as written, at a revision and for
/// the checkout, a kind's and a scheduler's name judged by no list
/// (a-publish-names-what-runs-it-as-an-apply-does).
#[test]
fn release_each_binding_is_answered_as_written() {
    let repo = Repo::new();
    for (runs, tables, publish, codebuild) in [
        (
            "ci = \"github-actions\"",
            "",
            StartedBy::Ci("github-actions".into()),
            None,
        ),
        (
            "ci = \"codebuild\"",
            BUILD,
            StartedBy::Ci("codebuild".into()),
            Some(the_build()),
        ),
        (
            "kind = \"timber/publish\"",
            "",
            StartedBy::Kind("timber/publish".into()),
            None,
        ),
        (
            "kind = \"acme/release@2\"",
            "",
            StartedBy::Kind("acme/release@2".into()),
            None,
        ),
        (
            "schedule = \"launchd\"",
            "",
            StartedBy::Schedule("launchd".into()),
            None,
        ),
    ] {
        let at = repo.at(&format!("[publish]\nruns = {{ {runs} }}\n\n{tables}"));
        assert_eq!(
            repo.policy().release(&at),
            Ok(ReleaseBinding {
                publish: Some(publish.clone()),
                codebuild,
            }),
            "{runs}"
        );
        assert_eq!(
            repo.policy().workflow().unwrap().publish,
            Some(publish),
            "{runs}"
        );
    }
}

/// A file with no `[publish]`, and a revision with no file, name nothing
/// that starts a publish, and every other answer reads as it did.
#[test]
fn release_of_a_policy_with_no_publish_is_none() {
    let repo = Repo::new();
    let none = repo.commit();
    assert_eq!(repo.policy().release(&none), Ok(ReleaseBinding::default()));
    let at = repo.at("[acceptance]\nrequire = []\n\n\
         [installations.site]\nchannel = \"stable\"\nruns = { ci = \"github-actions\" }\n");
    assert_eq!(repo.policy().release(&at), Ok(ReleaseBinding::default()));
    assert_eq!(repo.policy().installations(&at).unwrap().len(), 1);
    assert_eq!(repo.policy().workflow().unwrap().publish, None);
}

/// An installation that a build in AWS applies is answered so, and a build
/// that no binding names is answered beside every other answer.
#[test]
fn release_a_build_is_named_once_for_every_binding() {
    let repo = Repo::new();
    let site = "[installations.site]\nchannel = \"stable\"\nruns = { ci = \"codebuild\" }\n\n";
    let at = repo.at(&format!("{site}{BUILD}"));
    assert_eq!(
        repo.policy().installations(&at).unwrap()[0].applied_by,
        Some(AppliedBy::Ci("codebuild".into()))
    );
    let waits = repo.at(&format!("[acceptance]\nrequire = []\n\n{BUILD}"));
    for (asked, answer) in every_answer(&repo.policy(), &waits).into_iter().enumerate() {
        // The given policy for a layout and for upstream packages read too.
        assert!(answer.is_ok(), "{asked}: {answer:?}");
    }
    for at in [&at, &waits] {
        assert_eq!(
            repo.policy().release(at),
            Ok(ReleaseBinding {
                publish: None,
                codebuild: Some(the_build()),
            })
        );
    }
}

/// A project's name and a region are of AWS's own form, to its limits.
#[test]
fn release_a_projects_name_and_a_region_are_of_awss_form() {
    for (name, holds) in [
        ("ab", true),
        ("9_a-B", true),
        (&*"a".repeat(150), true),
        ("", false),
        ("a", false),
        (&*"a".repeat(151), false),
        ("-ab", false),
        ("_ab", false),
        ("acme pool", false),
        ("acme/pool", false),
        ("acmé", false),
    ] {
        assert_eq!(is_project(name), holds, "{name}");
    }
    for (name, holds) in [
        ("us-west-2", true),
        ("us-gov-west-1", true),
        ("ap-southeast-2", true),
        ("eusc-de-east-1", true),
        ("", false),
        ("us-west", false),
        ("west-2", false),
        ("us-west-2a", false),
        ("us--2", false),
        ("US-WEST-2", false),
        ("us-west-", false),
    ] {
        assert_eq!(is_region(name), holds, "{name}");
    }
}

/// A `[publish]` or a `[ci.codebuild]` outside its form refuses every
/// answer at a revision and of the checkout, in the same words.
#[test]
fn release_outside_its_form_refuses_every_answer() {
    for (text, words) in [
        ("[publish]\nruns = { preview = \"sluice\" }\n", "[publish] names runs.preview, and a binding is runs with one of ci, kind or schedule, whose value is a name, and names no workflow, token or host"),
        ("[publish]\nrun = { ci = \"github-actions\" }\n", "[publish] names run, which timber does not know: write runs in its place"),
        ("[publish]\nruns = { ci = \"codebuild\" }\n", "[publish] names the CI service codebuild, and the file holds no [ci.codebuild], the table that names the build's project and region"),
        ("[ci.codebuild]\nproject = \"acme-pool-release\"\n", "[ci.codebuild] names no region, the name of the project's AWS region, such as us-west-2"),
    ] {
        assert_eq!(refused_in_force(text), words, "{text}");
        assert_eq!(unreadable_checkout(text), words, "{text}");
    }
}

// Requirement: `[secrets]` names where a repository's keys are and what
// opens them

/// `[secrets]` is answered as written, its names in their order, and none
/// where the file holds none or the revision holds no file
/// (a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42).
#[test]
fn where_the_keys_are_is_answered_as_written() {
    let repo = Repo::new();
    for (store, sign_in) in [
        (
            "onepassword+token://acme-{installation}",
            &["service_account_token"][..],
        ),
        ("awssm://eu-west-1", &[]),
        ("onepassword://work@Production", &["b", "a"]),
    ] {
        let at = repo.at(&format!(
            "[secrets]\nstore = \"{store}\"\nsign_in = {sign_in:?}\n"
        ));
        let answer = repo.policy().secrets(&at).unwrap().expect("a store");
        assert_eq!(answer.store(), store);
        assert_eq!(answer.sign_in(), sign_in);
    }
    let none = repo.at("outputs = []\n");
    assert_eq!(repo.policy().secrets(&none), Ok(None));
}

/// What the checkout declares for timber's workflow holds `[secrets]` as
/// the checkout's file writes it, none where it writes none, and is
/// unreadable in the words of a revision's where it breaks its form.
#[test]
fn the_workflows_policy_says_where_the_keys_are() {
    let repo = Repo::new();
    repo.write("[secrets]\nstore = \"awssm://eu-west-1\"\nsign_in = [\"token\"]\n");
    assert_eq!(
        repo.policy().workflow().unwrap().secrets,
        Some(Secrets::new("awssm://eu-west-1", vec!["token".into()]).unwrap())
    );
    repo.write("outputs = []\n");
    assert_eq!(repo.policy().workflow().unwrap().secrets, None);
    assert_eq!(
        unreadable_checkout("[secrets]\nstore = \"awssm://eu-west-1\"\nsign_in = \"token\"\n"),
        "[secrets] sign_in is no list of names"
    );
}

fn declared_component(name: &str, outputs: &[&str], paths: &[&str], prefix: &str) -> Component {
    Component {
        name: ComponentName::new(name),
        outputs: outputs.iter().map(|o| OutputName::new(*o)).collect(),
        paths: paths.iter().map(|p| p.to_string()).collect(),
        prefix: prefix.into(),
    }
}

/// A file declaring no `[[component]]` declares the one component over
/// every path, its outputs and projections at the top level, each
/// projection a name or a table naming its ecosystem beside a later
/// reader's keys, its prefix the rule's, and each output's task
/// (a-version-belongs-to-a-declared-component).
#[test]
fn the_one_component_is_read_from_the_top_level_under_its_rule() {
    let repo = Repo::new();
    let at = repo.at(r#"
outputs = ["site", "cli"]

[version]
prefix = "release-"
initial = "1.0.0"
prerelease = "dev"
features_always_bump_minor = true
breaking_always_bump_major = false

[projections]
site = "file"
cli = { ecosystem = "eco-b" }

[build.outputs.site]
task = "web:build"
"#);
    let declared = repo.policy().declarations(&at).unwrap();
    assert_eq!(
        declared.rule,
        VersionRule {
            prefix: "release-".into(),
            initial: semver::Version::new(1, 0, 0),
            prerelease: "dev".into(),
        }
    );
    assert_eq!(
        declared.components,
        [declared_component(
            "repository",
            &["site", "cli"],
            &["**"],
            "release-"
        )]
    );
    let one = ComponentName::new("repository");
    let packed = |output: &str| {
        declared
            .projection_of(&one, &OutputName::new(output))
            .map(Ecosystem::as_str)
    };
    assert_eq!(
        (packed("site"), packed("cli")),
        (Some("file"), Some("eco-b"))
    );
    assert_eq!(
        (
            declared.task_of(&OutputName::new("site")).task,
            declared.task_of(&OutputName::new("cli")).task
        ),
        (Some(BuildTask::new("web:build")), None)
    );
}

// Requirement: A file that breaks the policy's form is unreadable,
// naming the table; one that breaks a rule is refused in words

/// The revision every wrong policy file is judged at.
const JUDGED_AT: &str = "c0ffee0000000000000000000000000000000000";

/// Every question the seam is asked of the policy file `text` at
/// [`JUDGED_AT`], with the fragment `givens` beneath it and `held`, where
/// given, as every other file the revision holds, and its answer:
/// acceptance, a layout, the channels and the policy of each channel in
/// force, or of the given beta where the channels cannot be read, the
/// installations, the keeping time, the declarations and the pinned
/// domains.
fn asked(text: &[u8], givens: &str, held: Option<&[u8]>) -> String {
    let givens = Givens::read(givens);
    let revision = Revision::new(JUDGED_AT);
    let at = || -> SeamResult<Parsed> {
        Parsed::new(
            ReadFrom::Revision(revision.clone()),
            givens.clone()?,
            Some(text.to_vec()),
            &|_| Ok(held.map(<[u8]>::to_vec)),
        )
    };
    let mut asked: Vec<(String, SeamResult<()>)> = Vec::new();
    for audience in [Audience::Acceptance, Audience::Layout, Audience::Upstream] {
        let answer = at().and_then(|at| at.policy_for(&audience)).map(drop);
        asked.push((audience_name(&audience), answer));
    }
    let channels = at().and_then(|at| at.channels());
    let in_force = match &channels {
        Ok(channels) => channels
            .in_force
            .iter()
            .map(|c| c.channel.clone())
            .collect(),
        Err(_) => vec![id(None, "beta")],
    };
    asked.push(("channels".into(), channels.map(drop)));
    for channel in in_force {
        let audience = Audience::Channel(channel);
        let answer = at().and_then(|at| at.policy_for(&audience)).map(drop);
        asked.push((audience_name(&audience), answer));
    }
    asked.push((
        "installations".into(),
        at().and_then(|at| at.installations()).map(drop),
    ));
    asked.push((
        "cache".into(),
        at().and_then(|at| at.cache_kept()).map(drop),
    ));
    asked.push((
        "declarations".into(),
        at().and_then(|at| at.declarations()).map(drop),
    ));
    if String::from_utf8_lossy(text).contains("secrets") {
        asked.push(("secrets".into(), at().and_then(|at| at.secrets()).map(drop)));
    }
    let names = |table: &str| String::from_utf8_lossy(text).contains(table);
    if names("[publish]") || names("codebuild") {
        asked.push(("release".into(), at().map(|at| at.release()).map(drop)));
    }
    asked.push(("domains".into(), at().map(|at| at.domains()).map(drop)));
    timber_fakes::wrong::answers(asked)
}

/// Each case of `wrong/`, a policy file with one kind of refusal, every
/// question asked of it and the answers compared with its snapshot
/// (wrong-input-is-one-table-of-cases-for-each-input): beneath it the
/// shipped fragment and [`HELD`]'s two givens held off, or in their
/// place the fragment `<case>.givens` beside it; and `<case>.json`
/// beside it, where there is one, as every other file the revision holds.
#[test]
fn each_wrong_policy_file_answers_as_its_snapshot() {
    insta::with_settings!({ prepend_module_to_snapshot => false }, {
        insta::glob!("wrong/*.toml", |case| {
            let text = std::fs::read(case).unwrap();
            let givens = std::fs::read_to_string(case.with_extension("givens"))
                .unwrap_or_else(|_| format!("{GIVENS}{HELD}"));
            let held = std::fs::read(case.with_extension("json")).ok();
            insta::assert_snapshot!(asked(&text, &givens, held.as_deref()));
        });
    });
}

// Requirement: A key that timber does not know makes the policy in force
// unreadable, and an older revision's reads without it

/// `stable` naming `aprovers`, and who `aprovers` names.
const APROVERS: &str = "[channels.stable]\npolicy = \"manual\"\naprovers = [\"@release\"]\n";

/// The words that refuse [`APROVERS`].
const WRITE_APPROVERS: &str = "[channels.stable] names aprovers, which timber does not know: \
                               write approvers in its place";

/// What every answer of `policy` at `at` says, each with what was asked.
fn every_answer(policy: &dyn Policy, at: &Revision) -> Vec<SeamResult<()>> {
    vec![
        policy.policy_for(at, &Audience::Acceptance).map(drop),
        policy.policy_for(at, &Audience::Layout).map(drop),
        policy.policy_for(at, &Audience::Upstream).map(drop),
        policy
            .policy_for(at, &Audience::Channel(id(None, "stable")))
            .map(drop),
        policy.channels(at).map(drop),
        policy.installations(at).map(drop),
        policy.cache_kept(at).map(drop),
        policy.declarations(at).map(drop),
        policy.signed_over(at).map(drop),
        policy.workflow_action(at).map(drop),
        policy.secrets(at).map(drop),
        policy.release(at).map(drop),
    ]
}

/// The one thing said by every answer of the policy in force that `text`
/// is, naming the file and the revision.
fn refused_in_force(text: &str) -> String {
    let repo = Repo::new();
    let at = repo.at(text);
    let mut said: Vec<String> = every_answer(&repo.policy(), &at)
        .into_iter()
        .map(|answer| match answer {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.what, format!("{POLICY_FILE} at {at}"), "{text}");
                u.said.unwrap_or_default()
            }
            other => panic!("{text}: answered {other:?}, not unreadable"),
        })
        .collect();
    said.dedup();
    assert_eq!(said.len(), 1, "{text}: {said:?}");
    said.remove(0)
}

/// A misspelled key refuses every answer at a revision in force, and of
/// the checkout for timber's workflow.
#[test]
fn unknown_key_in_a_channel_refuses_every_answer_in_force() {
    assert_eq!(refused_in_force(APROVERS), WRITE_APPROVERS);
    assert_eq!(unreadable_checkout(APROVERS), WRITE_APPROVERS);
}

/// One answer names every key, a line for each, in the tables' order.
#[test]
fn unknown_key_of_two_tables_is_one_answer() {
    assert_eq!(
        refused_in_force("[version]\nprefx = \"v\"\n\n[cache]\nexpire_aftr = \"3d\"\n"),
        "[cache] names expire_aftr, which timber does not know: write expire_after in its place\n\
         [version] names prefx, which timber does not know: write prefix in its place"
    );
}

/// A definition's keys are judged though no installation names it.
#[test]
fn unknown_key_of_an_adapter_no_installation_names_is_refused() {
    assert_eq!(
        refused_in_force("[adapters.fly]\nsetings = {}\n"),
        "[adapters.fly] names setings, which timber does not know: write settings in its place"
    );
}

/// As an older revision's, the policy answers as though the key were not
/// written, and answers the key; and the plain way answers it too.
#[test]
fn unknown_key_of_an_older_revision_is_left_out_and_answered() {
    let repo = Repo::new();
    let at = repo.at(APROVERS);
    let without = repo.at("[channels.stable]\npolicy = \"manual\"\n");
    let policy = repo.policy();
    let older = policy.older();
    let stable = Audience::Channel(id(None, "stable"));
    let read = older.policy_for(&at, &stable).unwrap();
    assert_eq!(read, policy.policy_for(&without, &stable).unwrap());
    assert!(matches!(read.approvers(), Some(Approvers::NoneNamed(_))));
    assert_eq!(older.channels(&at), policy.channels(&without));
    let left_out = vec![UnknownKey {
        revision: at.clone(),
        table: Some("[channels.stable]".into()),
        key: "aprovers".into(),
        instead: Some("approvers".into()),
    }];
    assert_eq!(older.unknown_keys(&at), Ok(left_out.clone()));
    assert_eq!(policy.unknown_keys(&at), Ok(left_out));
    assert_eq!(policy.unknown_keys(&without), Ok(vec![]));

    let none = Repo::new();
    let empty = none.commit();
    assert_eq!(none.policy().unknown_keys(&empty), Ok(vec![]));
}

/// Each table that the parser holds as written reads without its unknown
/// key where the revision is an older one, so every answer is the one of
/// the file without the key.
#[test]
fn unknown_key_of_each_table_held_as_written_is_left_out() {
    let member = chuck_under_acme().replacen("\n\n", "\n%\n", 1);
    let live = "[installations.live]\nchannel = \"beta\"\n";
    let texts = [
        "%\n[cache]\nexpire_after = \"3d\"\n".to_string(),
        member,
        format!("{}%\n", signers()),
        format!("{}[acceptance]\nrequire = []\n%\n", signers()),
        format!(
            "{}[acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"], % }}]\n",
            signers()
        ),
        "[layout]\nrequire = []\n%\n".into(),
        "[upstream]\nrequire = []\n%\n".into(),
        "[cache]\nexpire_after = \"3d\"\n%\n".into(),
        "[channels.edge]\nrequire = []\n%\n".into(),
        format!("{live}%\n"),
        format!("{live}runs = {{ ci = \"github-actions\", % }}\n"),
        format!("{live}[installations.live.agents]\npolicy = \"auto\"\n%\n"),
        format!("{live}target.fly = {{}}\n[adapters.fly]\n%\n"),
        format!("[workflow]\naction = \"{}\"\n%\n", "a".repeat(40)),
        "[secrets]\nstore = \"awssm://eu-west-1\"\nsign_in = []\n%\n".into(),
        "[publish]\nruns = { schedule = \"launchd\" }\n%\n".into(),
        "[publish]\nruns = { schedule = \"launchd\", % }\n".into(),
        "[ci.codebuild]\nproject = \"acme-pool-release\"\nregion = \"us-west-2\"\n%\n".into(),
        "[ci]\n%\n".into(),
        format!("{}\n%\n", component("web").trim_end()),
        "[version]\n%\n".into(),
        "[build.outputs.site]\n%\n".into(),
    ];
    for text in texts {
        let repo = Repo::new();
        let with = repo.at(&text.replace('%', "zzz = \"a\""));
        let without = repo.at(&text.replace(", %", "").replace('%', ""));
        let policy = repo.policy();
        let older = policy.older();
        assert_eq!(older.unknown_keys(&with).unwrap().len(), 1, "{text}");
        assert!(policy.channels(&with).is_err(), "{text}");
        for audience in [
            Audience::Acceptance,
            Audience::Layout,
            Audience::Upstream,
            Audience::Channel(id(None, "edge")),
        ] {
            assert_eq!(
                older.policy_for(&with, &audience).ok(),
                policy.policy_for(&without, &audience).ok(),
                "{text}"
            );
        }
        assert_eq!(older.channels(&with), policy.channels(&without), "{text}");
        assert_eq!(
            older.installations(&with),
            policy.installations(&without),
            "{text}"
        );
        assert_eq!(
            older.cache_kept(&with),
            policy.cache_kept(&without),
            "{text}"
        );
        assert_eq!(
            older.declarations(&with),
            policy.declarations(&without),
            "{text}"
        );
        assert_eq!(
            older.workflow_action(&with),
            policy.workflow_action(&without),
            "{text}"
        );
        assert_eq!(older.secrets(&with), policy.secrets(&without), "{text}");
        assert_eq!(older.release(&with), policy.release(&without), "{text}");
        assert_eq!(
            older.signed_over(&with).unwrap().members,
            policy.signed_over(&without).unwrap().members,
            "{text}"
        );
    }
}

/// A misspelled key of `[secrets]` refuses every answer in force, in words
/// that hold no value of the table, which may be a password; an older
/// revision's is left out and named, and stops none of its answers but where
/// the keys are, which is asked of the head alone.
#[test]
fn unknown_key_of_secrets_is_refused_in_force_and_named_of_an_older_revision() {
    let text = "[secrets]\nstroe = \"vault://ci:SECRET@vault.acme.dev\"\nsign_in = []\n\
                [installations.live]\nchannel = \"beta\"\n";
    assert_eq!(
        refused_in_force(text),
        "[secrets] names stroe, which timber does not know: write store in its place"
    );
    let repo = Repo::new();
    let at = repo.at(text);
    let policy = repo.policy();
    let older = policy.older();
    assert_eq!(older.installations(&at).unwrap().len(), 1);
    assert_eq!(
        older.unknown_keys(&at),
        Ok(vec![UnknownKey {
            revision: at.clone(),
            table: Some("[secrets]".into()),
            key: "stroe".into(),
            instead: Some("store".into()),
        }])
    );
}

/// A signer whose verifier is misspelled reads at an older revision by the
/// text it was read by, so what it may claim there stands, and the key is
/// answered; in force the file is refused.
#[test]
fn unknown_key_in_a_verifiers_place_reads_as_the_verifier_at_an_older_revision() {
    let repo = Repo::new();
    let text = "[signers.main]\nwrokflow = \"acme\"\nkinds = [\"promotion\"]\n";
    let at = repo.at(text);
    let policy = repo.policy();
    let older = policy.older();
    let Required::Layout { signers, .. } = older.policy_for(&at, &Audience::Layout).unwrap() else {
        panic!("no policy for a layout")
    };
    assert_eq!(signers.len(), 1);
    assert_eq!(signers[0].id, SignerId::new("main"));
    assert_eq!(signers[0].verified_by, "acme");
    let told = older.unknown_keys(&at).unwrap();
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].instead.as_deref(), Some("workflow"));
    assert_eq!(
        refused_in_force(text),
        "[signers.main] names wrokflow, which timber does not know: write workflow in its place"
    );
}

/// A file that does not parse is unreadable in the parser's words, read
/// either way, and has no unknown key to answer.
#[test]
fn unknown_key_is_asked_in_vain_of_a_file_that_does_not_parse() {
    let repo = Repo::new();
    let text = "[channels\n";
    let at = repo.at(text);
    let parser = toml::from_str::<toml::Table>(text).unwrap_err().to_string();
    let policy = repo.policy();
    let answers = [
        policy.older().channels(&at).map(drop),
        policy.channels(&at).map(drop),
        policy.unknown_keys(&at).map(drop),
    ];
    for answer in answers {
        let Err(SeamError::Unreadable(u)) = answer else {
            panic!("answered {answer:?}, not unreadable")
        };
        assert_eq!(u.said.as_deref(), Some(parser.as_str()));
    }
    assert_eq!(
        Parsed::unknown_in(&ReadFrom::Checked, text.as_bytes()),
        vec![]
    );
}

// Requirement: A working tree's policy that cannot be read is unreadable

/// A file that is not well formed is unreadable naming the file and the
/// checkout, with the parser's own words.
#[test]
fn the_workflows_policy_of_a_malformed_file_is_unreadable() {
    let text = "[channels\n";
    let said = unreadable_checkout(text);
    let parser = toml::from_str::<toml::Table>(text).unwrap_err().to_string();
    assert_eq!(said, parser);
}

/// A file whose declarations are refused, or whose installations or
/// declarations are unreadable, at a revision answers the same here, in
/// the same words, naming the checkout in place of the revision.
#[test]
fn the_workflows_policy_is_refused_and_unreadable_as_at_a_revision() {
    let repo = Repo::new();
    let twice = format!("{}{}", component("web"), component("web"));
    let at = repo.at(&twice);
    let refused = repo.policy().declarations(&at).unwrap_err();
    assert!(matches!(refused, SeamError::Refused(_)), "{refused:?}");
    assert_eq!(repo.policy().workflow(), Err(refused));

    let setup = "[installations.cache]\nchannel = \"beta\"\n\
                 runs = { kind = \"linux\" }\nsetup = \"proto\"\n";
    let initial = "[version]\ninitial = \"one\"\n";
    for (text, not) in [
        (setup, {
            let at = repo.at(setup);
            repo.policy().installations(&at).unwrap_err()
        }),
        (initial, {
            let at = repo.at(initial);
            repo.policy().declarations(&at).unwrap_err()
        }),
    ] {
        let SeamError::Unreadable(at_revision) = not else {
            panic!("{text}: answered {not:?}, not unreadable")
        };
        let said = unreadable_checkout(text);
        assert_eq!(Some(said), at_revision.said, "{text}");
    }
}

/// The policy at a revision answers nothing for the checkout, and the
/// checkout's answers no revision: each is absent
/// (the-policy-is-read-from-a-landed-revision).
#[test]
fn the_workflows_policy_is_the_checkouts_alone() {
    let read = |from| Parsed::new(from, Givens::shipped().unwrap(), None, &|_| Ok(None)).unwrap();
    let at = Revision::new(JUDGED_AT);
    let landed = read(ReadFrom::Revision(at.clone()));
    let not = Policy::workflow(&landed).unwrap_err();
    assert!(matches!(not, SeamError::Absent(_)), "{not:?}");
    let checkout = read(ReadFrom::Checkout);
    assert_eq!(Policy::workflow(&checkout), Ok(WorkflowPolicy::default()));
    let not = Policy::workflow_action(&checkout, &at).unwrap_err();
    assert!(matches!(not, SeamError::Absent(_)), "{not:?}");
}

// Requirement: A root is named by a file the repository holds

/// The path of `acme`'s root in the tests' repository.
const ACME: &str = ".config/timber/roots/acme.json";

/// A trusted root naming a certificate authority and a log: Sigstore's
/// public-good root, as the pinned crates carry it.
fn trusted_root() -> Vec<u8> {
    sigstore_trust_root::SIGSTORE_PRODUCTION_TRUSTED_ROOT
        .as_bytes()
        .to_vec()
}

/// `[roots.authority]` naming the file at [`ACME`].
fn authority() -> String {
    format!("[roots.authority]\ntrusted_root = \"{ACME}\"\n\n")
}

// Requirement: A person is listed by their principal's id under a pinned
// domain

/// The root `acme`, with the trust domain it pins.
fn acme() -> Root {
    Root {
        name: "acme".into(),
        domain: Digest::of(b"acme's first entry"),
    }
}

/// `[roots.acme]` pinning its domain.
fn acme_pinned() -> String {
    format!("[roots.acme]\ndomain = \"{}\"\n\n", acme().domain)
}

/// `[roots.acme]` pinning its domain, and `[signers.chuck]` listing the
/// principal `sha256:7c2f…` under it, who may claim a promotion.
fn chuck_under_acme() -> String {
    format!(
        "{}[signers.chuck]\nkey = \"sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f@acme\"\nkinds = [\"promotion\"]\n\n",
        acme_pinned()
    )
}

/// `chuck`, the principal `sha256:7c2f…` of the domain that `acme` pins,
/// as the policy answers them.
fn chuck() -> NamedSigner {
    NamedSigner {
        id: SignerId::new("chuck"),
        verified_by: "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f@acme"
            .into(),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: Some(acme()),
        installations: None,
        machines: None,
    }
}

#[test]
fn a_person_is_named_with_the_domain_their_root_pins() {
    let repo = Repo::new();
    let at = repo.at(&chuck_under_acme());
    let read = repo.policy().at(&at).unwrap().read.unwrap();
    assert_eq!(read.signers["chuck"], chuck());
}

#[test]
fn a_root_changed_in_the_checkout_alone_is_read_as_the_revision_holds_it() {
    let repo = Repo::new();
    repo.put(ACME, &trusted_root());
    let at = repo.at(&authority().replace(ACME, &format!("./{ACME}")));
    repo.put(ACME, b"{ \"hello\": \"world\" }");
    let over = repo.policy().signed_over(&at).unwrap();
    assert_eq!(over.roots[0].digest, Digest::of(&trusted_root()));
}

// Requirement: A root may pin a trust domain by its first entry

/// A digest of a domain's form: `sha256:` and 64 lowercase hex digits.
const LOCAL: &str = "sha256:9be0c1a4e1f0b7d6c5a4938271605f4e3d2c1b0a99887766554433221100ffee";

/// `[roots.local]` pinning `domain`.
fn local_pinned(domain: &str) -> String {
    format!("[roots.local]\ndomain = \"{domain}\"\n\n")
}

#[test]
fn a_root_pins_a_local_domain_by_its_digest() {
    let repo = Repo::new();
    let at = repo.at(&local_pinned(LOCAL));
    assert_eq!(
        repo.policy().domains(&at),
        Ok(vec![PinnedDomain {
            root: "local".into(),
            domain: Digest::parse(LOCAL).unwrap(),
        }])
    );
}

#[test]
fn a_pin_changed_in_the_checkout_alone_is_read_as_the_revision_holds_it() {
    let repo = Repo::new();
    let at = repo.at(&local_pinned(LOCAL));
    let other = Digest::of(b"another domain's first entry");
    repo.write(&local_pinned(other.as_str()));
    let pinned = repo.policy().domains(&at).unwrap();
    assert_eq!(pinned.len(), 1);
    assert_eq!(pinned[0].domain.as_str(), LOCAL);
}

/// The policy answers the domains its roots pin, in order by the root's
/// name, and nothing of a root that names a trusted root's file; an
/// empty list where it pins none, or where the revision holds no file
/// (seam-contracts: The policy answers the trust domains it pins).
#[test]
fn the_policy_answers_each_domain_it_pins_and_no_trusted_root() {
    let repo = Repo::new();
    let home = Digest::of(b"home's first entry");
    let at = repo.at(&format!(
        "{}[roots.acme]\ntrusted_root = \"{ACME}\"\n\n[roots.home]\ndomain = \"{home}\"\n\n",
        local_pinned(LOCAL)
    ));
    assert_eq!(
        repo.policy().domains(&at),
        Ok(vec![
            PinnedDomain {
                root: "home".into(),
                domain: home,
            },
            PinnedDomain {
                root: "local".into(),
                domain: Digest::parse(LOCAL).unwrap(),
            },
        ])
    );
    let none = repo.at(&authority());
    assert_eq!(repo.policy().domains(&none), Ok(vec![]));
    *repo.written.borrow_mut() = None;
    let no_file = repo.commit();
    assert_eq!(repo.policy().domains(&no_file), Ok(vec![]));
}

// Requirement: A person's listing outside its form is unreadable, and
// Requirement: A root table that cannot be read is unreadable: the cases
// of `wrong/` a-person-under-a-trusted-roots-file,
// a-person-under-a-root-no-table-names, a-person-by-no-principals-id,
// a-root-naming-both,
// a-root-naming-neither, a-domain-of-no-digests-form,
// a-root-the-revision-lacks and a-root-outside-the-repository, and here
// the words each says.

/// What the policy at a revision whose file is `text` answers unreadable,
/// the words it said.
fn refused(text: &str) -> String {
    let repo = Repo::new();
    let at = repo.at(text);
    let refused = repo.policy().domains(&at).unwrap_err();
    let SeamError::Unreadable(unreadable) = &refused else {
        panic!("the file is refused as unreadable: {refused:?}");
    };
    assert!(
        unreadable.what.contains(POLICY_FILE) && unreadable.what.contains(at.as_str()),
        "{unreadable:?}"
    );
    unreadable.said.clone().unwrap_or_default()
}

#[test]
fn a_person_listed_outside_the_form_is_unreadable_naming_their_table_and_what_is_wrong() {
    let id = "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f";
    for (key, says) in [
        (format!("{id}@authority"), "pins no trust domain"),
        (format!("{id}@other"), "other"),
        (
            "mbr_7Q2@acme".to_string(),
            "a person is listed by their principal's id",
        ),
        (
            id.to_string(),
            "a person is listed as <principal id>@<root>",
        ),
    ] {
        let said = refused(&format!(
            "{}{}[signers.chuck]\nkey = \"{key}\"\nkinds = [\"promotion\"]\n",
            acme_pinned(),
            authority()
        ));
        assert!(said.starts_with("[signers.chuck] "), "{said}");
        assert!(said.contains(says), "{said}");
    }
}

#[test]
fn a_domain_of_no_digests_form_is_unreadable_naming_the_table_and_domain() {
    for written in ["sha256:9BE0", "9be0", &LOCAL.to_uppercase()] {
        let said = refused(&local_pinned(written));
        assert!(said.starts_with("[roots.local] names domain = "), "{said}");
        assert!(
            said.ends_with("a domain is `sha256:` and 64 lowercase hexadecimal digits, the leaf of its first entry"),
            "{said}"
        );
    }
    let said = refused("[roots.local]\ndomain = 7\n");
    assert!(
        said.starts_with("[roots.local] domain is not a string"),
        "{said}"
    );
}

#[test]
fn a_root_naming_both_or_neither_is_unreadable_saying_it_names_one_of_the_two() {
    let both = refused(&format!(
        "[roots.local]\ntrusted_root = \"{ACME}\"\ndomain = \"{LOCAL}\"\n"
    ));
    assert!(
        both.starts_with("[roots.local] names both trusted_root and domain"),
        "{both}"
    );
    assert!(both.contains("a root names one of the two"), "{both}");
    let neither = refused("[roots.local]\n");
    assert!(
        neither.starts_with("[roots.local] names neither trusted_root nor domain"),
        "{neither}"
    );
    assert!(neither.contains("a root names one of the two"), "{neither}");
}

#[test]
fn a_root_file_the_revision_lacks_or_outside_the_repository_is_unreadable() {
    let lacks = refused("[roots.acme]\ntrusted_root = \".config/timber/roots/none.json\"\n");
    assert!(
        lacks.starts_with("[roots.acme] names trusted_root = \".config/timber/roots/none.json\", and the revision holds no file .config/timber/roots/none.json"),
        "{lacks}"
    );
    let outside = refused("[roots.acme]\ntrusted_root = \"../acme.json\"\n");
    assert!(
        outside.starts_with(
            "[roots.acme] names trusted_root = \"../acme.json\", a path that leaves the repository"
        ),
        "{outside}"
    );
}

// Requirement: A signer names every machine of a pinned domain, and
// Requirement: A signer of every machine names a root that pins a domain,
// Requirement: A signer of every machine claims a report alone, and
// Requirement: No require names a signer of every machine

/// `[roots.local]` pinning `domain`, and `[signers.machines]` naming
/// every machine of it, its table's further lines `lines`.
fn every_machine_of_local(domain: &str, lines: &str) -> String {
    format!(
        "{}[signers.machines]\nmachines = \"local\"\n{lines}\n",
        local_pinned(domain)
    )
}

/// The signer of every machine of `local`'s domain, `domain`, that may
/// claim a report and nothing else.
fn every_machine(domain: &str) -> NamedSigner {
    NamedSigner {
        id: SignerId::new("machines"),
        verified_by: "local".into(),
        kinds: vec![ClaimKind::Report],
        checks: vec![],
        root: None,
        machines: Some(Machines {
            root: "local".into(),
            domain: Digest::parse(domain).unwrap(),
            machine: None,
        }),
        installations: None,
    }
}

/// The words the policy for `audience` at a revision whose file is
/// `text` answers unreadable with, naming the file and the revision.
fn refused_for(text: &str, audience: &Audience) -> String {
    let repo = Repo::new();
    let at = repo.at(text);
    let refused = repo.policy().policy_for(&at, audience).unwrap_err();
    let SeamError::Unreadable(unreadable) = &refused else {
        panic!("the file is refused as unreadable: {refused:?}");
    };
    assert!(
        unreadable.what.contains(POLICY_FILE) && unreadable.what.contains(at.as_str()),
        "{unreadable:?}"
    );
    unreadable.said.clone().unwrap_or_default()
}

#[test]
fn a_signer_of_every_machine_names_every_machine_of_the_local_domain_for_a_report_alone() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[signers.laptop]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"provenance\"]\n",
        every_machine_of_local(LOCAL, "kinds = [\"report\"]")
    ));
    let Required::Layout { signers, .. } =
        repo.policy().policy_for(&at, &Audience::Layout).unwrap()
    else {
        panic!("a layout's policy is a layout's");
    };
    assert_eq!(signers, vec![every_machine(LOCAL), laptop()]);
}

#[test]
fn a_signer_of_every_machine_names_the_machines_of_the_landed_revisions_domain() {
    let repo = Repo::new();
    let at = repo.at(&every_machine_of_local(LOCAL, "kinds = [\"report\"]"));
    let other = Digest::of(b"another domain's first entry");
    repo.write(&every_machine_of_local(
        other.as_str(),
        "kinds = [\"report\"]",
    ));
    let read = repo.policy().at(&at).unwrap().read.unwrap();
    assert_eq!(read.signers["machines"], every_machine(LOCAL));
}

#[test]
fn a_signer_of_every_machine_under_a_root_no_table_names_is_unreadable() {
    let said = refused(&format!(
        "{}[signers.machines]\nmachines = \"other\"\nkinds = [\"report\"]\n",
        local_pinned(LOCAL)
    ));
    assert!(
        said.starts_with(
            "[signers.machines] names every machine of the root other, and no [roots] table holds it"
        ),
        "{said}"
    );
    assert!(
        said.contains("a signer of every machine is named under a root that pins a trust domain"),
        "{said}"
    );
}

#[test]
fn a_signer_of_every_machine_under_a_trusted_roots_file_is_unreadable() {
    let said = refused(&format!(
        "[roots.acme]\ntrusted_root = \"{ACME}\"\n\n[signers.machines]\nmachines = \"acme\"\nkinds = [\"report\"]\n"
    ));
    assert!(
        said.starts_with("[signers.machines] names every machine of the root acme, and [roots.acme] names a trusted root's file and pins no trust domain"),
        "{said}"
    );
}

#[test]
fn a_signer_of_every_machine_given_a_promotion_is_unreadable_naming_it() {
    let said = refused(&every_machine_of_local(
        LOCAL,
        "kinds = [\"report\", \"promotion\"]",
    ));
    assert_eq!(
        said,
        "[signers.machines] names promotion among its kinds, and a signer of every machine claims a report alone: a machine's key signs only for its machine"
    );
}

#[test]
fn a_signer_of_every_machine_given_a_check_is_unreadable_naming_checks() {
    let said = refused(&every_machine_of_local(
        LOCAL,
        "kinds = [\"report\"]\nchecks = [\"cli:test\"]",
    ));
    assert!(
        said.starts_with(
            "[signers.machines] names checks, and a signer of every machine claims a report alone"
        ),
        "{said}"
    );
}

#[test]
fn a_signer_of_every_machine_beside_a_key_is_unreadable_naming_both() {
    let said = refused(&every_machine_of_local(
        LOCAL,
        &format!("ssh = \"{LAPTOP_KEY}\"\nkinds = [\"report\"]"),
    ));
    assert_eq!(
        said,
        "[signers.machines] names machines, ssh besides kinds, checks and installations, and a signer is verified by one key"
    );
}

#[test]
fn a_signer_of_every_machine_named_by_a_require_is_unreadable_naming_its_table() {
    let entry = "require = [{ kind = \"provenance\", signers = [\"machines\"] }]";
    let signers = every_machine_of_local(LOCAL, "kinds = [\"report\"]");
    for (table, audience) in [
        ("[acceptance]", Audience::Acceptance),
        ("[layout]", Audience::Layout),
        ("[channels.beta]", Audience::Channel(id(None, "beta"))),
    ] {
        let said = refused_for(&format!("{signers}{table}\n{entry}\n"), &audience);
        assert!(
            said.starts_with(&format!(
                "{table} requires a claim of the signer machines, every machine of the root local, which claims a report alone"
            )),
            "{said}"
        );
    }
}

// Requirement: The profile answers what a signature of the policy is over

/// A file naming `authority`'s file and `acme`'s domain, and listing
/// `chuck` as a member that may claim a promotion, is answered by its
/// bytes' digest, which hold the pinned domain, `authority` alone among
/// the roots with its path and its file's digest, and `chuck` among the
/// members, the signers that are no members left out
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
#[test]
fn a_file_with_one_root_is_signed_over_its_digests_and_its_members() {
    let repo = Repo::new();
    let text = format!(
        "{}{}{}{}",
        signers(),
        ci_table(),
        authority(),
        chuck_under_acme()
    );
    let at = repo.at(&text);
    let over = repo.policy().signed_over(&at).unwrap();
    assert_eq!(over.policy, Digest::of(text.as_bytes()));
    assert_eq!(
        over.roots,
        vec![RootFile {
            name: "authority".into(),
            path: ACME.into(),
            digest: Digest::of(&trusted_root()),
        }]
    );
    assert_eq!(over.members, vec![chuck()]);
}

/// The digests are those of the files at the revision asked, whatever a
/// checkout holds written and not committed.
#[test]
fn a_checkouts_edit_is_not_what_a_signature_is_over() {
    let repo = Repo::new();
    let text = authority();
    let at = repo.at(&text);
    repo.write(&format!("{text}{}", ci_table()));
    repo.put(ACME, b"{ \"hello\": \"world\" }");
    let over = repo.policy().signed_over(&at).unwrap();
    assert_eq!(over.policy, Digest::of(text.as_bytes()));
    assert_eq!(over.roots[0].digest, Digest::of(&trusted_root()));
}

/// A `[roots]` table naming a file the revision lacks makes what a
/// signature is over unreadable, naming the file, the revision and the
/// table, as each answer of that revision is.
#[test]
fn a_root_file_the_revision_lacks_is_unreadable() {
    let repo = Repo::new();
    let at = repo.at(&authority().replace(ACME, ".config/timber/roots/gone.json"));
    let not = repo.policy().signed_over(&at).unwrap_err();
    let SeamError::Unreadable(u) = &not else {
        panic!("answered {not:?}, not unreadable")
    };
    assert!(u.what.contains(POLICY_FILE), "{not}");
    assert!(u.what.contains(at.as_str()), "{not}");
    let said = u.said.as_deref().unwrap_or_default();
    assert!(said.contains("[roots.authority]"), "{said}");
    assert!(said.contains(".config/timber/roots/gone.json"), "{said}");
    assert_eq!(
        repo.policy().channels(&at).unwrap_err().to_string(),
        not.to_string()
    );
}

/// A revision with no policy file is signed over the digest of no bytes,
/// no root and no member.
#[test]
fn a_revision_with_no_file_is_signed_over_nothing() {
    let repo = Repo::new();
    let at = repo.commit();
    assert_eq!(
        repo.policy().signed_over(&at).unwrap(),
        SignedOver::nothing()
    );
}

// Requirement: A require names a report only as a soak; a test names its
// suite and its installation; a soak its installation and its soak time

/// `ci`, which may claim a promotion; `qa`, which may claim a test and a
/// review; `deployer`, which may claim a report; and `staging`, an
/// installation following `beta`; then `line`.
fn with_staging(line: &str) -> String {
    format!(
        "{}[signers.qa]\nssh = \"ssh-ed25519 QQQQ\"\nkinds = [\"test\", \"review\"]\n\n\
         [signers.deployer]\nssh = \"ssh-ed25519 DDDD\"\nkinds = [\"report\"]\n\n\
         [installations.staging]\nchannel = \"beta\"\n\n{line}",
        ci_table()
    )
}

fn qa() -> NamedSigner {
    NamedSigner {
        id: SignerId::new("qa"),
        verified_by: "ssh-ed25519 QQQQ".into(),
        kinds: vec![ClaimKind::Test, ClaimKind::Review],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

fn deployer() -> NamedSigner {
    NamedSigner {
        id: SignerId::new("deployer"),
        verified_by: "ssh-ed25519 DDDD".into(),
        kinds: vec![ClaimKind::Report],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

/// A test of `suite` on `installation` by `qa`, each where it names it.
fn test_of(suite: Option<&str>, installation: Option<&str>) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Test,
        check: None,
        installation: installation.map(InstallationName::new),
        suite: suite.map(Suite::new),
        soak_time: None,
        signers: vec![qa()],
        asked_of: AskedOf::Built,
    }
}

/// A soak of `installation` for `soak_time` by `deployer`.
fn soak_of(installation: &str, soak_time: &str) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Report,
        check: None,
        installation: Some(InstallationName::new(installation)),
        suite: None,
        soak_time: Some(SoakTime::parse(soak_time).unwrap()),
        signers: vec![deployer()],
        asked_of: AskedOf::Every,
    }
}

/// The claims the policy for `channel` requires in the file `text`.
fn required_by(text: &str, channel: &str) -> SeamResult<Vec<RequiredClaim>> {
    let repo = Repo::new();
    let at = repo.at(text);
    channel_policy(&repo.policy(), &at, &id(None, channel)).map(|r| r.claims().to_vec())
}

/// The words `answer` is unreadable with.
pub(super) fn said<T: std::fmt::Debug>(answer: SeamResult<T>) -> String {
    match answer {
        Err(SeamError::Unreadable(u)) => u.said.unwrap_or_default(),
        other => panic!("answered {other:?}, not unreadable"),
    }
}

/// A report a `require` names, with no installation or with one and no
/// soak time, is unreadable naming its table, the report and `soak_time`:
/// a report is required of an installation as a soak, or by the channel
/// an `after` makes
/// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
#[test]
fn a_require_names_a_report_only_as_a_soak() {
    let by_name = said(required_by(
        &with_staging(
            "[channels.us]\nrequire = [{ kind = \"report\", signers = [\"deployer\"] }]\n",
        ),
        "us",
    ));
    assert!(
        by_name.starts_with("[channels.us] requires a report naming no soak_time"),
        "{by_name}"
    );
    let of_staging = said(required_by(
        &with_staging(
            "[channels.stable]\nrequire = [{ kind = \"report\", installation = \"staging\", signers = [\"deployer\"] }]\n",
        ),
        "stable",
    ));
    assert!(
        of_staging.starts_with("[channels.stable] requires a report naming no soak_time"),
        "{of_staging}"
    );
}

/// A test in a channel's `require` names its suite and the installation
/// it passed on, and the policy answers both; a suite of no characters is
/// unreadable naming the table and `suite`, and so is a suite in
/// `[acceptance]` (stable-moves-once-every-requirement-of-its-policy-holds).
#[test]
fn a_test_in_a_channels_require_names_its_suite_and_its_installation() {
    assert_eq!(
        required_by(
            &with_staging(
                "[channels.stable]\nrequire = [{ kind = \"test\", suite = \"e2e\", installation = \"staging\", signers = [\"qa\"] }]\n",
            ),
            "stable",
        ),
        Ok(vec![test_of(Some("e2e"), Some("staging"))])
    );
    let empty = said(required_by(
        &with_staging(
            "[channels.stable]\nrequire = [{ kind = \"test\", suite = \"\", signers = [\"qa\"] }]\n",
        ),
        "stable",
    ));
    assert!(
        empty.starts_with("[channels.stable] requires a test naming a suite of no characters"),
        "{empty}"
    );
    let repo = Repo::new();
    let at = repo.at(&with_staging(
        "[acceptance]\nrequire = [{ kind = \"test\", suite = \"e2e\", signers = [\"qa\"] }]\n",
    ));
    let acceptance = said(repo.policy().policy_for(&at, &Audience::Acceptance));
    assert!(
        acceptance.starts_with("[acceptance] requires a test naming suite,"),
        "{acceptance}"
    );
}

/// A report naming its installation and a soak time is a soak, answered
/// as a required report of that installation with that soak time by the
/// signers it names; in `[acceptance]` it is unreadable naming the table
/// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
#[test]
fn a_soak_in_a_channels_require_names_its_installation_and_its_soak_time() {
    let soak = "{ kind = \"report\", installation = \"staging\", soak_time = \"48h\", signers = [\"deployer\"] }";
    assert_eq!(
        required_by(
            &with_staging(&format!("[channels.stable]\nrequire = [{soak}]\n")),
            "stable"
        ),
        Ok(vec![soak_of("staging", "48h")])
    );
    let repo = Repo::new();
    let at = repo.at(&with_staging(&format!(
        "[acceptance]\nrequire = [{soak}]\n"
    )));
    let acceptance = said(repo.policy().policy_for(&at, &Audience::Acceptance));
    assert!(
        acceptance.starts_with("[acceptance] requires a report naming installation,"),
        "{acceptance}"
    );
}

/// The file whose `stable` requires a soak of `staging` for the soak time
/// `time`, as the file writes it.
fn soaking(time: &str) -> String {
    with_staging(&format!(
        "[channels.stable]\nrequire = [{{ kind = \"report\", installation = \"staging\", soak_time = {time}, signers = [\"deployer\"] }}]\n"
    ))
}

/// A soak time is a whole number and one unit, answered as written.
#[test]
fn length_of_time_soak_is_answered_as_written() {
    for (written, seconds) in [("2d", 172_800), ("1w", 604_800), ("90s", 90)] {
        let required = required_by(&soaking(&format!("{written:?}")), "stable").unwrap();
        assert_eq!(required, vec![soak_of("staging", written)]);
        let time = required[0].soak_time.as_ref().unwrap();
        assert_eq!((time.as_str(), time.seconds()), (written, seconds));
    }
}

/// Any other value is unreadable naming the table, the key and the value,
/// with what to write; a number is told that it is written in quotes.
#[test]
fn length_of_time_soak_of_another_form_is_unreadable() {
    for (written, words) in [
        ("\"1h30m\"", "`1h30m` has more than one part: write `90m`"),
        (
            "\"48\"",
            "`48` has no unit: write `48s`, `48m`, `48h`, `48d` or `48w`",
        ),
        (
            "48",
            "`48` has no unit: write `48s`, `48m`, `48h`, `48d` or `48w`, in quotes",
        ),
        (
            "\"0h\"",
            "`0h` is under the least time, `1s`: write `1s` or more",
        ),
    ] {
        assert_eq!(
            said(required_by(&soaking(written), "stable")),
            format!("[channels.stable] soak_time: {words}"),
            "{written}"
        );
    }
}

/// A soak's installation is one the file declares in the channel's
/// component; another makes the channels and the policy for the channel
/// unreadable naming the table and the installation.
#[test]
fn a_soaks_installation_is_one_of_the_channels_component() {
    let text = with_staging(
        "[channels.stable]\nrequire = [{ kind = \"report\", installation = \"qa\", soak_time = \"48h\", signers = [\"deployer\"] }]\n",
    );
    let repo = Repo::new();
    let at = repo.at(&text);
    let channels = said(repo.policy().channels(&at));
    assert_eq!(
        channels,
        "[channels.stable] requires a soak of qa, and [installations] does not declare qa"
    );
    assert_eq!(said(required_by(&text, "stable")), channels);
}

/// beta, auto and bound to no channel, takes each publish at once, so a
/// soak in its table is unreadable naming it; a manual stable bound to
/// beta may require one.
#[test]
fn a_channel_that_takes_each_publish_requires_nothing_of_an_installation() {
    let soak = "{ kind = \"report\", installation = \"staging\", soak_time = \"1h\", signers = [\"deployer\"] }";
    let repo = Repo::new();
    let at = repo.at(&with_staging(&format!(
        "[channels.beta]\nrequire = [{soak}]\n"
    )));
    let beta = said(repo.policy().channels(&at));
    assert!(
        beta.starts_with(
            "[channels.beta] requires a soak of staging, and beta is auto and bound to no channel"
        ),
        "{beta}"
    );
    let test = said(required_by(
        &with_staging(
            "[channels.beta]\nrequire = [{ kind = \"test\", installation = \"staging\", signers = [\"qa\"] }]\n",
        ),
        "beta",
    ));
    assert!(
        test.starts_with("[channels.beta] requires a test on staging,"),
        "{test}"
    );
    assert_eq!(
        required_by(
            &with_staging(&format!("[channels.stable]\nrequire = [{soak}]\n")),
            "stable"
        ),
        Ok(vec![soak_of("staging", "1h")])
    );
}

/// A check is named on a verdict or a required check alone: a review
/// naming one is unreadable naming the table, the kind and `check`.
#[test]
fn a_check_is_named_on_a_verdict_or_a_required_check_alone() {
    let words = said(required_by(
        &with_staging(
            "[channels.stable]\nrequire = [{ kind = \"review\", check = \"cli:test\", signers = [\"qa\"] }]\n",
        ),
        "stable",
    ));
    assert_eq!(
        words,
        "[channels.stable] requires a review naming check, and check is named on a verdict or a required check alone: a check is the landing's name of a verdict"
    );
}

// Requirement: A channel requires a check of a version by its name, asked
// of the version once

/// `forge`, which may claim a verdict of each of `checks`.
fn forge(checks: &[&str]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new("forge"),
        verified_by: "ssh-ed25519 FFFF".into(),
        kinds: vec![ClaimKind::Verdict],
        checks: checks.iter().copied().map(Check::new).collect(),
        root: None,
        installations: None,
        machines: None,
    }
}

/// `forge`'s table, `box`'s, which may claim a rebuild, and then `rest`
/// after [`with_staging`]'s.
fn with_forge(checks: &[&str], rest: &str) -> String {
    with_staging(&format!(
        "[signers.forge]\nssh = \"ssh-ed25519 FFFF\"\nkinds = [\"verdict\"]\nchecks = {}\n\n\
         [signers.box]\nssh = \"ssh-ed25519 BBBB\"\nkinds = [\"rebuild\"]\n\n{rest}",
        quoted(checks.iter().copied())
    ))
}

/// The required check `check`, counted from `signer` and asked of the
/// version once.
fn required_check(check: &str, signer: NamedSigner) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Check,
        check: Some(Check::new(check)),
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![signer],
        asked_of: AskedOf::Version,
    }
}

/// `stable`'s `require` holding two checks and a rebuild is answered in
/// its order: each check by its name, counted from `forge` and asked of
/// the version once, and the rebuild asked of built artifacts alone. A
/// check naming none, and one naming a suite, an installation or a soak
/// time, is unreadable naming the table, the kind and the key
/// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
#[test]
fn stable_requires_two_checks_and_a_rebuild() {
    let checks = ["cli:test-tools", "cli:test-e2e"];
    let stable = |entries: &str| {
        required_by(
            &with_forge(
                &checks,
                &format!("[channels.stable]\nrequire = [{entries}]\n"),
            ),
            "stable",
        )
    };
    let claims = stable(
        "{ kind = \"check\", check = \"cli:test-tools\", signers = [\"forge\"] }, \
         { kind = \"check\", check = \"cli:test-e2e\", signers = [\"forge\"] }, \
         { kind = \"rebuild\", signers = [\"box\"] }",
    )
    .unwrap();
    assert_eq!(
        claims[..2],
        checks.map(|check| required_check(check, forge(&checks)))
    );
    assert_eq!(claims.len(), 3);
    assert_eq!(claims[2].kind, ClaimKind::Rebuild);
    assert_eq!(claims[2].asked_of, AskedOf::Built);

    for (none, named) in [
        ("{ kind = \"check\", signers = [\"forge\"] }", "no check"),
        (
            "{ kind = \"check\", check = \"\", signers = [\"forge\"] }",
            "no check",
        ),
        (
            "{ kind = \"check\", check = \"cli:test-e2e\", installation = \"staging\", signers = [\"forge\"] }",
            "installation",
        ),
        (
            "{ kind = \"check\", check = \"cli:test-e2e\", suite = \"e2e\", signers = [\"forge\"] }",
            "suite",
        ),
        (
            "{ kind = \"check\", check = \"cli:test-e2e\", soak_time = \"1h\", signers = [\"forge\"] }",
            "soak_time",
        ),
    ] {
        let words = said(stable(none));
        assert!(
            words.starts_with(&format!("[channels.stable] requires a check naming {named}")),
            "{words}"
        );
    }
}

/// The `require` of an installation that makes a channel may hold a
/// check: the channel `eu`, made by its `after`, requires it before the
/// report of `us`.
#[test]
fn a_canarys_installation_requires_a_check() {
    let text = with_forge(
        &["cli:test-e2e"],
        "[installations.us]\nchannel = \"stable\"\n\n\
         [installations.eu]\nchannel = \"stable\"\nafter = [\"us\"]\n\
         require = [{ kind = \"check\", check = \"cli:test-e2e\", signers = [\"forge\"] }]\n",
    );
    assert_eq!(
        required_by(&text, "eu"),
        Ok(vec![
            required_check("cli:test-e2e", forge(&["cli:test-e2e"])),
            report_of_us(None),
        ])
    );
}

/// The signer of a required check is handed on with what its own table
/// lets it claim, a verdict of that check: `kinds` and `checks` as
/// written, with nothing of the kind `check` added.
#[test]
fn a_required_checks_signer_may_claim_its_verdict() {
    let claims = required_by(
        &with_forge(
            &["cli:test-tools"],
            "[channels.stable]\nrequire = [{ kind = \"check\", check = \"cli:test-tools\", signers = [\"forge\"] }]\n",
        ),
        "stable",
    )
    .unwrap();
    let [claim] = claims.as_slice() else {
        panic!("{claims:?}")
    };
    let [signer] = claim.signers.as_slice() else {
        panic!("{claim:?}")
    };
    assert_eq!(signer.id, SignerId::new("forge"));
    assert_eq!(signer.kinds, [ClaimKind::Verdict]);
    assert_eq!(signer.checks, [Check::new("cli:test-tools")]);
}

// Requirement: An installation's require is its channel's own claims; an
// after installation's soak time makes each of its reports a soak

/// `us` following `stable`, and `eu` after it with `words`.
fn eu_after_us(words: &str) -> String {
    with_staging(&format!(
        "[installations.us]\nchannel = \"stable\"\n\n[installations.eu]\nchannel = \"stable\"\nafter = [\"us\"]\n{words}"
    ))
}

/// A report of `us` by `deployer`, a soak where it names a soak time.
fn report_of_us(soak_time: Option<&str>) -> RequiredClaim {
    RequiredClaim {
        soak_time: soak_time.map(|t| SoakTime::parse(t).unwrap()),
        ..soak_of("us", "1h")
    }
}

/// A canary's second installation names `soak_time` and `require`, and the
/// channels answer lists `eu` auto, bound to `stable`, coming after `us`
/// and naming the soak time, so it moves on its requirements
/// (a-canary-waits-for-the-first-installations-smoke-check-and-soak).
#[test]
fn a_canarys_second_installation_is_read() {
    let repo = Repo::new();
    let at = repo.at(&eu_after_us(
        "soak_time = \"1h\"\n\
         require = [{ kind = \"test\", suite = \"smoke\", installation = \"us\", signers = [\"deployer\"] }]\n",
    ));
    let eu = DeclaredChannel {
        after: vec![InstallationName::new("us")],
        soak_time: Some(SoakTime::parse("1h").unwrap()),
        ..bound(auto(id(None, "eu")), "stable")
    };
    let mut in_force = givens(None);
    in_force.push(eu.clone());
    assert_eq!(repo.policy().listed(&at), Ok(sorted(in_force)));
    assert!(eu.moves_on_requirements() && !eu.moves_on_reports());
}

/// eu, after us, requires the smoke check on us its `require` names, then
/// a report of us; naming `soak_time`, a soak of us for that time in the
/// report's place, by the signers that may claim a report.
#[test]
fn eu_waits_for_the_smoke_check_on_us_and_soaks_on_us() {
    let smoke = RequiredClaim {
        signers: vec![deployer()],
        ..test_of(Some("smoke"), Some("us"))
    };
    let require = "require = [{ kind = \"test\", suite = \"smoke\", installation = \"us\", signers = [\"deployer\"] }]\n";
    assert_eq!(
        required_by(&eu_after_us(require), "eu"),
        Ok(vec![smoke.clone(), report_of_us(None)])
    );
    assert_eq!(
        required_by(&eu_after_us("soak_time = \"1h\"\n"), "eu"),
        Ok(vec![report_of_us(Some("1h"))])
    );
    assert_eq!(
        required_by(
            &eu_after_us(&format!("soak_time = \"1h\"\n{require}")),
            "eu"
        ),
        Ok(vec![smoke, report_of_us(Some("1h"))])
    );
}

/// The manual installation `prod`'s `require` comes first among its
/// channel's claims, then its line's.
#[test]
fn an_installations_require_comes_before_its_lines() {
    let text = with_staging(
        "[signers.box]\nssh = \"ssh-ed25519 BBBB\"\nkinds = [\"rebuild\"]\n\n\
         [installations.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n\
         require = [{ kind = \"review\", signers = [\"qa\"] }]\n\n\
         [channels.prod]\nrequire = [{ kind = \"rebuild\", signers = [\"box\"] }]\n",
    );
    let claims = required_by(&text, "prod").unwrap();
    assert_eq!(
        claims
            .iter()
            .map(|c| (c.kind, c.signers[0].id.to_string()))
            .collect::<Vec<_>>(),
        vec![
            (ClaimKind::Review, "qa".to_string()),
            (ClaimKind::Rebuild, "box".to_string()),
        ]
    );
}

/// `require` on an installation that makes no channel is unreadable naming
/// the table and the key, the channel it follows naming what a move into
/// it requires; so is `soak_time` on one naming no `after`, and a soak time
/// outside its form.
#[test]
fn an_installations_words_outside_c10_are_unreadable() {
    let (channels, policy) = unreadable_with(
        "[installations.site]\nchannel = \"stable\"\nrequire = [{ kind = \"review\", signers = [\"qa\"] }]\n",
        "stable",
    );
    assert_eq!(
        channels,
        "[installations.site] names require, and site makes no channel: the channel it follows, stable, names what a move into it requires (C.10)"
    );
    assert_eq!(policy, channels);
    let (channels, _) = unreadable_with(
        "[installations.site]\nchannel = \"stable\"\nsoak_time = \"1h\"\n",
        "stable",
    );
    assert!(
        channels.starts_with("[installations.site] names soak_time, and names no after"),
        "{channels}"
    );
    let repo = Repo::new();
    let at = repo.at(&eu_after_us("soak_time = \"1h30m\"\n"));
    assert_eq!(
        said(repo.policy().channels(&at)),
        "[installations.eu] soak_time: `1h30m` has more than one part: write `90m`"
    );
}

// Requirement: A report signer may name the installations its reports
// count for; a list out of form is unreadable

/// `[signers.<name>]`, listed by an SSH key of its own, claiming `kinds`,
/// then `line`.
fn listed_signer(name: &str, kinds: &[&str], line: &str) -> String {
    format!(
        "[signers.{name}]\nssh = \"ssh-ed25519 {name}\"\nkinds = {}\n{line}\n",
        quoted(kinds.iter().copied())
    )
}

/// `name`, as [`listed_signer`] writes one that claims reports alone, its
/// reports counting for `installations`, or for every one where none.
fn a_reporter(name: &str, installations: Option<&[&str]>) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(name),
        verified_by: format!("ssh-ed25519 {name}"),
        kinds: vec![ClaimKind::Report],
        checks: vec![],
        root: None,
        installations: installations.map(|i| i.iter().map(ToString::to_string).collect()),
        machines: None,
    }
}

/// The words acceptance, the channels, the installations, a layout and the
/// channel `stable` are each unreadable with in the file `text`, which are
/// the same words.
fn refused_in_every_answer(text: &str) -> String {
    let repo = Repo::new();
    let at = repo.at(text);
    let policy = repo.policy();
    let words = said(policy.policy_for(&at, &Audience::Acceptance));
    assert_eq!(said(policy.channels(&at)), words);
    assert_eq!(said(policy.installations(&at)), words);
    assert_eq!(said(policy.policy_for(&at, &Audience::Layout)), words);
    assert_eq!(
        said(channel_policy(&policy, &at, &id(None, "stable"))),
        words
    );
    words
}

/// A signer's list is answered as written, in the form the file's
/// components ask, and narrows its reports alone; a signer with none
/// answers none.
#[test]
fn a_signers_installations_are_answered_as_written() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}{}[installations.control-plane.staging]\nchannel = \"beta\"\n\n\
         [installations.control-plane.production]\nchannel = \"stable\"\n",
        component("control-plane"),
        listed_signer(
            "timber",
            &["provenance", "promotion", "report"],
            "installations = [\"control-plane.staging\"]\n"
        ),
        listed_signer("deployer", &["report"], ""),
    ));
    let read = repo.policy().at(&at).unwrap().read.unwrap();
    let timber = &read.signers["timber"];
    assert_eq!(
        timber.installations,
        Some(vec!["control-plane.staging".to_string()])
    );
    let of = ComponentName::new("control-plane");
    let (staging, production) = (
        InstallationName::new("staging"),
        InstallationName::new("production"),
    );
    assert!(timber.may_report(&of, &staging) && !timber.may_report(&of, &production));
    assert_eq!(read.signers["deployer"], a_reporter("deployer", None));
    // Its promotion counts for each channel, as with no list.
    let stable = channel_policy(&repo.policy(), &at, &id(Some("control-plane"), "stable")).unwrap();
    assert_eq!(stable.promoted_by(), std::slice::from_ref(timber));
}

/// A list is read on a signer listed by an SSH key, a workflow identity, a
/// KMS key and a person's principal, each verified as written.
#[test]
fn a_signers_installations_on_each_form_of_signer() {
    let forms = [
        ("ssh", "ssh-ed25519 AAAA host@srv"),
        (
            "workflow",
            "https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main",
        ),
        ("kms", "arn:aws:kms:us-east-1:111122223333:key/k"),
        (
            KEY,
            "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f@acme",
        ),
    ];
    let mut text = acme_pinned();
    for (key, verifier) in forms {
        text.push_str(&format!(
            "[signers.by-{key}]\n{key} = \"{verifier}\"\nkinds = [\"report\"]\ninstallations = [\"srv\"]\n\n"
        ));
    }
    text.push_str("[installations.srv]\nchannel = \"beta\"\n");
    let repo = Repo::new();
    let at = repo.at(&text);
    let read = repo.policy().at(&at).unwrap().read.unwrap();
    for (key, verifier) in forms {
        let signer = &read.signers[&format!("by-{key}")];
        assert_eq!(signer.verified_by, verifier);
        assert_eq!(signer.installations, Some(vec!["srv".to_string()]));
        assert_eq!(signer.root.is_some(), key == KEY);
    }
    assert!(repo.policy().installations(&at).is_ok());
}

/// A list out of form is unreadable in every answer, naming the signer's
/// table, `installations` and the entry at fault.
#[test]
fn a_signers_installations_out_of_form_are_unreadable_in_every_answer() {
    let production = "[installations.production]\nchannel = \"stable\"\n";
    let mac = |list: &str| {
        refused_in_every_answer(&format!(
            "{}{production}",
            listed_signer("mac", &["report"], &format!("installations = {list}\n"))
        ))
    };
    assert_eq!(
        mac("[\"production\", \"prod\"]"),
        "[signers.mac] installations names prod, which is no installation .config/timber.toml declares: an entry is written <name>, and the file declares no component"
    );
    assert_eq!(
        mac("[]"),
        "[signers.mac] installations is empty, and it would let the signer report nothing: name an installation, or leave the key out for every installation"
    );
    let other = mac("\"production\"");
    assert!(
        other.starts_with("[signers.mac] installations: "),
        "{other}"
    );
    // The kinds are judged first, whatever the list holds.
    for list in ["[\"production\"]", "[]", "[\"prod\"]"] {
        assert_eq!(
            refused_in_every_answer(&format!(
                "{}{production}",
                listed_signer("ci", &["provenance"], &format!("installations = {list}\n"))
            )),
            "[signers.ci] installations is on a signer whose kinds lack report, and the list narrows reports alone: name report among its kinds, or leave installations out"
        );
    }
}

/// An entry is written `<component>.<name>` where the file declares
/// components, and `<name>` where it declares none; the other form names
/// no installation.
#[test]
fn a_signers_installations_are_written_with_their_component_where_one_is_declared() {
    let staging = |entry: &str| {
        listed_signer(
            "job",
            &["report"],
            &format!("installations = [\"{entry}\"]\n"),
        )
    };
    let declared = format!(
        "{}[installations.control-plane.staging]\nchannel = \"beta\"\n\n",
        component("control-plane")
    );
    let repo = Repo::new();
    let at = repo.at(&format!("{declared}{}", staging("control-plane.staging")));
    assert!(repo.policy().installations(&at).is_ok());
    for entry in ["staging", "web.staging", "control-plane.production"] {
        assert_eq!(
            refused_in_every_answer(&format!("{declared}{}", staging(entry))),
            format!("[signers.job] installations names {entry}, which is no installation .config/timber.toml declares: an entry is written <component>.<name>, and the file declares components")
        );
    }

    let bare = "[installations.staging]\nchannel = \"beta\"\n\n";
    let at = repo.at(&format!("{bare}{}", staging("staging")));
    assert!(repo.policy().installations(&at).is_ok());
    let words = refused_in_every_answer(&format!("{bare}{}", staging("web.staging")));
    assert!(words.contains("names web.staging,"), "{words}");
}

/// Where a signer names a list, a file that holds an installation's table
/// out of its form answers that table's words, and where none does
/// acceptance never reads the installations.
#[test]
fn a_signers_installations_beside_a_table_out_of_form_answer_its_words() {
    let job = listed_signer("job", &["report"], "installations = [\"staging\"]\n");
    let nested = "[installations.web.staging]\nchannel = \"beta\"\n";
    let words = refused_in_every_answer(&format!("{job}{nested}"));
    assert!(words.contains("names the component web"), "{words}");

    let acceptance = "[acceptance]\nrequire = []\n";
    let every = listed_signer("job", &["report"], "");
    let repo = Repo::new();
    let at = repo.at(&format!("{every}{nested}\n{acceptance}"));
    assert!(repo.policy().policy_for(&at, &Audience::Acceptance).is_ok());
}

/// `eu`, after `us`, `ca` and `br`, requires a report of each by the
/// signers that count for it, one that names no list among them, and by
/// none where none may, as a soak too.
#[test]
fn an_after_requires_each_report_by_its_installations_signers() {
    let text = |every: &str, eu: &str| {
        let mut text = component("web");
        text.push_str(&listed_signer(
            "job",
            &["report"],
            "installations = [\"web.us\"]\n",
        ));
        text.push_str(&listed_signer(
            "mac",
            &["report"],
            "installations = [\"web.ca\", \"web.eu\"]\n",
        ));
        text.push_str(every);
        for name in ["us", "ca", "br"] {
            text.push_str(&format!(
                "[installations.web.{name}]\nchannel = \"stable\"\n\n"
            ));
        }
        text.push_str(&format!(
            "[installations.web.eu]\nchannel = \"stable\"\nafter = [\"us\", \"ca\", \"br\"]\n{eu}"
        ));
        text
    };
    let required = |text: &str| -> Vec<(String, Option<String>, Vec<NamedSigner>)> {
        let repo = Repo::new();
        let at = repo.at(text);
        channel_policy(&repo.policy(), &at, &id(Some("web"), "eu"))
            .unwrap()
            .claims()
            .iter()
            .map(|c| {
                assert_eq!(c.kind, ClaimKind::Report);
                (
                    c.installation.as_ref().unwrap().to_string(),
                    c.soak_time.as_ref().map(|t| t.as_str().to_string()),
                    c.signers.clone(),
                )
            })
            .collect()
    };
    let job = a_reporter("job", Some(&["web.us"]));
    let mac = a_reporter("mac", Some(&["web.ca", "web.eu"]));
    let any = a_reporter("any", None);
    for (eu, soak) in [("", None), ("soak_time = \"1h\"\n", Some("1h".to_string()))] {
        assert_eq!(
            required(&text("", eu)),
            [
                ("us".into(), soak.clone(), vec![job.clone()]),
                ("ca".into(), soak.clone(), vec![mac.clone()]),
                ("br".into(), soak.clone(), vec![]),
            ]
        );
        assert_eq!(
            required(&text(&listed_signer("any", &["report"], ""), eu)),
            [
                ("us".into(), soak.clone(), vec![any.clone(), job.clone()]),
                ("ca".into(), soak.clone(), vec![any.clone(), mac.clone()]),
                ("br".into(), soak, vec![any.clone()]),
            ]
        );
    }
}

/// A soak naming a signer whose list lacks its installation makes the
/// channel's policy unreadable naming the table, the signer and the
/// installation; one by a signer that names it is required as written.
#[test]
fn a_soak_by_another_installations_signer() {
    let text = |signer: &str| {
        format!(
            "{}{}[installations.staging]\nchannel = \"beta\"\n\n\
             [installations.production]\nchannel = \"stable\"\n\n\
             [channels.stable]\nrequire = [{{ kind = \"report\", installation = \"staging\", soak_time = \"48h\", signers = [\"{signer}\"] }}]\n",
            listed_signer("mac", &["report"], "installations = [\"production\"]\n"),
            listed_signer("job", &["report"], "installations = [\"staging\"]\n"),
        )
    };
    assert_eq!(
        said(required_by(&text("mac"), "stable")),
        "[channels.stable] requires a soak of staging by mac, whose reports count for production alone: name staging in [signers.mac] installations, or name a signer that counts for it"
    );
    assert_eq!(
        required_by(&text("job"), "stable"),
        Ok(vec![RequiredClaim {
            signers: vec![a_reporter("job", Some(&["staging"]))],
            ..soak_of("staging", "48h")
        }])
    );
}

// Requirement: A channel names the times that its checks are asked for

/// The project of the rule's example: `live`, bound to `beta`, requiring
/// two checks of `ci`, with `times` among its keys.
fn live(times: &str) -> String {
    format!(
        "[signers.ci]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"verdict\"]\n\n\
         [channels.live]\npromotes_from = \"beta\"\npolicy = \"manual\"\n{times}\
         require = [\n\
         {{ kind = \"check\", check = \"shop:load-test\", signers = [\"ci\"] }},\n\
         {{ kind = \"check\", check = \"shop:accessibility\", signers = [\"ci\"] }},\n\
         ]\n"
    )
}

/// A channel bound to another names when its checks are asked for, in a
/// time zone or in none, and is answered as it is without the two keys:
/// the same channels, and the same policy for it
/// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
#[test]
fn a_channels_check_schedule_changes_nothing_of_how_it_moves() {
    let repo = Repo::new();
    let answers = |times: &str| {
        let at = repo.at(&live(times));
        let audience = Audience::Channel(id(None, "live"));
        let listed = repo.policy().listed(&at).unwrap();
        let required = repo.policy().policy_for(&at, &audience).unwrap();
        (listed, required)
    };
    let without = answers("");
    assert!(
        without.0.contains(&bound(manual(id(None, "live")), "beta")),
        "{:?}",
        without.0
    );
    for times in [
        "check_schedule = \"0 2 * * *\"\ntimezone = \"America/New_York\"\n",
        "check_schedule = \"30 1,13 * * MON-FRI\"\n",
        "timezone = \"UTC\"\n",
    ] {
        assert_eq!(answers(times), without, "{times}");
    }
}

/// The given `stable` is bound to `beta` with no word of the file's, so a
/// table that names `check_schedule` alone is read for it.
#[test]
fn a_channels_check_schedule_stands_on_a_given_that_writes_no_binding() {
    let repo = Repo::new();
    let at = repo.at("[channels.stable]\ncheck_schedule = \"0 2 * * *\"\n");
    assert_eq!(repo.policy().listed(&at), Ok(givens(None)));
}

/// A table that names `check_schedule` alone is a channel's own and no
/// component's: `edge` is refused by its name, for being bound to none.
#[test]
fn a_channels_check_schedule_alone_makes_a_channels_table() {
    let repo = Repo::new();
    let at = repo.at("[channels.edge]\ncheck_schedule = \"0 2 * * *\"\n");
    let refused = repo.policy().listed(&at).unwrap_err().to_string();
    assert!(
        refused.contains("[channels.edge] names check_schedule, and edge promotes from no other"),
        "{refused}"
    );
}

/// A line under a channel that an installation makes may name both keys,
/// and the channel moves as its installation's words say.
#[test]
fn a_channels_check_schedule_stands_on_a_line_under_a_made_channel() {
    let repo = Repo::new();
    let installations = "[installations.us]\nchannel = \"stable\"\n\n\
                         [installations.eu]\nchannel = \"stable\"\nafter = [\"us\"]\n\n";
    let without = repo.at(installations);
    let with = repo.at(&format!(
        "{installations}[channels.eu]\ncheck_schedule = \"0 2 * * *\"\ntimezone = \"Europe/Berlin\"\n"
    ));
    let listed = repo.policy().listed(&with).unwrap();
    assert!(
        listed
            .iter()
            .any(|channel| channel.channel == id(None, "eu")),
        "{listed:?}"
    );
    assert_eq!(repo.policy().listed(&without), Ok(listed));
}

/// The tables of one installation and of the channel it follows, each whole
/// under its full name however the file writes it, and no other table: a
/// repository of components, one of none, a release's integration, and a
/// channel that the file does not write. The file's text is answered as
/// written.
#[test]
fn written_for_is_the_installations_tables_and_its_channels() {
    let web = component("web");
    let text = format!(
        "{web}[installations.web]\nlive = {{ channel = \"edge\", target = {{ pushed = {{ at = \"a place\" }} }} }}\n\n\
         [installations.web.staging]\nchannel = \"beta\"\n\n\
         # the edge\n[channels.web.edge]\npolicy = \"auto\"\nprereleases = true\n"
    );
    let repo = Repo::new();
    let at = repo.at(&text);
    let read = repo.policy();
    assert_eq!(read.written(&at), Ok(Some(text)));
    let of = |channel: &str, installation: &str| {
        let channel = id(Some("web"), channel);
        read.written_for(&at, &channel, &InstallationName::new(installation))
            .unwrap()
    };
    insta::assert_snapshot!(of("edge", "live"), @r#"
    [installations.web.live]
    channel = "edge"
    [installations.web.live.target.pushed]
    at = "a place"
    [channels.web.edge]
    policy = "auto"
    prereleases = true
    "#);
    insta::assert_snapshot!(of("beta", "staging"), @r#"
    [installations.web.staging]
    channel = "beta"
    "#);

    let alone = repo.at("[installations.live]\nchannel = \"beta\"\n");
    let read = repo.policy();
    let tables = read.written_for(&alone, &id(None, "beta"), &InstallationName::new("live"));
    assert_eq!(
        tables.as_deref(),
        Ok("[installations.live]\nchannel = \"beta\"\n")
    );
}

// Requirement: A component lists the versions that it withdraws

#[test]
fn a_components_withdrawn_versions_are_declared_with_their_reasons() {
    let repo = Repo::new();
    let at = repo.at(
        "[[component]]\nname = \"lib\"\noutputs = []\npaths = [\"lib/**\"]\nprefix = \"lib-v\"\n\
         withdrawn = [\n  { version = \"1.0.0\", reason = \"By mistake.\" },\n  \
         { version = \"1.0.1-pre.1\", reason = \"It lost a file.\" },\n]\n\
         [[component]]\nname = \"web\"\noutputs = []\npaths = [\"web/**\"]\nprefix = \"web-v\"\n",
    );
    let declared = repo.policy().declarations(&at).unwrap();
    let (lib, web) = (ComponentName::new("lib"), ComponentName::new("web"));
    let why = |component: &ComponentName, version: &str| {
        let entry = declared.withdraws(component, &timber_seams::Version::new(version));
        entry.map(|entry| entry.reason.clone())
    };
    assert_eq!(why(&lib, "1.0.0").as_deref(), Some("By mistake."));
    assert_eq!(why(&lib, "1.0.1-pre.1").as_deref(), Some("It lost a file."));
    assert_eq!((why(&lib, "1.0.1"), why(&web, "1.0.0")), (None, None));
    assert_eq!(declared.withdrawn.keys().collect::<Vec<_>>(), [&lib]);
}
