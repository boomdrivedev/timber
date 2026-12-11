//! The policy judged from the policy file's text at a revision, with the
//! fragment beneath it. git's answer for the text is held in memory, so
//! no test starts git; the profile's reading of the text with git is the
//! contract test's, `tests/end_to_end/policy_file.rs`.

use std::cell::RefCell;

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

    /// The policy file removed, nothing committed.
    fn remove(&self) {
        *self.written.borrow_mut() = None;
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

    fn environments(&self, revision: &Revision) -> SeamResult<Vec<DeclaredEnvironment>> {
        self.at(revision)?.environments()
    }

    fn cache_kept(&self, revision: &Revision) -> SeamResult<Keeping> {
        self.at(revision)?.cache_kept()
    }

    fn declarations(&self, revision: &Revision) -> SeamResult<Declarations> {
        self.at(revision)?.declarations()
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

#[test]
fn a_host_key_listed_is_a_signer_with_its_verifier_and_reach() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        signers()
    ));
    let required = repo
        .policy()
        .policy_for(&at, &Audience::Acceptance)
        .unwrap();
    assert_eq!(
        required,
        Required::Acceptance {
            claims: vec![RequiredClaim {
                kind: ClaimKind::Provenance,
                check: None,
                environment: None,
                signers: vec![laptop()],
                asked_of: AskedOf::Every,
            }],
        }
    );
}

#[test]
fn acceptance_requires_its_claims_in_the_order_written() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[acceptance]\nrequire = [\n  {{ kind = \"provenance\", signers = [\"laptop\"] }},\n  \
         {{ kind = \"verdict\", check = \"cli:test\", signers = [\"box\"] }},\n]\n",
        signers()
    ));
    let required = repo
        .policy()
        .policy_for(&at, &Audience::Acceptance)
        .unwrap();
    let claims = required.claims();
    assert_eq!(claims.len(), 2, "{claims:?}");
    assert_eq!(
        (claims[0].kind, &claims[0].check),
        (ClaimKind::Provenance, &None)
    );
    assert_eq!(claims[0].signers, [laptop()]);
    assert_eq!(
        (claims[1].kind, &claims[1].check),
        (ClaimKind::Verdict, &Some(Check::new("cli:test")))
    );
    assert_eq!(
        claims[1].signers,
        [NamedSigner {
            id: SignerId::new("box"),
            verified_by: "ssh-ed25519 BBBB".into(),
            kinds: vec![ClaimKind::Verdict],
            checks: vec![Check::new("cli:test"), Check::new("core:test")],
            root: None,
        }]
    );
}

#[test]
fn a_signer_may_claim_a_link_and_a_require_names_one() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "[signers.main]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"link\"]\n\n\
         [acceptance]\nrequire = [{{ kind = \"link\", signers = [\"main\"] }}]\n"
    ));
    let required = repo
        .policy()
        .policy_for(&at, &Audience::Acceptance)
        .unwrap();
    let main = NamedSigner {
        id: SignerId::new("main"),
        verified_by: LAPTOP_KEY.into(),
        kinds: vec![ClaimKind::Link],
        checks: vec![],
        root: None,
    };
    assert_eq!(
        required,
        Required::Acceptance {
            claims: vec![RequiredClaim {
                kind: ClaimKind::Link,
                check: None,
                environment: None,
                signers: vec![main],
                asked_of: AskedOf::Every,
            }],
        }
    );
}

#[test]
fn no_file_and_no_table_are_absent_naming_the_audience() {
    let repo = Repo::new();
    let none = repo.commit();
    absent(
        repo.policy().policy_for(&none, &Audience::Acceptance),
        "acceptance",
    );
    absent(repo.policy().policy_for(&none, &Audience::Layout), "layout");
    let at = repo.at(&format!(
        "{}[acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        signers()
    ));
    absent(
        repo.policy()
            .policy_for(&at, &Audience::Channel(id(None, "nightly"))),
        "the channel nightly",
    );
}

// Requirement: The given policy for a layout admits what a counted move
// reached

/// The policy for a layout at `text`'s revision, which must be the given
/// one, marked as given, requiring a promotion of every artifact alone;
/// answers the signers its promotion names, and every signer the answer
/// carries.
fn given_and_carried(text: &str) -> (Vec<NamedSigner>, Vec<NamedSigner>) {
    let repo = Repo::new();
    let at = repo.at(text);
    match repo.policy().policy_for(&at, &Audience::Layout) {
        Ok(Required::Layout {
            claims,
            given: true,
            signers,
        }) => match <[RequiredClaim; 1]>::try_from(claims) {
            Ok([claim]) => {
                assert_eq!(
                    (claim.kind, claim.check, claim.asked_of),
                    (ClaimKind::Promotion, None, AskedOf::Every)
                );
                (claim.signers, signers)
            }
            Err(claims) => panic!("the given requires {claims:?}"),
        },
        other => panic!("the policy for a layout answered {other:?}"),
    }
}

/// The signers the given's promotion names at `text`'s revision.
fn given(text: &str) -> Vec<NamedSigner> {
    given_and_carried(text).0
}

/// `[signers.<name>]` of `kinds`, verified by `<name>`'s key.
fn signer_table(name: &str, kinds: &str) -> String {
    format!("[signers.{name}]\nssh = \"ssh-ed25519 {name}\"\nkinds = {kinds}\n\n")
}

/// The signer [`signer_table`] writes for `name`, as the policy answers
/// it, with `kinds`.
fn named_signer(name: &str, kinds: Vec<ClaimKind>) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(name),
        verified_by: format!("ssh-ed25519 {name}"),
        kinds,
        checks: vec![],
        root: None,
    }
}

#[test]
fn with_no_layout_line_the_given_layout_requires_a_promotion_by_the_signers_that_may_promote() {
    let signers = given(&format!(
        "{}{}[acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        signer_table("ci", "[\"promotion\"]"),
        signer_table("laptop", "[\"provenance\"]"),
    ));
    assert_eq!(signers, [named_signer("ci", vec![ClaimKind::Promotion])]);

    let signers = given(&format!(
        "{}{}{}",
        signer_table("zeta", "[\"promotion\"]"),
        signer_table("laptop", "[\"provenance\"]"),
        signer_table("alpha", "[\"promotion\", \"verdict\"]"),
    ));
    let named: Vec<&str> = signers.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        named,
        ["zeta", "alpha"],
        "the promoters are not in the file's order"
    );
}

#[test]
fn with_one_publisher_and_no_promoter_the_given_layout_names_no_signer() {
    // The reader reads the promotion through its host's trusted signers
    // (the-host-binds-its-seams-in-one-file), and never through the
    // publisher the file lets claim provenance alone.
    let (promoters, carried) = given_and_carried(&signer_table("laptop", "[\"provenance\"]"));
    assert_eq!(promoters, []);
    assert_eq!(
        carried,
        [named_signer("laptop", vec![ClaimKind::Provenance])]
    );
}

#[test]
fn a_publisher_that_may_promote_is_the_given_layouts_promoter() {
    let (promoters, carried) =
        given_and_carried(&signer_table("laptop", "[\"provenance\", \"promotion\"]"));
    let laptop = named_signer("laptop", vec![ClaimKind::Provenance, ClaimKind::Promotion]);
    assert_eq!(
        promoters, carried,
        "laptop, which may promote, is not the given's one promoter"
    );
    assert_eq!(carried, [laptop]);
}

#[test]
fn with_several_publishers_and_no_promoter_the_given_layout_names_no_signer() {
    let signers = given(&format!(
        "{}{}",
        signer_table("laptop", "[\"provenance\"]"),
        signer_table("box", "[\"provenance\"]"),
    ));
    assert_eq!(signers, []);
}

// Requirement: The policy for a layout carries the file's signers

#[test]
fn the_given_layout_carries_every_signer_the_file_names_in_its_order() {
    let (_, carried) = given_and_carried(&format!(
        "{}{}{}",
        signer_table("zeta", "[\"promotion\"]"),
        signer_table("laptop", "[\"provenance\"]"),
        signer_table("alpha", "[\"layout_policy\"]"),
    ));
    let named: Vec<&str> = carried.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(named, ["zeta", "laptop", "alpha"]);
    assert_eq!(carried[2].kinds, [ClaimKind::LayoutPolicy]);
}

// Requirement: The given names no signer, and a written line stands alone

#[test]
fn a_layout_line_written_is_answered_with_nothing_of_the_given_beneath_it() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[layout]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        signers(),
        signer_table("ci", "[\"promotion\"]"),
    ));
    assert_eq!(
        repo.policy().policy_for(&at, &Audience::Layout),
        Ok(Required::Layout {
            claims: vec![RequiredClaim {
                kind: ClaimKind::Provenance,
                check: None,
                environment: None,
                signers: vec![laptop()],
                asked_of: AskedOf::Every,
            }],
            given: false,
            signers: vec![
                laptop(),
                NamedSigner {
                    id: SignerId::new("box"),
                    verified_by: "ssh-ed25519 BBBB".into(),
                    kinds: vec![ClaimKind::Verdict],
                    checks: vec![Check::new("cli:test"), Check::new("core:test")],
                    root: None,
                },
                named_signer("ci", vec![ClaimKind::Promotion]),
            ],
        })
    );
}

