//! The open bolts that an apply by the default branch's policy is of, where the
//! installation follows a channel pattern: each branch that the pattern names,
//! that the repository still holds, and whose own channel holds a version
//! (each-bolt-moves-an-alpha-channel-of-its-own). One apply is made for each,
//! by that branch, as for a branch that is named: the default branch's policy
//! says where the preview goes ([`Governed`](crate::Governed)).

use timber_seams::{
    Branch, ChannelId, ChannelPattern, ComponentName, InstallationName, Seam, SeamError,
    SeamResult, Seams, Source, BOUND,
};

use crate::promotion::held;
use crate::{History, Landed};

/// The previews of an installation that follows `pattern`, by their branches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Previews {
    pub pattern: ChannelPattern,
    /// Never empty.
    pub of: Vec<PreviewOf>,
}

/// One branch's preview: the branch, and its own channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewOf {
    pub branch: Branch,
    pub channel: ChannelId,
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

    if let Err(not) = crate::carry::hand_known_roots(seams, history, &landed) {
        return Some(Err(not));
    }
    // A branch whose name gives no channel has no version on one, so it stops no
    // other's preview; it is told where no other has one.
    let mut unnamed = None;
    let of: Vec<PreviewOf> = newest
        .landings
        .iter()
        .filter_map(|landing| {
            let channel = match pattern.own_of(&landing.branch) {
                Ok(own) => own?,
                Err(not) => {
                    unnamed.get_or_insert(not);
                    return None;
                }
            };
            // A chain that cannot be read is told by that branch's own apply.
            let chain = held(seams.drive_store.as_ref(), &channel);
            let moved = chain.map_or(true, |chain| !chain.is_empty());
            moved.then(|| PreviewOf {
                branch: landing.branch.clone(),
                channel,
            })
        })
        .collect();
    if let (true, Some(not)) = (of.is_empty(), unnamed) {
        return Some(Err(not));
    }
    if of.is_empty() {
        let what = format!(
            "a channel of {}, which installation {installation} follows: no branch of {} that \
             the repository holds has a version, so nothing was put out",
            pattern.name,
            pattern.branches.as_str()
        );
        let policy = Source::new(Seam::Policy, BOUND);
        return Some(Err(SeamError::absent(&policy, what)));
    }
    Some(Ok(Previews { pattern, of }))
}
