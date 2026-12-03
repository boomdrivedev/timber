//! Spec policy-file: the policy judged from the file's text at a
//! revision, with the fragment beneath it. git's answer for the text is
//! held in memory, so no test starts git; the profile's reading of the
//! text with git is the contract test's, `tests/end_to_end/policy_file.rs`.

use std::cell::RefCell;

use super::*;
use timber_seams::{BuildTask, Component, Ecosystem, VersionRule};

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
/// the text written and not yet committed.
struct Repo {
    revisions: RefCell<Vec<Option<String>>>,
    written: RefCell<Option<String>>,
}

impl Repo {
    fn new() -> Repo {
        Repo {
            revisions: RefCell::new(Vec::new()),
            written: RefCell::new(None),
        }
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
    }
}

/// `laptop()` as the profile answers it where the file lets no signer
/// claim acceptance and laptop alone claim provenance: the given gate,
/// the one host that offers and accepts
/// (the-host-binds-its-seams-in-one-file).
fn laptop_the_given_gate() -> NamedSigner {
    NamedSigner {
        kinds: vec![ClaimKind::Provenance, ClaimKind::Acceptance],
        ..laptop()
    }
}

/// The two signers, the laptop's key and the gate's.
fn signers() -> String {
    format!(
        "[signers.laptop]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"provenance\"]\n\n\
         [signers.box]\nssh = \"ssh-ed25519 BBBB\"\nkinds = [\"verdict\"]\nchecks = [\"cli:test\", \"core:test\"]\n\n"
    )
}

/// The words of an unreadable answer, once it names the file and the
/// revision.
fn unreadable<T: std::fmt::Debug>(answer: SeamResult<T>, revision: &Revision) -> String {
    match answer {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, source());
            assert_eq!(u.what, format!("{POLICY_FILE} at {revision}"));
            u.said.expect("the words it was read with")
        }
        other => panic!("answered {other:?}, not unreadable"),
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
                signers: vec![laptop_the_given_gate()],
                asked_of: AskedOf::Every,
            }],
        }
    );
}

#[test]
fn a_signer_with_two_verifiers_is_unreadable_naming_its_table() {
    let repo = Repo::new();
    let at = repo.at(
        "[signers.laptop]\nssh = \"ssh-ed25519 AAAA\"\nkms = \"a key's name\"\nkinds = [\"provenance\"]\n\n\
         [acceptance]\nrequire = [{ kind = \"provenance\", signers = [\"laptop\"] }]\n",
    );
    let said = unreadable(repo.policy().policy_for(&at, &Audience::Acceptance), &at);
    assert_eq!(
        said,
        "[signers.laptop] names kms, ssh, and a signer is verified by one key"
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
    assert_eq!(claims[0].signers, [laptop_the_given_gate()]);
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
        }]
    );
}

#[test]
fn acceptance_naming_a_channel_is_unreadable_naming_its_table() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[acceptance]\nbound_to = \"beta\"\nrequire = []\n",
        signers()
    ));
    let said = unreadable(repo.policy().policy_for(&at, &Audience::Acceptance), &at);
    assert!(said.starts_with("[acceptance] names bound_to"), "{said}");
}

#[test]
fn a_signer_the_signers_table_lacks_is_unreadable_naming_it() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[layout]\nrequire = [{{ kind = \"acceptance\", signers = [\"gate\"] }}]\n",
        signers()
    ));
    let said = unreadable(repo.policy().policy_for(&at, &Audience::Layout), &at);
    assert_eq!(
        said,
        "[layout] requires a claim of the signer gate, which [signers] does not name"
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

/// The policy for a layout at `text`'s revision, which must be the given
/// one, marked as given, requiring acceptance alone; answers the signers
/// its acceptance names, and every signer the answer carries.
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
                assert_eq!((claim.kind, claim.check), (ClaimKind::Acceptance, None));
                (claim.signers, signers)
            }
            Err(claims) => panic!("the given requires {claims:?}"),
        },
        other => panic!("the policy for a layout answered {other:?}"),
    }
}

/// The signers the given's acceptance names at `text`'s revision.
fn given(text: &str) -> Vec<NamedSigner> {
    given_and_carried(text).0
}

/// `[signers.<name>]` of `kinds`, verified by `<name>`'s key.
fn signer_table(name: &str, kinds: &str) -> String {
    format!("[signers.{name}]\nssh = \"ssh-ed25519 {name}\"\nkinds = {kinds}\n\n")
}

#[test]
fn with_no_layout_line_the_gate_named_is_the_given_layouts_acceptance() {
    let signers = given(&format!(
        "{}{}[acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        signer_table("laptop", "[\"provenance\"]"),
        signer_table("gate", "[\"acceptance\"]"),
    ));
    assert_eq!(
        signers,
        [NamedSigner {
            id: SignerId::new("gate"),
            verified_by: "ssh-ed25519 gate".into(),
            kinds: vec![ClaimKind::Acceptance],
            checks: vec![],
        }]
    );

    let signers = given(&format!(
        "{}{}{}",
        signer_table("zeta", "[\"acceptance\"]"),
        signer_table("laptop", "[\"provenance\"]"),
        signer_table("alpha", "[\"acceptance\", \"verdict\"]"),
    ));
    let named: Vec<&str> = signers.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        named,
        ["zeta", "alpha"],
        "the gate is not in the file's order"
    );
}

#[test]
fn with_one_publisher_and_no_gate_the_given_layout_names_no_signer_for_reading() {
    // The one host a policy may name both offerer and gate is for
    // publishing, not reading; the reader reads acceptance through its
    // host's trusted signers.
    let (gate, carried) = given_and_carried(&signer_table("laptop", "[\"provenance\"]"));
    assert_eq!(gate, []);
    assert_eq!(
        carried,
        [NamedSigner {
            id: SignerId::new("laptop"),
            verified_by: "ssh-ed25519 laptop".into(),
            kinds: vec![ClaimKind::Provenance],
            checks: vec![],
        }]
    );
}

#[test]
fn the_given_layout_carries_every_signer_the_file_names_in_its_order() {
    let (_, carried) = given_and_carried(&format!(
        "{}{}{}",
        signer_table("zeta", "[\"acceptance\"]"),
        signer_table("laptop", "[\"provenance\"]"),
        signer_table("alpha", "[\"layout_policy\"]"),
    ));
    let named: Vec<&str> = carried.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(named, ["zeta", "laptop", "alpha"]);
    assert_eq!(carried[2].kinds, [ClaimKind::LayoutPolicy]);
}

#[test]
fn with_several_publishers_and_no_gate_the_given_layout_names_no_signer() {
    let signers = given(&format!(
        "{}{}",
        signer_table("laptop", "[\"provenance\"]"),
        signer_table("box", "[\"provenance\"]"),
    ));
    assert_eq!(signers, []);
}

#[test]
fn a_layout_line_written_is_answered_with_nothing_of_the_given_beneath_it() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[layout]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        signers(),
        signer_table("gate", "[\"acceptance\"]"),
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
                },
                NamedSigner {
                    id: SignerId::new("gate"),
                    verified_by: "ssh-ed25519 gate".into(),
                    kinds: vec![ClaimKind::Acceptance],
                    checks: vec![],
                },
            ],
        })
    );
}

