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

/// A host key's listing, as a policy names one.
const LAPTOP_KEY: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv host@laptop";

/// Two givens held off, laid after the shipped fragment for the tests of
/// a held given: `canary`, following every accepted version, prereleases
/// too, and `extended`, bound to stable. The shipped fragment holds none
/// off (a-channel-is-its-component-and-its-name).
const HELD: &str =
    "\n[channels.canary]\nheld = true\non_each_publish = true\nprereleases = true\n\n\
                    [channels.extended]\nheld = true\nbound_to = \"stable\"\n";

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
    fn at(&self, revision: &Revision) -> SeamResult<AtRevision> {
        let givens = self.profile.givens()?.clone();
        let text = self.repo.text(revision);
        AtRevision::new(
            self.profile.source().clone(),
            revision.clone(),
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
}

fn laptop() -> NamedSigner {
    NamedSigner {
        id: SignerId::new("laptop"),
        verified_by: LAPTOP_KEY.into(),
        kinds: vec![ClaimKind::Provenance],
        checks: vec![],
        root: None,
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
    }
}

/// The channel `name` of `component`, or of none.
fn id(component: Option<&str>, name: &str) -> ChannelId {
    ChannelId::new(component.map(ComponentName::new), ChannelName::new(name))
}

fn declared(channel: ChannelId, moves: Moves) -> DeclaredChannel {
    DeclaredChannel { channel, moves }
}

fn bound(to: &str) -> Moves {
    Moves::Bound {
        to: ChannelName::new(to),
        after: vec![],
    }
}

/// `beta` and `stable` of `component`, as the shipped fragment gives
/// every component them.
fn givens(component: Option<&str>) -> Vec<DeclaredChannel> {
    vec![
        declared(
            id(component, "beta"),
            Moves::EachPublish { prereleases: false },
        ),
        declared(id(component, "stable"), bound("beta")),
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
    /// A given channel, `beta` or `stable`.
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
/// approvers it names, any signer the file holds; in `lib` of the two
/// components `lib` and `web` where `components`, of none otherwise.
#[derive(Clone, Debug)]
struct Generated {
    signers: Vec<GeneratedSigner>,
    components: bool,
    under: Under,
    require: Vec<(ClaimKind, Vec<String>)>,
    approvers: Option<Vec<String>>,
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
                prop::option::of(prop::sample::subsequence(names.clone(), 1..=names.len())),
            )
        })
        .prop_map(
            |(signers, components, under, require, approvers)| Generated {
                approvers: approvers.filter(|_| !matches!(under, Under::After)),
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
            Under::After => text.push_str(&format!(
                "[installations.{scope}us]\nchannel = \"stable\"\npolicy = \"manual\"\n\n\
                 [installations.{scope}eu]\nchannel = \"stable\"\nafter = [\"us\"]\n\n"
            )),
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
            text.push_str(&format!(
                "[channels.{scope}{}]\nrequire = [{}]\n{approvers}\n",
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
    /// of them its line names; its approvers are members that may claim a
    /// promotion, every such member where it names none, and a line
    /// naming one that may not, or that is no member, is unreadable, since
    /// a person's move counts only through a member's signature and a
    /// member promotes nothing (only-the-gate-accepts-or-promotes); the
    /// line's claims are the channel's, beside a report of each
    /// installation an `after` names, by every signer that may claim one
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
        let refused = file.approvers.iter().flatten().any(|name| {
            let signer = file.signer(name);
            !signer.kinds.contains(&ClaimKind::Promotion) || !signer.member()
        });
        if refused {
            prop_assert!(
                matches!(answer, Err(SeamError::Unreadable(_))),
                "an approver that may not claim a promotion or is no member was answered: {answer:?}"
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
                &Approvers::Named(names.iter().map(|n| file.signer(n).named()).collect())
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
                claims.push(RequiredClaim {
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
        let mut before = policy.listed(&without).unwrap();
        if let Under::Declared = file.under {
            before = sorted([before, vec![declared(channel.clone(), Moves::Promotion)]].concat());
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
                claims: vec![RequiredClaim {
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
/// layout, and answers the shipped fragment for the rest: `beta`
/// following each publish of a release and `stable` bound to it, none
/// held off, moved by no signer; no installation; thirty days' keeping,
/// given; and the one component under the given rule.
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
        Ok(Declarations::one_component())
    );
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
                    signers: vec![laptop()],
                    asked_of: AskedOf::Every,
                },
                RequiredClaim {
                    kind: ClaimKind::Verdict,
                    check: Some(Check::new("cli:test")),
                    installation: None,
                    signers: vec![the_box()],
                    asked_of: AskedOf::Every,
                },
            ],
            given: false,
            signers: vec![laptop(), the_box(), ci()],
        })
    );
}

/// A line under a given that writes how it moves replaces the fragment's
/// `on_each_publish` and `bound_to` together, keeping the fragment's
/// other keys: `beta` made a promotion alone, `beta` taking prereleases,
/// and `stable` rebound to a channel declared by hand
/// (a-channel-is-its-component-and-its-name).
#[test]
fn a_line_under_a_given_changes_how_it_moves() {
    let repo = Repo::new();
    for (line, moved) in [
        (
            "[channels.beta]\non_each_publish = false\n",
            vec![
                declared(id(None, "beta"), Moves::Promotion),
                declared(id(None, "stable"), bound("beta")),
            ],
        ),
        (
            "[channels.beta]\nprereleases = true\n",
            vec![
                declared(id(None, "beta"), Moves::EachPublish { prereleases: true }),
                declared(id(None, "stable"), bound("beta")),
            ],
        ),
        (
            "[channels.edge]\nrequire = []\n\n[channels.stable]\nbound_to = \"edge\"\n",
            vec![
                declared(id(None, "beta"), Moves::EachPublish { prereleases: false }),
                declared(id(None, "edge"), Moves::Promotion),
                declared(id(None, "stable"), bound("edge")),
            ],
        ),
    ] {
        let at = repo.at(line);
        assert_eq!(repo.policy().listed(&at), Ok(moved), "{line}");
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
    let held = |channel: ChannelId, moves: Moves, switch: &str| HeldChannel {
        channel: declared(channel, moves),
        switch: switch.into(),
    };
    let canary = Moves::EachPublish { prereleases: true };
    let mut in_force = [givens(Some("lib")), givens(Some("web"))].concat();
    in_force.push(declared(id(Some("lib"), "canary"), canary.clone()));
    assert_eq!(
        policy.channels(&at),
        Ok(PolicyChannels {
            in_force: sorted(in_force),
            held: vec![
                held(id(Some("web"), "canary"), canary, "[channels.web.canary]"),
                held(
                    id(Some("lib"), "extended"),
                    bound("stable"),
                    "[channels.lib.extended]"
                ),
                held(
                    id(Some("web"), "extended"),
                    bound("stable"),
                    "[channels.web.extended]"
                ),
            ],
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

// The installations' words

/// The installation `name` of `component`, following `channel`, waiting
/// on `approvers` where `waits`, with `target`.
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
        approvers: approvers.iter().map(|a| SignerId::new(*a)).collect(),
        target: target.map(|(profile, settings)| TargetTable {
            profile: TargetProfile::new(profile),
            settings,
            definition: None,
        }),
        applied_by: None,
        address: None,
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
         [installations.web.prod]\nchannel = \"stable\"\npolicy = \"manual\"\napprovers = [\"chuck\"]\n\n\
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
            installation(Some("web"), "prod", "prod", true, &["chuck"], None),
            installation(Some("web"), "staging", "beta", false, &[], None),
        ])
    );
    let mut in_force = [givens(Some("lib")), givens(Some("web"))].concat();
    in_force.push(declared(id(Some("web"), "prod"), bound("stable")));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(in_force)));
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
    let after = |installations: &[&str]| Moves::Bound {
        to: ChannelName::new("stable"),
        after: installations
            .iter()
            .map(|e| InstallationName::new(*e))
            .collect(),
    };
    let mut in_force = givens(None);
    in_force.push(declared(id(None, "eu"), after(&["us", "ca"])));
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
    };
    let report = |installation: &str| RequiredClaim {
        kind: ClaimKind::Report,
        check: None,
        installation: Some(InstallationName::new(installation)),
        signers: vec![deployer.clone()],
        asked_of: AskedOf::Every,
    };
    assert_eq!(
        channel_policy(&repo.policy(), &at, &id(None, "eu")).map(|r| r.claims().to_vec()),
        Ok(vec![report("us"), report("ca")])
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
features_always_bump_minor = false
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
            features_always_bump_minor: false,
            breaking_always_bump_major: false,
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
/// installations, the keeping time and the declarations.
fn asked(text: &[u8], givens: &str, held: Option<&[u8]>) -> String {
    let profile = PolicyFile::with_givens("/nowhere", givens);
    let revision = Revision::new(JUDGED_AT);
    let at = || -> SeamResult<AtRevision> {
        AtRevision::new(
            profile.source().clone(),
            revision.clone(),
            profile.givens()?.clone(),
            Some(text.to_vec()),
            &|_| Ok(held.map(<[u8]>::to_vec)),
        )
    };
    let mut asked: Vec<(String, SeamResult<()>)> = Vec::new();
    for audience in [Audience::Acceptance, Audience::Layout] {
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
