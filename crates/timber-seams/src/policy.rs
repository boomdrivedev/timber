//! The policy: the authors' rule for an audience, the channels it lists
//! with how each moves, and the installations it declares with their
//! targets, read at a landed revision
//! (a-channel-is-its-component-and-its-name).

use serde::{Deserialize, Serialize};

use crate::{
    ChannelId, ChannelName, Check, ClaimKind, Declarations, InstallationName, NamedSigner,
    Revision, SeamResult, SignerId,
};

/// Whom a policy is for: the claims each version requires, which every
/// check of a move asks first and which keep the name acceptance, though
/// no act signs one (a-channel-move-is-signed-by-whoever-makes-it); a
/// channel with its component (a-channel-is-its-component-and-its-name);
/// or a consumer layout.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Audience {
    Acceptance,
    Channel(ChannelId),
    Layout,
}

/// One claim a policy requires: its kind, the check it is for where it is
/// a verdict, the installation it is a report of where it is a report, the
/// signers that may make it, each with what it may claim, and the
/// artifacts it is asked of
/// (a-versions-notes-are-rendered-by-the-version-rules-tool), every
/// artifact where it names none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequiredClaim {
    pub kind: ClaimKind,
    pub check: Option<Check>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installation: Option<InstallationName>,
    pub signers: Vec<NamedSigner>,
    #[serde(default, skip_serializing_if = "AskedOf::is_every")]
    pub asked_of: AskedOf,
}

/// The artifacts a required claim is asked of: every artifact a version
/// names, or a built artifact alone, which leaves a rendered artifact,
/// one no build made, unasked
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AskedOf {
    #[default]
    Every,
    Built,
}

impl AskedOf {
    pub fn is_every(&self) -> bool {
        *self == AskedOf::Every
    }

    /// Whether a claim so asked is asked of an artifact a build made,
    /// `built`, or of one rendered with no build behind it.
    pub fn asks(self, built: bool) -> bool {
        match self {
            AskedOf::Every => true,
            AskedOf::Built => built,
        }
    }
}

/// The claims an audience requires, by audience, so the policy for
/// acceptance, the claims each version requires, has nowhere to name a
/// channel, and the policy for a channel names the channel it is bound to
/// where it is bound (a-channel-is-its-component-and-its-name), its
/// promoters, who may sign the policy's move of it, and who may sign a
/// person's move of it (a-channel-move-is-signed-by-whoever-makes-it,
/// offering-is-never-trusting). The policy
/// for a layout says whether it is the given laid beneath a file that
/// writes none, so a consumer stacks the publisher's policy above the
/// given and never above its own line
/// (a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim);
/// and it carries the signers the file names, each with what it may
/// claim, so a consumer reads every claim through its file's signers
/// alone where the file names one for it, and through its host's trusted
/// signers only where the file names none
/// (the-host-binds-its-seams-in-one-file).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Required {
    Acceptance {
        claims: Vec<RequiredClaim>,
    },
    Channel {
        claims: Vec<RequiredClaim>,
        bound_to: Option<ChannelName>,
        promoted_by: Vec<NamedSigner>,
        approvers: Approvers,
    },
    Layout {
        claims: Vec<RequiredClaim>,
        #[serde(default, skip_serializing_if = "is_false")]
        given: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        signers: Vec<NamedSigner>,
    },
}

fn is_false(given: &bool) -> bool {
    !given
}

/// Who may sign a person's move of a channel
/// (a-channel-move-is-signed-by-whoever-makes-it): the approvers the
/// channel's policy names, or, where it names none, each signer the policy
/// lets claim a promotion, which are no approvers it names. A line narrows
/// them and never widens them
/// (a-channels-line-narrows-who-asks-and-never-widens-who-signs).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Approvers {
    /// The approvers the channel's policy names.
    Named(Vec<NamedSigner>),
    /// The channel names no approvers: each signer the policy lets claim a
    /// promotion may sign a person's move of it.
    NoneNamed(Vec<NamedSigner>),
}

impl Approvers {
    /// Each signer that may sign a person's move of the channel.
    pub fn signers(&self) -> &[NamedSigner] {
        match self {
            Approvers::Named(signers) | Approvers::NoneNamed(signers) => signers,
        }
    }

