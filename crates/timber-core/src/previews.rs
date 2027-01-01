//! The open bolts that an apply by the default branch's policy is of, where the
//! installation follows a channel pattern: each branch that the pattern names,
//! that the repository still holds, and whose own channel holds a version of it
//! (each-bolt-moves-an-alpha-channel-of-its-own). One apply is made for each,
//! by that branch, as for a branch that is named: the default branch's policy
//! says where the preview goes ([`Governed`](crate::Governed)).

use timber_seams::{
    Branch, ChannelId, ChannelPattern, ComponentName, InstallationName, NewestLanding, Revision,
    Seam, SeamError, SeamResult, Seams, Source, Why, BOUND,
};

use crate::promotion::{head_move, held};
use crate::{History, Landed};

/// The previews of an installation that follows `pattern`, by their branches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Previews {
    pub pattern: ChannelPattern,
    /// Never empty.
    pub of: Vec<PreviewOf>,
    /// Each open branch that the pattern names and whose name gives no channel,
    /// with why: it has no preview, and stops no other's.
    pub unnamed: Vec<(Branch, SeamError)>,
}

/// One branch's preview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewOf {
    pub branch: Branch,
    /// The branch's own channel.
    pub channel: ChannelId,
    /// The revision of the version that the channel holds; none where the chain
    /// could not be read, which the branch's own apply tells.
    pub revision: Option<Revision>,
}

/// The pattern that an installation follows by the default branch's policy at its
/// newest landing, and the newest landing of each branch.
pub(crate) struct Followed {
    landed: Landed,
    landings: Vec<NewestLanding>,
    pub(crate) pattern: ChannelPattern,
}

/// What `installation` follows where `branch` is the default one and its policy has
/// it follow a pattern; none otherwise, as [`previews`] says.
pub(crate) fn pattern_followed(
    seams: &Seams,
    branch: &Branch,
    component: Option<&ComponentName>,
    installation: &InstallationName,
) -> Option<Followed> {
    let (landing, policy) = (seams.landing.as_ref(), seams.policy.as_ref());
    if landing.default_branch().ok()? != *branch {
        return None;
    }
    let newest = landing.newest().ok()?;
    if newest.read.away().is_some() {
        return None;
    }
    let head = newest.landings.iter().find(|l| l.branch == *branch)?;
    let landed = Landed::check(landing, branch, &head.revision).ok()?;

    let declared = policy.installations(landed.revision()).ok()?;
    let mut asked = declared.iter().filter(|it| {
        it.name == *installation && component.is_none_or(|c| it.channel.component_name() == *c)
    });
    let (Some(asked), None) = (asked.next(), asked.next()) else {
        return None;
    };
    let patterns = policy.channels(landed.revision()).ok()?.patterns;
    let pattern = patterns
        .into_iter()
        .find(|pattern| pattern.followed() == asked.channel)?;
    Some(Followed {
        landed,
        landings: newest.landings,
        pattern,
    })
}

/// The revision of the version that `channel` holds, none where it holds none.
fn at_head(seams: &Seams, channel: &ChannelId) -> SeamResult<Option<Revision>> {
    let chain = held(seams.drive_store.as_ref(), channel)?;
    Ok(head_move(channel, &chain)?.map(|head| head.revision))
}

/// The preview of `branch`, whose own channel `channel` is.
pub(crate) fn of_the_channel(seams: &Seams, branch: Branch, channel: ChannelId) -> PreviewOf {
    PreviewOf {
        revision: at_head(seams, &channel).ok().flatten(),
        branch,
        channel,
    }
}

/// The previews that an apply of `installation` by `branch` is of. None where
/// the apply is of that one installation, and its own answer stands: another
/// branch than the default one, an installation that follows no pattern or that
/// the policy does not name alone, and a policy or a remote that does not
/// answer. Absent, naming the pattern, where no open branch has a version, so
/// that an apply which put nothing out never reads as one that did.
pub fn previews(
    seams: &Seams,
    history: &History,
    branch: &Branch,
    component: Option<&ComponentName>,
    installation: &InstallationName,
) -> Option<SeamResult<Previews>> {
    let Followed {
        landed,
        landings,
        pattern,
    } = pattern_followed(seams, branch, component, installation)?;
    if let Err(not) = crate::carry::hand_known_roots(seams, history, &landed) {
        return Some(Err(not));
    }
    // A branch whose name gives no channel has no version on one, so it stops no
    // other's preview; it is told beside them.
    let mut unnamed = Vec::new();
    let of: Vec<PreviewOf> = landings
        .iter()
        .filter_map(|landing| {
            let channel = match pattern.own_of(&landing.branch) {
                Ok(own) => own?,
                Err(not) => {
                    unnamed.push((landing.branch.clone(), not));
                    return None;
                }
            };
            let revision = match at_head(seams, &channel) {
                Ok(head) => Some(head?),
                Err(_) => None,
            };
            // A branch made anew under a deleted one's name has no version yet,
            // though the channel holds the last one's.
            let anothers = revision.as_ref().is_some_and(|revision| {
                let landed = Landed::check(seams.landing.as_ref(), &landing.branch, revision);
                matches!(landed, Err(SeamError::Refused(not)) if matches!(not.why, Why::NotLanded { .. }))
            });
            (!anothers).then(|| PreviewOf {
                branch: landing.branch.clone(),
                channel,
                revision,
            })
        })
        .collect();
    if of.is_empty() {
        if let Some((_, not)) = unnamed.into_iter().next() {
            return Some(Err(not));
        }
        let what = format!(
            "a channel of {}, which installation {installation} follows: no branch of {} that \
             the repository holds has a version, so nothing was put out",
            pattern.name,
            pattern.branches.as_str()
        );
        let policy = Source::new(Seam::Policy, BOUND);
        return Some(Err(SeamError::absent(&policy, what)));
    }
    Some(Ok(Previews {
        pattern,
        of,
        unnamed,
    }))
}