#[test]
fn a_malformed_file_is_unreadable_with_the_parsers_words() {
    let repo = Repo::new();
    let text = "[signers.laptop\nssh = \"x\"\n";
    let at = repo.at(text);
    let said = unreadable(repo.policy().policy_for(&at, &Audience::Acceptance), &at);
    let words = toml::from_str::<toml::Table>(text).unwrap_err().to_string();
    assert_eq!(said, words);

    let at = repo.at("[signers.laptop]\nssh = \"x\"\nkinds = [\"blessing\"]\n");
    let said = unreadable(repo.policy().policy_for(&at, &Audience::Acceptance), &at);
    assert!(said.starts_with("[signers.laptop] kinds: "), "{said}");
    assert!(said.contains("blessing"), "{said}");
}

// The channels: helpers

/// A `[[component]]` table with every key the core requires.
fn component(name: &str) -> String {
    format!(
        "[[component]]\nname = \"{name}\"\noutputs = []\npaths = [\"{name}/**\"]\nprefix = \"{name}-v\"\n\n"
    )
}

/// The gate's signer, which may claim acceptance and, where `promotes`,
/// a promotion too.
fn gate_table(promotes: bool) -> String {
    let kinds = if promotes {
        "[\"acceptance\", \"promotion\"]"
    } else {
        "[\"acceptance\"]"
    };
    format!("[signers.gate]\nssh = \"ssh-ed25519 GGGG\"\nkinds = {kinds}\n\n")
}

fn gate(promotes: bool) -> NamedSigner {
    let mut kinds = vec![ClaimKind::Acceptance];
    if promotes {
        kinds.push(ClaimKind::Promotion);
    }
    NamedSigner {
        id: SignerId::new("gate"),
        verified_by: "ssh-ed25519 GGGG".into(),
        kinds,
        checks: vec![],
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

/// The gate's acceptance, by the signers that may claim it.
fn by_the_gate(signers: Vec<NamedSigner>) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Acceptance,
        check: None,
        environment: None,
        signers,
        asked_of: AskedOf::Every,
    }
}

/// The words of the channels' answer and of `channel`'s policy, which
/// are one.
fn both_unreadable(repo: &Repo, at: &Revision, channel: &ChannelId) -> String {
    both_unreadable_in(&repo.policy(), at, channel)
}

/// [`both_unreadable`] for the profile `policy`.
fn both_unreadable_in(policy: &Judged, at: &Revision, channel: &ChannelId) -> String {
    let said = unreadable(policy.channels(at), at);
    assert_eq!(unreadable(channel_policy_in(policy, at, channel), at), said);
    said
}

// Requirement: An audience with no table is absent

#[test]
fn a_given_channel_with_no_line_requires_the_gates_acceptance_and_is_promoted_by_it() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        gate_table(false),
        signers()
    ));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "stable")),
        Ok(Required::Channel {
            claims: vec![by_the_gate(vec![gate(false)])],
            bound_to: Some(ChannelName::new("beta")),
            promoted_by: vec![gate(false)],
            approvers: vec![],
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
            claims: vec![by_the_gate(vec![])],
            bound_to: None,
            promoted_by: vec![],
            approvers: vec![],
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
fn the_flat_form_among_components_is_unreadable_naming_the_form() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.edge]\nrequire = []\n",
        component("lib"),
        component("web")
    ));
    let said = both_unreadable(&repo, &at, &id(Some("lib"), "beta"));
    assert_eq!(
        said,
        format!(
            "[channels.edge] names no component, and {POLICY_FILE} declares lib, web: a channel is declared as [channels.<component>.<name>]"
        )
    );
}

#[test]
fn a_channel_under_a_component_not_declared_is_unreadable_naming_it() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[channels.app.edge]\nrequire = []\n",
        component("lib")
    ));
    let said = both_unreadable(&repo, &at, &id(Some("lib"), "beta"));
    assert_eq!(
        said,
        format!(
            "[channels.app.edge] names the component app, which {POLICY_FILE} does not declare; it declares lib"
        )
    );
}

#[test]
fn a_channel_named_as_a_tag_of_its_components_versions_is_unreadable_naming_the_tag() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[channels.lib.\"lib-v1.2.0\"]\nrequire = []\n",
        component("lib")
    ));
    let said = both_unreadable(&repo, &at, &id(Some("lib"), "beta"));
    assert_eq!(
        said,
        "[channels.lib.lib-v1.2.0] names a channel lib-v1.2.0 of lib, which reads as the tag \
         lib-v1.2.0 of version 1.2.0 of lib, whose tags carry the prefix lib-v: a registry \
         holds a component's channel and its versions as tags of one repository, so a channel \
         never shares a version's tag (C.1)"
    );
    let at = repo.at(&format!(
        "{}[channels.lib.lib-v1]\nrequire = []\n",
        component("lib")
    ));
    assert!(repo.policy().channels(&at).is_ok());
}

#[test]
fn the_component_key_of_before_is_unreadable_naming_the_form_to_use() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[channels.edge]\ncomponent = \"lib\"\nrequire = []\n",
        component("lib")
    ));
    let said = both_unreadable(&repo, &at, &id(Some("lib"), "beta"));
    assert_eq!(
        said,
        "[channels.edge] names its component with component = \"lib\", and a channel of a component is declared as [channels.lib.edge]"
    );
}

#[test]
fn a_per_component_table_where_no_component_is_declared_is_unreadable_naming_it() {
    let repo = Repo::new();
    let at = repo.at("[channels.lib.edge]\nrequire = []\n");
    let said = both_unreadable(&repo, &at, &id(None, "beta"));
    assert_eq!(
        said,
        format!(
            "[channels.lib.edge] names the component lib, and {POLICY_FILE} declares no component: a channel is declared as [channels.<name>]"
        )
    );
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
                signers: vec![laptop_the_given_gate()],
                asked_of: AskedOf::Every,
            }],
            bound_to: Some(ChannelName::new("edge")),
            promoted_by: vec![],
            approvers: vec![],
        })
    );
}

#[test]
fn a_binding_across_components_is_unreadable_naming_the_channel_bound_to() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.lib.next]\nbound_to = \"edge\"\n\n[channels.web.edge]\nrequire = []\n",
        component("lib"),
        component("web")
    ));
    let said = both_unreadable(&repo, &at, &id(Some("lib"), "next"));
    assert_eq!(
        said,
        "[channels.lib.next] is bound to edge, which is no channel of lib, and a channel is bound only within its component (125)"
    );
}