    /// The approvers the channel's policy names; none where it names none.
    pub fn named(&self) -> Option<&[NamedSigner]> {
        match self {
            Approvers::Named(signers) => Some(signers),
            Approvers::NoneNamed(_) => None,
        }
    }
}

impl Required {
    pub fn claims(&self) -> &[RequiredClaim] {
        match self {
            Required::Acceptance { claims }
            | Required::Channel { claims, .. }
            | Required::Layout { claims, .. } => claims,
        }
    }

    /// The channel of the same component this policy's channel is bound
    /// to; never one for acceptance or a layout.
    pub fn bound_to(&self) -> Option<&ChannelName> {
        match self {
            Required::Channel { bound_to, .. } => bound_to.as_ref(),
            Required::Acceptance { .. } | Required::Layout { .. } => None,
        }
    }

    /// The channel's promoters, the signers that may sign the policy's
    /// move of it, each with what it may claim; none for acceptance or a
    /// layout, which nothing moves (offering-is-never-trusting).
    pub fn promoted_by(&self) -> &[NamedSigner] {
        match self {
            Required::Channel { promoted_by, .. } => promoted_by,
            Required::Acceptance { .. } | Required::Layout { .. } => &[],
        }
    }

    /// Who may sign a person's move of this policy's channel, the
    /// approvers it names or, where it names none, each signer the policy
    /// lets claim a promotion; none for acceptance or a layout, which
    /// nothing moves (a-channel-move-is-signed-by-whoever-makes-it).
    pub fn approvers(&self) -> Option<&Approvers> {
        match self {
            Required::Channel { approvers, .. } => Some(approvers),
            Required::Acceptance { .. } | Required::Layout { .. } => None,
        }
    }
}

/// How a channel moves: on each publish that carries the claims each
/// version requires, by the policy's move
/// (a-channel-move-is-signed-by-whoever-makes-it), taking the releases
/// the version rule makes and prereleases too only where `prereleases`
/// says so; by a promotion alone; or bound to a
/// channel of its own component, taking only what that channel held
/// (a-channel-is-its-component-and-its-name), and where an installation's
/// `after` makes it, coming after the installations `after` names, each
/// by its name within the channel's component, in `after`'s order
/// (an-environment-that-waits-converges-only-by-a-promotion). One of the
/// three, so no channel both follows each publish and is bound.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "by", rename_all = "snake_case")]
pub enum Moves {
    EachPublish {
        prereleases: bool,
    },
    Promotion,
    Bound {
        to: ChannelName,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        after: Vec<InstallationName>,
    },
}

/// A channel the policy lists, with its component, and how it moves
/// (a-channel-is-its-component-and-its-name).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclaredChannel {
    pub channel: ChannelId,
    pub moves: Moves,
}

impl DeclaredChannel {
    /// The channel this one is bound to, of the same component; none
    /// where it moves on each publish or by a promotion alone
    /// (a-channel-is-its-component-and-its-name).
    pub fn bound_to(&self) -> Option<ChannelId> {
        match &self.moves {
            Moves::Bound { to, .. } => {
                Some(ChannelId::new(self.channel.component.clone(), to.clone()))
            }
            Moves::EachPublish { .. } | Moves::Promotion => None,
        }
    }
}

/// A channel the policy gives and holds off until the repository
/// switches it on, with how it would move once switched on and `switch`,
/// the line that switches it on, in the profile's own words, which the
/// core and every surface carry and never parse.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldChannel {
    #[serde(flatten)]
    pub channel: DeclaredChannel,
    pub switch: String,
}

/// The channels answer: the channels in force, and apart from them the
/// givens held off, so a surface shows both from one answer and no
/// reader takes a held given for a channel in force
/// (a-channel-is-its-component-and-its-name).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyChannels {
    /// Every channel in force, once each, ordered by name and then
    /// component, each with how it moves
    /// (a-channel-is-its-component-and-its-name).
    pub in_force: Vec<DeclaredChannel>,
    /// Every given the repository has not switched on, once each,
    /// ordered by name and then component, each with how it would move
    /// and the line that switches it on; never a channel in force.
    pub held: Vec<HeldChannel>,
}