// The channels: helpers

/// A `[[component]]` table with every key the core requires.
fn component(name: &str) -> String {
    format!(
        "[[component]]\nname = \"{name}\"\noutputs = []\npaths = [\"{name}/**\"]\nprefix = \"{name}-v\"\n\n"
    )
}

/// `[signers.<name>]`, verified by the key `key`, which may claim a
/// promotion alone.
fn promoter_table(name: &str, key: &str) -> String {
    format!("[signers.{name}]\nssh = \"ssh-ed25519 {key}\"\nkinds = [\"promotion\"]\n\n")
}

/// The signer [`promoter_table`] writes, as the policy answers it.
fn promoter(name: &str, key: &str) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(name),
        verified_by: format!("ssh-ed25519 {key}"),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: None,
    }
}

/// `ci`, the signer of main's CI job, which may claim a promotion.
fn ci_table() -> String {
    promoter_table("ci", "CCCC")
}

fn ci() -> NamedSigner {
    promoter("ci", "CCCC")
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

/// `beta` and `stable` of `component`, as every component is given them.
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

fn channel_policy(repo: &Repo, at: &Revision, channel: &ChannelId) -> SeamResult<Required> {
    channel_policy_in(&repo.policy(), at, channel)
}

/// The policy `policy` answers for `channel` at `at`.
fn channel_policy_in(policy: &Judged, at: &Revision, channel: &ChannelId) -> SeamResult<Required> {
    policy.policy_for(at, &Audience::Channel(channel.clone()))
}

// Requirement: An audience with no table is absent

#[test]
fn a_given_channel_with_no_line_requires_no_claim_and_is_promoted_by_the_signers_that_may_promote()
{
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        ci_table(),
        signers()
    ));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "stable")),
        Ok(Required::Channel {
            claims: vec![],
            bound_to: Some(ChannelName::new("beta")),
            promoted_by: vec![ci()],
            approvers: Approvers::NoneNamed(vec![]),
        })
    );
}

#[test]
fn a_channel_neither_given_nor_declared_is_absent_naming_it() {
    let repo = Repo::new();
    let at = repo.at(&signers());
    absent(
        channel_policy(&repo, &at, &id(None, "edge")),
        "the channel edge",
    );
}

#[test]
fn with_no_file_a_given_channel_is_answered_as_given() {
    let repo = Repo::new();
    let none = repo.commit();
    assert_eq!(
        channel_policy(&repo, &none, &id(None, "beta")),
        Ok(Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![]),
        })
    );
    absent(
        repo.policy().policy_for(&none, &Audience::Acceptance),
        "acceptance",
    );
}

// Requirement: A channel's table names its component

#[test]
fn with_no_component_declared_every_channel_is_spelled_by_its_name() {
    let repo = Repo::new();
    let at = repo.at("[channels.edge]\nrequire = []\n\n[channels.next]\nbound_to = \"edge\"\n");
    let mut all = givens(None);
    all.push(declared(id(None, "edge"), Moves::Promotion));
    all.push(declared(id(None, "next"), bound("edge")));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(all)));
    assert_eq!(id(None, "edge").spelled(), "edge");
}

#[test]
fn the_one_declared_component_holds_its_channels_in_the_per_component_form() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[channels.lib.edge]\nrequire = []\n",
        component("lib")
    ));
    let mut all = givens(Some("lib"));
    all.push(declared(id(Some("lib"), "edge"), Moves::Promotion));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(all)));
    assert_eq!(id(Some("lib"), "edge").spelled(), "lib/edge");
}

#[test]
fn a_channel_named_like_a_tag_with_no_version_in_it_is_read() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[channels.lib.lib-v1]\nrequire = []\n",
        component("lib")
    ));
    assert!(repo.policy().channels(&at).is_ok());
}

// Requirement: A channel is bound within its component

#[test]
fn a_bound_channel_names_the_channel_it_is_bound_to() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[channels.edge]\nrequire = []\n\n[channels.next]\nbound_to = \"edge\"\nfollows = \"left to its reader\"\n\
         require = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        signers()
    ));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "next")),
        Ok(Required::Channel {
            claims: vec![RequiredClaim {
                kind: ClaimKind::Provenance,
                check: None,
                environment: None,
                signers: vec![laptop()],
                asked_of: AskedOf::Every,
            }],
            bound_to: Some(ChannelName::new("edge")),
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![]),
        })
    );
}

#[test]
fn a_binding_to_a_given_channel_is_read() {
    let repo = Repo::new();
    let at = repo.at("[channels.next]\nbound_to = \"beta\"\n");
    let mut all = givens(None);
    all.push(declared(id(None, "next"), bound("beta")));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(all)));
}

// Requirement: The profile lists the channels the file declares

#[test]
fn two_components_channels_are_listed_by_name_then_component() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.lib.next]\nbound_to = \"beta\"\n\n[channels.web.edge]\non_each_publish = true\n",
        component("lib"),
        component("web")
    ));
    assert_eq!(
        repo.policy().listed(&at),
        Ok(vec![
            declared(
                id(Some("lib"), "beta"),
                Moves::EachPublish { prereleases: false }
            ),
            declared(
                id(Some("web"), "beta"),
                Moves::EachPublish { prereleases: false }
            ),
            declared(
                id(Some("web"), "edge"),
                Moves::EachPublish { prereleases: false }
            ),
            declared(id(Some("lib"), "next"), bound("beta")),
            declared(id(Some("lib"), "stable"), bound("beta")),
            declared(id(Some("web"), "stable"), bound("beta")),
        ])
    );
    assert_eq!(
        channel_policy(&repo, &at, &id(Some("lib"), "next")).map(|r| r.bound_to().cloned()),
        Ok(Some(ChannelName::new("beta")))
    );
}

#[test]
fn no_channel_declared_and_no_file_answer_the_given_channels() {
    let repo = Repo::new();
    let none = repo.commit();
    assert_eq!(repo.policy().listed(&none), Ok(givens(None)));
    let at = repo.at(&format!(
        "{}[acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        signers()
    ));
    assert_eq!(repo.policy().listed(&at), Ok(givens(None)));
}

#[test]
fn every_component_is_given_beta_and_stable() {
    let repo = Repo::new();
    let at = repo.at(&format!("{}{}", component("lib"), component("web")));
    assert_eq!(
        repo.policy().listed(&at),
        Ok(sorted([givens(Some("lib")), givens(Some("web"))].concat()))
    );
}

// Requirement: How a declared channel moves is read from its table

#[test]
fn a_hand_declared_channel_moves_as_its_table_says() {
    let repo = Repo::new();
    let at = repo.at(
        "[channels.edge]\non_each_publish = true\n\n[channels.rc]\nrequire = []\n\n\
         [channels.next]\nbound_to = \"edge\"\non_each_publish = false\n",
    );
    let mut all = givens(None);
    all.push(declared(
        id(None, "edge"),
        Moves::EachPublish { prereleases: false },
    ));
    all.push(declared(id(None, "rc"), Moves::Promotion));
    all.push(declared(id(None, "next"), bound("edge")));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(all)));
}

#[test]
fn a_hand_declared_channel_takes_prereleases_where_its_table_says_so() {
    let repo = Repo::new();
    let at = repo.at("[channels.edge]\non_each_publish = true\nprereleases = true\n");
    let mut all = givens(None);
    all.push(declared(
        id(None, "edge"),
        Moves::EachPublish { prereleases: true },
    ));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(all)));
}

// Requirement: The same line overrides a given

/// The verifier, which may claim a rebuild.
fn verifier_table() -> &'static str {
    "[signers.verifier]\nssh = \"ssh-ed25519 VVVV\"\nkinds = [\"rebuild\"]\n\n"
}

/// A rebuild by the verifier, as a line requires it.
fn a_rebuild() -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Rebuild,
        check: None,
        environment: None,
        signers: vec![NamedSigner {
            id: SignerId::new("verifier"),
            verified_by: "ssh-ed25519 VVVV".into(),
            kinds: vec![ClaimKind::Rebuild],
            checks: vec![],
            root: None,
        }],
        asked_of: AskedOf::Built,
    }
}

/// The policy for a given channel, bound to `to` where it is bound:
/// `line` alone, promoted by `ci`, the one signer that may claim a
/// promotion, and naming no approvers.
fn given_policy(line: Vec<RequiredClaim>, to: Option<&str>) -> Required {
    Required::Channel {
        claims: line,
        bound_to: to.map(ChannelName::new),
        promoted_by: vec![ci()],
        approvers: Approvers::NoneNamed(vec![]),
    }
}

