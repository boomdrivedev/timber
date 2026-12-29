//! `timber publish` with no revision: a branch's newest landing published,
//! and then the policy's moves, which whatever starts a publish asks for by
//! one command
//! (a-publish-names-what-runs-it-as-an-apply-does,
//! mains-ci-job-runs-timber-follow-after-its-publish). In order: the newest
//! landing of the branch, read from the landing's source; the publish of its
//! commit; the policy's move on each version that the publish answered; and
//! the policy's move on the reports and the requirements of each component.
//!
//! Each is an act of its own, made at its own moment, answered and recorded
//! as it is where a caller asks it alone, so a publish still moves no channel
//! (publish-offers-only-what-the-verdicts-name-and-moves-nothing). Nothing
//! here reads what the policy binds a publish to, and nothing starts it but
//! its caller (the-core-starts-nothing-after-an-offer-or-a-landing).
//!
//! A clock starts it again at a commit that it published already. The publish
//! then ends where the first did, and a channel whose move failed is moved. A
//! channel that held the version and was moved from it since is left where it
//! is, so a second start undoes no person's move ([`follow_once`]).

use serde::{Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::{
    Act, Branch, ChannelId, ComponentName, Landing, Mark, Revision, Seam, SeamError, SeamResult,
    Seams, SignerId, Source, Version,
};

use crate::cause::Visibility;
use crate::follow::follow_once;
use crate::named::from_the_source;
use crate::{
    answer_json, declared, follow, publish, recorded, After, Ask, FollowAsk, FollowPublish,
    Follows, History, Landed, Publish, PublishFollowed, Published, Refusing, BOUND,
};

/// What a publish of a branch is asked: what [`Ask`] holds, but the revision,
/// which the landing gives, and the moment, which each act takes from its
/// caller ([`Caller::now`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseAsk {
    pub branch: Branch,
    /// The one component to publish and to move the channels of, or every one.
    pub component: Option<ComponentName>,
    pub signer: SignerId,
    pub store: Source,
    pub tree: String,
    pub drive: Option<String>,
    pub fresh_mark: Mark,
    pub visibility: SeamResult<Visibility>,
}

impl ReleaseAsk {
    fn at(&self, revision: Revision, at: u64) -> Ask {
        Ask {
            branch: self.branch.clone(),
            revision,
            component: self.component.clone(),
            signer: self.signer.clone(),
            store: self.store.clone(),
            tree: self.tree.clone(),
            at,
            drive: self.drive.clone(),
            fresh_mark: self.fresh_mark.clone(),
            visibility: self.visibility.clone(),
        }
    }
}

/// An act that a publish of a branch is about to make.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acting<'a> {
    Publish(&'a Revision),
    /// The policy's move of a component's channels, to a version, or on the
    /// reports and the requirements.
    Move {
        component: Option<&'a ComponentName>,
        version: Option<&'a Version>,
    },
}

/// What the caller of a publish of a branch gives each of its acts.
pub trait Caller {
    /// The moment of the next act, in seconds since the Unix epoch, so the
    /// core reads no clock.
    fn now(&self) -> u64;

    /// Asked before each act; a no is that act's answer.
    fn before(&self, act: Acting<'_>) -> SeamResult<()>;
}

/// What the policy's move came to: on a version, or on the reports and the
/// requirements.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Followed {
    Publish(PublishFollowed),
    Reports(Follows),
}

impl Followed {
    /// Each channel's answer, in the order they were made.
    pub fn channels(&self) -> &[(ChannelId, SeamResult<After>)] {
        match self {
            Followed::Publish(publish) => &publish.channels,
            Followed::Reports(reports) => &reports.channels,
        }
    }
}

/// One of the policy's moves after a publish: whose channels it was asked of,
/// the version where it was asked for one, and its answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Follow {
    /// None where the policy that declares them could not be read.
    pub component: Option<ComponentName>,
    pub version: Option<Version>,
    pub answer: SeamResult<Followed>,
}

/// A publish of a branch: the publish's answer, and each of the policy's
/// moves after it, in the order they were made; none where the publish was
/// refused whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Released {
    pub publish: SeamResult<Publish>,
    pub follow: Vec<Follow>,
}

impl Serialize for Released {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let follow: Vec<Value> = self
            .follow
            .iter()
            .map(|follow| {
                let mut value = answer_json(&follow.answer);
                if let Some(component) = &follow.component {
                    value["component"] = json!(component);
                }
                if let Some(version) = &follow.version {
                    value["version"] = json!(version);
                }
                value
            })
            .collect();
        json!({ "publish": answer_json(&self.publish), "follow": follow }).serialize(serializer)
    }
}

