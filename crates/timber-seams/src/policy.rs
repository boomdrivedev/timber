//! The policy: the authors' rule for an audience, the channels it lists
//! with how each moves, the installations it declares with their
//! targets, and the trust domains it pins, read at a landed revision
//! (a-channel-is-its-component-and-its-name,
//! a-policy-pins-its-trust-domain-by-its-first-entry).

use std::time::Duration;

use serde::{Deserialize, Serialize};
use weir_duration::{parse_duration, DurationError, DurationOptions};

use crate::{
    Branch, ChannelId, ChannelName, Check, ClaimKind, ComponentName, Declarations, Digest,
    InstallationName, NamedSigner, PolicyDigests, Revision, RootFile, Seam, SeamError, SeamResult,
    Secrets, Source, ToolTold, Why, BOUND,
};

/// Whom a policy is for: the claims each version requires, which every
/// check of a move asks first and which keep the name acceptance, though
/// no act signs one (a-channel-move-is-signed-by-whoever-makes-it); a
/// channel with its component (a-channel-is-its-component-and-its-name);
/// a consumer layout; or the public packages a consumer reads through
/// the pull-through cache
/// (timber-reads-public-packages-through-a-pull-through-cache).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Audience {
    Acceptance,
    Channel(ChannelId),
    Layout,
    Upstream,
}

/// One claim a policy requires: its kind, the check it is for where it is
/// a verdict, or that it is where it is a required check, which a signed
/// result at the version's revision meets, the installation it is a report of where it is a report, or
/// a test ran on where it names one, the suite a test is of where it names
/// one, the soak time of a soak, a report naming one
/// (a-soak-names-an-installation-and-a-duration-in-timber-and-weir), the
/// signers that may make it, each with what it may claim, and the
/// artifacts it is asked of
/// (a-versions-notes-are-rendered-by-the-version-rules-tool), every
/// artifact where it names none. A suite or a soak time it names none of
/// is left out of its JSON.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequiredClaim {
    pub kind: ClaimKind,
    pub check: Option<Check>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installation: Option<InstallationName>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suite: Option<Suite>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub soak_time: Option<SoakTime>,
    pub signers: Vec<NamedSigner>,
    #[serde(default, skip_serializing_if = "AskedOf::is_every")]
    pub asked_of: AskedOf,
}

impl RequiredClaim {
    /// The claim in its kind's words, without its signers: a verdict of
    /// its check, a test of its suite on its installation, each part where
    /// it names it, a report of its installation, and a soak, a report
    /// naming a soak time, as `soak of <installation> for <soak time>`; and
    /// a required check by its check, as `check <check>`.
    pub fn words(&self) -> String {
        if let (ClaimKind::Check, Some(check)) = (self.kind, &self.check) {
            return format!("check {check}");
        }
        let mut words = match (&self.soak_time, &self.installation) {
            (Some(soak), Some(installation)) => {
                return format!("soak of {installation} for {soak}");
            }
            _ => self.kind.name().to_string(),
        };
        if let Some(check) = &self.check {
            words.push_str(&format!(" of {check}"));
        }
        if let Some(suite) = &self.suite {
            words.push_str(&format!(" of {suite}"));
        }
        if let Some(installation) = &self.installation {
            let word = if self.kind == ClaimKind::Test {
                "on"
            } else {
                "of"
            };
            words.push_str(&format!(" {word} {installation}"));
        }
        words
    }
}

text! {
    /// A suite of tests, by the name its runner gives it, which a required
    /// test names where it asks for one suite
    /// (stable-moves-once-every-requirement-of-its-policy-holds).
    Suite
}

/// How long an installation runs a version, or a later one, before its
/// soak holds, as the policy writes `soak_time`: a length of time of `1s`
/// or more (a-soak-names-an-installation-and-a-duration-in-timber-and-weir,
/// a-length-of-time-is-a-whole-number-and-one-unit). It is made only by
/// [`SoakTime::parse`], read from JSON through the same parse, and written
/// as it was given, so `48h` stays `48h` and is never `2d`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct SoakTime(String);

/// What a soak time may be: a second or more, and no greatest time.
const SOAK_TIME: DurationOptions = DurationOptions::new().min(Duration::from_secs(1));

impl SoakTime {
    /// `text` as a soak time where it is one, read by the family's one
    /// reader of a length of time. Any other text is refused in the
    /// reader's words, which name it and say what to write.
    pub fn parse(text: &str) -> Result<SoakTime, BadSoakTime> {
        parse_duration(text, &SOAK_TIME)
            .map(|_| SoakTime(text.to_string()))
            .map_err(BadSoakTime)
    }

    /// The soak time in seconds.
    pub fn seconds(&self) -> u64 {
        parse_duration(&self.0, &SOAK_TIME)
            .expect("a soak time is made by parse")
            .as_secs()
    }

    /// The soak time as it was written.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for SoakTime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for SoakTime {
    type Error = BadSoakTime;

    fn try_from(text: String) -> Result<Self, BadSoakTime> {
        SoakTime::parse(&text)
    }
}

impl From<SoakTime> for String {
    fn from(soak: SoakTime) -> String {
        soak.0
    }
}

/// A text read as a soak time that is not one, in the reader's words, which
/// name it and say what to write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadSoakTime(DurationError);

impl std::fmt::Display for BadSoakTime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for BadSoakTime {}