#[test]
fn a_binding_to_a_channel_not_declared_is_unreadable_naming_it() {
    let repo = Repo::new();
    let at = repo.at("[channels.next]\nbound_to = \"edge\"\n");
    let said = both_unreadable(&repo, &at, &id(None, "next"));
    assert_eq!(
        said,
        "[channels.next] is bound to edge, which the file neither declares, gives nor makes"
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

#[test]
fn the_channels_of_a_file_not_read_answer_as_policy_for() {
    let repo = Repo::new();
    let text = "[channels.beta\nrequire = []\n";
    let at = repo.at(text);
    let said = unreadable(repo.policy().listed(&at), &at);
    assert_eq!(
        said,
        toml::from_str::<toml::Table>(text).unwrap_err().to_string()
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

#[test]
fn a_following_channel_that_is_bound_is_unreadable_naming_it() {
    let repo = Repo::new();
    let at = repo.at("[channels.edge]\non_each_publish = true\nbound_to = \"beta\"\n");
    let said = both_unreadable(&repo, &at, &id(None, "edge"));
    assert_eq!(
        said,
        "[channels.edge] follows each publish and is bound to beta, and a bound channel takes no version from a publish (37)"
    );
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
        }],
        asked_of: AskedOf::Built,
    }
}

/// The policy for a given channel, bound to `to` where it is bound:
/// the gate's acceptance, then `line`, promoted by the gate.
fn given_policy(line: Vec<RequiredClaim>, to: Option<&str>) -> Required {
    let mut claims = vec![by_the_gate(vec![gate(false)])];
    claims.extend(line);
    Required::Channel {
        claims,
        bound_to: to.map(ChannelName::new),
        promoted_by: vec![gate(false)],
        approvers: vec![],
    }
}

#[test]
fn a_line_under_stable_adds_a_claim_and_stable_stays_bound_to_beta() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.stable]\nrequire = [{{ kind = \"rebuild\", signers = [\"verifier\"] }}]\n",
        gate_table(false),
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
        gate_table(false),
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
        gate_table(false),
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

#[test]
fn a_key_that_would_switch_a_given_on_or_off_is_unreadable_naming_it() {
    let repo = Repo::new();
    for (text, table, key) in [
        ("[channels.beta]\non = false\n", "[channels.beta]", "on"),
        (
            "[channels.stable]\nheld = true\n",
            "[channels.stable]",
            "held",
        ),
        ("[channels.alpha]\non = true\n", "[channels.alpha]", "on"),
    ] {
        let at = repo.at(text);
        let said = both_unreadable(&repo, &at, &id(None, "stable"));
        assert_eq!(
            said,
            format!(
                "{table} names {key}, and writing a channel's table is the one switch that turns it on: no key turns a channel on or off, and nothing turns beta or stable off (C.10)"
            )
        );
    }
}

#[test]
fn prereleases_on_a_channel_that_does_not_follow_each_publish_is_unreadable_naming_it() {
    let repo = Repo::new();
    for (text, table) in [
        (
            "[channels.stable]\nprereleases = true\n",
            "[channels.stable]",
        ),
        (
            "[channels.edge]\nrequire = []\nprereleases = false\n",
            "[channels.edge]",
        ),
    ] {
        let at = repo.at(text);
        let said = both_unreadable(&repo, &at, &id(None, "beta"));
        assert_eq!(
            said,
            format!(
                "{table} names prereleases, and only a channel that moves on each publish takes prereleases: this one takes no version from a publish (37, C.10)"
            )
        );
    }
}

#[test]
fn a_cycle_of_bindings_is_unreadable_naming_a_table_of_it() {
    let repo = Repo::new();
    let at = repo.at("[channels.beta]\nbound_to = \"stable\"\n");
    let said = both_unreadable(&repo, &at, &id(None, "beta"));
    assert_eq!(
        said,
        "[channels.beta] is bound in a cycle, beta to stable to beta, and no version could ever reach it (37)"
    );
}

// Requirement: The given channels' policy names the gate

#[test]
fn the_gates_signers_promote_beta_whatever_a_line_names() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.stable]\nrequire = [{{ kind = \"acceptance\", signers = [\"gate\", \"laptop\"] }}]\n",
        gate_table(true),
        "[signers.laptop]\nssh = \"ssh-ed25519 LLLL\"\nkinds = [\"promotion\"]\n\n"
    ));
    let beta = channel_policy(&repo, &at, &id(None, "beta")).unwrap();
    assert_eq!(beta.claims(), &[by_the_gate(vec![gate(true)])]);
    assert_eq!(beta.promoted_by(), &[gate(true)]);
    let stable = channel_policy(&repo, &at, &id(None, "stable")).unwrap();
    assert_eq!(
        stable.promoted_by(),
        &[gate(true)],
        "a line widened who signs"
    );
}

#[test]
fn beta_with_no_line_requires_the_gates_acceptance_and_names_it_its_one_promoter() {
    let repo = Repo::new();
    let at = repo.at(&format!("{}{}", gate_table(true), signers()));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "beta")),
        Ok(Required::Channel {
            claims: vec![by_the_gate(vec![gate(true)])],
            bound_to: None,
            promoted_by: vec![gate(true)],
            approvers: vec![],
        })
    );
}

#[test]
fn a_givens_line_naming_another_promoter_never_widens_who_signs() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[signers.release]\nssh = \"ssh-ed25519 RRRR\"\nkinds = [\"promotion\"]\n\n\
         [channels.canary]\nrequire = [{{ kind = \"promotion\", signers = [\"release\"] }}]\n",
        gate_table(false)
    ));
    let release = NamedSigner {
        id: SignerId::new("release"),
        verified_by: "ssh-ed25519 RRRR".into(),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
    };
    assert_eq!(
        channel_policy_in(&repo.holding(), &at, &id(None, "canary")),
        Ok(given_policy(
            vec![RequiredClaim {
                kind: ClaimKind::Promotion,
                check: None,
                environment: None,
                signers: vec![release],
                asked_of: AskedOf::Every,
            }],
            None
        ))
    );
}

#[test]
fn a_hand_declared_channels_promoters_are_the_signers_it_names_that_may_promote() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[signers.release]\nssh = \"ssh-ed25519 RRRR\"\nkinds = [\"promotion\"]\n\n\
         [channels.edge]\nrequire = [{{ kind = \"acceptance\", signers = [\"gate\", \"release\"] }}]\n",
        gate_table(false)
    ));
    let edge = channel_policy(&repo, &at, &id(None, "edge")).unwrap();
    assert_eq!(
        edge.promoted_by()
            .iter()
            .map(|s| s.id.as_str())
            .collect::<Vec<_>>(),
        ["release"]
    );
}

// Requirement: approvers names who may ask

/// Two signers that may claim acceptance, `ci` and `desk`.
fn askers_table() -> &'static str {
    "[signers.ci]\nssh = \"ssh-ed25519 CCCC\"\nkinds = [\"acceptance\"]\n\n\
     [signers.desk]\nssh = \"ssh-ed25519 DDDD\"\nkinds = [\"acceptance\"]\n\n"
}

fn asker(id: &str, key: &str) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("ssh-ed25519 {key}"),
        kinds: vec![ClaimKind::Acceptance],
        checks: vec![],
    }
}

#[test]
fn approvers_under_a_given_name_who_may_ask_and_never_who_signs() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[channels.stable]\napprovers = [\"ci\"]\n",
        askers_table()
    ));
    let stable = channel_policy(&repo, &at, &id(None, "stable")).unwrap();
    assert_eq!(stable.approvers(), &[asker("ci", "CCCC")]);
    assert_eq!(
        stable.promoted_by(),
        &[asker("ci", "CCCC"), asker("desk", "DDDD")],
        "the promoters are the gate's signers"
    );
    let beta = channel_policy(&repo, &at, &id(None, "beta")).unwrap();
    assert_eq!(
        beta.approvers(),
        &[],
        "a channel naming none is any asker's"
    );
    assert_eq!(repo.policy().listed(&at), Ok(givens(None)));
}

#[test]
fn approvers_under_a_hand_declared_channel_are_read() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[channels.rc]\nrequire = []\napprovers = [\"desk\", \"ci\"]\n",
        askers_table()
    ));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "rc")).map(|r| r.approvers().to_vec()),
        Ok(vec![asker("desk", "DDDD"), asker("ci", "CCCC")])
    );
}

#[test]
fn an_approver_the_signers_table_lacks_is_unreadable_naming_it() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[channels.stable]\napprovers = [\"nobody\"]\n",
        askers_table()
    ));
    let said = both_unreadable(&repo, &at, &id(None, "stable"));
    assert_eq!(
        said,
        "[channels.stable] names the approver nobody, which [signers] does not name"
    );
}

