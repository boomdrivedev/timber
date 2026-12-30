//! A revision its branch has landed: the one value every read of the
//! repository at a revision takes, so nothing is read at a revision the
//! branch has not landed
//! (publish-refuses-a-revision-that-has-not-landed,
//! the-policy-is-read-from-a-landed-revision), and how the landing read
//! it. A landed revision's landing may name the revision whose gate
//! judged it, its judging revision, which the branch need not have
//! landed: [`Judging`] is what a read there takes, and only a [`Landed`]
//! makes one, so the repository is read at a revision the branch landed
//! or one that a landed revision names, and at no other.

use timber_seams::{
    Audience, Branch, ChannelId, ChannelName, ChannelPattern, Component, ComponentName,
    Declarations, DeclaredChannel, IsLanded, LandedResult, LandedResults, Landing, Policy,
    PolicyChannels, Read, Required, Revision, Seam, SeamError, SeamResult, SignerId, Source,
    UnknownKey, Why, BOUND,
};

/// A revision the repository may be read at, on its branch: one the
/// branch landed ([`Landed`]), or the one whose gate judged such a landing
/// ([`Judging`]).
pub trait At {
    fn branch(&self) -> &Branch;
    fn revision(&self) -> &Revision;
}

/// A revision `branch` has landed, with the judging revision its landing
/// names. Only a yes makes one: the landing seam's, or, where a check has
/// no repository, the governed branch's own workflow's in a policy record
/// that counted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Landed {
    branch: Branch,
    revision: Revision,
    judging: Option<Revision>,
    /// Whether the landing itself said so, and no policy record in its place.
    asked: bool,
    read: Read,
    /// The signers by a key whose word a reader takes for the landing of what
    /// they signed; none but in the reading of a proof.
    vouched: Vec<SignerId>,
}

impl Landed {
    /// `revision` as landed on `branch`, asked of the landing seam;
    /// refused [`Why::NotLanded`] naming both when the branch has not
    /// landed it (publish-refuses-a-revision-that-has-not-landed), and
    /// the landing's own answer when it cannot say. A yes read from the
    /// host's copy as last fetched is a yes, since a branch only moves
    /// forward; a no read from it is refused [`Why::NotLandedAsFetched`]
    /// naming when the copy was fetched, with the remote's words, so it
    /// is asked again once the remote answers
    /// (absent-refused-and-unreadable-are-three-answers).
    pub fn check(
        landing: &dyn Landing,
        branch: &Branch,
        revision: &Revision,
    ) -> SeamResult<Landed> {
        let source = Source::new(Seam::Landing, BOUND);
        match landing.landed(branch, revision)? {
            IsLanded {
                landed: true,
                judging,
                read,
            } => Ok(Landed {
                branch: branch.clone(),
                revision: revision.clone(),
                judging,
                asked: true,
                read,
                vouched: Vec::new(),
            }),
            IsLanded {
                landed: false,
                read: Read::Source,
                ..
            } => Err(SeamError::refused(
                &source,
                Why::NotLanded {
                    branch: branch.clone(),
                    revision: revision.clone(),
                },
                None,
            )),
            IsLanded {
                landed: false,
                read: Read::Kept { at, said } | Read::Merged { at, said },
                ..
            } => Err(SeamError::refused(
                &source,
                Why::NotLandedAsFetched {
                    branch: branch.clone(),
                    revision: revision.clone(),
                    fetched: at,
                },
                Some(said),
            )),
        }
    }

    /// `revision` as landed on `branch`, as a policy record that counted
    /// says it: signed by the timber workflow in a run on `branch`, which
    /// records a policy only once it landed
    /// (a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it).
    /// A record names no judging revision and no signed result, so this
    /// names none of the first and says that the second is not known.
    pub(crate) fn recorded(branch: &Branch, revision: &Revision) -> Landed {
        Landed {
            branch: branch.clone(),
            revision: revision.clone(),
            judging: None,
            asked: false,
            read: Read::Source,
            vouched: Vec::new(),
        }
    }

    /// This, where the reader's own policy takes the word of each of `signers`
    /// that a version was built from a commit merged into the branch
    /// (what-a-proofs-reader-says-for-itself).
    pub(crate) fn by_the_word_of(self, signers: Vec<SignerId>) -> Landed {
        Landed {
            vouched: signers,
            ..self
        }
    }

    /// The signers by a key whose word is taken for a landing.
    pub(crate) fn vouched(&self) -> &[SignerId] {
        &self.vouched
    }

    pub fn branch(&self) -> &Branch {
        &self.branch
    }

    pub fn revision(&self) -> &Revision {
        &self.revision
    }

    /// Whether the landing itself said that the revision landed, and no
    /// policy record in its place.
    pub fn is_asked(&self) -> bool {
        self.asked
    }