/// The artifacts a required claim is asked of: every artifact a version
/// names; a built artifact alone, which leaves a rendered artifact, one
/// no build made, unasked
/// (a-versions-notes-are-rendered-by-the-version-rules-tool); or none, a
/// required check being asked of the version once
/// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AskedOf {
    #[default]
    Every,
    Built,
    Version,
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
            AskedOf::Version => false,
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
/// (the-host-binds-its-seams-in-one-file). The policy for upstream
/// packages takes a layout's form: the claims a public package requires,
/// each asked of its one artifact, whether it is the given, and the
/// file's signers
/// (timber-reads-public-packages-through-a-pull-through-cache).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Required {
    Acceptance {
        claims: Vec<RequiredClaim>,
    },
    Channel {
        claims: Vec<RequiredClaim>,
        promotes_from: Option<ChannelName>,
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
    Upstream {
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

/// The given policy for upstream packages, where a policy writes none:
/// one fetch, asked of the package's artifact, by every one of `signers`
/// that may claim a fetch, in their order, and by none where none may,
/// so its reader reads the fetch through its host's trusted signers;
/// marked as given, and carrying `signers`
/// (timber-reads-public-packages-through-a-pull-through-cache).
pub fn given_upstream(signers: &[NamedSigner]) -> Required {
    Required::Upstream {
        claims: vec![RequiredClaim {
            kind: ClaimKind::Fetch,
            check: None,
            installation: None,
            suite: None,
            soak_time: None,
            signers: signers
                .iter()
                .filter(|s| s.kinds.contains(&ClaimKind::Fetch))
                .cloned()
                .collect(),
            asked_of: AskedOf::Every,
        }],
        given: true,
        signers: signers.to_vec(),
    }
}

text! {
    /// A commit of `boomdrivedev/timber-action` by its full hash, 40
    /// lowercase hex digits: the one that `.github/workflows/timber.yml`
    /// names in place of `v1` while timber's release is stuck, as the
    /// policy's `[workflow] action` names it
    /// (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build).
    ActionCommit
}

text! {
    /// A team of the account, as a policy file names it in `approvers`:
    /// `@` and its name (team, every-gate-names-its-approvers-as-members).
    Team
}

impl Team {
    /// `text` as a team where it is one: `@` and one character or more,
    /// none of them `@` or white space, the form a store's schema checks
    /// (a-stores-gate-records-use-the-gates-words).
    pub fn parse(text: &str) -> Option<Team> {
        let name = text.strip_prefix('@')?;
        (!name.is_empty() && !name.chars().any(|c| c == '@' || c.is_whitespace()))
            .then(|| Team::new(text))
    }
}

/// Who may sign a person's move of a channel
/// (a-channel-move-is-signed-by-whoever-makes-it): the teams of the
/// account the channel's policy names as its approvers, or, where it
/// names none, each member the policy lets claim a promotion, since a
/// person's move counts only through a member's signature
/// (only-the-gate-accepts-or-promotes,
/// every-gate-names-its-approvers-as-members). timber reads no team's
/// members, so a channel that names teams counts no member's signature,
/// and a person's move of it is refused naming its teams
/// (a-gate-counts-an-approval-only-from-its-teams). A line narrows them
/// and never widens them
/// (a-channels-line-narrows-who-asks-and-never-widens-who-signs).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Approvers {
    /// The teams the channel's policy names as its approvers, in the
    /// order it names them.
    Named(Vec<Team>),
    /// The channel names no approvers: each member the policy lets claim a
    /// promotion may sign a person's move of it.
    NoneNamed(Vec<NamedSigner>),
}

impl Approvers {
    /// Each member whose signature counts for a person's move of the
    /// channel: none where it names teams, whose members timber does not
    /// read (a-gate-counts-an-approval-only-from-its-teams).
    pub fn signers(&self) -> &[NamedSigner] {
        match self {
            Approvers::Named(_) => &[],
            Approvers::NoneNamed(signers) => signers,
        }
    }

    /// The teams the channel's policy names; none where it names none.
    pub fn named(&self) -> Option<&[Team]> {
        match self {
            Approvers::Named(teams) => Some(teams),
            Approvers::NoneNamed(_) => None,
        }
    }

    /// Whether two answers name the same approvers: the same teams in any
    /// order, or, where neither names any, the same members in any order,
    /// each with the same listing, root name and pinned domain. The kinds and checks
    /// each member may claim are not compared, since every one may claim a
    /// promotion of the channel. A list of teams and a list of members are
    /// never the same.
    pub fn same(&self, other: &Approvers) -> bool {
        use std::collections::BTreeSet;
        let key = |s: &NamedSigner| {
            (
                s.id.clone(),
                s.verified_by.clone(),
                s.root
                    .as_ref()
                    .map(|root| (root.name.clone(), root.domain.clone())),
            )
        };
        match (self, other) {
            (Approvers::Named(a), Approvers::Named(b)) => {
                a.iter().collect::<BTreeSet<_>>() == b.iter().collect::<BTreeSet<_>>()
            }
            (Approvers::NoneNamed(a), Approvers::NoneNamed(b)) => {
                a.iter().map(key).collect::<BTreeSet<_>>()
                    == b.iter().map(key).collect::<BTreeSet<_>>()
            }
            _ => false,
        }
    }
}

impl Required {
    pub fn claims(&self) -> &[RequiredClaim] {
        match self {
            Required::Acceptance { claims }
            | Required::Channel { claims, .. }
            | Required::Layout { claims, .. }
            | Required::Upstream { claims, .. } => claims,
        }
    }

    /// The channel of the same component this policy's channel is bound
    /// to; never one for acceptance, a layout or upstream packages.
    pub fn promotes_from(&self) -> Option<&ChannelName> {
        match self {
            Required::Channel { promotes_from, .. } => promotes_from.as_ref(),
            Required::Acceptance { .. } | Required::Layout { .. } | Required::Upstream { .. } => {
                None
            }
        }
    }

    /// The channel's promoters, the signers that may sign the policy's
    /// move of it, each with what it may claim; none for acceptance, a
    /// layout or upstream packages, which nothing moves
    /// (offering-is-never-trusting).
    pub fn promoted_by(&self) -> &[NamedSigner] {
        match self {
            Required::Channel { promoted_by, .. } => promoted_by,
            Required::Acceptance { .. } | Required::Layout { .. } | Required::Upstream { .. } => {
                &[]
            }
        }
    }

    /// Who may sign a person's move of this policy's channel, the
    /// approvers it names or, where it names none, each signer the policy
    /// lets claim a promotion; none for acceptance, a layout or upstream
    /// packages, which nothing moves
    /// (a-channel-move-is-signed-by-whoever-makes-it).
    pub fn approvers(&self) -> Option<&Approvers> {
        match self {
            Required::Channel { approvers, .. } => Some(approvers),
            Required::Acceptance { .. } | Required::Layout { .. } | Required::Upstream { .. } => {
                None
            }
        }
    }
}

/// A gate's promotion policy
/// (every-tools-policy-spells-a-gate-with-require-policy-and-approvers):
/// `auto`, a channel that the policy's move moves once the claims it
/// requires are there, signed by one of its promoters
/// (a-channel-move-is-signed-by-whoever-makes-it); or `manual`, one that
/// waits for a person's move, signed by one of its approvers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromotionPolicy {
    Auto,
    Manual,
}

impl std::fmt::Display for PromotionPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            PromotionPolicy::Auto => "auto",
            PromotionPolicy::Manual => "manual",
        })
    }
}

/// A channel the policy lists, with its component, and how it moves in
/// the gate's words (a-channel-is-its-component-and-its-name,
/// every-tools-policy-spells-a-gate-with-require-policy-and-approvers):
/// its promotion policy; the channel of its own component it is bound
/// to, taking only what that channel held, where it is bound; the
/// installations it comes after, each by its name within the channel's
/// component in `after`'s order, where an installation's `after` makes
/// it (an-environment-that-waits-converges-only-by-a-promotion); and,
/// for an auto channel bound to no other, whether it takes the
/// prereleases a publish names as well as the releases the version rule
/// makes; and, for a channel an `after` makes, the soak time its
/// installation names, where it names one, none otherwise and left out
/// of its JSON then
/// (a-canary-waits-for-the-first-installations-smoke-check-and-soak).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclaredChannel {
    pub channel: ChannelId,
    pub policy: PromotionPolicy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub promotes_from: Option<ChannelName>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub after: Vec<InstallationName>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub soak_time: Option<SoakTime>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub prereleases: bool,
    /// The installations of the channel's component that the channel's
    /// followers see, in the policy's order, each once, and none where
    /// it names none
    /// (a-follow-carries-where-the-publisher-runs-each-version). The
    /// policy carries them and acts on none of them: no move, apply,
    /// check, publish or record of the drive's store reads them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub followers_see: Vec<InstallationName>,
}

impl DeclaredChannel {
    /// The channel this one is bound to, of the same component; none
    /// where it is bound to none
    /// (a-channel-is-its-component-and-its-name).
    pub fn bound_channel(&self) -> Option<ChannelId> {
        self.promotes_from
            .as_ref()
            .map(|to| ChannelId::new(self.channel.component.clone(), to.clone()))
    }

    /// Whether the policy's move moves this channel on a publish: an
    /// auto channel that comes after no installation.
    pub fn moves_on_publish(&self) -> bool {
        self.policy == PromotionPolicy::Auto && self.after.is_empty()
    }

    /// Whether the policy's move moves this channel on the reports of
    /// the installations it comes after: one an `after` makes whose
    /// installation names no soak time
    /// (an-after-channel-moves-only-to-what-every-environment-last-reported).
    pub fn moves_on_reports(&self) -> bool {
        !self.after.is_empty() && self.soak_time.is_none()
    }

    /// Whether the policy's move moves this channel on its requirements,
    /// to the newest version its bound channel held whose requirements
    /// hold: an auto channel bound to another that comes after no
    /// installation, or one an `after` makes whose installation names a
    /// soak time, which moves on its installations' soaks
    /// (stable-moves-once-every-requirement-of-its-policy-holds,
    /// a-canary-waits-for-the-first-installations-smoke-check-and-soak).
    pub fn moves_on_requirements(&self) -> bool {
        self.policy == PromotionPolicy::Auto
            && self.promotes_from.is_some()
            && (self.after.is_empty() || self.soak_time.is_some())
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
    /// Every channel pattern the policy declares, once each, ordered by
    /// name and then component, each with its component and the branches
    /// whose merges move it; never a channel in force or held
    /// (each-bolt-moves-an-alpha-channel-of-its-own).
    pub patterns: Vec<ChannelPattern>,
}

text! {
    /// The branches whose merges move a channel pattern, as the policy
    /// writes `branches`: `<prefix>/*`, such as `bolt/*`
    /// (each-bolt-moves-an-alpha-channel-of-its-own).
    BranchPattern
}

impl BranchPattern {
    /// The text before the pattern's `/*`: `bolt` of `bolt/*`. A text made
    /// other than as the policy writes it, with no `/*`, is its own
    /// prefix.
    pub fn prefix(&self) -> &str {
        self.0.strip_suffix("/*").unwrap_or(&self.0)
    }

    /// Whether every branch that it names is a bolt's: `bolt/*`, or one of
    /// fewer bolts, such as `bolt/web/*`.
    pub fn of_bolts(&self) -> bool {
        let prefix = self.prefix();
        prefix == "bolt" || prefix.starts_with("bolt/")
    }
}

/// A channel pattern, such as `alpha/*`, of its component, and the
/// branches whose merges move it. It is no channel: no channel in force
/// or held is named by it (each-bolt-moves-an-alpha-channel-of-its-own).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelPattern {
    pub component: Option<ComponentName>,
    pub name: String,
    pub branches: BranchPattern,
}

impl ChannelPattern {
    /// The pattern as the channel that an installation which follows it names.
    /// No chain is of it.
    pub fn followed(&self) -> ChannelId {
        self.channel(&self.name)
    }