#[test]
fn an_empty_approvers_list_is_unreadable_naming_its_table() {
    let repo = Repo::new();
    let at = repo.at("[channels.stable]\napprovers = []\n");
    let said = both_unreadable(&repo, &at, &id(None, "stable"));
    assert_eq!(
        said,
        "[channels.stable] names no approver, and an empty approvers would read as naming no one; leave it out for any asker the gate verifies (C.10)"
    );
}

#[test]
fn approvers_under_a_channel_an_environment_makes_are_unreadable_naming_its_table() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[environments.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n\n\
         [channels.prod]\napprovers = [\"ci\"]\n",
        askers_table()
    ));
    let said = both_unreadable(&repo, &at, &id(None, "prod"));
    assert_eq!(
        said,
        "[channels.prod] names approvers, and who may ask for prod, a channel its environment makes, is written on [environments.prod] and never on the channel it makes (C.10)"
    );
}

#[test]
fn a_manual_environments_approvers_are_who_may_ask_for_the_channel_it_makes() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[environments.prod]\nchannel = \"stable\"\npolicy = \"manual\"\napprovers = [\"ci\"]\n",
        askers_table()
    ));
    let mut all = givens(None);
    all.push(declared(id(None, "prod"), bound("stable")));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(all)));
    let prod = channel_policy(&repo, &at, &id(None, "prod")).unwrap();
    assert_eq!(prod.approvers(), &[asker("ci", "CCCC")]);
    assert_eq!(
        prod.promoted_by(),
        &[asker("ci", "CCCC"), asker("desk", "DDDD")],
        "the promoters are the gate's signers"
    );
}

#[test]
fn a_manual_environments_approver_the_signers_table_lacks_is_unreadable_naming_it() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[environments.prod]\nchannel = \"stable\"\npolicy = \"manual\"\napprovers = [\"nobody\"]\n",
        askers_table()
    ));
    assert_eq!(
        both_unreadable(&repo, &at, &id(None, "prod")),
        "[environments.prod] names the approver nobody, which [signers] does not name"
    );
    let at =
        repo.at("[environments.prod]\nchannel = \"stable\"\npolicy = \"manual\"\napprovers = []\n");
    assert_eq!(
        both_unreadable(&repo, &at, &id(None, "prod")),
        "[environments.prod] names no approver, and an empty approvers would read as naming no one; leave it out for any asker the gate verifies (C.10)"
    );
}

// Requirement: The environments' words are read

/// The words of the channels' answer and of the environments', which
/// are one.
fn environments_unreadable(repo: &Repo, at: &Revision) -> String {
    let said = unreadable(repo.policy().channels(at), at);
    assert_eq!(unreadable(repo.policy().environments(at), at), said);
    said
}

/// The words a `target` not of its form ends with.
const TARGET_FORM_WORDS: &str = "an environment's target is a table of one key, its target's profile, whose value is that target's own table (C.10)";

#[test]
fn an_environment_naming_its_target_is_read_and_makes_no_channel() {
    let repo = Repo::new();
    let at = repo.at(
        "[environments.site]\nchannel = \"stable\"\ntarget.nix_cache = { attic = \"fleet:site\" }\n",
    );
    assert_eq!(repo.policy().listed(&at), Ok(givens(None)));
}

#[test]
fn a_target_naming_two_profiles_is_unreadable_naming_the_table_and_target() {
    let repo = Repo::new();
    let at = repo.at(
        "[environments.site]\nchannel = \"stable\"\n\n\
         [environments.site.target]\nnix_cache = { attic = \"fleet:site\" }\nbucket = { name = \"example-site\" }\n",
    );
    assert_eq!(
        environments_unreadable(&repo, &at),
        format!(
            "[environments.site] names target.bucket and target.nix_cache, and {TARGET_FORM_WORDS}"
        )
    );
}

#[test]
fn a_target_whose_profile_names_no_table_is_unreadable_naming_the_table_and_target() {
    let repo = Repo::new();
    let at = repo
        .at("[environments.site]\nchannel = \"stable\"\ntarget = { nix_cache = \"fleet:site\" }\n");
    assert_eq!(
        environments_unreadable(&repo, &at),
        format!("[environments.site] names target.nix_cache, which is no table, and {TARGET_FORM_WORDS}")
    );
}

#[test]
fn a_target_that_is_no_table_or_names_no_profile_is_unreadable_naming_target() {
    let repo = Repo::new();
    let at = repo.at("[environments.site]\nchannel = \"stable\"\ntarget = \"site\"\n");
    assert_eq!(
        environments_unreadable(&repo, &at),
        format!("[environments.site] names target, which is no table, and {TARGET_FORM_WORDS}")
    );
    let at = repo.at("[environments.site]\nchannel = \"stable\"\ntarget = {}\n");
    assert_eq!(
        environments_unreadable(&repo, &at),
        format!("[environments.site] names target with no profile in it, and {TARGET_FORM_WORDS}")
    );
}

#[test]
fn an_environment_with_a_targets_own_key_is_unreadable_naming_the_table_and_the_key() {
    let repo = Repo::new();
    let at = repo.at("[environments.site]\nchannel = \"stable\"\nbucket = \"example-site\"\n");
    assert_eq!(
        both_unreadable(&repo, &at, &id(None, "stable")),
        "[environments.site] names bucket, and an environment's table holds channel, policy, after, target and, where it is manual, approvers: a target's own settings sit in the target's table (C.10)"
    );
}

#[test]
fn approvers_on_an_environment_that_moves_on_its_own_are_unreadable_naming_the_key() {
    let repo = Repo::new();
    let refusal = "[environments.site] names approvers, and only a manual environment waits on a yes: no one says yes to an environment whose policy is auto (C.10)";
    let at = repo.at(&format!(
        "{}[environments.site]\nchannel = \"stable\"\napprovers = [\"ci\"]\n",
        askers_table()
    ));
    assert_eq!(both_unreadable(&repo, &at, &id(None, "stable")), refusal);
    let at = repo.at(&format!(
        "{}[environments.site]\nchannel = \"stable\"\npolicy = \"auto\"\napprovers = [\"ci\"]\n",
        askers_table()
    ));
    assert_eq!(both_unreadable(&repo, &at, &id(None, "stable")), refusal);
}

#[test]
fn an_unknown_policy_word_is_unreadable_naming_it() {
    let repo = Repo::new();
    let at = repo.at("[environments.prod]\nchannel = \"stable\"\npolicy = \"sometimes\"\n");
    let said = both_unreadable(&repo, &at, &id(None, "beta"));
    assert_eq!(
        said,
        "[environments.prod] names the policy sometimes, and an environment's policy is auto or manual"
    );
}

#[test]
fn an_environment_following_a_channel_not_known_is_unreadable_naming_it() {
    let repo = Repo::new();
    let at = repo.at("[environments.prod]\nchannel = \"edge\"\n");
    let said = unreadable(repo.policy().listed(&at), &at);
    assert_eq!(
        said,
        "[environments.prod] follows edge, which the file neither declares, gives nor makes"
    );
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

    let at = repo.at(&format!(
        "{}{}[environments.prod]\nchannel = \"stable\"\n",
        component("lib"),
        component("web")
    ));
    let said = unreadable(repo.policy().listed(&at), &at);
    assert_eq!(
        said,
        format!(
            "[environments.prod] names no component, and {POLICY_FILE} declares lib, web: an environment is declared as [environments.<component>.<name>]"
        )
    );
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
        }),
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
        "{}[environments.prod]\nchannel = \"stable\"\npolicy = \"manual\"\napprovers = [\"ci\"]\n",
        askers_table()
    ));
    assert_eq!(
        repo.policy().environments(&at),
        Ok(vec![environment(None, "prod", "prod", true, &["ci"], None)])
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
    let at =
        repo.at("[environments.site]\nchannel = \"stable\"\ntarget.pushed = { share = nan }\n");
    assert_eq!(
        environments_unreadable(&repo, &at),
        "[environments.site] names target.pushed holding NaN, a number a target's settings cannot carry"
    );
}