#[test]
fn a_line_under_stable_adds_a_claim_and_stable_stays_bound_to_beta() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.stable]\nrequire = [{{ kind = \"rebuild\", signers = [\"verifier\"] }}]\n",
        ci_table(),
        verifier_table()
    ));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "stable")),
        Ok(given_policy(vec![a_rebuild()], Some("beta")))
    );
    assert_eq!(repo.policy().listed(&at), Ok(givens(None)));
}

#[test]
fn a_line_that_restates_how_a_given_moves_adds_its_claims() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.stable]\nbound_to = \"beta\"\nrequire = [{{ kind = \"rebuild\", signers = [\"verifier\"] }}]\n",
        ci_table(),
        verifier_table()
    ));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "stable")),
        Ok(given_policy(vec![a_rebuild()], Some("beta")))
    );
    assert_eq!(repo.policy().listed(&at), Ok(givens(None)));
}

#[test]
fn a_line_under_one_components_given_is_that_components_alone() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}{}{}[channels.lib.stable]\nrequire = [{{ kind = \"rebuild\", signers = [\"verifier\"] }}]\n",
        component("lib"),
        component("web"),
        ci_table(),
        verifier_table()
    ));
    assert_eq!(
        channel_policy(&repo, &at, &id(Some("lib"), "stable")),
        Ok(given_policy(vec![a_rebuild()], Some("beta")))
    );
    assert_eq!(
        channel_policy(&repo, &at, &id(Some("web"), "stable")),
        Ok(given_policy(vec![], Some("beta")))
    );
}

#[test]
fn stable_is_rebound_to_a_held_given_switched_on_by_the_same_line() {
    let repo = Repo::new();
    let at = repo.at("[channels.canary]\n\n[channels.stable]\nbound_to = \"canary\"\n");
    let policy = repo.holding();
    assert_eq!(
        policy.listed(&at),
        Ok(vec![
            declared(id(None, "beta"), Moves::EachPublish { prereleases: false }),
            declared(id(None, "canary"), Moves::EachPublish { prereleases: true }),
            declared(id(None, "stable"), bound("canary")),
        ])
    );
    assert_eq!(
        channel_policy_in(&policy, &at, &id(None, "stable")).map(|r| r.bound_to().cloned()),
        Ok(Some(ChannelName::new("canary")))
    );
}

#[test]
fn beta_is_made_a_promotion_alone_by_the_same_line() {
    let repo = Repo::new();
    let at = repo.at("[channels.beta]\non_each_publish = false\n");
    let listed = repo.policy().listed(&at).unwrap();
    assert_eq!(
        listed,
        [
            declared(id(None, "beta"), Moves::Promotion),
            declared(id(None, "stable"), bound("beta")),
        ]
    );
    assert!(
        !listed
            .iter()
            .any(|c| matches!(c.moves, Moves::EachPublish { .. })),
        "a channel still follows each publish: {listed:?}"
    );
}

#[test]
fn beta_takes_prereleases_by_the_same_line_and_stable_stays_bound_to_it() {
    let repo = Repo::new();
    let at = repo.at("[channels.beta]\nprereleases = true\n");
    assert_eq!(
        repo.policy().listed(&at),
        Ok(vec![
            declared(id(None, "beta"), Moves::EachPublish { prereleases: true }),
            declared(id(None, "stable"), bound("beta")),
        ])
    );
}

// Requirement: A given or made channel's policy is its line, promoted by
// the file's promoters

#[test]
fn the_files_promoters_promote_every_given_whatever_a_line_names() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}{}[channels.stable]\nrequire = [\n  {{ kind = \"rebuild\", signers = [\"verifier\"] }},\n  \
         {{ kind = \"promotion\", signers = [\"release\"] }},\n]\n",
        ci_table(),
        promoter_table("release", "RRRR"),
        verifier_table()
    ));
    let promoters = [ci(), promoter("release", "RRRR")];
    let beta = channel_policy(&repo, &at, &id(None, "beta")).unwrap();
    assert!(beta.claims().is_empty(), "{beta:?}");
    assert_eq!(beta.promoted_by(), promoters);
    let stable = channel_policy(&repo, &at, &id(None, "stable")).unwrap();
    assert_eq!(
        stable.claims(),
        [
            a_rebuild(),
            RequiredClaim {
                kind: ClaimKind::Promotion,
                check: None,
                environment: None,
                signers: vec![promoter("release", "RRRR")],
                asked_of: AskedOf::Every,
            },
        ]
    );
    assert_eq!(stable.promoted_by(), promoters, "a line changed who signs");
}

#[test]
fn beta_with_no_line_requires_no_claim_and_names_its_one_promoter() {
    let repo = Repo::new();
    let at = repo.at(&format!("{}{}", ci_table(), signers()));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "beta")),
        Ok(Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![ci()],
            approvers: Approvers::NoneNamed(vec![]),
        })
    );
}

#[test]
fn a_made_channel_requires_no_claim_and_is_promoted_by_every_signer_that_may_promote() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[environments.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n",
        promoters_table(),
        signers()
    ));
    let promoters = vec![ci(), promoter("desk", "DDDD")];
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "prod")),
        Ok(Required::Channel {
            claims: vec![],
            bound_to: Some(ChannelName::new("stable")),
            promoted_by: promoters,
            approvers: Approvers::NoneNamed(vec![]),
        })
    );
}

#[test]
fn a_hand_declared_channels_promoters_are_the_signers_it_names_that_may_promote() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}{}[channels.edge]\nrequire = [\n  {{ kind = \"provenance\", signers = [\"laptop\"] }},\n  \
         {{ kind = \"promotion\", signers = [\"release\"] }},\n]\n",
        signers(),
        ci_table(),
        promoter_table("release", "RRRR"),
    ));
    let edge = channel_policy(&repo, &at, &id(None, "edge")).unwrap();
    assert_eq!(
        edge.promoted_by(),
        [promoter("release", "RRRR")],
        "a promoter edge's line does not name promotes it"
    );
}

// Requirement: approvers names who may ask

/// Two signers that may claim a promotion, `ci` and `desk`.
fn promoters_table() -> String {
    format!("{}{}", ci_table(), promoter_table("desk", "DDDD"))
}

/// `[roots.acme]` naming [`ACME`], and the members `chuck` and `dana`
/// under it, each of whom may claim a promotion.
fn members_table() -> String {
    format!(
        "{}[signers.dana]\npasskey = \"mbr_9D4@acme\"\nkinds = [\"promotion\"]\n\n",
        chuck_under_acme()
    )
}

/// `dana`, the member `mbr_9D4` under `acme`, as the policy answers her.
fn dana() -> NamedSigner {
    NamedSigner {
        id: SignerId::new("dana"),
        verified_by: "mbr_9D4@acme".into(),
        ..chuck(trusted_root())
    }
}

#[test]
fn approvers_under_a_given_name_who_may_sign_a_persons_move_and_never_who_promotes() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.stable]\napprovers = [\"chuck\"]\n",
        promoters_table(),
        members_table()
    ));
    let stable = channel_policy(&repo, &at, &id(None, "stable")).unwrap();
    assert_eq!(
        stable.approvers(),
        Some(&Approvers::Named(vec![chuck(trusted_root())]))
    );
    assert_eq!(
        stable.promoted_by(),
        [ci(), promoter("desk", "DDDD")],
        "the promoters are every signer but a member that may claim a promotion"
    );
    assert_eq!(repo.policy().listed(&at), Ok(givens(None)));
}

#[test]
fn a_member_is_no_promoter_of_a_given_channel_and_may_sign_a_persons_move() {
    let repo = Repo::new();
    let at = repo.at(&format!("{}{}", ci_table(), chuck_under_acme()));
    let beta = channel_policy(&repo, &at, &id(None, "beta")).unwrap();
    assert_eq!(beta.promoted_by(), [ci()]);
    let stable = channel_policy(&repo, &at, &id(None, "stable")).unwrap();
    assert_eq!(stable.promoted_by(), [ci()]);
    assert_eq!(
        stable.approvers(),
        Some(&Approvers::NoneNamed(vec![chuck(trusted_root())]))
    );
}

#[test]
fn a_member_is_no_promoter_of_a_hand_declared_channel_its_require_names() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.edge]\nrequire = [{{ kind = \"promotion\", signers = [\"chuck\", \"release\"] }}]\n",
        promoter_table("release", "RRRR"),
        chuck_under_acme()
    ));
    let edge = channel_policy(&repo, &at, &id(None, "edge")).unwrap();
    assert_eq!(edge.promoted_by(), [promoter("release", "RRRR")]);
}

