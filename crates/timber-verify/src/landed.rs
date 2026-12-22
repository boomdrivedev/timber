//! A revision its branch has landed: the one value every read of the
//! repository at a revision takes, so nothing is read at a revision the
//! branch has not landed
//! (publish-refuses-a-revision-that-has-not-landed,
//! the-policy-is-read-from-a-landed-revision), and how the landing read
//! it.

use timber_seams::{
    Audience, Branch, ChannelName, Component, ComponentName, Declarations, DeclaredChannel,
    IsLanded, Landing, Policy, PolicyChannels, Read, Required, Revision, Seam, SeamError,
    SeamResult, Source, Why, BOUND,
};

/// A revision `branch` has landed. Only a yes makes one: the landing
/// seam's, or, where a check has no repository, the governed branch's own
/// workflow's in a policy record that counted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Landed {
    branch: Branch,
    revision: Revision,
    read: Read,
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
            IsLanded { landed: true, read } => Ok(Landed {
                branch: branch.clone(),
                revision: revision.clone(),
                read,
            }),
            IsLanded {
                landed: false,
                read: Read::Source,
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
                read: Read::Kept { at, said },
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
    pub(crate) fn recorded(branch: &Branch, revision: &Revision) -> Landed {
        Landed {
            branch: branch.clone(),
            revision: revision.clone(),
            read: Read::Source,
        }
    }

    pub fn branch(&self) -> &Branch {
        &self.branch
    }

    pub fn revision(&self) -> &Revision {
        &self.revision
    }

    /// How the landing read the revision as landed: from itself, or from
    /// the host's copy as last fetched.
    pub fn read(&self) -> &Read {
        &self.read
    }
}

/// What `audience` requires at the landed revision, as the policy seam
/// answers it (the-policy-is-read-from-a-landed-revision).
pub fn policy_at(
    policy: &dyn Policy,
    landed: &Landed,
    audience: &Audience,
) -> SeamResult<Required> {
    policy.policy_for(&landed.revision, audience)
}

/// The whole channels answer at the landed revision, the channels in
/// force and the givens held off apart from them, as the policy seam
/// answers it (the-policy-is-read-from-a-landed-revision,
/// a-channel-is-its-component-and-its-name).
pub fn policy_channels_at(policy: &dyn Policy, landed: &Landed) -> SeamResult<PolicyChannels> {
    policy.channels(&landed.revision)
}

/// The channels in force at the landed revision, as the policy seam
/// answers them; never a given held off
/// (the-policy-is-read-from-a-landed-revision,
/// a-channel-is-its-component-and-its-name).
pub fn channels_at(policy: &dyn Policy, landed: &Landed) -> SeamResult<Vec<DeclaredChannel>> {
    policy_channels_at(policy, landed).map(|channels| channels.in_force)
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
    use timber_seams::{ChannelId, PromotionPolicy};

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
                bound_to: None,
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
}