    /// The signed results that the landing commit names, asked of `landing`
    /// and empty where it names none; none where no landing said that the
    /// revision landed, as where a policy record says it, so what the commit
    /// names is not known. A line that cannot be read is the answer: it is
    /// never a commit that names no result
    /// (absent-refused-and-unreadable-are-three-answers).
    pub fn results(&self, landing: &dyn Landing) -> SeamResult<Option<Vec<LandedResult>>> {
        if !self.asked {
            return Ok(None);
        }
        match landing.results_of(&self.revision, None)? {
            LandedResults::Named(named) => Ok(Some(named)),
            LandedResults::Unread { why, .. } => Err(why),
            LandedResults::Before
            | LandedResults::Silent { .. }
            | LandedResults::OfOthers
            | LandedResults::LaterEntry { .. } => Ok(Some(Vec::new())),
        }
    }

    /// How the landing read the revision as landed: from itself, or from
    /// the host's copy as last fetched.
    pub fn read(&self) -> &Read {
        &self.read
    }

    /// The revision whose gate judged this landing, as its landing names
    /// it, or this revision itself where its landing names none
    /// (the-policy-is-read-from-a-landed-revision).
    pub fn judging(&self) -> Judging {
        Judging {
            branch: self.branch.clone(),
            landed: self.revision.clone(),
            named: self.judging.clone(),
        }
    }
}

impl At for Landed {
    fn branch(&self) -> &Branch {
        &self.branch
    }

    fn revision(&self) -> &Revision {
        &self.revision
    }
}

/// The judging revision of a landed revision: the one whose gate judged
/// its landing, whose declarations and layout policy the landing is
/// published under (the-policy-is-read-from-a-landed-revision). Only
/// [`Landed::judging`] makes one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judging {
    branch: Branch,
    landed: Revision,
    named: Option<Revision>,
}

impl Judging {
    /// The landed revision whose judging revision this is.
    pub fn landed(&self) -> &Revision {
        &self.landed
    }

    /// Whether the landing named the judging revision; where it named
    /// none, the judging revision is the landed one.
    pub fn named(&self) -> bool {
        self.named.is_some()
    }
}

impl At for Judging {
    fn branch(&self) -> &Branch {
        &self.branch
    }

    fn revision(&self) -> &Revision {
        self.named.as_ref().unwrap_or(&self.landed)
    }
}

/// The policy that a read at `revision` takes, `head` its branch's landed
/// head: the one in force at the head, and an older revision's anywhere
/// else, the judging revision of a landing below the head's among them,
/// which reads without the keys that timber does not know and answers them
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
pub fn as_of<'a>(
    policy: &'a dyn Policy,
    head: &Revision,
    revision: &Revision,
) -> Box<dyn Policy + 'a> {
    if revision == head {
        Box::new(policy)
    } else {
        policy.older()
    }
}

/// `more` added to `keys`, each key of a revision once.
pub fn also(keys: &mut Vec<UnknownKey>, more: Vec<UnknownKey>) {
    for key in more {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
}

/// What `audience` requires at `at`, a landed revision or the judging
/// revision of one, as the policy seam
/// answers it (the-policy-is-read-from-a-landed-revision).
pub fn policy_at(policy: &dyn Policy, at: &dyn At, audience: &Audience) -> SeamResult<Required> {
    policy.policy_for(at.revision(), audience)
}

/// The whole channels answer at `at`, the channels in
/// force and the givens held off apart from them, as the policy seam
/// answers it (the-policy-is-read-from-a-landed-revision,
/// a-channel-is-its-component-and-its-name); and in force beside them the own
/// channel that each pattern gives the branch, where no table of the file
/// declares it, which no file has to name
/// (each-bolt-moves-an-alpha-channel-of-its-own). Refused where the branch's name
/// gives none ([`ChannelPattern::own_of`]).
pub fn policy_channels_at(policy: &dyn Policy, at: &dyn At) -> SeamResult<PolicyChannels> {
    let mut channels = policy.channels(at.revision())?;
    let own_of = |pattern: &ChannelPattern| pattern.own_of(at.branch()).transpose();
    let own: Vec<ChannelId> = channels
        .patterns
        .iter()
        .filter_map(own_of)
        .collect::<SeamResult<_>>()?;
    for own in own {
        let place = channels.in_force.binary_search_by(|c| c.channel.cmp(&own));
        if let Err(place) = place {
            channels.in_force.insert(place, ChannelPattern::made(own));
        }
    }
    Ok(channels)
}

/// The channels in force at `at` ([`policy_channels_at`]); never a given held off
/// (the-policy-is-read-from-a-landed-revision,
/// a-channel-is-its-component-and-its-name).
pub fn channels_at(policy: &dyn Policy, at: &dyn At) -> SeamResult<Vec<DeclaredChannel>> {
    policy_channels_at(policy, at).map(|channels| channels.in_force)
}

/// The channel named `name` of `component` as the policy lists it at
/// `landed`; absent naming both where it lists none
/// (a-channel-is-its-component-and-its-name).
pub fn listed(
    policy: &dyn Policy,
    landed: &Landed,
    name: &ChannelName,
    component: &ComponentName,
) -> SeamResult<DeclaredChannel> {
    channels_at(policy, landed)?
        .into_iter()
        .find(|c| c.channel.name == *name && c.channel.component_name() == *component)
        .ok_or_else(|| {
            SeamError::absent(
                &Source::new(Seam::Policy, BOUND),
                format!("channel {name} of {component} at {}", landed.revision()),
            )
        })
}

/// The component `named`, or the only one `declared` holds at `head`;
/// absent from `source` naming it where none is so named, and refused
/// [`Why::WhichComponent`] where several are declared and none named
/// (a-version-belongs-to-a-declared-component).
pub fn chosen<'d>(
    source: &Source,
    declared: &'d Declarations,
    named: Option<&ComponentName>,
    head: &Revision,
) -> SeamResult<&'d Component> {
    match named {
        Some(name) => declared
            .components
            .iter()
            .find(|c| c.name == *name)
            .ok_or_else(|| {
                SeamError::absent(source, format!("component {name} in the policy at {head}"))
            }),
        None => match declared.components.as_slice() {
            [one] => Ok(one),
            several => Err(SeamError::refused(
                source,
                Why::WhichComponent {
                    declared: several.iter().map(|c| c.name.clone()).collect(),
                },
                None,
            )),
        },
    }
}