#[test]
fn a_channel_naming_no_approvers_lets_every_member_that_may_promote_sign_a_persons_move() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}{}[channels.stable]\nrequire = []\n",
        promoters_table(),
        members_table(),
        signers()
    ));
    let stable = channel_policy(&repo, &at, &id(None, "stable")).unwrap();
    let approvers = stable
        .approvers()
        .expect("a channel's policy answers who may sign a person's move");
    assert_eq!(
        approvers,
        &Approvers::NoneNamed(vec![chuck(trusted_root()), dana()]),
        "the members that may claim a promotion, never ci or desk"
    );
    assert_eq!(stable.promoted_by(), [ci(), promoter("desk", "DDDD")]);
    assert_eq!(
        approvers.named(),
        None,
        "a channel naming none names no approvers"
    );
}

#[test]
fn approvers_under_a_hand_declared_channel_are_read() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.rc]\nrequire = []\napprovers = [\"dana\", \"chuck\"]\n",
        promoters_table(),
        members_table()
    ));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "rc")).map(|r| r.approvers().cloned()),
        Ok(Some(Approvers::Named(vec![dana(), chuck(trusted_root())])))
    );
}

#[test]
fn a_manual_environments_approvers_are_who_may_sign_a_persons_move_of_the_channel_it_makes() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[environments.prod]\nchannel = \"stable\"\npolicy = \"manual\"\napprovers = [\"chuck\"]\n",
        promoters_table(),
        members_table()
    ));
    let mut all = givens(None);
    all.push(declared(id(None, "prod"), bound("stable")));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(all)));
    let prod = channel_policy(&repo, &at, &id(None, "prod")).unwrap();
    assert_eq!(
        prod.approvers(),
        Some(&Approvers::Named(vec![chuck(trusted_root())]))
    );
    assert_eq!(
        prod.promoted_by(),
        [ci(), promoter("desk", "DDDD")],
        "the promoters are every signer but a member that may claim a promotion"
    );
}

// Requirement: The environments' words are read

#[test]
fn an_environment_naming_its_target_is_read_and_makes_no_channel() {
    let repo = Repo::new();
    let at = repo.at(
        "[environments.site]\nchannel = \"stable\"\ntarget.nix_cache = { attic = \"fleet:site\" }\n",
    );
    assert_eq!(repo.policy().listed(&at), Ok(givens(None)));
}

#[test]
fn environments_among_components_are_declared_per_component() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[environments.web.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n",
        component("lib"),
        component("web")
    ));
    let mut all = [givens(Some("lib")), givens(Some("web"))].concat();
    all.push(declared(id(Some("web"), "prod"), bound("stable")));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(all)));
}

// Requirement: The profile answers the environments the file declares

/// The environment `name` of `component`, following `channel`, waiting
/// on `approvers` where `waits`, with `target`.
fn environment(
    component: Option<&str>,
    name: &str,
    channel: &str,
    waits: bool,
    approvers: &[&str],
    target: Option<(&str, serde_json::Value)>,
) -> DeclaredEnvironment {
    DeclaredEnvironment {
        name: EnvironmentName::new(name),
        channel: id(component, channel),
        waits,
        approvers: approvers.iter().map(|a| SignerId::new(*a)).collect(),
        target: target.map(|(profile, settings)| TargetTable {
            profile: TargetProfile::new(profile),
            settings,
            definition: None,
        }),
        applied_by: None,
    }
}

#[test]
fn a_cache_environment_in_a_component_is_answered_with_its_target_as_written() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[environments.swancloud-srv.cache]\nchannel = \"beta\"\n\
         target.nix_cache = {{ attic = \"fleet:swancloud\", closures = [\"swancloud-srv\"] }}\n",
        component("swancloud-srv")
    ));
    assert_eq!(
        repo.policy().environments(&at),
        Ok(vec![environment(
            Some("swancloud-srv"),
            "cache",
            "beta",
            false,
            &[],
            Some((
                "nix_cache",
                serde_json::json!({ "attic": "fleet:swancloud", "closures": ["swancloud-srv"] })
            )),
        )])
    );
}

#[test]
fn a_manual_environment_follows_its_made_channel_and_waits_on_its_approvers() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[environments.prod]\nchannel = \"stable\"\npolicy = \"manual\"\napprovers = [\"chuck\"]\n",
        promoters_table(),
        members_table()
    ));
    assert_eq!(
        repo.policy().environments(&at),
        Ok(vec![environment(
            None,
            "prod",
            "prod",
            true,
            &["chuck"],
            None
        )])
    );
}

#[test]
fn an_environment_after_another_follows_its_made_channel() {
    let repo = Repo::new();
    let at = repo.at("[environments.us]\nchannel = \"stable\"\n\n\
         [environments.eu]\nchannel = \"stable\"\nafter = [\"us\"]\n");
    assert_eq!(
        repo.policy().environments(&at),
        Ok(vec![
            environment(None, "eu", "eu", false, &[], None),
            environment(None, "us", "stable", false, &[], None),
        ])
    );
}

#[test]
fn an_environment_with_no_target_is_answered_with_none() {
    let repo = Repo::new();
    let at = repo.at("[environments.prod]\nchannel = \"stable\"\n");
    assert_eq!(
        repo.policy().environments(&at),
        Ok(vec![environment(None, "prod", "stable", false, &[], None)])
    );
}

#[test]
fn the_environments_are_ordered_by_component_and_then_name() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[environments.web.staging]\nchannel = \"beta\"\n\n\
         [environments.web.cache]\nchannel = \"beta\"\n\n\
         [environments.lib.docs]\nchannel = \"stable\"\n",
        component("web"),
        component("lib")
    ));
    let names: Vec<(Option<String>, String)> = repo
        .policy()
        .environments(&at)
        .unwrap()
        .into_iter()
        .map(|e| {
            (
                e.channel.component.map(|c| c.to_string()),
                e.name.to_string(),
            )
        })
        .collect();
    let of = |c: &str, n: &str| (Some(c.to_string()), n.to_string());
    assert_eq!(
        names,
        [of("lib", "docs"), of("web", "cache"), of("web", "staging")]
    );
}

#[test]
fn a_targets_settings_are_carried_as_written() {
    let repo = Repo::new();
    let at = repo.at(
        "[environments.site]\nchannel = \"stable\"\n\n\
         [environments.site.target.pushed]\nat = \"a place\"\ntries = 3\nshare = 0.5\non = true\n\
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
        repo.policy().environments(&at),
        Ok(vec![environment(
            None,
            "site",
            "stable",
            false,
            &[],
            Some(("pushed", settings))
        )])
    );
}

// Requirement: The repository defines adapters under `[adapters.<name>]`

/// `[environments.web.production]` of `web` following `stable`, its
/// target `fly` with `app`, beside `adapters`, the file's `[adapters]`
/// tables as written.
fn fly_production(adapters: &str) -> String {
    format!(
        "{}{adapters}\n[environments.web.production]\nchannel = \"stable\"\n\
         target.fly = {{ app = \"acme-web\" }}\n",
        component("web")
    )
}

/// The one environment the file at `at` declares.
fn the_one(repo: &Repo, at: &Revision) -> DeclaredEnvironment {
    let environments = repo.policy().environments(at).unwrap();
    let [one] = environments.as_slice() else {
        panic!("the file declares {environments:?}")
    };
    one.clone()
}

#[test]
fn an_environment_carries_the_repositorys_definition_of_its_adapter() {
    let repo = Repo::new();
    let at = repo.at(&fly_production(
        "[adapters.fly]\ncredentials = \"value\"\n\
         apply = [[\"flyctl\", \"deploy\", \"--app\", \"{{app}}\"]]\n\n\
         [adapters.fly.settings]\napp = {}\n\n\
         [adapters.other]\napply = [[\"other\"]]\n",
    ));
    let target = the_one(&repo, &at)
        .target
        .expect("production names a target");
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
}

#[test]
fn an_environment_carries_no_definition_the_file_does_not_write() {
    let repo = Repo::new();
    let at = repo.at(&fly_production(
        "[adapters.alchemy]\napply = [[\"alchemy\"]]\n",
    ));
    let target = the_one(&repo, &at)
        .target
        .expect("production names a target");
    assert_eq!(target.profile, TargetProfile::new("fly"));
    assert_eq!(target.definition, None);
    let at = repo.at(&fly_production(""));
    assert_eq!(the_one(&repo, &at).target.unwrap().definition, None);
}

#[test]
fn a_definition_is_carried_unjudged() {
    let repo = Repo::new();
    let at = repo.at(&fly_production(
        "[adapters.fly]\ncommand = \"flyctl deploy\"\n",
    ));
    let target = the_one(&repo, &at)
        .target
        .expect("production names a target");
    assert_eq!(
        target.definition,
        Some(serde_json::json!({ "command": "flyctl deploy" }))
    );
}

// Requirement: An environment's `runs` names one of three bindings

/// `environment`, its apply run by `by`.
fn applied(environment: DeclaredEnvironment, by: AppliedBy) -> DeclaredEnvironment {
    DeclaredEnvironment {
        applied_by: Some(by),
        ..environment
    }
}