    /// Whether `channel`, as an installation names it, is a pattern and no one
    /// channel.
    pub fn names(channel: &ChannelId) -> bool {
        channel.name.as_str().ends_with("/*")
    }

    /// The own channel that the pattern gives `branch`: `alpha/x` of `bolt/x`,
    /// where `bolt/*` moves `alpha/*`; none where the pattern does not name the
    /// branch. Refused where the name holds more than [`plain_name`] allows: git takes
    /// `bolt/x$(id)` for a branch, whoever pushes a branch names it, and an
    /// adapter's run may hand the channel to a shell beside the keys of a deploy,
    /// so no channel of such a name is made.
    pub fn own_of(&self, branch: &Branch) -> SeamResult<Option<ChannelId>> {
        let under = under(self.branches.prefix(), branch.as_str());
        let (Some(name), Some(stem)) = (under, self.stem()) else {
            return Ok(None);
        };
        let own = format!("{stem}/{name}");
        if plain_name(&own) {
            return Ok(Some(self.channel(&own)));
        }
        let said = format!(
            "{} gives {branch} the channel {own}, and timber makes no channel of that name, since \
             a shell could read it as a command: a channel that a pattern makes holds ASCII \
             letters, digits, ., _, - and / alone. Rename the branch",
            self.name
        );
        let policy = Source::new(Seam::Policy, BOUND);
        Err(SeamError::refused(&policy, Why::Said, Some(said)))
    }

    /// Whether the pattern gives some branch `channel`.
    pub fn makes(&self, channel: &ChannelId) -> bool {
        channel.component == self.component
            && self
                .stem()
                .and_then(|stem| under(stem, channel.name.as_str()))
                .is_some_and(|name| name != "*")
    }

    /// The branch that `channel`, which the pattern makes, is the own channel of:
    /// `bolt/x` of `alpha/x`; none where the pattern does not make it.
    pub fn branch_of(&self, channel: &ChannelId) -> Option<Branch> {
        let name = under(self.stem()?, channel.name.as_str())?;
        self.makes(channel)
            .then(|| Branch::new(self.branches.as_str().replace('*', name)))
    }

    /// A channel that the pattern would make, standing for each: `alpha/x`.
    pub fn sample(&self) -> ChannelId {
        self.channel(&self.name.replace('*', "x"))
    }

    /// The channel that the pattern would make of some branch with the slug of
    /// `channel`, which is another; none where no branch gives one. A slug that
    /// lost something ends in a hash of its own name, so the two can meet only
    /// where neither did ([`ChannelName::slug`]).
    pub fn of_one_slug_with(&self, channel: &ChannelId) -> Option<ChannelId> {
        let slug = channel.name.slug();
        let name = slug.strip_prefix(self.stem()?)?.strip_prefix('-')?;
        let made = self.channel(&format!("{}/{name}", self.stem()?));
        let meets = channel.component == self.component && made.name.slug() == slug;
        (meets && made != *channel).then_some(made)
    }

    /// How a channel that the pattern makes moves: by each publish of its
    /// branch, whose versions are prereleases, and by no other channel.
    pub fn made(channel: ChannelId) -> DeclaredChannel {
        DeclaredChannel {
            channel,
            policy: PromotionPolicy::Auto,
            promotes_from: None,
            after: vec![],
            soak_time: None,
            prereleases: true,
            followers_see: vec![],
        }
    }

    /// The name before the pattern's `/*`.
    fn stem(&self) -> Option<&str> {
        self.name.strip_suffix("/*")
    }

    fn channel(&self, name: &str) -> ChannelId {
        ChannelId::new(self.component.clone(), ChannelName::new(name))
    }
}

/// Whether `name` is one or more segments of ASCII letters, digits, `-`, `_` and
/// `.`, none `.` or `..`, joined by `/`: a name that no shell reads as more than
/// one word, and that leads out of no folder.
pub fn plain_name(name: &str) -> bool {
    name.split('/').all(|segment| {
        !matches!(segment, "" | "." | "..")
            && segment
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    })
}

/// What `named` holds after `prefix` and a `/`, where it holds more.
fn under<'a>(prefix: &str, named: &'a str) -> Option<&'a str> {
    let rest = named.strip_prefix(prefix)?.strip_prefix('/')?;
    (!rest.is_empty()).then_some(rest)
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
/// repository's CI service, a kind that a host of the drive takes, a
/// scheduler on its own clock, or what runs a preview on a host that a
/// member picks, each by its one name as written
/// (an-apply-runs-wherever-the-operator-binds-it,
/// a-bolts-preview-is-deployed-by-timber-or-run-by-sluice-as-its-installation-says).
/// It is written as one key, `ci`, `kind`, `schedule` or `preview`, the
/// file's own form.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppliedBy {
    Ci(String),
    Kind(String),
    Schedule(String),
    Preview(String),
}

/// What starts a repository's publish after a merge, as the policy writes
/// `runs` under `[publish]`: a CI service, a kind that a computer of the
/// drive takes, or a scheduler on its own clock, each by its one name as
/// written (a-publish-names-what-runs-it-as-an-apply-does). It is written
/// as one key, `ci`, `kind` or `schedule`, the file's own form. A preview
/// runs a version and publishes none, so nothing here names one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartedBy {
    Ci(String),
    Kind(String),
    Schedule(String),
}

/// The project and the region of a build in the team's own AWS account, as
/// the policy names them once for the repository
/// (a-publish-names-what-runs-it-as-an-apply-does).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodeBuild {
    pub project: String,
    pub region: String,
}

/// What starts a repository's publish, none where the policy names nothing
/// that does, and the build in AWS that its bindings name, none where it
/// names no project. The policy carries both and acts on neither. An answer
/// writes no key for what it does not name, and a key left out reads as
/// none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReleaseBinding {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publish: Option<StartedBy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codebuild: Option<CodeBuild>,
}

text! {
    /// The one https URL where an installation answers, as the policy
    /// writes `address` and as the policy profile checked it, the text
    /// itself and never another form of it
    /// (an-installations-address-is-declared-in-its-policy).
    InstallationAddress
}

text! {
    /// The name of a setup as the policy writes it under `setup`, carried
    /// as written and judged by no list, which timber's action installs
    /// before an apply in CI
    /// (an-installation-applied-in-ci-names-its-setup).
    SetupName
}

text! {
    /// The longest temporary access that an approver's yes may grant for
    /// an installation, as the policy writes `access`: a length of time in
    /// whole minutes, from `1m` to `1h`, the text as written and never
    /// another form of it
    /// (a-length-of-time-is-a-whole-number-and-one-unit,
    /// an-agents-act-passes-its-installations-rules,
    /// a-yes-grants-temporary-access-for-one-task).
    AccessTime
}

/// The seconds of a minute, and of the hour that a yes grants at most
/// (a-yes-grants-temporary-access-for-one-task).
const MINUTE: Duration = Duration::from_secs(60);
const HOUR: Duration = Duration::from_secs(60 * 60);

/// What an access may be, beside whole minutes.
const ACCESS: DurationOptions = DurationOptions::new().min(MINUTE).max(HOUR);

/// Why a text is no access time, in words that name it and say what to
/// write; those of a time past the hour also say that a yes grants no more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessRefusal(String);

impl std::fmt::Display for AccessRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for AccessRefusal {}

impl AccessTime {
    /// `text` as an access time where it is one: a length of time in whole
    /// minutes, from one minute to one hour.
    pub fn parse(text: &str) -> Result<AccessTime, AccessRefusal> {
        AccessTime::read(text).map(|_| AccessTime::new(text))
    }

    /// The minutes the access names. A text made other than by `parse`
    /// that is outside the form or past the hour reads as sixty minutes,
    /// as an unwritten access does, so it never names more than a yes
    /// grants.
    pub fn minutes(&self) -> u32 {
        AccessTime::read(&self.0).unwrap_or(60)
    }

    fn read(text: &str) -> Result<u32, AccessRefusal> {
        let refused =
            |wrong: &str, write: String| AccessRefusal(format!("`{text}` {wrong}: write {write}"));
        match parse_duration(text, &ACCESS) {
            Ok(time) => {
                whole_minutes(time).map_err(|write| refused("is not in whole minutes", write))
            }
            Err(said) => {
                // The reader gives the one form that means what was written,
                // which may be of seconds that are no whole minutes.
                let between = said
                    .suggestion()
                    .and_then(|form| parse_duration(form, &ACCESS).ok())
                    .and_then(|time| whole_minutes(time).err());
                Err(match between {
                    Some(write) if text.bytes().all(|b| b.is_ascii_digit()) => {
                        refused("has no unit, and an access is in whole minutes", write)
                    }
                    Some(write) => refused("is not in whole minutes", write),
                    None if past_the_hour(text) => AccessRefusal(format!(
                        "{said}, since a yes grants temporary access for at most one hour"
                    )),
                    None => AccessRefusal(said.to_string()),
                })
            }
        }
    }
}