#[cfg(test)]
mod tests {
    use timber_fakes::{FakeLanding, FakePolicy};
    use timber_seams::{Approvers, BranchPattern, PromotionPolicy};

    use super::*;

    #[test]
    fn the_channels_in_force_never_carry_a_held_given() {
        let (landing, policy) = (FakeLanding::new(), FakePolicy::new());
        let (main, rev) = (Branch::new("main"), Revision::new("4f2a9c1"));
        landing.land(&main, &rev);
        let canary = ChannelId::new(None, ChannelName::new("canary"));
        policy.holds(
            DeclaredChannel {
                channel: canary.clone(),
                policy: PromotionPolicy::Manual,
                promotes_from: None,
                after: vec![],
                soak_time: None,
                prereleases: false,
                followers_see: vec![],
            },
            "[channels.canary]",
        );

        let landed = Landed::check(&landing, &main, &rev).unwrap();
        let whole = policy_channels_at(&policy, &landed).unwrap();
        assert_eq!(whole.held.len(), 1);
        assert_eq!(whole.held[0].channel.channel, canary);
        assert_eq!(channels_at(&policy, &landed), Ok(vec![]));
    }

    // Requirement: A pattern makes a branch's own channel

    /// The channels in force for `branch` at a revision whose file declares
    /// `alpha/*`, moved by `bolt/*`, and nothing else but what `script` adds.
    fn in_force(branch: &str, script: impl Fn(&FakePolicy)) -> Vec<DeclaredChannel> {
        let (landing, policy) = (FakeLanding::new(), FakePolicy::new());
        let (branch, revision) = (Branch::new(branch), Revision::new("4f2a9c1"));
        landing.land(&branch, &revision);
        policy.pattern(ChannelPattern {
            component: None,
            name: "alpha/*".into(),
            branches: BranchPattern::new("bolt/*"),
        });
        script(&policy);
        let landed = Landed::check(&landing, &branch, &revision).unwrap();
        channels_at(&policy, &landed).unwrap()
    }

    #[test]
    fn a_branch_that_a_pattern_names_has_its_own_channel_in_force_and_no_other() {
        let own = ChannelId::new(None, ChannelName::new("alpha/x"));
        let made = ChannelPattern::made(own);
        assert!(made.moves_on_publish() && made.prereleases);
        assert_eq!(in_force("bolt/x", |_| {}), [made]);
        assert_eq!(in_force("main", |_| {}), []);
    }

    /// A table that writes the channel by hand says how it moves.
    #[test]
    fn a_channel_that_the_file_declares_is_listed_once_as_declared() {
        let own = ChannelId::new(None, ChannelName::new("alpha/x"));
        let listed = in_force("bolt/x", |policy| {
            let required = Required::Channel {
                claims: vec![],
                promotes_from: None,
                promoted_by: vec![],
                approvers: Approvers::NoneNamed(vec![]),
            };
            policy.require(Audience::Channel(own.clone()), required);
        });
        assert_eq!(listed.len(), 1, "{listed:?}");
        assert_eq!(listed[0].policy, PromotionPolicy::Manual);
    }

    /// The judging revision of `7b0e3d9` landed on `main`, its landing
    /// naming `judging`.
    fn judged(judging: Option<&str>) -> Judging {
        let landing = FakeLanding::new();
        let (main, landed) = (Branch::new("main"), Revision::new("7b0e3d9"));
        match judging {
            Some(judging) => landing.land_judged(&main, &landed, &Revision::new(judging)),
            None => landing.land(&main, &landed),
        }
        let judging = Landed::check(&landing, &main, &landed).unwrap().judging();
        assert_eq!((judging.branch(), judging.landed()), (&main, &landed));
        judging
    }

    #[test]
    fn a_landed_revision_is_judged_at_the_revision_its_landing_names() {
        let judging = judged(Some("4f2a9c1"));
        assert_eq!(judging.revision(), &Revision::new("4f2a9c1"));
        assert!(judging.named());
    }

    #[test]
    fn a_landing_that_names_none_is_judged_at_its_own_revision() {
        let judging = judged(None);
        assert_eq!(judging.revision(), &Revision::new("7b0e3d9"));
        assert!(!judging.named());
    }
}