text! {
    /// A target profile, by the one key an installation's `target` table
    /// names it by (the-host-binds-its-seams-in-one-file).
    TargetProfile
}

/// An installation's target: the adapter its `target` table names by its
/// one key, that key's table as written, the target's own settings,
/// which the target alone reads (timber-keeps-no-credential), and the
/// repository's definition of that adapter as written, where its file
/// writes one (timber-meets-each-system-through-an-adapter). An answer
/// carrying no definition writes no `definition` key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetTable {
    pub profile: TargetProfile,
    pub settings: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition: Option<serde_json::Value>,
}

/// What runs an installation's apply, as the policy writes `runs`: the
/// repository's CI service, a kind that a host of the drive takes, or a
/// scheduler on its own clock, each by its one name as written
/// (an-apply-runs-wherever-the-operator-binds-it). It is written as one
/// key, `ci`, `kind` or `schedule`, the file's own form.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppliedBy {
    Ci(String),
    Kind(String),
    Schedule(String),
}

text! {
    /// The one https URL where an installation answers, as the policy
    /// writes `address` and as the policy profile checked it, the text
    /// itself and never another form of it
    /// (an-installations-address-is-declared-in-its-policy).
    InstallationAddress
}

/// An installation the policy declares: the channel it follows, with its
/// component (a-channel-is-its-component-and-its-name), the one made for
/// it where it waits or comes after another
/// (an-environment-that-waits-converges-only-by-a-promotion); whether it
/// waits, and whom it waits on where it does; its target where it names
/// one; what runs its apply where it names one
/// (an-apply-runs-wherever-the-operator-binds-it); and its address
/// where it names one (an-installations-address-is-declared-in-its-policy).
/// The policy carries what runs its apply and its address, and acts on
/// neither. An answer with no address writes no `address` key, and one
/// written with none reads as none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclaredInstallation {
    pub name: InstallationName,
    pub channel: ChannelId,
    pub waits: bool,
    pub approvers: Vec<SignerId>,
    pub target: Option<TargetTable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applied_by: Option<AppliedBy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<InstallationAddress>,
}

/// How long a repository keeps its cache entries from their push, in
/// whole days, and whether that is the givens' time, thirty days, where
/// the policy file writes none
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keeping {
    pub days: u32,
    /// The givens' time, where the file writes none.
    pub given: bool,
}

pub trait Policy {
    /// The claims `audience` requires, read from the repository at
    /// `revision`, a landed revision of the branch the policy governs
    /// (the-policy-is-read-from-a-landed-revision); absent where no
    /// policy is declared for it. For a channel, its promoters and who
    /// may sign a person's move of it
    /// (a-channel-move-is-signed-by-whoever-makes-it).
    fn policy_for(&self, revision: &Revision, audience: &Audience) -> SeamResult<Required>;

    /// Every channel the policy at `revision` declares or gives, once
    /// each, ordered by name and then component, each with its component
    /// (a-channel-is-its-component-and-its-name) and how it moves; in
    /// the one component of a repository that declares one or none
    /// (a-version-belongs-to-a-declared-component), and an empty list,
    /// never absent, where it lists no channel. Apart from them, every
    /// given it holds off that the repository has not switched on, with
    /// the line that switches it on, an empty list where it holds none;
    /// one answer, so the two never disagree.
    fn channels(&self, revision: &Revision) -> SeamResult<PolicyChannels>;

    /// Every installation the policy at `revision` declares, ordered by
    /// component and then name, each with the channel it follows,
    /// whether it waits, whom it waits on and its target with its own
    /// settings as written; an empty list, never absent, where it
    /// declares none.
    fn installations(&self, revision: &Revision) -> SeamResult<Vec<DeclaredInstallation>>;

    /// How long the repository at `revision` keeps its cache entries
    /// from their push, the repository's own and none of a component's;
    /// the givens' thirty days where the policy writes none or the
    /// revision holds no policy, answered given
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    fn cache_kept(&self, revision: &Revision) -> SeamResult<Keeping>;