/// The minutes of `time`, an hour at most, where it is whole minutes, and
/// otherwise the two to write that it is between.
fn whole_minutes(time: Duration) -> Result<u32, String> {
    let minutes = u32::try_from(time.as_secs() / 60).expect("an hour at most");
    if time.as_secs().is_multiple_of(60) {
        Ok(minutes)
    } else {
        Err(format!("`{minutes}m` or `{}m`", minutes + 1))
    }
}

/// Whether `text` means one time and it is past the hour, written in the
/// form or not, as `90m` and `1h30m` are, however long it is.
fn past_the_hour(text: &str) -> bool {
    const UNITS: [char; 5] = ['s', 'm', 'h', 'd', 'w'];
    let any = DurationOptions::new();
    let time = parse_duration(text, &any).or_else(|said| match said.suggestion() {
        Some(form) => parse_duration(form, &any),
        None => Err(said),
    });
    match time {
        Ok(time) => time > HOUR,
        // With no limit given, the reader refuses numbers that each have a
        // unit, and gives no form to write, only where they are past the
        // longest time that it holds.
        Err(_) => text.strip_suffix(UNITS).is_some_and(|parts| {
            parts
                .split(UNITS)
                .all(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()))
        }),
    }
}

/// An installation's rules for an agent's act through a connection that
/// names it, in the gate's words
/// (an-agents-act-passes-its-installations-rules): its policy, `auto` for
/// acts that go at once or `manual` for acts that wait for an approver's
/// yes; the teams whose members may say yes, none where none is named;
/// and the longest temporary access a yes may grant, none where it is
/// unwritten, which reads as one hour
/// (a-yes-grants-temporary-access-for-one-task). An answer with no access
/// writes no `access` key. Its default is `manual` with no approver and no
/// access, which lets no act through.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentRules {
    pub policy: PromotionPolicy,
    pub approvers: Vec<Team>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access: Option<AccessTime>,
}

impl Default for AgentRules {
    fn default() -> Self {
        AgentRules {
            policy: PromotionPolicy::Manual,
            approvers: vec![],
            access: None,
        }
    }
}

/// An installation the policy declares: the channel it follows, with its
/// component (a-channel-is-its-component-and-its-name), the one made for
/// it where it waits or comes after another
/// (an-environment-that-waits-converges-only-by-a-promotion); whether it
/// waits, and whom it waits on where it does; its target where it names
/// one; what runs its apply where it names one
/// (an-apply-runs-wherever-the-operator-binds-it); the setup of its job
/// where it names one (an-installation-applied-in-ci-names-its-setup);
/// its address where it names one
/// (an-installations-address-is-declared-in-its-policy); and its rules
/// for agents' acts. The policy carries what runs its apply, its setup,
/// its address and its rules for agents' acts, and acts on none of them.
/// An answer with no setup or no address writes no `setup` or `address`
/// key, and one written with none reads as none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclaredInstallation {
    pub name: InstallationName,
    pub channel: ChannelId,
    pub waits: bool,
    pub approvers: Vec<Team>,
    pub target: Option<TargetTable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applied_by: Option<AppliedBy>,
    /// The names of the installation's setup, in the order of their
    /// install, none where the installation names none
    /// (an-installation-applied-in-ci-names-its-setup). The policy carries
    /// them and acts on none of them: no apply, publish, check or move
    /// reads or installs them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub setup: Vec<SetupName>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<InstallationAddress>,
    /// The installation's rules for an agent's act through a connection
    /// that names it, as the policy answers them, written or not
    /// (an-agents-act-passes-its-installations-rules). The
    /// policy carries them and acts on none of them: no apply, publish,
    /// check or move reads them.
    pub agents: AgentRules,
}

/// What the policy in a checkout declares for timber's workflow,
/// `.github/workflows/timber.yml`, which is made in that checkout and
/// lands with it (the-policy-is-read-from-a-landed-revision): what starts a
/// publish, its channel patterns, its installations, the tools told of each deploy, the commit
/// of timber's action it names while timber's release is stuck
/// (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build), and
/// where the repository's keys are, whose `sign_in` the job is handed
/// (a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42). It
/// carries no signer, claim or gate, so nothing judges a landing by it.
/// An answer that names nothing that starts a publish writes no `publish`
/// key, one with no tool no `tools` key, one with no commit no
/// `action` key, one with no store of keys no `secrets` key, and a key left
/// out reads as none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkflowPolicy {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publish: Option<StartedBy>,
    /// Every channel pattern, ordered by name and then component.
    pub patterns: Vec<ChannelPattern>,
    /// Every installation, ordered by component and then name.
    pub installations: Vec<DeclaredInstallation>,
    /// Each tool told of deploys, ordered by its integration's name.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<ToolTold>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<ActionCommit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secrets: Option<Secrets>,
}

/// How long a repository keeps its cache entries from their push, in
/// seconds, and whether that is the givens' time, thirty days, where the
/// policy file writes none
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
/// a-length-of-time-is-a-whole-number-and-one-unit).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keeping {
    pub seconds: u64,
    /// The givens' time, where the file writes none.
    pub given: bool,
}

/// A trust domain a policy pins: the name of the `[roots]` table that
/// pins it and the domain's digest, `sha256:` and the lowercase hex of
/// its first entry's leaf
/// (a-policy-pins-its-trust-domain-by-its-first-entry).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PinnedDomain {
    pub root: String,
    pub domain: Digest,
}

/// What a member's signature over the policy at a landed revision is
/// about: the digest of the policy file's bytes, of no bytes where the
/// revision holds none; each root the policy names, by its name and path,
/// with the digest of its file's bytes, in order by name; and beside them
/// each member the policy lets claim a promotion, who are the approvers of
/// a channel that names none
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedOver {
    pub policy: Digest,
    pub roots: Vec<RootFile>,
    pub members: Vec<NamedSigner>,
}

impl SignedOver {
    /// What a signature over a revision that holds no policy file is
    /// about: the digest of no bytes, no root and no member.
    pub fn nothing() -> SignedOver {
        SignedOver {
            policy: Digest::of(b""),
            roots: vec![],
            members: vec![],
        }
    }

    /// The digests a signature is about: the policy's and its roots'.
    pub fn digests(&self) -> PolicyDigests {
        PolicyDigests {
            policy: self.policy.clone(),
            roots: self.roots.clone(),
        }
    }
}

/// A key of the policy at `revision` that timber does not know: the table
/// that holds it, as an answer names it, none at the file's top level; the
/// key; and `instead`, the closest key that timber knows there, where one
/// is close
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnknownKey {
    pub revision: Revision,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub table: Option<String>,
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instead: Option<String>,
}