/// The commit that `branch`'s newest landing landed; absent, naming the
/// branch, where the landing has none, and unreadable in the landing's words
/// where it answers as last fetched, since a newer one may have landed.
fn newest(landing: &dyn Landing, branch: &Branch) -> SeamResult<Revision> {
    let answer = landing.newest()?;
    let what = || format!("the newest landing of {branch}");
    from_the_source(&answer.read, what)?;
    answer
        .landings
        .into_iter()
        .find(|landing| landing.branch == *branch)
        .map(|landing| landing.revision)
        .ok_or_else(|| SeamError::absent(&Source::new(Seam::Landing, BOUND), what()))
}

/// The newest landing of `ask`'s branch published, and then the policy's
/// moves, as this module says. A refusal of the whole publish makes no move,
/// and so does a head of the branch that has not landed, whose policy each
/// move would read (the-policy-is-read-from-a-landed-revision). A component
/// that is refused stops the moves of its own version alone, and no move's
/// answer stops the next.
pub fn run(seams: &Seams, history: &History, ask: &ReleaseAsk, caller: &dyn Caller) -> Released {
    let (landed, publish) = match published(seams, history, ask, caller) {
        Ok(answers) => answers,
        Err(not) => {
            return Released {
                publish: Err(not),
                follow: Vec::new(),
            }
        }
    };
    let follow = moves(seams, history, ask, caller, (&landed, &publish));
    Released {
        publish: Ok(publish),
        follow,
    }
}

/// The branch's landed head and the publish of its newest landing.
fn published(
    seams: &Seams,
    history: &History,
    ask: &ReleaseAsk,
    caller: &dyn Caller,
) -> SeamResult<(Landed, Publish)> {
    let revision = newest(seams.landing.as_ref(), &ask.branch)?;
    let head = history.head(&ask.branch)?;
    let landed = recorded(
        seams,
        Landed::check(seams.landing.as_ref(), &ask.branch, &head),
        Refusing {
            branch: Some(ask.branch.clone()),
            revision: Some(head.clone()),
            component: ask.component.clone(),
            ..Refusing::of(Act::Publish, caller.now())
        },
    )?;
    caller.before(Acting::Publish(&revision))?;
    let publish = publish(seams, history, &ask.at(revision, caller.now()))?;
    Ok((landed, publish))
}

/// The policy's move on each version that `publish` answered, and then on the
/// reports and the requirements of each component that the policy at `landed`
/// declares.
fn moves(
    seams: &Seams,
    history: &History,
    ask: &ReleaseAsk,
    caller: &dyn Caller,
    (landed, publish): (&Landed, &Publish),
) -> Vec<Follow> {
    let declared = declared(seams.policy.as_ref(), landed);
    let mut follow_all: Vec<Follow> = Vec::new();
    for (component, answer) in &publish.components {
        let version = match answer {
            Ok(Published::Version { version, .. }) => Some(version.clone()),
            // Its newest version, whose move may have failed.
            Ok(Published::Unchanged {
                last: Some(tag), ..
            }) => declared.as_ref().ok().and_then(|declared| {
                let of = declared.components.iter().find(|c| c.name == *component)?;
                tag.strip_prefix(&of.prefix).map(Version::new)
            }),
            Ok(Published::Unchanged { last: None, .. }) | Err(_) => None,
        };
        let Some(version) = version else {
            continue;
        };
        let acting = Acting::Move {
            component: Some(component),
            version: Some(&version),
        };
        let answer = caller.before(acting).and_then(|()| {
            follow_once(
                seams,
                history,
                &FollowPublish {
                    branch: ask.branch.clone(),
                    component: Some(component.clone()),
                    version: version.clone(),
                    signer: ask.signer.clone(),
                    at: caller.now(),
                },
            )
        });
        follow_all.push(Follow {
            component: Some(component.clone()),
            version: Some(version),
            answer: answer.map(Followed::Publish),
        });
    }

    // Each component by its name, since a move of several names one; and one
    // move that names none where they could not be read, which says why.
    let components: Vec<Option<ComponentName>> = match (&ask.component, &declared) {
        (Some(component), _) => vec![Some(component.clone())],
        (None, Ok(declared)) => {
            let names = declared.components.iter().map(|c| Some(c.name.clone()));
            names.collect()
        }
        (None, Err(_)) => vec![None],
    };
    follow_all.extend(components.into_iter().map(|component| {
        let acting = Acting::Move {
            component: component.as_ref(),
            version: None,
        };
        let answer = caller.before(acting).and_then(|()| {
            follow(
                seams,
                history,
                &FollowAsk {
                    branch: ask.branch.clone(),
                    component: component.clone(),
                    signer: ask.signer.clone(),
                    at: caller.now(),
                },
            )
        });
        Follow {
            component,
            version: None,
            answer: answer.map(Followed::Reports),
        }
    }));
    follow_all
}
