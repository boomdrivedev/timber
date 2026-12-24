//! The policy judged from the policy file's text at a revision, with the
//! fragment beneath it. git's answer for the text is held in memory, so
//! no test starts git; the profile's reading of the text with git, and the
//! policy seam's contract over the file, are the contract test's,
//! `tests/end_to_end/policy_file.rs`. What these tests hold is what the
//! seam's suite does not ask: who may sign a move of a channel over every
//! file, the given layout, a revision with no file, the givens and a line
//! under one, the installations' words and the keeping time, and each wrong
//! file's answer.

use std::cell::RefCell;

use proptest::prelude::*;

use super::*;
use timber_seams::{Approvers, BuildTask, Component, Ecosystem, VersionRule};
use timber_verify::trust::PASSKEY;

/// A host key's listing, as a policy names one.
const LAPTOP_KEY: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv host@laptop";

/// Two givens held off, laid after the shipped fragment for the tests of
/// a held given: `canary`, auto, prereleases too, and `extended`, manual
/// and bound to stable. The shipped fragment holds none off
/// (a-channel-is-its-component-and-its-name).
const HELD: &str = "\n[channels.canary]\nheld = true\npolicy = \"auto\"\nprereleases = true\n\n\
                    [channels.extended]\nheld = true\npolicy = \"manual\"\nbound_to = \"stable\"\n";

/// The policy file's text at each revision made, as git answers it, and
/// the text written and not yet committed; and every other file of each
/// revision, by its path, and those written and not yet committed, `acme`'s
/// root at [`ACME`] among them from the first.
struct Repo {
    revisions: RefCell<Vec<Option<String>>>,
    written: RefCell<Option<String>>,
    trees: RefCell<Vec<BTreeMap<String, Vec<u8>>>>,
    checkout: RefCell<BTreeMap<String, Vec<u8>>>,
}

impl Repo {
    fn new() -> Repo {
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
    fn write(&self, text: &str) {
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
    fn at(&self, text: &str) -> Revision {
        self.write(text);
        self.commit()
    }

    /// The revisions git lists on `revision`'s line, oldest first, that
    /// change the policy file: each made up to it whose text is not the
    /// one before it, the history being one line.
    fn line(&self, revision: &Revision) -> Vec<Revision> {
        let made = usize::from_str_radix(revision.as_str(), 16).unwrap() - 0xc0_0000;
        let revisions = self.revisions.borrow();
        (0..made)
            .filter(|&at| at == 0 || revisions[at] != revisions[at - 1])
            .filter(|&at| at > 0 || revisions[0].is_some())
            .map(|at| Revision::new(format!("{:040x}", 0xc0_0001 + at)))
            .collect()
    }

    /// The file's text at `revision`, as git answers it.
    fn text(&self, revision: &Revision) -> Option<Vec<u8>> {
        let made = usize::from_str_radix(revision.as_str(), 16).unwrap() - 0xc0_0001;
        self.revisions.borrow()[made]
            .as_ref()
            .map(|text| text.as_bytes().to_vec())
    }

    /// The profile over this repository, with the fragment it ships.
    fn policy(&self) -> Judged<'_> {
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
            profile: PolicyFile::with_givens("/nowhere", givens),
        }
    }
}

/// The profile judging the text git answers at a revision, as
/// [`PolicyFile`] does once it has read it.
struct Judged<'a> {
    repo: &'a Repo,
    profile: PolicyFile,
}