#[test]
fn an_environment_applied_by_ci_names_its_service() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[environments.control-plane.production]\nchannel = \"stable\"\n\
         runs = {{ ci = \"github-actions\" }}\n",
        component("control-plane")
    ));
    assert_eq!(
        repo.policy().environments(&at),
        Ok(vec![applied(
            environment(
                Some("control-plane"),
                "production",
                "stable",
                false,
                &[],
                None
            ),
            AppliedBy::Ci("github-actions".into()),
        )])
    );
}

#[test]
fn an_environment_applied_by_a_kind_names_it_as_written() {
    for kind in ["timber/apply", "acme/apply@2"] {
        let repo = Repo::new();
        let at = repo.at(&format!(
            "[environments.cache]\nchannel = \"beta\"\n\
             target.nix_cache = {{ attic = \"fleet:site\" }}\nruns = {{ kind = \"{kind}\" }}\n"
        ));
        assert_eq!(
            repo.policy().listed(&at),
            Ok(sorted(givens(None))),
            "{kind}"
        );
        assert_eq!(
            repo.policy().environments(&at),
            Ok(vec![applied(
                environment(
                    None,
                    "cache",
                    "beta",
                    false,
                    &[],
                    Some(("nix_cache", serde_json::json!({ "attic": "fleet:site" }))),
                ),
                AppliedBy::Kind(kind.into()),
            )]),
            "{kind}"
        );
    }
}

#[test]
fn an_environment_applied_by_a_scheduler_names_it_as_written() {
    for scheduler in ["dagu", "systemd"] {
        let repo = Repo::new();
        let at = repo.at(&format!(
            "[environments.close]\nchannel = \"stable\"\nruns = {{ schedule = \"{scheduler}\" }}\n"
        ));
        assert_eq!(
            repo.policy().environments(&at),
            Ok(vec![applied(
                environment(None, "close", "stable", false, &[], None),
                AppliedBy::Schedule(scheduler.into()),
            )]),
            "{scheduler}"
        );
    }
}

#[test]
fn an_environment_applied_by_nothing_writes_no_runs() {
    let repo = Repo::new();
    let at = repo.at("[environments.site]\nchannel = \"stable\"\n\
         target.nix_cache = { attic = \"fleet:site\" }\n");
    let answered = repo.policy().environments(&at).unwrap();
    assert_eq!(
        answered,
        vec![environment(
            None,
            "site",
            "stable",
            false,
            &[],
            Some(("nix_cache", serde_json::json!({ "attic": "fleet:site" }))),
        )]
    );
    assert_eq!(answered[0].applied_by, None);
}

// Requirement: The environments are unreadable as the channels are

#[test]
fn no_environment_declared_and_no_file_answer_an_empty_list() {
    let repo = Repo::new();
    let none = repo.commit();
    assert_eq!(repo.policy().environments(&none), Ok(vec![]));
    let at = repo.at(&format!("{}[channels.edge]\n", ci_table()));
    assert_eq!(repo.policy().environments(&at), Ok(vec![]));
}

// Requirement: A manual environment has a channel of its own

#[test]
fn prod_waits_on_stable_with_a_channel_of_its_own() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[environments.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n",
        ci_table()
    ));
    let mut all = givens(None);
    all.push(declared(id(None, "prod"), bound("stable")));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(all)));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "prod")),
        Ok(Required::Channel {
            claims: vec![],
            bound_to: Some(ChannelName::new("stable")),
            promoted_by: vec![ci()],
            approvers: Approvers::NoneNamed(vec![]),
        })
    );
}

// Requirement: An after environment has a channel bound to theirs

/// Bound to `to` and coming after `environments`, in their order.
fn bound_after(to: &str, environments: &[&str]) -> Moves {
    Moves::Bound {
        to: ChannelName::new(to),
        after: environments
            .iter()
            .map(|e| EnvironmentName::new(*e))
            .collect(),
    }
}

#[test]
fn eu_after_us_is_bound_to_us_and_comes_after_it() {
    let repo = Repo::new();
    let at = repo.at(
        "[environments.us]\nchannel = \"stable\"\npolicy = \"manual\"\n\n\
         [environments.eu]\nchannel = \"stable\"\nafter = [\"us\"]\n",
    );
    let mut all = givens(None);
    all.push(declared(id(None, "us"), bound("stable")));
    all.push(declared(id(None, "eu"), bound_after("us", &["us"])));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(all)));
}

#[test]
fn a_channel_an_after_makes_comes_after_its_environments_in_the_order_written() {
    let repo = Repo::new();
    let at = repo.at(
        "[environments.us]\nchannel = \"stable\"\n\n[environments.ca]\nchannel = \"stable\"\n\n\
         [environments.eu]\nchannel = \"stable\"\nafter = [\"us\", \"ca\"]\n",
    );
    let mut all = givens(None);
    all.push(declared(
        id(None, "eu"),
        bound_after("stable", &["us", "ca"]),
    ));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(all)));
}

// Requirement: The policy for an after channel requires a report of each
// environment

/// A report of `environment` by `signers`, asked of every artifact.
fn report_of(environment: &str, signers: Vec<NamedSigner>) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Report,
        check: None,
        environment: Some(EnvironmentName::new(environment)),
        signers,
        asked_of: AskedOf::Every,
    }
}

/// `us` waiting on `stable`, and `eu` after it.
const EU_AFTER_US: &str = "[environments.us]\nchannel = \"stable\"\npolicy = \"manual\"\n\n\
     [environments.eu]\nchannel = \"stable\"\nafter = [\"us\"]\n";

#[test]
fn eus_policy_requires_its_lines_claims_then_a_report_of_us_and_names_its_promoter() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[signers.deployer]\nssh = \"ssh-ed25519 DDDD\"\nkinds = [\"promotion\", \"report\"]\n\n\
         {EU_AFTER_US}\n[channels.eu]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        signers()
    ));
    let deployer = NamedSigner {
        id: SignerId::new("deployer"),
        verified_by: "ssh-ed25519 DDDD".into(),
        kinds: vec![ClaimKind::Promotion, ClaimKind::Report],
        checks: vec![],
        root: None,
    };
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "eu")),
        Ok(Required::Channel {
            claims: vec![
                RequiredClaim {
                    kind: ClaimKind::Provenance,
                    check: None,
                    environment: None,
                    signers: vec![laptop()],
                    asked_of: AskedOf::Every,
                },
                report_of("us", vec![deployer.clone()]),
            ],
            bound_to: Some(ChannelName::new("us")),
            promoted_by: vec![deployer.clone()],
            approvers: Approvers::NoneNamed(vec![]),
        })
    );
    // us, which a manual environment makes, comes after none and
    // requires no report.
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "us")),
        Ok(Required::Channel {
            claims: vec![],
            bound_to: Some(ChannelName::new("stable")),
            promoted_by: vec![deployer],
            approvers: Approvers::NoneNamed(vec![]),
        })
    );
}

#[test]
fn a_channel_after_two_environments_requires_a_report_of_each_in_the_order_written() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[signers.deployer]\nssh = \"ssh-ed25519 DDDD\"\nkinds = [\"report\"]\n\n\
         [environments.us]\nchannel = \"stable\"\n\n[environments.ca]\nchannel = \"stable\"\n\n\
         [environments.eu]\nchannel = \"stable\"\nafter = [\"us\", \"ca\"]\n",
        ci_table()
    ));
    let deployer = NamedSigner {
        id: SignerId::new("deployer"),
        verified_by: "ssh-ed25519 DDDD".into(),
        kinds: vec![ClaimKind::Report],
        checks: vec![],
        root: None,
    };
    let required = channel_policy(&repo, &at, &id(None, "eu")).unwrap();
    assert_eq!(
        required.claims(),
        [
            report_of("us", vec![deployer.clone()]),
            report_of("ca", vec![deployer]),
        ]
    );
    assert_eq!(required.promoted_by(), [ci()]);
}

#[test]
fn nobody_may_report_so_eus_report_of_us_names_no_signer() {
    let repo = Repo::new();
    let at = repo.at(&format!("{}{}{EU_AFTER_US}", ci_table(), signers()));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "eu")),
        Ok(Required::Channel {
            claims: vec![report_of("us", vec![])],
            bound_to: Some(ChannelName::new("us")),
            promoted_by: vec![ci()],
            approvers: Approvers::NoneNamed(vec![]),
        })
    );
}

// Requirement: report is a kind a signer may claim

#[test]
fn the_deployer_may_report() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[signers.deployer]\nssh = \"ssh-ed25519 DDDD\"\nkinds = [\"provenance\", \"report\"]\n\n{EU_AFTER_US}",
        ci_table()
    ));
    let deployer = NamedSigner {
        id: SignerId::new("deployer"),
        verified_by: "ssh-ed25519 DDDD".into(),
        kinds: vec![ClaimKind::Provenance, ClaimKind::Report],
        checks: vec![],
        root: None,
    };
    let required = channel_policy(&repo, &at, &id(None, "eu")).unwrap();
    assert_eq!(required.claims(), [report_of("us", vec![deployer])]);
    assert_eq!(required.promoted_by(), [ci()]);
}