    /// What the repository declares at `revision`, a landed revision:
    /// its components, each output's build task where one is named, the
    /// version rule and each component's projections;
    /// [`Declarations::one_component`] where it declares no component
    /// (a-version-belongs-to-a-declared-component). The core and the
    /// build take them from this answer, and only the policy profile
    /// reads them
    /// (`the-policy-seam-answers-the-repositorys-declarations`).
    fn declarations(&self, revision: &Revision) -> SeamResult<Declarations>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{round_trip, ComponentName};
    use serde_json::{json, Value};

    fn main() -> NamedSigner {
        NamedSigner {
            id: SignerId::new("main"),
            verified_by: "a public key".into(),
            kinds: vec![ClaimKind::Promotion],
            checks: vec![],
        }
    }

    fn release() -> NamedSigner {
        NamedSigner {
            id: SignerId::new("release"),
            verified_by: "another public key".into(),
            kinds: vec![],
            checks: vec![],
        }
    }

    fn claims() -> Vec<RequiredClaim> {
        vec![RequiredClaim {
            kind: ClaimKind::Verdict,
            check: Some(Check::new("test")),
            installation: None,
            signers: vec![NamedSigner {
                id: SignerId::new("landing"),
                verified_by: "a public key".into(),
                kinds: vec![ClaimKind::Verdict],
                checks: vec![Check::new("test")],
            }],
            asked_of: AskedOf::Every,
        }]
    }