impl Judged<'_> {
    fn at(&self, revision: &Revision) -> SeamResult<Parsed> {
        let givens = self.profile.givens()?.clone();
        let text = self.repo.text(revision);
        Parsed::new(
            self.profile.source().clone(),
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

    fn signed_over(&self, revision: &Revision) -> SeamResult<SignedOver> {
        Ok(self.at(revision)?.signed_over())
    }

    /// The first of the revisions git would list, read as the profile
    /// reads each.
    fn first_counted(&self, revision: &Revision) -> SeamResult<Option<Revision>> {
        self.profile.givens()?;
        Ok(first_of(&self.repo.line(revision), &|at| self.at(at)))
    }

    fn workflow_action(&self, revision: &Revision) -> SeamResult<Option<ActionCommit>> {
        self.at(revision)?.workflow_action()
    }

    /// The text written and not committed, read as the profile reads the
    /// working tree's.
    fn workflow(&self) -> SeamResult<WorkflowPolicy> {
        let text = self.repo.written.borrow().clone().map(String::into_bytes);
        Parsed::new(
            self.profile.source().clone(),
            ReadFrom::Checkout,
            self.profile.givens()?.clone(),
            text,
            &|path| Ok(self.repo.checkout.borrow().get(path).cloned()),
        )?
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
fn component(name: &str) -> String {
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
    }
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
/// it, and the kinds it may claim; a member where its key is `passkey`,
/// listed under `acme`, whose root the repository holds at [`ACME`].
#[derive(Clone, Debug)]
struct GeneratedSigner {
    name: String,
    key: &'static str,
    kinds: Vec<ClaimKind>,
}

impl GeneratedSigner {
    /// The text its key holds, which the policy hands on whole: a
    /// member's `<member id>@acme`.
    fn verifier(&self) -> String {
        if self.member() {
            format!("mbr_{}@acme", self.name)
        } else {
            format!("{} of {}", self.key, self.name)
        }
    }

    /// Whether it is a member, listed by `passkey`.
    fn member(&self) -> bool {
        self.key == PASSKEY
    }

    /// The signer as the policy answers it, a member with `acme`'s root.
    fn named(&self) -> NamedSigner {
        NamedSigner {
            id: SignerId::new(&self.name),
            verified_by: self.verifier(),
            kinds: self.kinds.clone(),
            checks: vec![],
            root: self.member().then(|| Root {
                name: "acme".into(),
                bytes: trusted_root(),
            }),
            installations: None,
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
/// name, a member's passkey among them, and let claim any of [`KINDS`],
/// written in any order.
fn generated_signers() -> impl Strategy<Value = Vec<GeneratedSigner>> {
    prop::collection::vec(
        (
            prop::sample::select(vec!["ssh", "workflow", "kms", PASSKEY]),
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
            text.push_str(&format!("[roots.acme]\ntrusted_root = \"{ACME}\"\n\n"));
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
            prop_assert_eq!(answer.bound_to(), None);
        } else {
            let before = channel_policy(&policy, &without, &channel).unwrap();
            prop_assert_eq!(answer.promoted_by(), promoters.as_slice());
            prop_assert_eq!(answer.promoted_by(), before.promoted_by());
            prop_assert_eq!(answer.bound_to(), before.bound_to());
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
        let text: String = format!("[roots.acme]\ntrusted_root = \"{ACME}\"\n\n")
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
            bound_to: Some(ChannelName::new("beta")),
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![]),
        })
    );
    assert_eq!(policy.installations(&none), Ok(vec![]));
    assert_eq!(
        policy.cache_kept(&none),
        Ok(Keeping {
            days: 30,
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
            "[channels.edge]\nrequire = []\n\n[channels.stable]\nbound_to = \"edge\"\n",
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
/// `bound_to`, its table is unreadable naming the table and the key (37,
/// C.10).
#[test]
fn a_given_the_repository_binds_takes_no_prereleases_of_the_fragments() {
    let repo = Repo::new();
    let at = repo.at("[channels.canary]\nbound_to = \"beta\"\n");
    let listed = repo.holding().listed(&at);
    let mut in_force = givens(None);
    in_force.push(bound(auto(id(None, "canary")), "beta"));
    assert_eq!(listed, Ok(sorted(in_force)));

    for line in [
        "[channels.canary]\nbound_to = \"beta\"\nprereleases = true\n",
        "[channels.next]\nbound_to = \"beta\"\nprereleases = true\n",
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
        "{}{}[channels.lib.next]\nbound_to = \"beta\"\npolicy = \"manual\"\n\n\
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
/// `bound_to`, and its prereleases where it is auto and bound to none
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
            "[channels.next]\npolicy = \"manual\"\nbound_to = \"beta\"\n",
            bound(manual(id(None, "next")), "beta"),
        ),
        (
            "[channels.next]\nbound_to = \"beta\"\n",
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
            "[channels.next]\nbound_to = \"beta\"\npolicy = \"auto\"\nprereleases = true\n",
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

// Requirement: on_each_publish is unreadable, naming policy

/// `on_each_publish`, written as `true` or as `false`, is unreadable
/// naming the table and the key and saying that `policy` takes its
/// place, `auto` or `manual`; and so is the policy for its channel
/// (timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it).
#[test]
fn on_each_publish_is_unreadable_naming_policy() {
    for (line, channel) in [
        ("[channels.beta]\non_each_publish = true\n", "beta"),
        (
            "[channels.edge]\non_each_publish = false\nrequire = []\n",
            "edge",
        ),
    ] {
        let (channels, policy) = unreadable_with(line, channel);
        assert!(
            channels.starts_with(&format!(
                "[channels.{channel}] names on_each_publish, and policy takes its place:"
            )),
            "{line}: {channels}"
        );
        assert!(
            channels.contains("policy = \"auto\"") && channels.contains("policy = \"manual\""),
            "{line}: {channels}"
        );
        assert_eq!(policy, channels, "{line}");
    }
}

// Requirement: approvers under an auto channel is unreadable

/// `[signers.ci]` a workflow that may claim a promotion, and `chuck` and
/// `dana`, members under `acme` that may claim one.
fn ci_chuck_and_dana() -> String {
    format!(
        "{}{}[signers.dana]\npasskey = \"mbr_9D1@acme\"\nkinds = [\"promotion\"]\n\n",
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
        verified_by: "mbr_9D1@acme".into(),
        ..chuck(trusted_root())
    };
    assert_eq!(
        channel_policy(&repo.policy(), &at, &id(None, "beta")),
        Ok(Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![ci()],
            approvers: Approvers::NoneNamed(vec![chuck(trusted_root()), dana]),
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
    assert_eq!(shipped.keep_days, Some(30));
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
            bound_to: None,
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

// The installations' words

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
        "{}{prod}[channels.prod]\nbound_to = \"stable\"\npolicy = \"manual\"\n\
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
/// written: the repository's CI, a kind, or a scheduler; and nothing where
/// it writes none (an-apply-runs-wherever-the-operator-binds-it).
#[test]
fn each_binding_of_what_runs_an_apply_is_answered_as_written() {
    let repo = Repo::new();
    let at = repo.at(
        "[installations.a]\nchannel = \"stable\"\nruns = { ci = \"github-actions\" }\n\n\
         [installations.b]\nchannel = \"stable\"\nruns = { kind = \"acme/apply@2\" }\n\n\
         [installations.c]\nchannel = \"stable\"\nruns = { schedule = \"dagu\" }\n\n\
         [installations.d]\nchannel = \"stable\"\n",
    );
    assert_eq!(
        repo.policy()
            .installations(&at)
            .map(|e| e.into_iter().map(|e| e.applied_by).collect::<Vec<_>>()),
        Ok(vec![
            Some(AppliedBy::Ci("github-actions".into())),
            Some(AppliedBy::Kind("acme/apply@2".into())),
            Some(AppliedBy::Schedule("dagu".into())),
            None,
        ])
    );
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

#[test]
fn agents_access_is_carried_as_written() {
    let repo = Repo::new();
    for written in ["30m", "60m"] {
        let at = repo.at(&prod_with_access(written));
        let answered = repo.policy().installations(&at).unwrap();
        assert_eq!(
            answered[0].agents.access.as_ref().map(AccessTime::as_str),
            Some(written),
            "carried as written"
        );
    }
    let at = repo.at(&prod_with_access("60m"));
    let answered = repo.policy().installations(&at).unwrap();
    assert_ne!(
        answered[0].agents.access.as_ref().map(AccessTime::as_str),
        Some("1h"),
        "60m never read as 1h"
    );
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

/// How long the repository keeps its cache entries is `[cache]`'s
/// `keep_days` as written, from 0, and the fragment's thirty days, given,
/// where it writes none
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
#[test]
fn the_keeping_time_is_the_files_or_else_the_givens() {
    let repo = Repo::new();
    for (text, kept) in [
        ("[cache]\nkeep_days = 14\n", (14, false)),
        ("[cache]\nkeep_days = 0\n", (0, false)),
        ("[cache]\n", (30, true)),
        ("outputs = []\n", (30, true)),
    ] {
        let at = repo.at(text);
        assert_eq!(
            repo.policy().cache_kept(&at),
            Ok(Keeping {
                days: kept.0,
                given: kept.1
            }),
            "{text}"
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

/// `[workflow] action` is the commit the checkout's file names by its
/// full hash, and none where the file names no `[workflow]`
/// (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build).
#[test]
fn the_workflows_policy_action_is_the_commit_the_file_names() {
    let named = format!("[workflow]\naction = \"{FIX_BUILD}\"\n");
    let (_dir, policy) = checkout(&[(POLICY_FILE, named.as_bytes())]);
    assert_eq!(
        policy.workflow().unwrap().action,
        Some(ActionCommit::new(FIX_BUILD))
    );
    let (_dir, policy) = checkout(&[(POLICY_FILE, b"outputs = []\n")]);
    assert_eq!(policy.workflow().unwrap().action, None);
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
        let (what, said) = unreadable_checkout(&[(POLICY_FILE, text.as_bytes())]);
        assert_eq!(what, format!("{POLICY_FILE} in the checkout"), "{text}");
        assert!(said.contains("[workflow]"), "{text}: {said}");
        assert!(said.contains(named), "{text}: {said}");
    }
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
cli = { ecosystem = "eco-b", later = "a later reader's" }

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

// Requirement (releases): timber and its site are the components of
// timber's policy

/// timber's own policy, `.config/timber.toml`, as the tree holds it: the
/// file that the publish in timber.yml's job reads at each landing.
const TIMBERS_OWN: &str = include_str!("../../../../../../.config/timber.toml");

mod timbers_own;

/// timber's own policy reads whole: every question the seam is asked of
/// it answers, and it declares the component `timber` with its three
/// archives, each packed as `file` and made by its dist task, the
/// component `site` with its archive made by `site:release`, the bump
/// keys it names read, the installation `github` of `timber` on `beta`,
/// applied by GitHub Actions through the target `github_release`, the
/// installation `live` of `site`, applied by GitHub Actions under proto
/// through `cloudflare_workers`, `beta` and `stable` as given for each
/// component, and no commit of timber's action, since timber.yml names it
/// at `v1` (the change timbers-github-release-follows-beta,
/// a-site-is-a-component-that-timber-publishes-and-applies,
/// a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build). The publish
/// runs a released timber, and this holds the tree's timber to the same
/// file, so a key that timber refuses fails before it lands.
#[test]
fn timbers_own_policy_reads() {
    let repo = Repo::new();
    let at = repo.at(TIMBERS_OWN);
    let policy = repo.policy();
    for audience in [Audience::Acceptance, Audience::Layout] {
        if let Err(e) = policy.policy_for(&at, &audience) {
            panic!("{}: {e:?}", audience_name(&audience));
        }
    }
    let channels = policy.listed(&at).unwrap();
    let mut given = givens(Some("site"));
    given.extend(givens(Some("timber")));
    assert_eq!(channels, sorted(given));
    for channel in &channels {
        if let Err(e) = channel_policy(&policy, &at, &channel.channel) {
            panic!("{}: {e:?}", channel.channel);
        }
    }
    policy.cache_kept(&at).unwrap();

    let declared = policy.declarations(&at).unwrap();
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
    let installations = policy.installations(&at).unwrap();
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
        policy.workflow_action(&at),
        Ok(None),
        "timber's policy names no [workflow] action"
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
/// installations, the keeping time and the declarations.
fn asked(text: &[u8], givens: &str, held: Option<&[u8]>) -> String {
    let profile = PolicyFile::with_givens("/nowhere", givens);
    let revision = Revision::new(JUDGED_AT);
    let at = || -> SeamResult<Parsed> {
        Parsed::new(
            profile.source().clone(),
            ReadFrom::Revision(revision.clone()),
            profile.givens()?.clone(),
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
    crate::wrong::answers(asked)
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

// Requirement: The workflow's policy is read from the working tree

/// A scratch folder that is no git repository, with each of `files`
/// written at its path, and the profile over it. Every answer from it is
/// read with no git and no commit.
fn checkout(files: &[(&str, &[u8])]) -> (tempfile::TempDir, PolicyFile) {
    let dir = tempfile::TempDir::new().unwrap();
    for (path, bytes) in files {
        let path = dir.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
    let policy = PolicyFile::new(dir.path());
    (dir, policy)
}

/// The workflow's policy of a checkout that holds `files`, which is
/// unreadable: what could not be read, and the words said of it.
fn unreadable_checkout(files: &[(&str, &[u8])]) -> (String, String) {
    let (_dir, policy) = checkout(files);
    match policy.workflow() {
        Err(SeamError::Unreadable(u)) => (u.what, u.said.unwrap_or_default()),
        other => panic!("answered {other:?}, not unreadable"),
    }
}

/// A file not committed declares the workflow's policy: its pattern, its
/// installation and the commit of timber's action
/// (the-policy-is-read-from-a-landed-revision).
#[test]
fn the_workflows_policy_is_the_working_trees_file_not_committed() {
    let text = format!(
        "[channels.\"alpha/*\"]\nbranches = \"bolt/*\"\n\n\
         [installations.cache]\nchannel = \"beta\"\nruns = {{ ci = \"github-actions\" }}\n\n\
         [workflow]\naction = \"{FIX_BUILD}\"\n"
    );
    let (_dir, policy) = checkout(&[(POLICY_FILE, text.as_bytes())]);
    let answer = policy.workflow().unwrap();
    assert_eq!(
        answer.patterns,
        [ChannelPattern {
            component: None,
            name: "alpha/*".into(),
            branches: BranchPattern::new("bolt/*"),
        }]
    );
    let [cache] = answer.installations.as_slice() else {
        panic!("{:?}", answer.installations)
    };
    assert_eq!(cache.name.as_str(), "cache");
    assert_eq!(cache.channel, id(None, "beta"));
    assert_eq!(
        cache.applied_by,
        Some(AppliedBy::Ci("github-actions".into()))
    );
    assert_eq!(answer.action, Some(ActionCommit::new(FIX_BUILD)));
}

/// A working tree with no policy file declares nothing, and is not
/// absent.
#[test]
fn the_workflows_policy_is_empty_where_the_working_tree_holds_no_file() {
    let (_dir, policy) = checkout(&[]);
    assert_eq!(policy.workflow(), Ok(WorkflowPolicy::default()));
}

/// A file that is not well formed is unreadable naming the file and the
/// checkout, with the parser's own words.
#[test]
fn the_workflows_policy_of_a_malformed_file_is_unreadable() {
    let text = "[channels\n";
    let (what, said) = unreadable_checkout(&[(POLICY_FILE, text.as_bytes())]);
    assert_eq!(what, format!("{POLICY_FILE} in the checkout"));
    let parser = toml::from_str::<toml::Table>(text).unwrap_err().to_string();
    assert_eq!(said, parser);
}

/// A policy file that is there and cannot be read, here a folder, is
/// unreadable, never a policy that declares nothing.
#[test]
fn the_workflows_policy_of_a_file_that_cannot_be_read_is_unreadable() {
    let (what, said) = unreadable_checkout(&[(&format!("{POLICY_FILE}/held"), b"")]);
    assert_eq!(what, format!("{POLICY_FILE} in the checkout"));
    assert!(!said.is_empty());
}

/// A root file is read from the working tree beside the policy, and one
/// the checkout lacks is unreadable naming the policy file, the checkout,
/// its table and its path.
#[test]
fn the_workflows_policy_reads_each_root_from_the_working_tree() {
    let text = chuck_under_acme();
    let (_dir, policy) = checkout(&[(POLICY_FILE, text.as_bytes()), (ACME, &trusted_root())]);
    assert_eq!(policy.workflow(), Ok(WorkflowPolicy::default()));

    let (what, said) = unreadable_checkout(&[(POLICY_FILE, text.as_bytes())]);
    assert_eq!(what, format!("{POLICY_FILE} in the checkout"));
    assert!(said.contains("[roots.acme]"), "{said}");
    assert!(
        said.contains(&format!("the checkout holds no file {ACME}")),
        "{said}"
    );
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
    let (_dir, policy) = checkout(&[(POLICY_FILE, twice.as_bytes())]);
    assert_eq!(policy.workflow(), Err(refused));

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
        let (what, said) = unreadable_checkout(&[(POLICY_FILE, text.as_bytes())]);
        assert_eq!(what, format!("{POLICY_FILE} in the checkout"), "{text}");
        assert_eq!(Some(said), at_revision.said, "{text}");
    }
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

/// `[roots.acme]` naming [`ACME`], and `[signers.chuck]` listing the
/// member `mbr_7Q2` under it, who may claim a promotion.
fn chuck_under_acme() -> String {
    format!(
        "[roots.acme]\ntrusted_root = \"{ACME}\"\n\n\
         [signers.chuck]\npasskey = \"mbr_7Q2@acme\"\nkinds = [\"promotion\"]\n\n"
    )
}

/// `chuck`, the member `mbr_7Q2` under `acme`, whose root's bytes are
/// `root`, as the policy answers him.
fn chuck(root: Vec<u8>) -> NamedSigner {
    NamedSigner {
        id: SignerId::new("chuck"),
        verified_by: "mbr_7Q2@acme".into(),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: Some(Root {
            name: "acme".into(),
            bytes: root,
        }),
        installations: None,
    }
}

#[test]
fn a_root_is_read_at_the_revision_the_policy_is_read_at() {
    let repo = Repo::new();
    repo.put(ACME, &trusted_root());
    let at = repo.at(&chuck_under_acme());
    let read = repo.policy().at(&at).unwrap().read.unwrap();
    assert_eq!(read.signers["chuck"], chuck(trusted_root()));
}

#[test]
fn a_root_changed_in_the_checkout_alone_is_read_as_the_revision_holds_it() {
    let repo = Repo::new();
    repo.put(ACME, &trusted_root());
    let at = repo.at(&chuck_under_acme().replace(ACME, &format!("./{ACME}")));
    repo.put(ACME, b"{ \"hello\": \"world\" }");
    let read = repo.policy().at(&at).unwrap().read.unwrap();
    assert_eq!(read.signers["chuck"].root, chuck(trusted_root()).root);
}

// Requirement: The profile answers what a signature of the policy is over

/// A file naming `acme`'s root and listing `chuck` as a member that may
/// claim a promotion is answered by its bytes' digest, `acme` with its
/// path and its file's digest, and `chuck` among the members, the
/// signers that are no members left out
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
#[test]
fn a_file_with_one_root_is_signed_over_its_digests_and_its_members() {
    let repo = Repo::new();
    let text = format!("{}{}{}", signers(), ci_table(), chuck_under_acme());
    let at = repo.at(&text);
    let over = repo.policy().signed_over(&at).unwrap();
    assert_eq!(over.policy, Digest::of(text.as_bytes()));
    assert_eq!(
        over.roots,
        vec![RootFile {
            name: "acme".into(),
            path: ACME.into(),
            digest: Digest::of(&trusted_root()),
        }]
    );
    assert_eq!(over.members, vec![chuck(trusted_root())]);
}

/// The digests are those of the files at the revision asked, whatever a
/// checkout holds written and not committed.
#[test]
fn a_checkouts_edit_is_not_what_a_signature_is_over() {
    let repo = Repo::new();
    let text = chuck_under_acme();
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
    let at = repo.at(&chuck_under_acme().replace(ACME, ".config/timber/roots/gone.json"));
    let not = repo.policy().signed_over(&at).unwrap_err();
    let SeamError::Unreadable(u) = &not else {
        panic!("answered {not:?}, not unreadable")
    };
    assert!(u.what.contains(POLICY_FILE), "{not}");
    assert!(u.what.contains(at.as_str()), "{not}");
    let said = u.said.as_deref().unwrap_or_default();
    assert!(said.contains("[roots.acme]"), "{said}");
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

// Requirement: The profile answers the first policy along the first-parent line

/// The first commit lists `ci`, a workflow's key, alone, and a later
/// one lists `chuck` as a member that may claim a promotion: the first
/// policy reached from the head is the later commit, and from the first
/// commit there is none.
#[test]
fn members_added_by_a_later_commit_count_from_that_commit() {
    let repo = Repo::new();
    let first = repo.at(&ci_table());
    let members = repo.at(&format!("{}{}", ci_table(), chuck_under_acme()));
    repo.put("README", b"later");
    let head = repo.commit();
    assert_eq!(repo.policy().first_counted(&head).unwrap(), Some(members));
    assert_eq!(repo.policy().first_counted(&first).unwrap(), None);
}

/// A commit on the line whose file cannot be parsed lets no member claim
/// a promotion, and the first policy is the later commit that lists one.
#[test]
fn a_malformed_file_before_the_first_member_is_passed_over() {
    let repo = Repo::new();
    repo.at("[signers.chuck\npasskey = ");
    let members = repo.at(&chuck_under_acme());
    assert_eq!(
        repo.policy().first_counted(&members).unwrap(),
        Some(members)
    );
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
fn said<T: std::fmt::Debug>(answer: SeamResult<T>) -> String {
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

/// A soak time is a whole number from 1 and `m`, `h` or `d`, answered as
/// written; `48` and `0h` are unreadable naming the table and the value.
#[test]
fn a_soak_time_is_a_whole_number_of_minutes_hours_or_days() {
    let soaking = |time: &str| {
        required_by(
            &with_staging(&format!(
                "[channels.stable]\nrequire = [{{ kind = \"report\", installation = \"staging\", soak_time = \"{time}\", signers = [\"deployer\"] }}]\n"
            )),
            "stable",
        )
    };
    let two_days = soaking("2d").unwrap();
    assert_eq!(two_days, vec![soak_of("staging", "2d")]);
    let time = two_days[0].soak_time.as_ref().unwrap();
    assert_eq!((time.as_str(), time.seconds()), ("2d", 172_800));
    for wrong in ["48", "0h"] {
        let words = said(soaking(wrong));
        assert!(
            words.starts_with(&format!(
                "[channels.stable] names the soak_time \"{wrong}\""
            )),
            "{words}"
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

/// A check is named on a verdict alone: a review naming one is unreadable
/// naming the table, the kind and `check`.
#[test]
fn a_check_is_named_on_a_verdict_alone() {
    let words = said(required_by(
        &with_staging(
            "[channels.stable]\nrequire = [{ kind = \"review\", check = \"cli:test\", signers = [\"qa\"] }]\n",
        ),
        "stable",
    ));
    assert_eq!(
        words,
        "[channels.stable] requires a review naming check, and check is named on a verdict alone: a check is the landing's name of a verdict"
    );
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
    let at = repo.at(&eu_after_us("soak_time = \"1w\"\n"));
    let words = said(repo.policy().channels(&at));
    assert!(
        words.starts_with("[installations.eu] names the soak_time \"1w\""),
        "{words}"
    );
}

// Requirement: timber check reads the checkout's policy alone

/// `files`, each by its path in the repository, written in a new working
/// tree, which no test commits.
fn working_tree(files: &[(&str, &[u8])]) -> tempfile::TempDir {
    let tree = tempfile::tempdir().unwrap();
    for (path, bytes) in files {
        let path = tree.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
    tree
}

fn stated_in(tree: &tempfile::TempDir) -> SeamResult<Stated> {
    PolicyFile::new("/nowhere").stated_in(tree.path())
}

/// What each part of `stated` that is unreadable says, each with what it
/// names, in the reading's order.
fn refusals(stated: Stated) -> Vec<(String, String)> {
    let mut refused = vec![
        stated.declarations.err(),
        stated.installations.err(),
        stated.acceptance.err(),
    ];
    refused.extend(stated.channels.into_iter().map(Result::err));
    refused.push(stated.action.err());
    refused
        .into_iter()
        .flatten()
        .filter_map(|not| match not {
            SeamError::Unreadable(u) => Some((u.what, u.said.unwrap())),
            _ => None,
        })
        .collect()
}

/// One tree, committed and checked out, whose policy file is `text`,
/// beside `files`: each refusal of the one and of the other says the same
/// words, the revision's naming it and the checkout's none; answers those
/// words.
fn stated_alike(text: &str, files: &[(&str, &[u8])]) -> Vec<String> {
    let repo = Repo::new();
    for (path, bytes) in files {
        repo.put(path, bytes);
    }
    let at = repo.at(text);
    let mut tree = files.to_vec();
    tree.push((POLICY_FILE, text.as_bytes()));
    let tree = working_tree(&tree);

    let mut landed = refusals(Stated::at(&repo.policy(), &at));
    let mut here = match stated_in(&tree) {
        Ok(stated) => refusals(stated),
        Err(SeamError::Unreadable(u)) => vec![(u.what, u.said.unwrap())],
        Err(other) => panic!("answered {other:?}, not unreadable"),
    };
    landed.dedup();
    here.dedup();
    let named = format!("{POLICY_FILE} at {at}");
    assert!(landed.iter().all(|(what, _)| *what == named), "{landed:?}");
    assert!(here.iter().all(|(what, _)| what == POLICY_FILE), "{here:?}");
    let words =
        |refused: Vec<(String, String)>| refused.into_iter().map(|r| r.1).collect::<Vec<_>>();
    let here = words(here);
    assert_eq!(here, words(landed));
    here
}

#[test]
fn stated_in_says_the_revisions_words_of_a_bad_installation() {
    let said = stated_alike(
        "[installations.live]\nchannel = \"stable\"\nruns = { ci = \"jenkins\" }\n",
        &[],
    );
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("[installations.live]"), "{said:?}");
    assert!(said[0].contains("runs.ci"), "{said:?}");
}

#[test]
fn stated_in_says_the_revisions_words_of_a_bad_workflow() {
    let said = stated_alike("[workflow]\naction = \"v1\"\n", &[]);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("[workflow] action"), "{said:?}");
}

#[test]
fn stated_in_says_the_revisions_words_of_a_claim_by_a_signer_not_named() {
    let claim = "require = [{ kind = \"provenance\", signers = [\"laptop\"] }]\n";
    let said = stated_alike(&format!("[acceptance]\n{claim}"), &[]);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("[acceptance]"), "{said:?}");
    assert!(said[0].contains("laptop"), "{said:?}");
    let said = stated_alike(
        &format!("[channels.stable]\n{claim}\n[installations.live]\nchannel = \"stable\"\n"),
        &[],
    );
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("[channels.stable]"), "{said:?}");
}

#[test]
fn stated_in_says_the_revisions_words_of_a_roots_file() {
    assert_eq!(
        stated_alike(&chuck_under_acme(), &[(ACME, &trusted_root())]),
        [""; 0]
    );
    let said = stated_alike(&chuck_under_acme(), &[(ACME, b"{}")]);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("no trusted root"), "{said:?}");
    let elsewhere = chuck_under_acme().replace(ACME, "roots/none.json");
    let said = stated_alike(&elsewhere, &[]);
    assert!(
        said[0].contains("holds no file roots/none.json"),
        "{said:?}"
    );
}

/// A report signer's list of installations is judged in a checkout as at a
/// revision, and so is a soak by a signer that does not count for its
/// installation.
#[test]
fn stated_in_says_the_revisions_words_of_a_signers_installations() {
    let staging = "[installations.staging]\nchannel = \"stable\"\n\n";
    let mac = |entry: &str| {
        let line = format!("installations = [\"{entry}\"]\n");
        format!("{staging}{}", listed_signer("mac", &["report"], &line))
    };
    assert_eq!(stated_alike(&mac("staging"), &[]), [""; 0]);
    let said = stated_alike(&mac("prod"), &[]);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].starts_with("[signers.mac] installations names prod,"),
        "{said:?}"
    );
    let soak = format!(
        "{}[installations.next]\nchannel = \"beta\"\n\n\
         [channels.stable]\nrequire = [{{ kind = \"report\", installation = \"next\", soak_time = \"48h\", signers = [\"mac\"] }}]\n",
        mac("staging")
    );
    let said = stated_alike(&soak, &[]);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].starts_with("[channels.stable] requires a soak of next by mac,"),
        "{said:?}"
    );
}

#[test]
fn stated_in_states_what_the_revision_does() {
    let text = format!(
        "{}[acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n\n\
         [installations.live]\nchannel = \"stable\"\n\n[installations.next]\nchannel = \"beta\"\n",
        signers()
    );
    let repo = Repo::new();
    let at = repo.at(&text);
    let landed = Stated::at(&repo.policy(), &at);
    assert_eq!(landed.channels.len(), 2);
    let tree = working_tree(&[(POLICY_FILE, text.as_bytes())]);
    assert_eq!(stated_in(&tree), Ok(landed));
}

#[test]
fn stated_in_a_tree_with_no_policy_is_absent_naming_the_file() {
    let Err(SeamError::Absent(a)) = stated_in(&working_tree(&[])) else {
        panic!("a tree with no policy file is not absent")
    };
    assert!(a.what.starts_with(POLICY_FILE), "{}", a.what);
}

/// A policy that is a symbolic link is its link's text, as git holds it,
/// and a root's file beneath a linked folder is none, whatever each points
/// at: the signers and the acceptance are unreadable in the root's words.
#[cfg(unix)]
#[test]
fn stated_in_reads_a_symbolic_link_by_its_text() {
    use std::os::unix::fs::symlink;
    let tree = working_tree(&[(".config/policy.toml", b"")]);
    symlink("policy.toml", tree.path().join(POLICY_FILE)).unwrap();
    let words = |text: &str| {
        let repo = Repo::new();
        let at = repo.at(text);
        match repo.policy().at(&at) {
            Err(SeamError::Unreadable(u)) => u.said,
            _ => panic!("{text:?} reads"),
        }
    };
    match stated_in(&tree) {
        Err(SeamError::Unreadable(u)) => assert_eq!(u.said, words("policy.toml")),
        other => panic!("answered {other:?}, not unreadable"),
    }

    let text = chuck_under_acme().replace(ACME, "roots/acme.json");
    let tree = working_tree(&[
        (POLICY_FILE, text.as_bytes()),
        ("elsewhere/acme.json", &trusted_root()),
    ]);
    symlink("elsewhere", tree.path().join("roots")).unwrap();
    let read = PolicyFile::new("/nowhere").read_in(tree.path()).unwrap();
    let not = match read.signers {
        Err(SeamError::Unreadable(u)) => u,
        other => panic!("answered {other:?}, not unreadable"),
    };
    let said = not.said.as_deref().unwrap();
    assert!(said.contains("holds no file roots/acme.json"), "{said}");
    assert_eq!(read.stated.acceptance, Err(SeamError::Unreadable(not)));
    assert_eq!(stated_in(&tree), Ok(read.stated));
}

/// The policy file `text` in a working tree, its parts each answered.
fn read_in(text: &str) -> InCheckout {
    let tree = working_tree(&[(POLICY_FILE, text.as_bytes())]);
    PolicyFile::new("/nowhere").read_in(tree.path()).unwrap()
}

const PATTERN: &str = "[channels.\"alpha/*\"]\nbranches = \"bolt/*\"\n\n";

#[test]
fn read_in_answers_the_patterns_and_the_signers_in_the_files_order() {
    let read = read_in(&format!(
        "{PATTERN}[signers.zoe]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"verdict\"]\n\n\
         [signers.amy]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"provenance\"]\n"
    ));
    let patterns = read.patterns.unwrap();
    assert_eq!(patterns.len(), 1, "{patterns:?}");
    assert_eq!(patterns[0].branches.prefix(), "bolt");
    let signers = read.signers.unwrap();
    let named: Vec<&str> = signers.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(named, ["zoe", "amy"]);
    assert_eq!(signers[0].kinds, [ClaimKind::Verdict]);
}

/// The claims of acceptance name signers, so they are unreadable in the
/// signer's words even where the file requires none, and the file is
/// refused; the declarations, the installations, the patterns and the
/// action stand.
#[test]
fn read_in_a_signer_that_cannot_be_read_hides_no_other_part() {
    let read = read_in(&format!(
        "{PATTERN}[signers.laptop]\nkinds = [\"verdict\"]\n\n\
         [installations.live]\nchannel = \"stable\"\n"
    ));
    let not = read.signers.unwrap_err();
    assert!(not.to_string().contains("[signers.laptop]"), "{not}");
    assert_eq!(read.stated.acceptance, Err(not.clone()));
    assert_eq!(read.stated.channels, [Err(not)]);
    assert_eq!(read.patterns.unwrap().len(), 1);
    assert_eq!(read.stated.installations.unwrap().len(), 1);
    assert_eq!(read.stated.action, Ok(None));
    read.stated.declarations.unwrap();
}

#[test]
fn read_in_a_pattern_that_cannot_be_read_hides_no_signer() {
    let read = read_in(&format!(
        "[channels.\"alpha/*\"]\nbranches = \"bolt\"\n\n\
         [signers.amy]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"provenance\"]\n"
    ));
    let not = read.patterns.unwrap_err();
    assert!(not.to_string().contains("alpha/*"), "{not}");
    assert_eq!(read.signers.unwrap().len(), 1);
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
/// KMS key and a member's passkey, each verified as written.
#[test]
fn a_signers_installations_on_each_form_of_signer() {
    let forms = [
        ("ssh", "ssh-ed25519 AAAA host@srv"),
        (
            "workflow",
            "https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main",
        ),
        ("kms", "arn:aws:kms:us-east-1:111122223333:key/k"),
        (PASSKEY, "mbr_7Q2@acme"),
    ];
    let mut text = format!("[roots.acme]\ntrusted_root = \"{ACME}\"\n\n");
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
        assert_eq!(signer.root.is_some(), key == PASSKEY);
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

/// Where a signer names a list, a file that holds the table of before, or
/// an installation's table out of its form, answers that table's words,
/// and where none does acceptance never reads the installations.
#[test]
fn a_signers_installations_beside_a_table_out_of_form_answer_its_words() {
    let job = listed_signer("job", &["report"], "installations = [\"staging\"]\n");
    let before = format!("[{TABLE_OF_BEFORE}.staging]\nchannel = \"beta\"\n");
    let words = refused_in_every_answer(&format!("{job}{before}"));
    assert!(words.contains("which timber no longer reads"), "{words}");
    let nested = "[installations.web.staging]\nchannel = \"beta\"\n";
    let words = refused_in_every_answer(&format!("{job}{nested}"));
    assert!(words.contains("names the component web"), "{words}");

    let acceptance = "[acceptance]\nrequire = []\n";
    let every = listed_signer("job", &["report"], "");
    let repo = Repo::new();
    for broken in [before.as_str(), nested] {
        let at = repo.at(&format!("{every}{broken}\n{acceptance}"));
        assert!(repo.policy().policy_for(&at, &Audience::Acceptance).is_ok());
    }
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