// Requirement: The environments are unreadable as the channels are

#[test]
fn no_environment_declared_and_no_file_answer_an_empty_list() {
    let repo = Repo::new();
    let none = repo.commit();
    assert_eq!(repo.policy().environments(&none), Ok(vec![]));
    let at = repo.at(&format!("{}[channels.edge]\n", gate_table(false)));
    assert_eq!(repo.policy().environments(&at), Ok(vec![]));
}

#[test]
fn a_broken_environment_table_makes_the_environments_unreadable_as_the_channels() {
    let repo = Repo::new();
    let at = repo.at("[environments.prod]\nchannel = \"stable\"\npolicy = \"sometimes\"\n");
    assert_eq!(
        environments_unreadable(&repo, &at),
        "[environments.prod] names the policy sometimes, and an environment's policy is auto or manual"
    );
}

#[test]
fn the_environments_of_a_file_not_read_answer_as_policy_for() {
    let repo = Repo::new();
    let at = repo.at("[environments.prod\nchannel = \"stable\"\n");
    let said = unreadable(repo.policy().environments(&at), &at);
    assert_eq!(unreadable(repo.policy().channels(&at), &at), said);
}

// Requirement: A manual environment has a channel of its own

#[test]
fn prod_waits_on_stable_with_a_channel_of_its_own() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[environments.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n",
        gate_table(false)
    ));
    let mut all = givens(None);
    all.push(declared(id(None, "prod"), bound("stable")));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(all)));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "prod")),
        Ok(Required::Channel {
            claims: vec![by_the_gate(vec![gate(false)])],
            bound_to: Some(ChannelName::new("stable")),
            promoted_by: vec![gate(false)],
            approvers: vec![],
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
fn eus_policy_requires_the_gates_acceptance_then_its_lines_claims_then_a_report_of_us() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[signers.deployer]\nssh = \"ssh-ed25519 DDDD\"\nkinds = [\"acceptance\", \"promotion\", \"report\"]\n\n\
         {EU_AFTER_US}\n[channels.eu]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        signers()
    ));
    let deployer = NamedSigner {
        id: SignerId::new("deployer"),
        verified_by: "ssh-ed25519 DDDD".into(),
        kinds: vec![
            ClaimKind::Acceptance,
            ClaimKind::Promotion,
            ClaimKind::Report,
        ],
        checks: vec![],
    };
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "eu")),
        Ok(Required::Channel {
            claims: vec![
                by_the_gate(vec![deployer.clone()]),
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
            approvers: vec![],
        })
    );
    // us, which a manual environment makes, comes after none and
    // requires no report.
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "us")),
        Ok(Required::Channel {
            claims: vec![by_the_gate(vec![deployer.clone()])],
            bound_to: Some(ChannelName::new("stable")),
            promoted_by: vec![deployer],
            approvers: vec![],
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
        gate_table(false)
    ));
    let deployer = NamedSigner {
        id: SignerId::new("deployer"),
        verified_by: "ssh-ed25519 DDDD".into(),
        kinds: vec![ClaimKind::Report],
        checks: vec![],
    };
    let required = channel_policy(&repo, &at, &id(None, "eu")).unwrap();
    assert_eq!(
        required.claims(),
        [
            by_the_gate(vec![gate(false)]),
            report_of("us", vec![deployer.clone()]),
            report_of("ca", vec![deployer]),
        ]
    );
    assert_eq!(required.promoted_by(), [gate(false)]);
}

#[test]
fn the_deployer_may_report() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[signers.deployer]\nssh = \"ssh-ed25519 DDDD\"\nkinds = [\"provenance\", \"report\"]\n\n{EU_AFTER_US}",
        gate_table(true)
    ));
    let deployer = NamedSigner {
        id: SignerId::new("deployer"),
        verified_by: "ssh-ed25519 DDDD".into(),
        kinds: vec![ClaimKind::Provenance, ClaimKind::Report],
        checks: vec![],
    };
    let required = channel_policy(&repo, &at, &id(None, "eu")).unwrap();
    assert_eq!(
        required.claims(),
        [
            by_the_gate(vec![gate(true)]),
            report_of("us", vec![deployer]),
        ]
    );
    assert_eq!(required.promoted_by(), [gate(true)]);
}

#[test]
fn nobody_may_report_so_eus_report_of_us_names_no_signer() {
    let repo = Repo::new();
    let at = repo.at(&format!("{}{}{EU_AFTER_US}", gate_table(true), signers()));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "eu")),
        Ok(Required::Channel {
            claims: vec![by_the_gate(vec![gate(true)]), report_of("us", vec![])],
            bound_to: Some(ChannelName::new("us")),
            promoted_by: vec![gate(true)],
            approvers: vec![],
        })
    );
}

#[test]
fn the_one_host_108_admits_may_accept_and_promote_and_never_report() {
    let repo = Repo::new();
    let at = repo.at(&format!("{}\n{EU_AFTER_US}", laptop_alone()));
    let required = channel_policy(&repo, &at, &id(None, "eu")).unwrap();
    assert_eq!(
        required,
        Required::Channel {
            claims: vec![
                by_the_gate(vec![laptop_the_given_gate()]),
                report_of("us", vec![]),
            ],
            bound_to: Some(ChannelName::new("us")),
            promoted_by: vec![laptop_the_given_gate()],
            approvers: vec![],
        }
    );
    assert!(!laptop_the_given_gate().kinds.contains(&ClaimKind::Report));
}

#[test]
fn a_report_a_require_names_is_unreadable_naming_its_table() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[signers.deployer]\nssh = \"ssh-ed25519 DDDD\"\nkinds = [\"report\"]\n\n{EU_AFTER_US}\n\
         [channels.us]\nrequire = [{{ kind = \"report\", signers = [\"deployer\"] }}]\n",
        gate_table(false)
    ));
    assert_eq!(
        unreadable(channel_policy(&repo, &at, &id(None, "us")), &at),
        "[channels.us] requires a report, and a report names its environment: it is required of the environments an after names, by the channel it makes (C.10)"
    );
    let at = repo.at(&format!(
        "{}[signers.deployer]\nssh = \"ssh-ed25519 DDDD\"\nkinds = [\"report\"]\n\n\
         [acceptance]\nrequire = [{{ kind = \"report\", signers = [\"deployer\"] }}]\n",
        gate_table(false)
    ));
    assert_eq!(
        unreadable(repo.policy().policy_for(&at, &Audience::Acceptance), &at),
        "[acceptance] requires a report, and a report names its environment: it is required of the environments an after names, by the channel it makes (C.10)"
    );
}

#[test]
fn after_two_environments_that_follow_two_channels_is_unreadable_naming_them() {
    let repo = Repo::new();
    let at = repo.at(
        "[environments.us]\nchannel = \"stable\"\n\n[environments.asia]\nchannel = \"beta\"\n\n\
         [environments.eu]\nchannel = \"stable\"\nafter = [\"us\", \"asia\"]\n",
    );
    let said = unreadable(repo.policy().listed(&at), &at);
    assert_eq!(
        said,
        "[environments.eu] is after us and asia, which follow stable and beta, and the environments one comes after follow one channel"
    );
}