#[test]
fn the_one_host_may_claim_provenance_alone_and_neither_promotes_nor_reports() {
    let repo = Repo::new();
    let at = repo.at(&format!("{}\n{EU_AFTER_US}", laptop_alone()));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "eu")),
        Ok(Required::Channel {
            claims: vec![report_of("us", vec![])],
            bound_to: Some(ChannelName::new("us")),
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![]),
        })
    );
    let acceptance = repo
        .policy()
        .policy_for(&at, &Audience::Acceptance)
        .unwrap();
    assert_eq!(
        acceptance.claims()[0].signers,
        [laptop()],
        "laptop may claim more than provenance"
    );
}

// Requirement: An environment's channel is named for it

#[test]
fn a_line_that_restates_prods_binding_adds_its_claims() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[environments.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n\n\
         [channels.prod]\nbound_to = \"stable\"\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        ci_table(),
        signers()
    ));
    let mut all = givens(None);
    all.push(declared(id(None, "prod"), bound("stable")));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(all)));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "prod")).map(|r| r.claims().to_vec()),
        Ok(vec![RequiredClaim {
            kind: ClaimKind::Provenance,
            check: None,
            environment: None,
            signers: vec![laptop()],
            asked_of: AskedOf::Every,
        },])
    );
}

// Requirement: The table in force lays the fragment beneath the file

#[test]
fn the_shipped_fragment_declares_beta_and_stable_and_holds_nothing_off() {
    let givens = Givens::read(GIVENS).expect("the shipped fragment parses");
    let read: Vec<(&str, bool, Moves)> = givens
        .channels
        .iter()
        .map(|(name, table)| {
            let full = format!("[channels.{name}]");
            let keys: ChannelTable = toml::Value::Table(laid(table.as_table().unwrap(), None))
                .try_into()
                .unwrap();
            let moves = moves_of(&full, &keys).unwrap();
            (name.as_str(), givens.holds_off(name), moves)
        })
        .collect();
    assert_eq!(
        read,
        [
            ("beta", false, Moves::EachPublish { prereleases: false }),
            ("stable", false, bound("beta")),
        ]
    );
}

#[test]
fn another_fragment_gives_its_channels_alone() {
    let repo = Repo::new();
    let none = repo.commit();
    let policy = repo.with_givens("[channels.edge]\non_each_publish = true\n");
    assert_eq!(
        policy.listed(&none),
        Ok(vec![declared(
            id(None, "edge"),
            Moves::EachPublish { prereleases: false }
        )])
    );
}

#[test]
fn a_fragment_of_other_names_is_read_with_a_line_under_one() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.release]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        ci_table(),
        signers()
    ));
    let policy = repo.with_givens("[channels.nightly]\non_each_publish = true\n\n[channels.release]\nbound_to = \"nightly\"\n",
    );
    assert_eq!(
        policy.listed(&at),
        Ok(vec![
            declared(
                id(None, "nightly"),
                Moves::EachPublish { prereleases: false }
            ),
            declared(id(None, "release"), bound("nightly")),
        ])
    );
    let release = policy
        .policy_for(&at, &Audience::Channel(id(None, "release")))
        .unwrap();
    assert_eq!(release.promoted_by(), &[ci()]);
    assert_eq!(
        release.claims(),
        &[RequiredClaim {
            kind: ClaimKind::Provenance,
            check: None,
            environment: None,
            signers: vec![laptop()],
            asked_of: AskedOf::Every,
        },]
    );
}

// Requirement: One line switches a held given on

#[test]
fn a_held_given_following_each_publish_is_switched_on_by_an_empty_table() {
    let repo = Repo::new();
    let at = repo.at(&format!("{}[channels.canary]\n", ci_table()));
    let policy = repo.holding();
    let mut all = givens(None);
    all.push(declared(
        id(None, "canary"),
        Moves::EachPublish { prereleases: true },
    ));
    assert_eq!(policy.listed(&at), Ok(sorted(all)));
    assert_eq!(
        channel_policy_in(&policy, &at, &id(None, "canary")),
        Ok(given_policy(vec![], None))
    );
}

#[test]
fn a_held_bound_given_is_switched_on_by_an_empty_table_its_keys_the_fragments() {
    let repo = Repo::new();
    let at = repo.at(&format!("{}[channels.extended]\n", ci_table()));
    let policy = repo.holding();
    let mut all = givens(None);
    all.push(declared(id(None, "extended"), bound("stable")));
    assert_eq!(policy.listed(&at), Ok(sorted(all)));
    assert_eq!(
        channel_policy_in(&policy, &at, &id(None, "extended")),
        Ok(given_policy(vec![], Some("stable")))
    );
}

#[test]
fn a_held_given_is_switched_on_for_one_component_alone() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.lib.extended]\n",
        component("lib"),
        component("web")
    ));
    let policy = repo.holding();
    let mut all = [givens(Some("lib")), givens(Some("web"))].concat();
    all.push(declared(id(Some("lib"), "extended"), bound("stable")));
    assert_eq!(policy.listed(&at), Ok(sorted(all)));
    absent(
        channel_policy_in(&policy, &at, &id(Some("web"), "extended")),
        "the channel web/extended",
    );
}

#[test]
fn a_channel_held_off_is_no_channel() {
    let repo = Repo::new();
    let policy = repo.holding();
    let at = repo.at(&signers());
    assert_eq!(policy.listed(&at), Ok(givens(None)));
    absent(
        channel_policy_in(&policy, &at, &id(None, "canary")),
        "the channel canary",
    );
}

// Requirement: A signer claims only the kinds its table names

/// `[signers.laptop]` for provenance alone, and `[acceptance]` requiring
/// its provenance.
fn laptop_alone() -> String {
    format!(
        "[signers.laptop]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"provenance\"]\n\n\
         [acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n"
    )
}

/// A provenance by `signers`, asked of every artifact.
fn provenance_by(signers: Vec<NamedSigner>) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Provenance,
        check: None,
        environment: None,
        signers,
        asked_of: AskedOf::Every,
    }
}

#[test]
fn a_laptops_policy_names_it_for_provenance_alone_and_no_promoter_of_the_givens() {
    let repo = Repo::new();
    let at = repo.at(&laptop_alone());
    assert_eq!(
        repo.policy().policy_for(&at, &Audience::Acceptance),
        Ok(Required::Acceptance {
            claims: vec![provenance_by(vec![laptop()])],
        })
    );
    for (channel, bound_to) in [("beta", None), ("stable", Some(ChannelName::new("beta")))] {
        assert_eq!(
            channel_policy(&repo, &at, &id(None, channel)),
            Ok(Required::Channel {
                claims: vec![],
                bound_to,
                promoted_by: vec![],
                approvers: Approvers::NoneNamed(vec![]),
            }),
            "{channel}"
        );
    }
}

#[test]
fn a_file_naming_a_promoter_answers_its_provenance_signer_as_written() {
    let repo = Repo::new();
    let at = repo.at(&format!("{}{}", ci_table(), laptop_alone()));
    assert_eq!(
        repo.policy().policy_for(&at, &Audience::Acceptance),
        Ok(Required::Acceptance {
            claims: vec![provenance_by(vec![laptop()])],
        })
    );
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "beta")),
        Ok(given_policy(vec![], None))
    );
}

#[test]
fn a_file_naming_no_provenance_signer_is_answered_as_written() {
    let repo = Repo::new();
    let at = repo.at(
        "[signers.box]\nssh = \"ssh-ed25519 BBBB\"\nkinds = [\"verdict\"]\nchecks = [\"cli:test\"]\n\n\
         [acceptance]\nrequire = [{ kind = \"verdict\", check = \"cli:test\", signers = [\"box\"] }]\n",
    );
    let required = repo
        .policy()
        .policy_for(&at, &Audience::Acceptance)
        .unwrap();
    assert_eq!(required.claims()[0].signers[0].kinds, [ClaimKind::Verdict]);
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "beta")),
        Ok(Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![]),
        })
    );
}

/// `[signers.laptop]` and `[signers.desk]`, each for provenance alone,
/// and no signer that may claim a promotion.
fn two_publishers() -> String {
    format!(
        "[signers.laptop]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"provenance\"]\n\n\
         [signers.desk]\nssh = \"ssh-ed25519 DDDD\"\nkinds = [\"provenance\"]\n\n"
    )
}