    fn lib(name: &str) -> ChannelId {
        ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new(name))
    }

    #[test]
    fn acceptance_names_no_channel_and_no_promoter() {
        let acceptance = Required::Acceptance { claims: claims() };
        assert_eq!(acceptance.bound_to(), None);
        assert_eq!(acceptance.promoted_by(), &[]);
        assert_eq!(acceptance.approvers(), None);
        assert_eq!(acceptance.claims(), claims().as_slice());
        let json = serde_json::to_value(&acceptance).unwrap();
        assert!(json["acceptance"].get("bound_to").is_none(), "{json}");
        assert!(json["acceptance"].get("promoted_by").is_none(), "{json}");
        assert!(json["acceptance"].get("approvers").is_none(), "{json}");
    }

    #[test]
    fn a_channels_policy_names_its_binding_and_its_promoters() {
        let stable = Required::Channel {
            claims: claims(),
            bound_to: Some(ChannelName::new("beta")),
            promoted_by: vec![main()],
            approvers: Approvers::Named(vec![release()]),
        };
        assert_eq!(stable.bound_to(), Some(&ChannelName::new("beta")));
        assert_eq!(stable.promoted_by(), &[main()]);
        assert_eq!(
            stable.approvers().map(Approvers::signers),
            Some(&[release()][..])
        );
    }

    #[test]
    fn a_channel_that_names_no_approvers_answers_the_signers_that_may_claim_a_promotion() {
        let desk = NamedSigner {
            id: SignerId::new("desk"),
            ..main()
        };
        let stable = Required::Channel {
            claims: claims(),
            bound_to: Some(ChannelName::new("beta")),
            promoted_by: vec![main(), desk.clone()],
            approvers: Approvers::NoneNamed(vec![main(), desk.clone()]),
        };
        let approvers = stable.approvers().unwrap();
        assert_eq!(approvers.named(), None);
        assert_eq!(approvers.signers(), &[main(), desk.clone()]);
        round_trip(stable.clone());
        let json = serde_json::to_value(&stable).unwrap();
        assert_eq!(
            json["channel"]["approvers"]["none_named"][1]["id"], "desk",
            "{json}"
        );

        let named = Approvers::Named(vec![desk.clone()]);
        assert_eq!(named.named(), Some(&[desk.clone()][..]));
        assert_eq!(named.signers(), &[desk]);
        round_trip(named);
    }

    #[test]
    fn a_channels_approvers_round_trip_and_never_join_its_promoters() {
        let stable = Required::Channel {
            claims: claims(),
            bound_to: None,
            promoted_by: vec![main()],
            approvers: Approvers::Named(vec![release(), main()]),
        };
        assert_eq!(
            stable.approvers().and_then(Approvers::named),
            Some(&[release(), main()][..])
        );
        assert_eq!(stable.promoted_by(), &[main()]);
        round_trip(stable.clone());
        let json = serde_json::to_value(&stable).unwrap();
        assert_eq!(
            json["channel"]["approvers"]["named"][0]["id"], "release",
            "{json}"
        );
    }

    #[test]
    fn a_keeping_round_trips_through_json() {
        round_trip(Keeping {
            days: 30,
            given: true,
        });
        round_trip(Keeping {
            days: 0,
            given: false,
        });
    }

    #[test]
    fn every_type_round_trips_through_json() {
        round_trip(Audience::Acceptance);
        round_trip(Audience::Channel(lib("beta")));
        round_trip(Audience::Channel(ChannelId::new(
            None,
            ChannelName::new("beta"),
        )));
        round_trip(Audience::Layout);
        round_trip(claims().remove(0));
        round_trip(Required::Acceptance { claims: claims() });
        round_trip(Required::Channel {
            claims: claims(),
            bound_to: None,
            promoted_by: vec![main()],
            approvers: Approvers::NoneNamed(vec![main()]),
        });
        round_trip(Required::Layout {
            claims: vec![],
            given: false,
            signers: vec![],
        });
    }

    #[test]
    fn a_layout_policy_reads_back_given_or_written() {
        let given = Required::Layout {
            claims: claims(),
            given: true,
            signers: claims().remove(0).signers,
        };
        round_trip(given.clone());
        let json = serde_json::to_value(&given).unwrap();
        assert_eq!(json["layout"]["given"], true, "{json}");
        assert_eq!(json["layout"]["signers"][0]["id"], "landing", "{json}");

        let written = Required::Layout {
            claims: claims(),
            given: false,
            signers: vec![],
        };
        round_trip(written.clone());
        let json = serde_json::to_value(&written).unwrap();
        assert!(json["layout"].get("given").is_none(), "{json}");
        assert!(json["layout"].get("signers").is_none(), "{json}");
        let read: Required = serde_json::from_value(json!({ "layout": { "claims": [] } })).unwrap();
        assert_eq!(
            read,
            Required::Layout {
                claims: vec![],
                given: false,
                signers: vec![],
            }
        );
    }

    #[test]
    fn a_required_claim_reads_back_the_artifacts_it_is_asked_of() {
        let built = RequiredClaim {
            asked_of: AskedOf::Built,
            ..claims().remove(0)
        };
        let every = RequiredClaim {
            kind: ClaimKind::Provenance,
            check: None,
            installation: None,
            signers: vec![],
            asked_of: AskedOf::Every,
        };
        round_trip(built.clone());
        round_trip(every.clone());
        let json = serde_json::to_value(&built).unwrap();
        assert_eq!(json["asked_of"], "built", "{json}");
        let json = serde_json::to_value(&every).unwrap();
        assert!(json.get("asked_of").is_none(), "{json}");

        assert!(AskedOf::Every.asks(true) && AskedOf::Every.asks(false));
        assert!(AskedOf::Built.asks(true) && !AskedOf::Built.asks(false));
    }

    #[test]
    fn a_layout_policy_written_before_asks_every_artifact() {
        let read: Required = serde_json::from_value(json!({
            "layout": { "claims": [
                { "kind": "verdict", "check": "test", "signers": [] },
                { "kind": "acceptance", "check": null, "signers": [] },
            ] }
        }))
        .unwrap();
        assert_eq!(read.claims().len(), 2);
        for claim in read.claims() {
            assert_eq!(claim.asked_of, AskedOf::Every, "{claim:?}");
        }
    }

    #[test]
    fn each_way_a_channel_moves_round_trips_by_what_moves_it() {
        let cases = [
            (
                Moves::EachPublish { prereleases: false },
                serde_json::json!({ "by": "each_publish", "prereleases": false }),
            ),
            (
                Moves::EachPublish { prereleases: true },
                serde_json::json!({ "by": "each_publish", "prereleases": true }),
            ),
            (Moves::Promotion, serde_json::json!({ "by": "promotion" })),
            (
                Moves::Bound {
                    to: ChannelName::new("beta"),
                    after: vec![],
                },
                serde_json::json!({ "by": "bound", "to": "beta" }),
            ),
            (
                Moves::Bound {
                    to: ChannelName::new("first"),
                    after: vec![InstallationName::new("first")],
                },
                serde_json::json!({ "by": "bound", "to": "first", "after": ["first"] }),
            ),
        ];
        for (moves, json) in cases {
            assert_eq!(serde_json::to_value(&moves).unwrap(), json);
            round_trip(moves.clone());
            round_trip(DeclaredChannel {
                channel: lib("stable"),
                moves,
            });
        }
    }

    #[test]
    fn a_channel_after_installations_names_them_in_the_order_written() {
        let eu = DeclaredChannel {
            channel: lib("eu"),
            moves: Moves::Bound {
                to: ChannelName::new("stable"),
                after: vec![InstallationName::new("us"), InstallationName::new("ap")],
            },
        };
        let json = serde_json::to_value(&eu).unwrap();
        assert_eq!(
            json,
            json!({
                "channel": { "component": "lib", "name": "eu" },
                "moves": { "by": "bound", "to": "stable", "after": ["us", "ap"] },
            })
        );
        assert_eq!(eu.bound_to(), Some(lib("stable")));
        round_trip(eu);
    }

    #[test]
    fn a_bound_channel_written_with_no_after_reads_back_the_same() {
        let written = json!({
            "channel": { "component": "lib", "name": "stable" },
            "moves": { "by": "bound", "to": "beta" },
        });
        let read: DeclaredChannel = serde_json::from_value(written.clone()).unwrap();
        assert_eq!(
            read.moves,
            Moves::Bound {
                to: ChannelName::new("beta"),
                after: vec![],
            }
        );
        assert_eq!(serde_json::to_value(&read).unwrap(), written);
    }

    #[test]
    fn a_report_requirement_names_its_installation_and_reads_back_the_same() {
        let deployer = NamedSigner {
            id: SignerId::new("deployer"),
            verified_by: "a public key".into(),
            kinds: vec![ClaimKind::Provenance, ClaimKind::Report],
            checks: vec![],
        };
        let report = RequiredClaim {
            kind: ClaimKind::Report,
            check: None,
            installation: Some(InstallationName::new("first")),
            signers: vec![deployer],
            asked_of: AskedOf::Every,
        };
        let json = serde_json::to_value(&report).unwrap();
        assert_eq!(json["kind"], "report", "{json}");
        assert_eq!(json["installation"], "first", "{json}");
        assert!(json.get("asked_of").is_none(), "{json}");
        round_trip(report.clone());
        let read: RequiredClaim = serde_json::from_value(json).unwrap();
        assert_eq!(read, report);
        assert_eq!(read.asked_of, AskedOf::Every);

        let verdict = claims().remove(0);
        let json = serde_json::to_value(&verdict).unwrap();
        assert!(json.get("installation").is_none(), "{json}");
        let read: RequiredClaim = serde_json::from_value(json!({
            "kind": "verdict", "check": "test", "signers": [],
        }))
        .unwrap();
        assert_eq!(read.installation, None);
    }

    #[test]
    fn a_link_requirement_reads_back_asked_of_every_artifact() {
        let main = NamedSigner {
            kinds: vec![ClaimKind::Link],
            ..main()
        };
        let link = RequiredClaim {
            kind: ClaimKind::Link,
            check: None,
            installation: None,
            signers: vec![main],
            asked_of: AskedOf::Every,
        };
        let json = serde_json::to_value(&link).unwrap();
        assert_eq!(json["kind"], "link", "{json}");
        assert_eq!(json["signers"][0]["kinds"], json!(["link"]), "{json}");
        assert!(json.get("asked_of").is_none(), "{json}");
        round_trip(link.clone());
        let read: RequiredClaim = serde_json::from_value(json).unwrap();
        assert_eq!(read, link);
        assert_eq!(read.kind, ClaimKind::Link);
        assert_eq!(read.asked_of, AskedOf::Every);
        assert!(read.asked_of.asks(true) && read.asked_of.asks(false));
    }

    #[test]
    fn a_declared_channel_names_its_component_or_none_and_how_it_moves() {
        let stable = DeclaredChannel {
            channel: lib("stable"),
            moves: Moves::Bound {
                to: ChannelName::new("beta"),
                after: vec![],
            },
        };
        assert_eq!(
            serde_json::to_value(&stable).unwrap(),
            serde_json::json!({
                "channel": { "component": "lib", "name": "stable" },
                "moves": { "by": "bound", "to": "beta" },
            })
        );
        assert_eq!(stable.bound_to(), Some(lib("beta")));

        let edge = DeclaredChannel {
            channel: ChannelId::new(None, ChannelName::new("edge")),
            moves: Moves::EachPublish { prereleases: false },
        };
        assert_eq!(
            serde_json::to_value(&edge).unwrap(),
            serde_json::json!({
                "channel": { "component": null, "name": "edge" },
                "moves": { "by": "each_publish", "prereleases": false },
            })
        );
        assert_eq!(edge.bound_to(), None);
    }

    #[test]
    fn the_channels_answer_carries_the_held_givens_apart_from_the_channels_in_force() {
        let answer = PolicyChannels {
            in_force: vec![DeclaredChannel {
                channel: ChannelId::new(None, ChannelName::new("beta")),
                moves: Moves::EachPublish { prereleases: false },
            }],
            held: vec![
                HeldChannel {
                    channel: DeclaredChannel {
                        channel: ChannelId::new(None, ChannelName::new("alpha")),
                        moves: Moves::EachPublish { prereleases: true },
                    },
                    switch: "[channels.alpha]".into(),
                },
                HeldChannel {
                    channel: DeclaredChannel {
                        channel: lib("lts"),
                        moves: Moves::Bound {
                            to: ChannelName::new("stable"),
                            after: vec![],
                        },
                    },
                    switch: "[channels.lib.lts]".into(),
                },
            ],
        };
        assert_eq!(
            serde_json::to_value(&answer).unwrap(),
            serde_json::json!({
                "in_force": [{
                    "channel": { "component": null, "name": "beta" },
                    "moves": { "by": "each_publish", "prereleases": false },
                }],
                "held": [
                    {
                        "channel": { "component": null, "name": "alpha" },
                        "moves": { "by": "each_publish", "prereleases": true },
                        "switch": "[channels.alpha]",
                    },
                    {
                        "channel": { "component": "lib", "name": "lts" },
                        "moves": { "by": "bound", "to": "stable" },
                        "switch": "[channels.lib.lts]",
                    },
                ],
            })
        );
        for held in answer.held.clone() {
            round_trip(held);
        }
        round_trip(answer);
        round_trip(PolicyChannels::default());
    }

    #[test]
    fn an_installation_reads_back_with_its_targets_settings_and_definition_or_none() {
        let prod = DeclaredInstallation {
            name: InstallationName::new("prod"),
            channel: ChannelId::new(Some(ComponentName::new("web")), ChannelName::new("prod")),
            waits: true,
            approvers: vec![SignerId::new("box")],
            target: Some(TargetTable {
                profile: TargetProfile::new("pushed"),
                settings: json!({ "at": "a place of its own", "outputs": ["site"] }),
                definition: None,
            }),
            applied_by: None,
            address: None,
        };
        let json = serde_json::to_value(&prod).unwrap();
        assert_eq!(json["target"].get("definition"), None, "{json}");
        assert_eq!(
            serde_json::to_value(&prod).unwrap(),
            json!({
                "name": "prod",
                "channel": { "component": "web", "name": "prod" },
                "waits": true,
                "approvers": ["box"],
                "target": {
                    "profile": "pushed",
                    "settings": { "at": "a place of its own", "outputs": ["site"] },
                },
            })
        );
        round_trip(prod.clone());

        let defined = DeclaredInstallation {
            name: InstallationName::new("production"),
            channel: ChannelId::new(Some(ComponentName::new("web")), ChannelName::new("stable")),
            waits: false,
            approvers: vec![],
            target: Some(TargetTable {
                profile: TargetProfile::new("fly"),
                settings: json!({ "app": "acme-web" }),
                definition: Some(json!({
                    "credentials": "value",
                    "settings": { "app": {} },
                    "apply": [["flyctl", "deploy", "--app", "{{app}}"]],
                })),
            }),
            applied_by: None,
            address: None,
        };
        assert_eq!(
            serde_json::to_value(&defined).unwrap()["target"]["definition"]["apply"],
            json!([["flyctl", "deploy", "--app", "{{app}}"]])
        );
        round_trip(defined.clone());

        let beta = DeclaredInstallation {
            name: InstallationName::new("staging"),
            channel: ChannelId::new(None, ChannelName::new("beta")),
            waits: false,
            approvers: vec![],
            target: None,
            applied_by: None,
            address: None,
        };
        let json = serde_json::to_value(&beta).unwrap();
        assert_eq!(json["target"], Value::Null, "{json}");
        round_trip(beta.clone());
        round_trip(vec![prod, defined, beta]);
        round_trip(Vec::<DeclaredInstallation>::new());
    }

    #[test]
    fn an_installations_applied_by_is_written_as_the_file_writes_runs() {
        let production = DeclaredInstallation {
            name: InstallationName::new("production"),
            channel: ChannelId::new(
                Some(ComponentName::new("control-plane")),
                ChannelName::new("stable"),
            ),
            waits: false,
            approvers: vec![],
            target: None,
            applied_by: Some(AppliedBy::Ci("github-actions".into())),
            address: None,
        };
        let json = serde_json::to_value(&production).unwrap();
        assert_eq!(
            json["applied_by"],
            json!({ "ci": "github-actions" }),
            "{json}"
        );
        round_trip(production.clone());

        for (applied_by, written) in [
            (
                AppliedBy::Ci("github-actions".into()),
                json!({ "ci": "github-actions" }),
            ),
            (
                AppliedBy::Kind("timber/apply".into()),
                json!({ "kind": "timber/apply" }),
            ),
            (
                AppliedBy::Schedule("dagu".into()),
                json!({ "schedule": "dagu" }),
            ),
        ] {
            assert_eq!(serde_json::to_value(&applied_by).unwrap(), written);
            round_trip(applied_by.clone());
            round_trip(DeclaredInstallation {
                applied_by: Some(applied_by),
                ..production.clone()
            });
        }

        let by_hand = DeclaredInstallation {
            applied_by: None,
            ..production.clone()
        };
        let json = serde_json::to_value(&by_hand).unwrap();
        assert!(json.get("applied_by").is_none(), "{json}");
        round_trip(by_hand.clone());

        let before: DeclaredInstallation = serde_json::from_value(json!({
            "name": "production",
            "channel": { "component": "control-plane", "name": "stable" },
            "waits": false,
            "approvers": [],
            "target": null,
        }))
        .unwrap();
        assert_eq!(before, by_hand);
        assert!(serde_json::to_value(&before)
            .unwrap()
            .get("applied_by")
            .is_none());
    }

    #[test]
    fn an_installations_address_is_written_as_the_file_writes_it() {
        let staging = DeclaredInstallation {
            name: InstallationName::new("staging"),
            channel: ChannelId::new(Some(ComponentName::new("web")), ChannelName::new("beta")),
            waits: false,
            approvers: vec![],
            target: None,
            applied_by: None,
            address: Some(InstallationAddress::new("https://staging.acme.example")),
        };
        let json = serde_json::to_value(&staging).unwrap();
        assert_eq!(
            json["address"],
            json!("https://staging.acme.example"),
            "{json}"
        );
        round_trip(staging.clone());

        let none = DeclaredInstallation {
            address: None,
            ..staging.clone()
        };
        let json = serde_json::to_value(&none).unwrap();
        assert!(json.get("address").is_none(), "{json}");
        round_trip(none.clone());

        let before: DeclaredInstallation = serde_json::from_value(json!({
            "name": "staging",
            "channel": { "component": "web", "name": "beta" },
            "waits": false,
            "approvers": [],
            "target": null,
        }))
        .unwrap();
        assert_eq!(before, none);
        assert!(serde_json::to_value(&before)
            .unwrap()
            .get("address")
            .is_none());
    }
}