/// The repository's policy. Asked of a revision in the plain way, each
/// answer is of the policy in force, unreadable where the revision's holds
/// a key that timber does not know; [`Policy::older`] gives the answers of
/// an older revision, which leave such a key out
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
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
    /// whether it waits, whom it waits on, its target with its own
    /// settings as written and its rules for agents' acts in force; an
    /// empty list, never absent, where it declares none.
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
    /// (a-version-belongs-to-a-declared-component), naming in `lacks` the
    /// policy file a revision that holds none lacks, as the profile names
    /// it, and none for a revision that holds one. The core and the
    /// build take them from this answer, and only the policy profile
    /// reads them
    /// (`the-policy-seam-answers-the-repositorys-declarations`).
    fn declarations(&self, revision: &Revision) -> SeamResult<Declarations>;

    /// What a member's signature over the policy at `revision`, a landed
    /// revision, is about: the policy file's digest, each root it names
    /// with its path and its file's digest, and each member it lets claim
    /// a promotion, read from the revision's tree and never from a
    /// checkout; unreadable where the policy is
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    fn signed_over(&self, revision: &Revision) -> SeamResult<SignedOver>;

    /// Each signer the policy at `revision` names, with its verifier and
    /// what it may claim, once each, in the order the policy names them,
    /// as every other answer of that revision carries it; an empty list,
    /// never absent, where it names none or the revision holds no policy
    /// (a-claim-counts-only-through-a-signer-the-policy-names,
    /// each-check-of-a-move-works-out-the-acceptance).
    fn signers(&self, revision: &Revision) -> SeamResult<Vec<NamedSigner>>;

    /// The repository's first policy reached from `revision`, a landed
    /// revision: the oldest revision on its first-parent line, `revision`
    /// among them, whose policy lets a member claim a promotion; none,
    /// never absent, where no revision on the line does. A revision whose
    /// policy cannot be read lets no member claim one
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    fn first_counted(&self, revision: &Revision) -> SeamResult<Option<Revision>>;

    /// The commit of timber's action that the policy at `revision`, a
    /// landed revision, names for `.github/workflows/timber.yml` while
    /// timber's release is stuck; none, never absent, where it names
    /// none or the revision holds no policy
    /// (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build).
    fn workflow_action(&self, revision: &Revision) -> SeamResult<Option<ActionCommit>>;

    /// Where the repository's keys are at `revision`, a landed revision:
    /// the address and the names of what opens it; none, never absent,
    /// where the policy names none or the revision holds no policy
    /// (a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42).
    fn secrets(&self, revision: &Revision) -> SeamResult<Option<Secrets>>;

    /// What starts the repository's publish at `revision`, a landed
    /// revision, and the build in AWS that its bindings name; none of
    /// each, never absent, where the policy names none or the revision
    /// holds no policy (a-publish-names-what-runs-it-as-an-apply-does).
    fn release(&self, revision: &Revision) -> SeamResult<ReleaseBinding>;

    /// Each integration that is on and is told of deploys at `revision`, a
    /// landed revision, ordered by its name; an empty list, never absent,
    /// where the policy tells no tool or the revision holds no policy
    /// (a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys).
    fn tools_told(&self, revision: &Revision) -> SeamResult<Vec<ToolTold>>;

    /// Each trust domain the policy at `revision`, a landed revision,
    /// pins: each root whose table pins one, with the domain's digest, in
    /// order by the root's name; an empty list, never absent, where it
    /// pins none (a-policy-pins-its-trust-domain-by-its-first-entry).
    fn domains(&self, revision: &Revision) -> SeamResult<Vec<PinnedDomain>>;

    /// The policy at `revision`, a landed revision, as it is written, for a
    /// person to read what changed of it; none, never absent, where the
    /// revision holds no policy. Nothing is judged by it.
    fn written(&self, revision: &Revision) -> SeamResult<Option<String>>;

    /// What the policy at `revision`, a landed revision, writes of
    /// `installation` and of `channel`, which it follows, a line for each
    /// table and each key, for a person to read; empty where it writes
    /// neither. Nothing is judged by it.
    fn written_for(
        &self,
        revision: &Revision,
        channel: &ChannelId,
        installation: &InstallationName,
    ) -> SeamResult<String>;

    /// This policy, its answers of a revision given as of an older one,
    /// one that is no longer its branch's head: each key that timber does
    /// not know is left out, and the rest answers as though it were not
    /// written. For a revision that holds none, each answer is the plain
    /// one
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    fn older(&self) -> Box<dyn Policy + '_>;

    /// Each key of the policy at `revision` that timber does not know,
    /// once for each table, in the tables' order by name; an empty list,
    /// never absent, where it holds none or the revision holds no policy.
    fn unknown_keys(&self, revision: &Revision) -> SeamResult<Vec<UnknownKey>>;

    /// What the policy in the checkout, committed or not, declares for
    /// timber's workflow. It is the one answer that is for the checkout
    /// and for no revision
    /// (the-policy-is-read-from-a-landed-revision); empty, never absent,
    /// where the checkout holds no policy, and unreadable or refused
    /// where the same policy's channels, installations or declarations
    /// would be at a revision.
    fn workflow(&self) -> SeamResult<WorkflowPolicy>;
}

/// A policy borrowed, which answers as the policy does.
impl<P: Policy + ?Sized> Policy for &P {
    fn policy_for(&self, revision: &Revision, audience: &Audience) -> SeamResult<Required> {
        (**self).policy_for(revision, audience)
    }

    fn channels(&self, revision: &Revision) -> SeamResult<PolicyChannels> {
        (**self).channels(revision)
    }

    fn installations(&self, revision: &Revision) -> SeamResult<Vec<DeclaredInstallation>> {
        (**self).installations(revision)
    }

    fn cache_kept(&self, revision: &Revision) -> SeamResult<Keeping> {
        (**self).cache_kept(revision)
    }

    fn declarations(&self, revision: &Revision) -> SeamResult<Declarations> {
        (**self).declarations(revision)
    }

    fn signed_over(&self, revision: &Revision) -> SeamResult<SignedOver> {
        (**self).signed_over(revision)
    }

    fn signers(&self, revision: &Revision) -> SeamResult<Vec<NamedSigner>> {
        (**self).signers(revision)
    }

    fn first_counted(&self, revision: &Revision) -> SeamResult<Option<Revision>> {
        (**self).first_counted(revision)
    }

    fn workflow_action(&self, revision: &Revision) -> SeamResult<Option<ActionCommit>> {
        (**self).workflow_action(revision)
    }

    fn secrets(&self, revision: &Revision) -> SeamResult<Option<Secrets>> {
        (**self).secrets(revision)
    }

    fn release(&self, revision: &Revision) -> SeamResult<ReleaseBinding> {
        (**self).release(revision)
    }

    fn tools_told(&self, revision: &Revision) -> SeamResult<Vec<ToolTold>> {
        (**self).tools_told(revision)
    }

    fn domains(&self, revision: &Revision) -> SeamResult<Vec<PinnedDomain>> {
        (**self).domains(revision)
    }

    fn written(&self, revision: &Revision) -> SeamResult<Option<String>> {
        (**self).written(revision)
    }

    fn written_for(
        &self,
        revision: &Revision,
        channel: &ChannelId,
        installation: &InstallationName,
    ) -> SeamResult<String> {
        (**self).written_for(revision, channel, installation)
    }