#[test]
fn two_publishers_and_no_promoter_are_answered_as_written_and_no_channel_names_a_promoter() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\", \"desk\"] }}]\n\n\
         [layout]\nrequire = [{{ kind = \"provenance\", signers = [\"desk\"] }}]\n\n\
         [channels.edge]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        two_publishers()
    ));
    let desk = NamedSigner {
        id: SignerId::new("desk"),
        verified_by: "ssh-ed25519 DDDD".into(),
        kinds: vec![ClaimKind::Provenance],
        checks: vec![],
        root: None,
    };
    assert_eq!(
        repo.policy().policy_for(&at, &Audience::Acceptance),
        Ok(Required::Acceptance {
            claims: vec![provenance_by(vec![laptop(), desk.clone()])],
        })
    );
    assert_eq!(
        repo.policy().policy_for(&at, &Audience::Layout),
        Ok(Required::Layout {
            claims: vec![provenance_by(vec![desk.clone()])],
            given: false,
            signers: vec![laptop(), desk],
        })
    );
    for (channel, claims, bound_to) in [
        ("beta", vec![], None),
        ("edge", vec![provenance_by(vec![laptop()])], None),
        ("stable", vec![], Some(ChannelName::new("beta"))),
    ] {
        assert_eq!(
            channel_policy(&repo, &at, &id(None, channel)),
            Ok(Required::Channel {
                claims,
                bound_to,
                promoted_by: vec![],
                approvers: Approvers::NoneNamed(vec![]),
            }),
            "{channel}"
        );
    }
    let mut all = givens(None);
    all.push(declared(id(None, "edge"), Moves::Promotion));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(all)));
}

// Requirement: Acceptance is no kind a signer claims or a require names

#[test]
fn the_signer_that_moved_channels_keeps_its_moves_with_promotion_alone() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}",
        signer_table("gate", "[\"promotion\"]"),
        laptop_alone()
    ));
    assert_eq!(
        repo.policy().policy_for(&at, &Audience::Acceptance),
        Ok(Required::Acceptance {
            claims: vec![provenance_by(vec![laptop()])],
        })
    );
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "beta")).map(|r| r.promoted_by().to_vec()),
        Ok(vec![named_signer("gate", vec![ClaimKind::Promotion])])
    );
}

// Requirement: A held given is answered with the line that switches it on

fn held(channel: ChannelId, moves: Moves, switch: &str) -> HeldChannel {
    HeldChannel {
        channel: declared(channel, moves),
        switch: switch.into(),
    }
}

/// That no channel the channels answer at `at` holds off is among its
/// channels in force.
fn none_in_both(policy: &Judged, at: &Revision) {
    let answer = policy.channels(at).unwrap();
    for given in &answer.held {
        assert!(
            !answer
                .in_force
                .iter()
                .any(|c| c.channel == given.channel.channel),
            "{} is both held off and in force",
            given.channel.channel
        );
    }
}

#[test]
fn with_nothing_switched_on_the_held_givens_are_held_off_with_their_lines() {
    let repo = Repo::new();
    let at = repo.at(&signers());
    let policy = repo.holding();
    let answer = policy.channels(&at).unwrap();
    assert_eq!(
        answer.held,
        [
            held(
                id(None, "canary"),
                Moves::EachPublish { prereleases: true },
                "[channels.canary]"
            ),
            held(id(None, "extended"), bound("stable"), "[channels.extended]"),
        ]
    );
    assert_eq!(answer.in_force, givens(None));
    none_in_both(&policy, &at);
    repo.remove();
    let none = repo.commit();
    assert_eq!(policy.channels(&none), Ok(answer));
}

#[test]
fn the_shipped_fragment_holds_no_channel_off() {
    let repo = Repo::new();
    let at = repo.at(&signers());
    let answer = repo.policy().channels(&at).unwrap();
    assert!(answer.held.is_empty(), "{answer:?}");
    assert_eq!(answer.in_force, givens(None));
}

#[test]
fn one_components_held_given_switched_on_leaves_the_held_givens_and_joins_the_channels() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.lib.canary]\n",
        component("lib"),
        component("web")
    ));
    let policy = repo.holding();
    let answer = policy.channels(&at).unwrap();
    assert_eq!(
        answer.held,
        [
            held(
                id(Some("web"), "canary"),
                Moves::EachPublish { prereleases: true },
                "[channels.web.canary]"
            ),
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
        ]
    );
    assert!(
        answer
            .in_force
            .iter()
            .any(|c| c.channel == id(Some("lib"), "canary")),
        "{answer:?}"
    );
    none_in_both(&policy, &at);
}

#[test]
fn another_fragments_held_given_is_answered_with_its_line() {
    let repo = Repo::new();
    let none = repo.commit();
    let policy = repo.with_givens("[channels.edge]\non_each_publish = true\n\n[channels.canary]\nheld = true\nbound_to = \"edge\"\n",
    );
    assert_eq!(
        policy.channels(&none),
        Ok(PolicyChannels {
            in_force: vec![declared(
                id(None, "edge"),
                Moves::EachPublish { prereleases: false }
            )],
            held: vec![held(id(None, "canary"), bound("edge"), "[channels.canary]")],
        })
    );
    none_in_both(&policy, &none);
}

// Requirement: Each required claim is answered with the artifacts it is asked of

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

#[test]
fn acceptance_asks_its_provenance_of_every_artifact_and_its_verdict_of_built_ones() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[acceptance]\nrequire = [\n  {{ kind = \"provenance\", signers = [\"laptop\"] }},\n  \
         {{ kind = \"verdict\", check = \"cli:test\", signers = [\"box\"] }},\n]\n",
        signers()
    ));
    assert_eq!(
        repo.policy().policy_for(&at, &Audience::Acceptance),
        Ok(Required::Acceptance {
            claims: vec![
                RequiredClaim {
                    kind: ClaimKind::Provenance,
                    check: None,
                    environment: None,
                    signers: vec![laptop()],
                    asked_of: AskedOf::Every,
                },
                RequiredClaim {
                    kind: ClaimKind::Verdict,
                    check: Some(Check::new("cli:test")),
                    environment: None,
                    signers: vec![the_box()],
                    asked_of: AskedOf::Built,
                },
            ],
        })
    );
}

#[test]
fn a_given_channels_line_asks_its_rebuild_of_built_artifacts_and_no_other_claim() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.stable]\nrequire = [{{ kind = \"rebuild\", signers = [\"verifier\"] }}]\n",
        ci_table(),
        verifier_table()
    ));
    let required = channel_policy(&repo, &at, &id(None, "stable")).unwrap();
    let asked: Vec<(ClaimKind, AskedOf)> = required
        .claims()
        .iter()
        .map(|c| (c.kind, c.asked_of))
        .collect();
    assert_eq!(asked, [(ClaimKind::Rebuild, AskedOf::Built)]);
}

#[test]
fn the_one_hosts_beta_requires_no_claim_and_no_acceptance_of_it() {
    let repo = Repo::new();
    let at = repo.at(&laptop_alone());
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "beta")).map(|r| r.claims().to_vec()),
        Ok(vec![])
    );
}

#[test]
fn a_promotion_a_line_requires_is_asked_of_every_artifact() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[channels.stable]\nrequire = [{{ kind = \"promotion\", signers = [\"ci\"] }}]\n",
        ci_table()
    ));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "stable")).map(|r| r.claims().to_vec()),
        Ok(vec![RequiredClaim {
            kind: ClaimKind::Promotion,
            check: None,
            environment: None,
            signers: vec![ci()],
            asked_of: AskedOf::Every,
        }])
    );
}

#[test]
fn a_layouts_verdict_is_asked_of_every_artifact() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[layout]\nrequire = [{{ kind = \"verdict\", check = \"cli:test\", signers = [\"box\"] }}]\n",
        signers()
    ));
    let required = repo.policy().policy_for(&at, &Audience::Layout).unwrap();
    assert_eq!(
        required.claims(),
        [RequiredClaim {
            kind: ClaimKind::Verdict,
            check: Some(Check::new("cli:test")),
            environment: None,
            signers: vec![the_box()],
            asked_of: AskedOf::Every,
        }]
    );
}

#[test]
fn the_keeping_time_written_is_answered_written() {
    let repo = Repo::new();
    let at = repo.at(&format!("{}[cache]\nkeep_days = 14\n", signers()));
    assert_eq!(
        repo.policy().cache_kept(&at),
        Ok(Keeping {
            days: 14,
            given: false
        })
    );
}

#[test]
fn no_cache_table_answers_the_givens_thirty_days() {
    let repo = Repo::new();
    let at = repo.at(&signers());
    assert_eq!(
        repo.policy().cache_kept(&at),
        Ok(Keeping {
            days: 30,
            given: true
        })
    );
    let empty = repo.at(&format!("{}[cache]\n", signers()));
    assert_eq!(
        repo.policy().cache_kept(&empty),
        Ok(Keeping {
            days: 30,
            given: true
        }),
        "an empty [cache] writes no time"
    );
}

#[test]
fn a_revision_with_no_file_answers_the_givens_thirty_days() {
    let repo = Repo::new();
    let none = repo.commit();
    assert_eq!(
        repo.policy().cache_kept(&none),
        Ok(Keeping {
            days: 30,
            given: true
        })
    );
}