#[test]
fn a_cycle_through_after_is_unreadable_naming_the_table() {
    let repo = Repo::new();
    let at = repo.at(
        "[environments.eu]\nchannel = \"stable\"\nafter = [\"us\"]\n\n\
         [environments.us]\nchannel = \"stable\"\nafter = [\"eu\"]\n",
    );
    let said = unreadable(repo.policy().listed(&at), &at);
    assert_eq!(said, "[environments.eu] comes after itself through after");
}

#[test]
fn after_an_environment_not_declared_is_unreadable_naming_it() {
    let repo = Repo::new();
    let at = repo.at("[environments.eu]\nchannel = \"stable\"\nafter = [\"mars\"]\n");
    let said = unreadable(repo.policy().listed(&at), &at);
    assert_eq!(
        said,
        "[environments.eu] is after mars, which [environments] does not declare"
    );
}

// Requirement: An environment's channel is named for it

#[test]
fn a_manual_environment_named_beta_is_unreadable_naming_it() {
    let repo = Repo::new();
    let at = repo.at("[environments.beta]\nchannel = \"stable\"\npolicy = \"manual\"\n");
    let said = unreadable(repo.policy().listed(&at), &at);
    assert_eq!(
        said,
        "[environments.beta] makes a channel named beta, which the givens hold, held off or not (C.10)"
    );
}

#[test]
fn a_manual_environment_named_for_a_held_given_is_unreadable_naming_it() {
    let repo = Repo::new();
    let at = repo.at("[environments.extended]\nchannel = \"stable\"\npolicy = \"manual\"\n");
    let said = both_unreadable_in(&repo.holding(), &at, &id(None, "extended"));
    assert_eq!(
        said,
        "[environments.extended] makes a channel named extended, which the givens hold, held off or not (C.10)"
    );
}

#[test]
fn a_line_that_restates_prods_binding_adds_its_claims() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[environments.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n\n\
         [channels.prod]\nbound_to = \"stable\"\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        gate_table(false),
        signers()
    ));
    let mut all = givens(None);
    all.push(declared(id(None, "prod"), bound("stable")));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(all)));
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "prod")).map(|r| r.claims().to_vec()),
        Ok(vec![
            by_the_gate(vec![gate(false)]),
            RequiredClaim {
                kind: ClaimKind::Provenance,
                check: None,
                environment: None,
                signers: vec![laptop()],
                asked_of: AskedOf::Every,
            },
        ])
    );
}

#[test]
fn a_line_under_prod_that_rebinds_it_is_unreadable_naming_it() {
    let repo = Repo::new();
    let at = repo.at(
        "[environments.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n\n\
         [channels.prod]\nbound_to = \"beta\"\n",
    );
    let said = both_unreadable(&repo, &at, &id(None, "prod"));
    assert_eq!(
        said,
        "[channels.prod] would change how prod moves, and prod is bound to stable by its environment's words: a line under a channel an environment makes never changes how it moves (C.10)"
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
fn a_fragment_that_cannot_be_read_makes_every_answer_unreadable_naming_the_givens() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        signers()
    ));
    let broken = "[channels.beta\non_each_publish = true\n";
    let words = toml::from_str::<toml::Table>(broken)
        .unwrap_err()
        .to_string();
    for (text, said) in [
        (broken, words),
        (
            "[acceptance]\nrequire = []\n",
            "the givens hold acceptance, and they hold only channels' tables, [channels.<name>], and [cache]"
                .to_string(),
        ),
    ] {
        let policy = repo.with_givens(text);
        let not = SeamError::unreadable(&source(), GIVENS_NAME, Some(said));
        assert_eq!(policy.listed(&at), Err(not.clone()));
        assert_eq!(policy.environments(&at), Err(not.clone()));
        for audience in [
            Audience::Acceptance,
            Audience::Layout,
            Audience::Channel(id(None, "beta")),
        ] {
            assert_eq!(policy.policy_for(&at, &audience), Err(not.clone()));
        }
    }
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
        gate_table(false),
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
    assert_eq!(release.promoted_by(), &[gate(false)]);
    assert_eq!(
        release.claims(),
        &[
            by_the_gate(vec![gate(false)]),
            RequiredClaim {
                kind: ClaimKind::Provenance,
                check: None,
                environment: None,
                signers: vec![laptop()],
                asked_of: AskedOf::Every,
            },
        ]
    );
}

// Requirement: One line switches a held given on

#[test]
fn a_held_given_following_each_publish_is_switched_on_by_an_empty_table() {
    let repo = Repo::new();
    let at = repo.at(&format!("{}[channels.canary]\n", gate_table(false)));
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
    let at = repo.at(&format!("{}[channels.extended]\n", gate_table(false)));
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
    let at = repo.at("[environments.prod]\nchannel = \"canary\"\n");
    let said = both_unreadable_in(&policy, &at, &id(None, "canary"));
    assert_eq!(
        said,
        "[environments.prod] follows canary, which the givens hold off until [channels.canary] is written, and a channel held off is no channel (C.10)"
    );
    let at = repo.at(&signers());
    assert_eq!(policy.listed(&at), Ok(givens(None)));
    absent(
        channel_policy_in(&policy, &at, &id(None, "canary")),
        "the channel canary",
    );
}

// Requirement: A file naming no gate names its one provenance signer as
// the gate

/// `[signers.laptop]` for provenance alone, and `[acceptance]` requiring
/// its provenance.
fn laptop_alone() -> String {
    format!(
        "[signers.laptop]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"provenance\"]\n\n\
         [acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n"
    )
}

#[test]
fn a_laptops_policy_names_it_the_gate_for_acceptance_and_the_given_channels() {
    let repo = Repo::new();
    let text = laptop_alone();
    let at = repo.at(&text);
    assert_eq!(
        repo.policy().policy_for(&at, &Audience::Acceptance),
        Ok(Required::Acceptance {
            claims: vec![RequiredClaim {
                kind: ClaimKind::Provenance,
                check: None,
                environment: None,
                signers: vec![laptop_the_given_gate()],
                asked_of: AskedOf::Every,
            }],
        })
    );
    for (channel, bound_to) in [("beta", None), ("stable", Some(ChannelName::new("beta")))] {
        assert_eq!(
            channel_policy(&repo, &at, &id(None, channel)),
            Ok(Required::Channel {
                claims: vec![by_the_gate(vec![laptop_the_given_gate()])],
                bound_to,
                promoted_by: vec![laptop_the_given_gate()],
                approvers: vec![],
            }),
            "{channel}"
        );
    }
}

#[test]
fn a_file_naming_a_gate_answers_its_provenance_signer_as_written() {
    let repo = Repo::new();
    let at = repo.at(&format!("{}{}", gate_table(false), laptop_alone()));
    assert_eq!(
        repo.policy().policy_for(&at, &Audience::Acceptance),
        Ok(Required::Acceptance {
            claims: vec![RequiredClaim {
                kind: ClaimKind::Provenance,
                check: None,
                environment: None,
                signers: vec![laptop()],
                asked_of: AskedOf::Every,
            }],
        })
    );
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "beta")),
        Ok(Required::Channel {
            claims: vec![by_the_gate(vec![gate(false)])],
            bound_to: None,
            promoted_by: vec![gate(false)],
            approvers: vec![],
        })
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
            claims: vec![by_the_gate(vec![])],
            bound_to: None,
            promoted_by: vec![],
            approvers: vec![],
        })
    );
}