    fn older(&self) -> Box<dyn Policy + '_> {
        (**self).older()
    }

    fn unknown_keys(&self, revision: &Revision) -> SeamResult<Vec<UnknownKey>> {
        (**self).unknown_keys(revision)
    }

    fn workflow(&self) -> SeamResult<WorkflowPolicy> {
        (**self).workflow()
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::json;

    use super::*;
    use crate::{arbitrary, round_trip, ComponentName, SignerId};

    proptest! {
        /// Each answer of the policy a surface prints or a claim carries,
        /// what an audience requires, the claims it requires, the
        /// channels in force and the givens held off with how each moves,
        /// how long cache entries are kept, what runs an apply and what a
        /// checkout declares for timber's workflow, reads back from its
        /// JSON; and a channel is bound only to a channel of its own
        /// component, the one its `promotes_from` names
        /// (a-channel-is-its-component-and-its-name,
        /// a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim).
        #[test]
        fn every_answer_of_the_policy_reads_back_from_its_json(
            required in arbitrary::required(),
            claim in arbitrary::required_claim(),
            channels in arbitrary::policy_channels(),
            keeping in arbitrary::keeping(),
            applied_by in arbitrary::applied_by(),
            pinned in arbitrary::pinned_domain(),
            over in arbitrary::signed_over(),
            workflow in arbitrary::workflow_policy(),
        ) {
            for declared in channels.in_force.iter().chain(channels.held.iter().map(|h| &h.channel)) {
                let bound = declared.bound_channel();
                prop_assert_eq!(bound.as_ref().map(|to| &to.name), declared.promotes_from.as_ref());
                if let Some(to) = bound {
                    prop_assert_eq!(&to.component, &declared.channel.component);
                }
            }
            let check = claim.kind == ClaimKind::Check;
            prop_assert_eq!(check, claim.asked_of == AskedOf::Version);
            let json = serde_json::to_value(&claim).unwrap();
            prop_assert_eq!(json.get("asked_of").is_none(), claim.asked_of == AskedOf::Every);
            if check {
                prop_assert_eq!(&json["kind"], "check");
                prop_assert_eq!(&json["asked_of"], "version");
                let named = claim.check.as_ref().map(Check::as_str).unwrap();
                prop_assert_eq!(&json["check"], named);
                prop_assert_eq!(claim.words(), format!("check {named}"));
                prop_assert!(!claim.asked_of.asks(true) && !claim.asked_of.asks(false));
            }
            round_trip(required);
            round_trip(claim);
            round_trip(channels);
            round_trip(keeping);
            round_trip(applied_by);
            round_trip(pinned);
            prop_assert_eq!(over.digests().policy, over.policy.clone());
            round_trip(over);
            round_trip(workflow);
            prop_assert_eq!(
                serde_json::from_value::<WorkflowPolicy>(json!({})).unwrap(),
                WorkflowPolicy::default()
            );
        }

        /// How a channel moves is read from the channels answer alone: on
        /// a publish where it is auto and comes after no installation; on
        /// reports where an `after` makes it and its installation names no
        /// soak time; and on its requirements where it is auto and bound to
        /// another, and comes after no installation or names a soak time.
        /// Only a channel an `after` makes names a soak time, and none
        /// moves on reports and on requirements both
        /// (the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy).
        #[test]
        fn how_a_channel_moves_is_read_from_its_policy_binding_after_and_soak_time(
            declared in arbitrary::declared_channel(),
        ) {
            let auto = declared.policy == PromotionPolicy::Auto;
            let after = !declared.after.is_empty();
            let soaks = declared.soak_time.is_some();
            prop_assert!(!soaks || after);
            prop_assert_eq!(declared.moves_on_publish(), auto && !after);
            prop_assert_eq!(declared.moves_on_reports(), after && !soaks);
            prop_assert_eq!(
                declared.moves_on_requirements(),
                auto && declared.promotes_from.is_some() && (!after || soaks)
            );
            prop_assert!(!(declared.moves_on_reports() && declared.moves_on_requirements()));
            let json = serde_json::to_value(&declared).unwrap();
            prop_assert_eq!(json.get("soak_time").is_none(), !soaks);
            round_trip(declared);
        }

        /// Every text of a soak time's form, a whole number from 1 and one
        /// of the five units, parses, answers its seconds, a day 24 hours
        /// and a week seven days, and is written and read back from JSON as
        /// it was given (a-length-of-time-is-a-whole-number-and-one-unit).
        #[test]
        fn length_of_time_soak_of_the_form_answers_its_seconds_and_its_written_form(
            number in 1u64..1_000_000,
            unit in prop::sample::select(&UNITS[..]),
        ) {
            let text = format!("{number}{}", unit.0);
            let soak = SoakTime::parse(&text).unwrap();
            prop_assert_eq!(soak.seconds(), number * unit.1);
            prop_assert_eq!(soak.as_str(), text.as_str());
            prop_assert_eq!(soak.to_string(), text.clone());
            prop_assert_eq!(serde_json::to_value(&soak).unwrap(), json!(text));
            round_trip(soak);
        }

        /// No text outside a soak time's form makes one, from Rust or from
        /// JSON.
        #[test]
        fn length_of_time_soak_is_made_of_no_other_text(
            text in prop_oneof!["(?s:.{0,8})", "[0-9]{0,3}[smhdw]?[0-9]{0,2}[smhdwMy ]?"],
        ) {
            let mut chars = text.chars();
            let unit = chars.next_back();
            let number: String = chars.collect();
            let form = UNITS.iter().any(|(known, _)| unit == Some(*known))
                && number.chars().next().is_some_and(|c| matches!(c, '1'..='9'))
                && number.chars().all(|c| c.is_ascii_digit());
            prop_assert_eq!(SoakTime::parse(&text).is_ok(), form);
            prop_assert_eq!(serde_json::from_value::<SoakTime>(json!(text)).is_ok(), form);
        }
    }

    proptest! {
        /// What starts a publish reads back from its JSON, for a revision
        /// and for the checkout.
        #[test]
        fn release_reads_back_from_its_json(
            release in arbitrary::release_binding(),
            workflow in arbitrary::workflow_policy(),
        ) {
            round_trip(release);
            round_trip(workflow);
        }
    }

    /// A binding is written as one key, as the policy file writes `runs`,
    /// and what is not named is not written.
    #[test]
    fn release_is_written_in_the_files_own_form() {
        for (publish, written) in [
            (
                StartedBy::Ci("codebuild".into()),
                json!({ "ci": "codebuild" }),
            ),
            (
                StartedBy::Kind("timber/publish".into()),
                json!({ "kind": "timber/publish" }),
            ),
            (
                StartedBy::Schedule("launchd".into()),
                json!({ "schedule": "launchd" }),
            ),
        ] {
            let release = ReleaseBinding {
                publish: Some(publish.clone()),
                codebuild: None,
            };
            assert_eq!(
                serde_json::to_value(&release).unwrap(),
                json!({ "publish": written })
            );
            let workflow = WorkflowPolicy {
                publish: Some(publish),
                ..WorkflowPolicy::default()
            };
            assert_eq!(serde_json::to_value(&workflow).unwrap()["publish"], written);
        }
        let build = ReleaseBinding {
            publish: None,
            codebuild: Some(CodeBuild {
                project: "acme-pool-release".into(),
                region: "us-west-2".into(),
            }),
        };
        assert_eq!(
            serde_json::to_value(&build).unwrap(),
            json!({ "codebuild": { "project": "acme-pool-release", "region": "us-west-2" } })
        );
        assert_eq!(
            serde_json::to_value(ReleaseBinding::default()).unwrap(),
            json!({})
        );
        assert!(serde_json::to_value(WorkflowPolicy::default())
            .unwrap()
            .get("publish")
            .is_none());
        assert!(serde_json::from_value::<StartedBy>(json!({ "preview": "sluice" })).is_err());
    }

    /// A text written for a length of time, right or not: a number with a
    /// needless zero, with no unit, of two parts, past either limit, or of
    /// no form.
    fn written_for_a_time() -> impl Strategy<Value = String> {
        let part = || {
            (
                prop::sample::select(vec!["", "", "", "0"]),
                prop_oneof![0u64..100, 0u64..4000, Just(u64::MAX)],
                prop::sample::select(vec!["s", "m", "h", "d", "w", ""]),
            )
                .prop_map(|(zero, number, unit)| format!("{zero}{number}{unit}"))
        };
        prop_oneof![
            4 => part(),
            3 => (part(), part()).prop_map(|(a, b)| a + &b),
            1 => "(?s:.{0,8})",
        ]
    }

    /// Each text that the refusal `said` tells a person to write.
    fn told_to_write(said: &str) -> Vec<String> {
        let (_, write) = said.rsplit_once(": write ").expect("says what to write");
        let told: Vec<String> = write
            .split('`')
            .skip(1)
            .step_by(2)
            .map(String::from)
            .collect();
        assert!(!told.is_empty(), "{said}");
        told
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(4096))]

        /// Whatever the refusal of a soak time or of an access tells a
        /// person to write is taken once it is written.
        #[test]
        fn length_of_time_refused_is_taken_as_the_refusal_says_to_write_it(
            text in written_for_a_time(),
        ) {
            if let Err(said) = SoakTime::parse(&text) {
                for write in told_to_write(&said.to_string()) {
                    prop_assert!(SoakTime::parse(&write).is_ok(), "{said}");
                }
            }
            if let Err(said) = AccessTime::parse(&text) {
                for write in told_to_write(&said.to_string()) {
                    prop_assert!(AccessTime::parse(&write).is_ok(), "{said}");
                }
            }
        }
    }

    /// Each unit of a length of time, with its seconds.
    const UNITS: [(char, u64); 5] = [
        ('s', 1),
        ('m', 60),
        ('h', 3600),
        ('d', 86_400),
        ('w', 604_800),
    ];

    /// A text that is no soak time is refused in words that name it and say
    /// what to write.
    #[test]
    fn length_of_time_soak_refused_says_what_to_write() {
        for (text, write) in [
            ("1h30m", "write `90m`"),
            ("0m", "write `1s` or more"),
            ("1.5h", "write one such as `90m`"),
            ("048h", "write `48h`"),
            ("48", "write `48s`, `48m`, `48h`, `48d` or `48w`"),
        ] {
            let said = SoakTime::parse(text).unwrap_err().to_string();
            assert!(said.starts_with(&format!("`{text}` ")), "{said}");
            assert!(said.ends_with(write), "{said}");
        }
        assert!(SoakTime::parse("99999999999999999999d").is_err());
    }

    /// A soak's claim reads back from its JSON naming its soak time, which
    /// a claim naming none leaves out.
    #[test]
    fn length_of_time_soak_is_named_by_a_soaks_claim_alone() {
        let soak = RequiredClaim {
            kind: ClaimKind::Report,
            check: None,
            installation: Some(InstallationName::new("staging")),
            suite: None,
            soak_time: Some(SoakTime::parse("48h").unwrap()),
            signers: vec![],
            asked_of: AskedOf::Every,
        };
        let json = serde_json::to_value(&soak).unwrap();
        assert_eq!(json["soak_time"], json!("48h"), "{json}");
        assert!(json.get("suite").is_none(), "{json}");
        round_trip(soak.clone());
        let verdict = RequiredClaim {
            kind: ClaimKind::Verdict,
            check: Some(Check::new("test")),
            installation: None,
            soak_time: None,
            ..soak
        };
        let json = serde_json::to_value(&verdict).unwrap();
        assert!(json.get("soak_time").is_none(), "{json}");
        assert!(json.get("suite").is_none(), "{json}");
    }

    /// A pinned domain is written as its root's name and the domain's
    /// digest, and reads back as the same pin
    /// (a-policy-pins-its-trust-domain-by-its-first-entry).
    #[test]
    fn a_pinned_domain_is_its_root_and_its_digest() {
        let pinned = PinnedDomain {
            root: "local".into(),
            domain: Digest::of(b"first entry"),
        };
        assert_eq!(
            serde_json::to_value(&pinned).unwrap(),
            json!({ "root": "local", "domain": Digest::of(b"first entry").as_str() })
        );
        round_trip(pinned);
    }

    /// A gate's promotion policy is spelled `auto` or `manual`, and reads
    /// back as the same policy
    /// (every-tools-policy-spells-a-gate-with-require-policy-and-approvers).
    #[test]
    fn a_promotion_policy_is_spelled_auto_or_manual() {
        for (policy, word) in [
            (PromotionPolicy::Auto, "auto"),
            (PromotionPolicy::Manual, "manual"),
        ] {
            assert_eq!(serde_json::to_value(policy).unwrap(), json!(word));
            assert_eq!(policy.to_string(), word);
            round_trip(policy);
        }
    }

    /// A declared channel names its policy, and its binding, the
    /// installations it comes after and its prereleases only where it
    /// has them, in the gate's words.
    #[test]
    fn a_declared_channel_is_written_in_the_gates_words() {
        let lib =
            |name: &str| ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new(name));
        let beta = DeclaredChannel {
            channel: lib("beta"),
            policy: PromotionPolicy::Auto,
            promotes_from: None,
            after: vec![],
            soak_time: None,
            prereleases: false,
            followers_see: vec![],
        };
        assert_eq!(
            serde_json::to_value(&beta).unwrap(),
            json!({ "channel": { "component": "lib", "name": "beta" }, "policy": "auto" })
        );
        let stable = DeclaredChannel {
            channel: lib("stable"),
            policy: PromotionPolicy::Manual,
            promotes_from: Some(ChannelName::new("beta")),
            ..beta.clone()
        };
        assert_eq!(
            serde_json::to_value(&stable).unwrap(),
            json!({
                "channel": { "component": "lib", "name": "stable" },
                "policy": "manual",
                "promotes_from": "beta",
            })
        );
        assert_eq!(stable.bound_channel(), Some(lib("beta")));
        assert!(beta.moves_on_publish() && !beta.moves_on_reports());
        assert!(!stable.moves_on_publish() && !stable.moves_on_reports());
        let eu = DeclaredChannel {
            channel: lib("eu"),
            policy: PromotionPolicy::Auto,
            promotes_from: Some(ChannelName::new("us")),
            after: vec![InstallationName::new("us")],
            soak_time: None,
            prereleases: false,
            followers_see: vec![],
        };
        assert!(!eu.moves_on_publish() && eu.moves_on_reports());
        assert!(!eu.moves_on_requirements());
        let auto_stable = DeclaredChannel {
            policy: PromotionPolicy::Auto,
            ..stable.clone()
        };
        assert!(auto_stable.moves_on_requirements() && auto_stable.moves_on_publish());
        assert!(!stable.moves_on_requirements() && !beta.moves_on_requirements());
        let soaking = DeclaredChannel {
            soak_time: Some(SoakTime::parse("1h").unwrap()),
            ..eu.clone()
        };
        assert!(soaking.moves_on_requirements() && !soaking.moves_on_reports());
        assert_eq!(
            serde_json::to_value(&soaking).unwrap()["soak_time"],
            json!("1h")
        );
        round_trip(soaking);
        let canary = DeclaredChannel {
            channel: lib("canary"),
            prereleases: true,
            ..beta.clone()
        };
        assert_eq!(
            serde_json::to_value(&canary).unwrap()["prereleases"],
            json!(true)
        );
        for declared in [beta, stable, eu, canary] {
            round_trip(declared);
        }
    }

    /// A channel's followers see the installations the policy names, in
    /// its order, written as `followers_see` only where it names any
    /// (a-follow-carries-where-the-publisher-runs-each-version).
    #[test]
    fn the_installations_a_channels_followers_see_are_written_as_the_policy_names_them() {
        let stable = DeclaredChannel {
            channel: ChannelId::new(None, ChannelName::new("stable")),
            policy: PromotionPolicy::Manual,
            promotes_from: Some(ChannelName::new("beta")),
            after: vec![],
            soak_time: None,
            prereleases: false,
            followers_see: vec![
                InstallationName::new("production"),
                InstallationName::new("staging"),
            ],
        };
        let json = serde_json::to_value(&stable).unwrap();
        assert_eq!(
            json["followers_see"],
            json!(["production", "staging"]),
            "{json}"
        );
        round_trip(stable.clone());

        let none = DeclaredChannel {
            followers_see: vec![],
            ..stable.clone()
        };
        let json = serde_json::to_value(&none).unwrap();
        assert!(json.get("followers_see").is_none(), "{json}");
        round_trip(none.clone());
    }

    /// The channels answer writes each channel pattern as `patterns`,
    /// apart from the channels in force, and reads back the same answer
    /// (each-bolt-moves-an-alpha-channel-of-its-own).
    #[test]
    fn channel_patterns_are_written_and_read_back() {
        let channel = |name: &str, policy, promotes_from: Option<&str>| DeclaredChannel {
            channel: ChannelId::new(None, ChannelName::new(name)),
            policy,
            promotes_from: promotes_from.map(ChannelName::new),
            after: vec![],
            soak_time: None,
            prereleases: false,
            followers_see: vec![],
        };
        let answer = PolicyChannels {
            in_force: vec![
                channel("beta", PromotionPolicy::Auto, None),
                channel("stable", PromotionPolicy::Manual, Some("beta")),
            ],
            held: vec![],
            patterns: vec![ChannelPattern {
                component: None,
                name: "alpha/*".into(),
                branches: BranchPattern::new("bolt/*"),
            }],
        };
        let json = serde_json::to_value(&answer).unwrap();
        assert_eq!(
            json["patterns"],
            json!([{ "component": null, "name": "alpha/*", "branches": "bolt/*" }]),
            "{json}"
        );
        assert_eq!(answer.patterns[0].branches.prefix(), "bolt");
        round_trip(answer);
    }

    /// A channels answer names its patterns, if only that it has none
    /// (each-bolt-moves-an-alpha-channel-of-its-own).
    #[test]
    fn a_channels_answer_with_no_patterns_does_not_read() {
        let answer = json!({ "in_force": [], "held": [] });
        let not = serde_json::from_value::<PolicyChannels>(answer).unwrap_err();
        assert!(not.to_string().contains("patterns"), "{not}");
        round_trip(PolicyChannels::default());
    }

    #[test]
    fn a_layout_policy_that_names_no_artifacts_asks_every_one() {
        let read: Required = serde_json::from_value(json!({
            "layout": { "claims": [
                { "kind": "verdict", "check": "test", "signers": [] },
                { "kind": "provenance", "check": null, "signers": [] },
            ] }
        }))
        .unwrap();
        assert_eq!(read.claims().len(), 2);
        for claim in read.claims() {
            assert_eq!(claim.asked_of, AskedOf::Every, "{claim:?}");
            assert_eq!(claim.installation, None, "{claim:?}");
        }
        assert_eq!(
            read,
            Required::Layout {
                claims: read.claims().to_vec(),
                given: false,
                signers: vec![],
            }
        );
    }

    /// The policy for upstream packages reads back from its JSON still
    /// marked as given, requiring a fetch asked of the package's
    /// artifact, with the same signers
    /// (timber-reads-public-packages-through-a-pull-through-cache).
    #[test]
    fn an_upstream_policy_round_trips_through_json() {
        let signer = |id: &str, kinds: Vec<ClaimKind>| NamedSigner {
            id: SignerId::new(id),
            verified_by: format!("ssh-ed25519 {id}"),
            kinds,
            checks: vec![],
            root: None,
            installations: None,
            machines: None,
        };
        let ci = signer("ci", vec![ClaimKind::Fetch]);
        let laptop = signer("laptop", vec![ClaimKind::Provenance]);
        let upstream = Required::Upstream {
            claims: vec![RequiredClaim {
                kind: ClaimKind::Fetch,
                check: None,
                installation: None,
                suite: None,
                soak_time: None,
                signers: vec![ci.clone()],
                asked_of: AskedOf::Every,
            }],
            given: true,
            signers: vec![ci, laptop],
        };
        let json = serde_json::to_value(&upstream).unwrap();
        assert_eq!(json["upstream"]["given"], json!(true), "{json}");
        assert_eq!(
            json["upstream"]["claims"][0]["kind"],
            json!("fetch"),
            "{json}"
        );
        assert!(
            json["upstream"]["claims"][0].get("asked_of").is_none(),
            "{json}"
        );
        assert_eq!(upstream.claims()[0].asked_of, AskedOf::Every);
        assert_eq!(upstream.promotes_from(), None);
        assert!(upstream.promoted_by().is_empty());
        assert_eq!(upstream.approvers(), None);
        round_trip(upstream);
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
            setup: vec![],
            address: Some(InstallationAddress::new("https://staging.acme.example")),
            agents: AgentRules::default(),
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
    }

    /// An installation's setup is written under `setup` as a list of its
    /// names in the order of their install, and read back the same; an
    /// installation with no setup writes no `setup`
    /// (an-installation-applied-in-ci-names-its-setup).
    #[test]
    fn setup_is_written_and_read_back() {
        let staging = DeclaredInstallation {
            name: InstallationName::new("staging"),
            channel: ChannelId::new(
                Some(ComponentName::new("control-plane")),
                ChannelName::new("beta"),
            ),
            waits: false,
            approvers: vec![],
            target: None,
            applied_by: Some(AppliedBy::Ci("github-actions".into())),
            setup: vec![SetupName::new("proto")],
            address: None,
            agents: AgentRules::default(),
        };
        let json = serde_json::to_value(&staging).unwrap();
        assert_eq!(json["setup"], json!(["proto"]), "{json}");
        round_trip(staging.clone());

        let two = DeclaredInstallation {
            setup: vec![SetupName::new("mise"), SetupName::new("proto")],
            ..staging.clone()
        };
        let json = serde_json::to_value(&two).unwrap();
        assert_eq!(json["setup"], json!(["mise", "proto"]), "{json}");
        round_trip(two);

        let none = DeclaredInstallation {
            setup: vec![],
            ..staging.clone()
        };
        let json = serde_json::to_value(&none).unwrap();
        assert!(json.get("setup").is_none(), "{json}");
        round_trip(none.clone());
    }

    /// An installation's rules for agents' acts are written under
    /// `agents`, `access` only where there is one, and read back the
    /// same; an installation written with none does not read
    /// (an-agents-act-passes-its-installations-rules).
    #[test]
    fn agents_rules_are_written_and_read_back() {
        let cp = |name: &str| {
            ChannelId::new(
                Some(ComponentName::new("control-plane")),
                ChannelName::new(name),
            )
        };
        let production = DeclaredInstallation {
            name: InstallationName::new("production"),
            channel: cp("stable"),
            waits: true,
            approvers: vec![Team::new("@release")],
            target: None,
            applied_by: None,
            setup: vec![],
            address: None,
            agents: AgentRules {
                policy: PromotionPolicy::Manual,
                approvers: vec![Team::new("@ops")],
                access: Some(AccessTime::parse("1h").unwrap()),
            },
        };
        let json = serde_json::to_value(&production).unwrap();
        assert_eq!(
            json["agents"],
            json!({ "policy": "manual", "approvers": ["@ops"], "access": "1h" }),
            "{json}"
        );
        round_trip(production.clone());

        let staging = DeclaredInstallation {
            name: InstallationName::new("staging"),
            channel: cp("beta"),
            waits: false,
            approvers: vec![],
            agents: AgentRules {
                policy: PromotionPolicy::Auto,
                approvers: vec![],
                access: None,
            },
            ..production.clone()
        };
        let json = serde_json::to_value(&staging).unwrap();
        assert_eq!(
            json["agents"],
            json!({ "policy": "auto", "approvers": [] }),
            "{json}"
        );
        assert!(json["agents"].get("access").is_none(), "{json}");
        round_trip(staging);

        let bare = json!({
            "name": "production",
            "channel": { "component": "control-plane", "name": "stable" },
            "waits": true,
            "approvers": ["@release"],
            "target": null,
        });
        let not = serde_json::from_value::<DeclaredInstallation>(bare).unwrap_err();
        assert!(not.to_string().contains("agents"), "{not}");
    }

    /// A keeping time's JSON is its seconds, a number, and whether it is the
    /// givens'.
    #[test]
    fn length_of_time_keeping_is_written_as_seconds() {
        let thirty_days = Keeping {
            seconds: 2_592_000,
            given: true,
        };
        assert_eq!(
            serde_json::to_value(thirty_days).unwrap(),
            json!({ "seconds": 2_592_000, "given": true })
        );
        round_trip(thirty_days);
    }

    /// An access is a length of time in whole minutes, from one to sixty,
    /// kept as written, and gives its minutes
    /// (a-yes-grants-temporary-access-for-one-task).
    #[test]
    fn length_of_time_access_gives_its_minutes() {
        for (text, minutes) in [
            ("30m", 30),
            ("60m", 60),
            ("1h", 60),
            ("120s", 2),
            ("3600s", 60),
        ] {
            let access = AccessTime::parse(text).unwrap();
            assert_eq!(access.as_str(), text);
            assert_eq!(access.minutes(), minutes, "{text}");
        }
    }

    /// Any other text is refused in words that name it and say what to
    /// write, and that a yes grants no more where it is past the hour.
    #[test]
    fn length_of_time_access_refused_says_what_to_write() {
        const RANGE: &str = "write a time from `1m` to `1h`";
        const PAST: &str = "write a time from `1m` to `1h`, since a yes grants temporary access \
                            for at most one hour";
        for (text, write) in [
            ("90s", "is not in whole minutes: write `1m` or `2m`"),
            ("1m30s", "is not in whole minutes: write `1m` or `2m`"),
            ("090s", "is not in whole minutes: write `1m` or `2m`"),
            (
                "90",
                "has no unit, and an access is in whole minutes: write `1m` or `2m`",
            ),
            ("60", "has no unit: write `60s` or `60m`"),
            ("2h", PAST),
            ("61m", PAST),
            ("1d", PAST),
            ("1h30m", PAST),
            ("9223372036854775807s", PAST),
            ("9223372036854775808s", PAST),
            ("1234567890123456789012345678901234567890m", PAST),
            ("1m9223372036854775808s", PAST),
            ("0m", RANGE),
            ("59s", RANGE),
            ("01m", "write `1m`"),
            ("", "write one such as `1h`"),
        ] {
            let said = AccessTime::parse(text).unwrap_err().to_string();
            assert!(said.starts_with(&format!("`{text}` ")), "{said}");
            assert!(said.ends_with(write), "{said}");
        }
        assert_eq!(AccessTime::new("90s").minutes(), 60);
    }

    /// `alpha/*` of `web`, which `branches` moves.
    fn alpha(branches: &str) -> ChannelPattern {
        ChannelPattern {
            component: Some(ComponentName::new("web")),
            name: "alpha/*".into(),
            branches: BranchPattern::new(branches),
        }
    }

    fn of(component: &str, name: &str) -> ChannelId {
        ChannelId::new(Some(ComponentName::new(component)), ChannelName::new(name))
    }

    // Requirement: A pattern makes a branch's own channel

    #[test]
    fn a_pattern_gives_each_branch_that_it_names_a_channel_of_its_own() {
        let own = |branches: &str, branch: &str| {
            let own = alpha(branches).own_of(&Branch::new(branch));
            own.unwrap()
        };
        assert_eq!(own("bolt/*", "bolt/x"), Some(of("web", "alpha/x")));
        assert_eq!(own("bolt/web/*", "bolt/web/x"), Some(of("web", "alpha/x")));
        for branch in ["main", "bolt", "bolt/", "bolts/x", "fix/bolt/x"] {
            assert_eq!(own("bolt/*", branch), None, "{branch}");
        }
        assert_eq!(own("bolt/web/*", "bolt/x"), None);
    }

    // Requirement: A branch whose name a shell could run gets no channel

    #[test]
    fn a_name_of_other_signs_than_the_allowed_ones_is_refused_and_never_cleaned() {
        let own = |branch: &str| alpha("bolt/*").own_of(&Branch::new(branch));
        for branch in [
            "bolt/x;id",
            "bolt/x$HOME",
            "bolt/x y",
            "bolt/../x",
            "bolt/x//y",
        ] {
            let answer = own(branch);
            assert!(matches!(answer, Err(SeamError::Refused(_))), "{answer:?}");
        }
        let plain = own("bolt/A.b_c-1/2").unwrap();
        assert_eq!(plain, Some(of("web", "alpha/A.b_c-1/2")));
        // Another's branch is none of the pattern's to refuse.
        assert_eq!(own("fix/x;id"), Ok(None));
    }

    #[test]
    fn a_pattern_makes_the_channels_under_its_name_and_never_itself() {
        let makes = |component: &str, name: &str| alpha("bolt/*").makes(&of(component, name));
        assert!(makes("web", "alpha/x"));
        for name in ["alpha/*", "alpha", "alpha/", "alphas/x", "beta"] {
            assert!(!makes("web", name), "{name}");
        }
        assert!(!makes("lib", "alpha/x"), "another component's");
    }
}