#[test]
fn keep_days_of_zero_is_answered() {
    let repo = Repo::new();
    let at = repo.at("[cache]\nkeep_days = 0\n");
    assert_eq!(
        repo.policy().cache_kept(&at),
        Ok(Keeping {
            days: 0,
            given: false
        })
    );
}

// Requirement: The profile answers the repository's declarations

/// Two components, as the core's reader read them before this profile
/// did.
const TWO: &str = r#"
[[component]]
name = "lib"
outputs = ["lib-pack"]
paths = ["crates/lib/**"]
prefix = "lib-v"

[[component]]
name = "web"
outputs = ["site", "cli"]
paths = ["site/**", "crates/web/**"]
prefix = "web-v"
"#;

fn declared_component(name: &str, outputs: &[&str], paths: &[&str], prefix: &str) -> Component {
    Component {
        name: ComponentName::new(name),
        outputs: outputs.iter().map(|o| OutputName::new(*o)).collect(),
        paths: paths.iter().map(|p| p.to_string()).collect(),
        prefix: prefix.into(),
    }
}

/// The declarations the file `text` declares at a commit of its own.
fn declarations_of(text: &str) -> SeamResult<Declarations> {
    let repo = Repo::new();
    let at = repo.at(text);
    repo.policy().declarations(&at)
}

#[test]
fn two_components_and_a_task_are_answered_as_written() {
    let text = "[[component]]\nname = \"lib\"\noutputs = [\"library\"]\npaths = [\"lib/**\"]\n\
                prefix = \"lib-v\"\nprojections = { library = \"file\" }\n\n\
                [[component]]\nname = \"app\"\noutputs = [\"server\"]\npaths = [\"app/**\"]\n\
                prefix = \"app-v\"\nprojections = { server = \"image\" }\n\n\
                [build.outputs.server]\ntask = \"app:build\"\n";
    let declared = declarations_of(text).unwrap();
    assert_eq!(
        declared.components,
        [
            declared_component("lib", &["library"], &["lib/**"], "lib-v"),
            declared_component("app", &["server"], &["app/**"], "app-v"),
        ]
    );
    assert_eq!(
        declared.tasks,
        BTreeMap::from([(OutputName::new("server"), BuildTask::new("app:build"))])
    );
    assert_eq!(declared.task_of(&OutputName::new("library")).task, None);
    assert_eq!(declared.rule, VersionRule::default());
    assert_eq!(
        declared
            .projection_of(&ComponentName::new("app"), &OutputName::new("server"))
            .map(Ecosystem::as_str),
        Some("image")
    );
}

#[test]
fn the_one_component_is_answered_with_its_prefix_projection_and_task() {
    let declared = declarations_of(
        "outputs = [\"site\"]\n\n[projections]\nsite = \"file\"\n\n[version]\nprefix = \"r\"\n\n\
         [build.outputs.site]\ntask = \"web:build\"\n",
    )
    .unwrap();
    assert_eq!(
        declared.components,
        [declared_component("repository", &["site"], &["**"], "r")]
    );
    assert_eq!(declared.rule.prefix, "r");
    assert_eq!(
        declared
            .projection_of(&ComponentName::new("repository"), &OutputName::new("site"))
            .map(Ecosystem::as_str),
        Some("file")
    );
    assert_eq!(
        declared.task_of(&OutputName::new("site")).task,
        Some(BuildTask::new("web:build"))
    );
}

#[test]
fn no_file_at_the_revision_is_the_one_component_under_the_given_rule() {
    let repo = Repo::new();
    repo.remove();
    let at = repo.commit();
    assert_eq!(
        repo.policy().declarations(&at),
        Ok(Declarations::one_component())
    );
}

#[test]
fn a_file_committed_after_the_revision_is_not_read() {
    let repo = Repo::new();
    let earlier = repo.at(TWO);
    repo.at("[version]\nprefix = \"x\"\n");
    let declared = repo.policy().declarations(&earlier).unwrap();
    assert_eq!(
        declared
            .components
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>(),
        ["lib", "web"]
    );
}

#[test]
fn a_checkouts_edit_of_the_declarations_is_not_read() {
    let repo = Repo::new();
    let at = repo.at(TWO);
    repo.write("[version]\nprefix = \"x\"\n");
    let declared = repo.policy().declarations(&at).unwrap();
    assert_eq!(declared.components.len(), 2);
    assert_eq!(declared.rule, VersionRule::default());
}

#[test]
fn two_components_are_read_each_with_its_own_outputs_paths_and_prefix() {
    assert_eq!(
        declarations_of(TWO).unwrap().components,
        [
            declared_component("lib", &["lib-pack"], &["crates/lib/**"], "lib-v"),
            declared_component(
                "web",
                &["site", "cli"],
                &["site/**", "crates/web/**"],
                "web-v"
            ),
        ]
    );
}

#[test]
fn a_file_with_no_component_is_one_component_under_its_rule() {
    let declared = declarations_of(
        r#"
outputs = ["site"]

[version]
prefix = "release-"
initial = "1.0.0"
prerelease = "dev"
features_always_bump_minor = false
breaking_always_bump_major = false

[projections.site]
ecosystem = "a later reader's"
"#,
    )
    .unwrap();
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
            &["site"],
            &["**"],
            "release-"
        )]
    );
}

#[test]
fn a_components_outputs_are_read_with_their_ecosystems() {
    let policy = TWO
        .replace(
            "prefix = \"lib-v\"\n",
            "prefix = \"lib-v\"\nprojections = { lib-pack = \"eco-a\" }\n",
        )
        .replace(
            "prefix = \"web-v\"\n",
            "prefix = \"web-v\"\n[component.projections]\nsite = \"file\"\ncli = { ecosystem = \"eco-b\", later = \"a later reader's\" }\n",
        );
    let declared = declarations_of(&policy).unwrap();
    let of = |c: &str, o: &str| {
        declared
            .projection_of(&ComponentName::new(c), &OutputName::new(o))
            .map(|e| e.as_str().to_string())
    };
    assert_eq!(of("lib", "lib-pack").as_deref(), Some("eco-a"));
    assert_eq!(of("web", "site").as_deref(), Some("file"));
    assert_eq!(of("web", "cli").as_deref(), Some("eco-b"));
    assert_eq!(of("lib", "site"), None);
    assert_eq!(of("other", "lib-pack"), None);
    assert_eq!(declared.projections[&ComponentName::new("web")].len(), 2);
}

#[test]
fn the_one_components_projections_are_read_from_the_top_level() {
    let declared =
        declarations_of("outputs = [\"site\", \"cli\"]\n[projections]\nsite = \"file\"\n").unwrap();
    let one = ComponentName::new("repository");
    assert_eq!(
        declared
            .projection_of(&one, &OutputName::new("site"))
            .map(|e| e.as_str()),
        Some("file")
    );
    assert_eq!(declared.projection_of(&one, &OutputName::new("cli")), None);
}

// Requirement: No component's tag enters a reserved space

#[test]
fn a_prefix_that_only_begins_like_a_space_is_read() {
    let declared = declarations_of(&TWO.replace("web-v", "artifact-v")).unwrap();
    assert_eq!(declared.components[1].prefix, "artifact-v");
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
/// environments, the keeping time and the declarations.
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
        "environments".into(),
        at().and_then(|at| at.environments()).map(drop),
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

// Requirement: A member is listed under a root

#[test]
fn a_member_listed_is_handed_with_its_roots_bytes_and_carried_for_a_layout() {
    let repo = Repo::new();
    repo.put(ACME, &trusted_root());
    let at = repo.at(&format!(
        "{}{}",
        chuck_under_acme(),
        signer_table("laptop", "[\"provenance\"]")
    ));
    let Ok(Required::Layout { signers, .. }) = repo.policy().policy_for(&at, &Audience::Layout)
    else {
        panic!("the policy for a layout was not answered")
    };
    assert_eq!(
        signers,
        [
            chuck(trusted_root()),
            named_signer("laptop", vec![ClaimKind::Provenance])
        ]
    );
}

// Requirement: Signers are named with their verifier and their reach

#[test]
fn a_workflow_identity_listed_promotes_beta_verified_by_that_identity() {
    let identity = "https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main";
    let repo = Repo::new();
    let at = repo.at(&format!(
        "[signers.main]\nworkflow = \"{identity}\"\nkinds = [\"provenance\", \"promotion\"]\n"
    ));
    let main = NamedSigner {
        id: SignerId::new("main"),
        verified_by: identity.into(),
        kinds: vec![ClaimKind::Provenance, ClaimKind::Promotion],
        checks: vec![],
        root: None,
    };
    let beta = channel_policy(&repo, &at, &id(None, "beta")).unwrap();
    assert_eq!(beta.promoted_by(), [main]);
}