// Requirement: Several publishers and no gate is refused in words

/// `[signers.laptop]` and `[signers.desk]`, each for provenance alone,
/// and no signer that may claim acceptance.
fn two_publishers() -> String {
    format!(
        "[signers.laptop]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"provenance\"]\n\n\
         [signers.desk]\nssh = \"ssh-ed25519 DDDD\"\nkinds = [\"provenance\"]\n\n"
    )
}

/// That `answer` is the refusal of a policy with several publishers and
/// no gate, wanting an acceptance no signer may make, in its own words.
fn refused_for_no_gate(answer: SeamResult<Required>, what: &str) {
    assert_eq!(
        answer,
        Err(SeamError::refused(
            &source(),
            Why::Wanting {
                kind: ClaimKind::Acceptance,
                check: None,
                environment: None,
                signers: vec![],
            },
            Some("several publishers and no gate, name an accepting signer".into()),
        )),
        "{what}"
    );
}

#[test]
fn two_publishers_and_no_gate_refuse_acceptance_and_the_given_channels_in_words() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        two_publishers()
    ));
    refused_for_no_gate(
        repo.policy().policy_for(&at, &Audience::Acceptance),
        "acceptance",
    );
    for channel in ["beta", "stable"] {
        refused_for_no_gate(channel_policy(&repo, &at, &id(None, channel)), channel);
    }
    let bare = repo.at(&two_publishers());
    refused_for_no_gate(
        repo.policy().policy_for(&bare, &Audience::Acceptance),
        "acceptance with no [acceptance] table",
    );
}

#[test]
fn with_two_publishers_and_no_gate_the_layout_and_a_hand_declared_channel_answer_as_written() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}[layout]\nrequire = [{{ kind = \"provenance\", signers = [\"desk\"] }}]\n\n\
         [channels.edge]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        two_publishers()
    ));
    let desk = NamedSigner {
        id: SignerId::new("desk"),
        verified_by: "ssh-ed25519 DDDD".into(),
        kinds: vec![ClaimKind::Provenance],
        checks: vec![],
    };
    let provenance_by = |signer: NamedSigner| RequiredClaim {
        kind: ClaimKind::Provenance,
        check: None,
        environment: None,
        signers: vec![signer],
        asked_of: AskedOf::Every,
    };
    assert_eq!(
        repo.policy().policy_for(&at, &Audience::Layout),
        Ok(Required::Layout {
            claims: vec![provenance_by(desk.clone())],
            given: false,
            signers: vec![laptop(), desk],
        })
    );
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "edge")),
        Ok(Required::Channel {
            claims: vec![provenance_by(laptop())],
            bound_to: None,
            promoted_by: vec![],
            approvers: vec![],
        })
    );
    let mut all = givens(None);
    all.push(declared(id(None, "edge"), Moves::Promotion));
    assert_eq!(repo.policy().listed(&at), Ok(sorted(all)));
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
                    signers: vec![laptop_the_given_gate()],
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
fn a_given_channels_line_asks_its_rebuild_of_built_artifacts_and_the_gates_acceptance_of_every() {
    let repo = Repo::new();
    let at = repo.at(&format!(
        "{}{}[channels.stable]\nrequire = [{{ kind = \"rebuild\", signers = [\"verifier\"] }}]\n",
        gate_table(false),
        verifier_table()
    ));
    let required = channel_policy(&repo, &at, &id(None, "stable")).unwrap();
    let asked: Vec<(ClaimKind, AskedOf)> = required
        .claims()
        .iter()
        .map(|c| (c.kind, c.asked_of))
        .collect();
    assert_eq!(
        asked,
        [
            (ClaimKind::Acceptance, AskedOf::Every),
            (ClaimKind::Rebuild, AskedOf::Built),
        ]
    );
}

#[test]
fn the_one_hosts_own_given_acceptance_is_asked_of_every_artifact() {
    let repo = Repo::new();
    let at = repo.at(&laptop_alone());
    assert_eq!(
        channel_policy(&repo, &at, &id(None, "beta")).map(|r| r.claims().to_vec()),
        Ok(vec![RequiredClaim {
            kind: ClaimKind::Acceptance,
            check: None,
            environment: None,
            signers: vec![laptop_the_given_gate()],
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
fn a_key_naming_the_artifacts_a_claim_is_asked_of_is_unreadable() {
    let repo = Repo::new();
    let text = format!(
        "{}[acceptance]\nrequire = [\n  \
         {{ kind = \"verdict\", check = \"cli:test\", signers = [\"box\"], asked_of = \"built\" }},\n]\n",
        signers()
    );
    let at = repo.at(&text);
    let said = unreadable(repo.policy().policy_for(&at, &Audience::Acceptance), &at);
    assert_eq!(
        said,
        "[acceptance]: unknown field `asked_of`, expected one of `kind`, `check`, `signers`"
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
    let policy = repo.with_givens("[channels.edge]\non_each_publish = true\n");
    assert_eq!(
        policy.cache_kept(&none),
        Err(SeamError::unreadable(
            &source(),
            GIVENS_NAME,
            Some("the givens give no [cache] keep_days".into())
        )),
        "a fragment that gives no time is named"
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

#[test]
fn another_key_under_cache_is_unreadable_naming_it() {
    let repo = Repo::new();
    let at = repo.at(&format!("{}[cache]\nkeep = 14\n", signers()));
    let policy = repo.policy();
    assert_eq!(
        unreadable(policy.cache_kept(&at), &at),
        "[cache] names keep, and [cache] holds keep_days alone"
    );
    assert!(
        policy.listed(&at).is_ok(),
        "[cache] is read when the keeping time is asked"
    );
}

#[test]
fn keep_days_of_another_form_is_unreadable_naming_it() {
    let repo = Repo::new();
    for (written, said) in [
        (
            "\"14d\"",
            "[cache] keep_days is \"14d\", and it is a whole number of days from 0 to 4294967295",
        ),
        (
            "-1",
            "[cache] keep_days is -1, and it is a whole number of days from 0 to 4294967295",
        ),
        (
            "4294967296",
            "[cache] keep_days is 4294967296, and it is a whole number of days from 0 to 4294967295",
        ),
        (
            "14.5",
            "[cache] keep_days is 14.5, and it is a whole number of days from 0 to 4294967295",
        ),
    ] {
        let at = repo.at(&format!("[cache]\nkeep_days = {written}\n"));
        assert_eq!(
            unreadable(repo.policy().cache_kept(&at), &at),
            said,
            "{written}"
        );
    }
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
fn a_task_that_is_no_text_is_unreadable_with_the_parsers_words() {
    let repo = Repo::new();
    let text = "outputs = [\"site\"]\n\n[build.outputs.site]\ntask = 3\n";
    let at = repo.at(text);
    let said = unreadable(repo.policy().declarations(&at), &at);
    let words = toml::from_str::<File>(text).err().unwrap().to_string();
    assert_eq!(said, words);
    assert!(said.contains("task"), "{said}");
}

#[test]
fn two_components_with_one_prefix_are_refused_naming_both() {
    let Err(SeamError::Refused(r)) = declarations_of(&TWO.replace("web-v", "lib-v")) else {
        panic!("one prefix twice was read")
    };
    assert_eq!(
        r.why,
        Why::DeclaredTwice {
            first: ComponentName::new("lib"),
            second: ComponentName::new("web"),
            what: "prefix \"lib-v\"".into(),
        }
    );
    assert_eq!(r.source, source());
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
fn two_components_with_one_name_are_refused_naming_both() {
    let Err(SeamError::Refused(r)) = declarations_of(&TWO.replace("\"web\"", "\"lib\"")) else {
        panic!("one name twice was read")
    };
    assert_eq!(
        r.why,
        Why::DeclaredTwice {
            first: ComponentName::new("lib"),
            second: ComponentName::new("lib"),
            what: "name \"lib\"".into(),
        }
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
fn a_malformed_file_is_unreadable_naming_the_file_and_revision_with_the_parsers_words() {
    let repo = Repo::new();
    let at = repo.at("[[component]\nname = 1\n");
    let said = unreadable(repo.policy().declarations(&at), &at);
    let parser = toml::from_str::<toml::Table>("[[component]\nname = 1\n")
        .unwrap_err()
        .to_string();
    assert_eq!(said, parser);
}

#[test]
fn a_component_missing_a_key_is_unreadable_with_the_parsers_words() {
    let repo = Repo::new();
    let at = repo.at("[[component]]\nname = \"lib\"\noutputs = []\npaths = [\"a/**\"]\n");
    let said = unreadable(repo.policy().declarations(&at), &at);
    assert!(said.contains("missing field `prefix`"), "{said}");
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

#[test]
fn a_projection_naming_an_undeclared_output_is_unreadable_naming_it() {
    let repo = Repo::new();
    let at = repo.at(&TWO.replace(
        "prefix = \"lib-v\"\n",
        "prefix = \"lib-v\"\nprojections = { site = \"file\" }\n",
    ));
    let said = unreadable(repo.policy().declarations(&at), &at);
    assert!(
        said.contains("component lib: projections names site"),
        "{said}"
    );

    let at = repo.at("outputs = [\"site\"]\n[projections]\ncli = \"file\"\n");
    let said = unreadable(repo.policy().declarations(&at), &at);
    assert!(said.contains("projections names cli"), "{said}");
}

#[test]
fn an_output_packed_as_notes_is_refused_naming_the_component_and_the_output() {
    let Err(SeamError::Refused(r)) = declarations_of(
        "outputs = [\"site\", \"changelog\"]\n[projections]\nsite = \"file\"\nchangelog = \"notes\"\n",
    ) else {
        panic!("an output packed as notes was read")
    };
    assert_eq!(r.why, Why::Said);
    assert_eq!(r.source, source());
    let said = r.said.unwrap();
    assert!(
        said.contains("component repository: projections packs changelog as notes"),
        "{said}"
    );
}

#[test]
fn a_components_output_packed_as_notes_is_refused_naming_both() {
    let policy = TWO.replace(
        "prefix = \"web-v\"\n",
        "prefix = \"web-v\"\nprojections = { site = \"file\", cli = { ecosystem = \"notes\" } }\n",
    );
    let Err(SeamError::Refused(r)) = declarations_of(&policy) else {
        panic!("a component's output packed as notes was read")
    };
    assert_eq!(r.why, Why::Said);
    let said = r.said.unwrap();
    assert!(
        said.contains("component web: projections packs cli as notes"),
        "{said}"
    );
}

// Requirement (component-versions): No component's tag enters a reserved
// space

fn reserved(component: &str, what: &str, space: &str) -> Why {
    Why::Reserved {
        component: ComponentName::new(component),
        what: what.into(),
        space: space.into(),
    }
}

fn refused_reading(policy: &str) -> timber_seams::Refusal {
    match declarations_of(policy) {
        Err(SeamError::Refused(r)) => r,
        other => panic!("{policy} was read: {other:?}"),
    }
}

#[test]
fn a_prefix_in_the_artifact_space_is_refused_naming_the_component_the_prefix_and_the_space() {
    let r = refused_reading(&TWO.replace("web-v", "artifact/web-v"));
    assert_eq!(
        r.why,
        reserved("web", "prefix \"artifact/web-v\"", "artifact/")
    );
    assert_eq!(r.source, source());
    let channel = refused_reading(&TWO.replace("lib-v", "channel/lib-v"));
    assert_eq!(
        channel.why,
        reserved("lib", "prefix \"channel/lib-v\"", "channel/")
    );
}

#[test]
fn the_rules_prefix_in_the_cache_space_is_refused_naming_it() {
    let r = refused_reading("[version]\nprefix = \"cache/\"\n");
    assert_eq!(r.why, reserved("repository", "prefix \"cache/\"", "cache/"));
    let text = r.why.to_string();
    assert!(
        text.contains("prefix \"cache/\"") && text.contains("enters cache/"),
        "{text}"
    );
}

#[test]
fn a_prefix_that_only_begins_like_a_space_is_read() {
    let declared = declarations_of(&TWO.replace("web-v", "artifact-v")).unwrap();
    assert_eq!(declared.components[1].prefix, "artifact-v");
}

// Requirement (component-versions): A component's name names one
// repository

#[test]
fn a_component_named_for_a_reserved_space_is_refused_naming_it_and_the_space() {
    let r = refused_reading(&TWO.replace("\"web\"", "\"cache\""));
    assert_eq!(r.why, reserved("cache", "name \"cache\"", "cache/"));
    let r = refused_reading(&TWO.replace("\"lib\"", "\"artifact\""));
    assert_eq!(
        r.why,
        reserved("artifact", "name \"artifact\"", "artifact/")
    );
}

#[test]
fn a_component_named_as_the_undeclared_one_is_refused_naming_it() {
    let r = refused_reading(&TWO.replace("\"web\"", "\"repository\""));
    let Why::Reserved { component, .. } = &r.why else {
        panic!("refused for {:?}", r.why)
    };
    assert_eq!(component.as_str(), "repository");
    assert!(r.why.to_string().contains("component repository"));
}

#[test]
fn a_reserved_name_in_another_case_is_refused_naming_it_and_the_space() {
    let r = refused_reading(&TWO.replace("\"web\"", "\"Cache\""));
    assert_eq!(r.why, reserved("Cache", "name \"Cache\"", "cache/"));
    let r = refused_reading(&TWO.replace("\"lib\"", "\"ARTIFACT\""));
    assert_eq!(
        r.why,
        reserved("ARTIFACT", "name \"ARTIFACT\"", "artifact/")
    );
    let r = refused_reading(&TWO.replace("\"web\"", "\"Repository\""));
    let Why::Reserved { component, .. } = &r.why else {
        panic!("refused for {:?}", r.why)
    };
    assert_eq!(component.as_str(), "Repository");
}

#[test]
fn a_component_whose_name_holds_a_slash_or_a_colon_is_refused_naming_it() {
    for name in ["web/app", "web:app"] {
        let r = refused_reading(&TWO.replace("\"web\"", &format!("\"{name}\"")));
        let Why::Reserved {
            component, what, ..
        } = &r.why
        else {
            panic!("{name} refused for {:?}", r.why)
        };
        assert_eq!(component.as_str(), name);
        assert_eq!(what, &format!("name \"{name}\""));
    }
}

#[test]
fn two_components_whose_names_differ_only_by_case_are_refused_naming_both() {
    let r = refused_reading(&TWO.replace("\"web\"", "\"Lib\""));
    assert_eq!(
        r.why,
        Why::DeclaredTwice {
            first: ComponentName::new("lib"),
            second: ComponentName::new("Lib"),
            what: "name once lowercased, \"lib\" and \"Lib\"".into(),
        }
    );
}
