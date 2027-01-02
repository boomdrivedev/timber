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
//! Each move is judged by the policy of that newest landing, whatever the
//! checkout's own branch holds: a checkout that is behind it would else move a
//! channel by a policy that was tightened since
//! (the-policy-is-read-from-a-landed-revision). Where the landing answers as
//! last fetched, or answers a landing that lacks what the checkout's branch
//! landed, which landing is the newest is not known, and nothing is published
//! or moved.
//!
//! A clock starts it again at a commit that it published already. The publish
//! then ends where the first did, and a channel whose move failed is moved. A
//! channel that held the version and was moved from it since is left where it
//! is, so a second start undoes no person's move ([`follow_once`]).

use serde::{Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::{
    printable, Act, Branch, ChannelId, ComponentName, Landing, Mark, Newest, ProvenAt, Refusal,
    Revision, Seam, SeamError, SeamResult, Seams, SignerId, Source, Version, Why,
};

use crate::after::follow_at;
use crate::cause::Visibility;
use crate::follow::follow_once;
use crate::named::as_last_fetched;
use crate::{
    answer_json, declared, publish, recorded, After, Ask, FollowAsk, FollowPublish, Follows,
    History, Landed, Publish, PublishFollowed, Published, Refusing, BOUND,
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
    /// reports and the requirements, under the policy at `policy_at`, the
    /// branch's newest landing.
    Move {
        policy_at: &'a Revision,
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

/// The words of an act that needs a branch's newest landing, where that landing
/// can't be known.
pub struct Stops {
    /// What is not done until the landing's remote answers.
    nothing: &'static str,
    /// The act to start again.
    again: &'static str,
}

const PUBLISH: Stops = Stops {
    nothing: "nothing is published or moved",
    again: "the publish",
};

pub(crate) const PRUNE: Stops = Stops {
    nothing: "nothing is removed",
    again: "the prune",
};

pub(crate) const APPLY: Stops = Stops {
    nothing: "nothing is applied",
    again: "the apply",
};

/// A move of a channel.
pub const MOVE: Stops = Stops {
    nothing: "nothing is moved",
    again: "the move",
};

/// The revision that a refusal of an act names: the one that its policy was
/// read at, and where that could not be read, the checkout's own head.
pub(crate) fn judged_at(
    newest: &SeamResult<Landed>,
    history: &History,
    branch: &Branch,
) -> Option<Revision> {
    match newest {
        Ok(landed) => Some(landed.revision().clone()),
        Err(_) => history.head(branch).ok(),
    }
}

/// The commit that `branch`'s newest landing landed; absent, naming the
/// branch, where the landing has none, and unreadable in the landing's words
/// where it answers as last fetched, since a newer one may have landed.
fn newest(landing: &dyn Landing, branch: &Branch, stops: &Stops) -> SeamResult<Revision> {
    let answer = landing.newest()?;
    if let Some(away) = answer.read.away() {
        return Err(not_known(away, branch, stops));
    }
    landed_last(answer, branch)
}

/// The answer of an act that stops where the landing answers from a copy, as
/// `away` says with the remote's words: a newer one may have landed.
fn not_known(away: (ProvenAt, &str), branch: &Branch, stops: &Stops) -> SeamError {
    let mut not = as_last_fetched(&newest_of(branch), away);
    if let SeamError::Unreadable(unread) = &mut not {
        unread.what.push_str(&format!(
            ": a newer one may have landed, whose policy is not known here, so {} until the \
             landing's remote answers",
            stops.nothing
        ));
    }
    not
}

fn newest_of(branch: &Branch) -> String {
    format!("the newest landing of {branch}")
}

/// The commit that `branch`'s newest landing landed, as `answer` gives it;
/// absent, naming the branch, where it gives none.
fn landed_last(answer: Newest, branch: &Branch) -> SeamResult<Revision> {
    let mut landings = answer.landings.into_iter();
    landings
        .find(|landing| landing.branch == *branch)
        .map(|landing| landing.revision)
        .ok_or_else(|| SeamError::absent(&Source::new(Seam::Landing, BOUND), newest_of(branch)))
}

/// A policy read while the landing's remote does not answer: the landed
/// revision that it is from, the moment that proves how new that is, and the
/// remote's own words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AsOf {
    pub revision: Revision,
    pub when: ProvenAt,
    pub said: String,
    /// The newer landing that the remote named before it stopped answering, and
    /// that this host could not read; none where it named none, though one may
    /// have merged since.
    pub newer: Option<Revision>,
}

impl AsOf {
    /// The two lines that say so, `shown` a moment as the reader is shown one:
    /// the remote's words, on their one line, and where the policy and the
    /// roots that the repository was published under are from.
    pub fn lines(&self, shown: impl Fn(u64) -> String) -> [String; 2] {
        let said: Vec<String> = self
            .said
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(printable)
            .collect();
        let said = match said.is_empty() {
            true => "the landing's remote does not answer".into(),
            false => said.join(" "),
        };
        let when = match self.when {
            ProvenAt::Read(at) => format!("read {}", shown(at)),
            ProvenAt::Merged(at) => format!("merged {}", shown(at)),
        };
        let newer = match &self.newer {
            Some(newer) => format!("A newer one has merged, {newer}, and could not be read."),
            None => "A newer one may have merged.".into(),
        };
        let policy = format!(
            "The policy and its roots are from {}, {when}. {newer}",
            self.revision
        );
        [said, policy]
    }
}

/// The newest landing of a branch that is known here, and, where the landing's
/// remote does not answer, as of when. Without that the landing was read from
/// its source.
#[derive(Clone, Debug)]
pub struct NewestKnown {
    pub landed: Landed,
    pub as_of: Option<AsOf>,
}

/// The landing's remote not answering: its own words, and the answer of an act
/// that does not go on without it.
struct Away {
    said: String,
    not: SeamError,
    /// The newest landing, where the remote named it before.
    named: Option<Revision>,
}

/// The newest landing of `branch` as [`newest_landed`] reads it, but where the
/// landing's remote does not answer, the newest that this host has read from it
/// ([`Landing::last_read`]), with its moment and the remote's words: for an act
/// that goes on and says so. The checkout's own branch is then not read, since
/// it can hold a commit that never landed. `stops` names the act in a refusal.
pub fn newest_known(
    seams: &Seams,
    history: &History,
    branch: &Branch,
    stops: &Stops,
) -> SeamResult<NewestKnown> {
    let away = match newest_asked(seams, history, branch, stops)? {
        Ok(landed) => {
            return Ok(NewestKnown {
                landed,
                as_of: None,
            })
        }
        Err(away) => away,
    };
    let landing = seams.landing.as_ref();
    let last = match landing.last_read(branch) {
        Ok(last) => last,
        Err(SeamError::Absent(_)) => return Err(away.not),
        Err(not) => return Err(not),
    };
    // One that the last read holds is no newer: the remote went back to it.
    let newer = away
        .named
        .filter(|named| !matches!(history.reaches(&last.revision, named), Ok(true)));
    Ok(NewestKnown {
        landed: Landed::check(landing, branch, &last.revision)?,
        as_of: Some(AsOf {
            revision: last.revision,
            when: last.when,
            said: away.said,
            newer,
        }),
    })
}

/// The newest landing of `branch`, as an apply reads it: asked of the landing's
/// source, since the checkout's own branch can be behind what another clone
/// landed, and brought into the checkout where it is not held yet. The
/// checkout's own head must have landed too, and the newest landing hold it.
///
/// Unreadable in the landing's words where its remote does not answer, and
/// refused where the newest landing lacks the checkout's own, since which policy
/// is the newest is then not known
/// (the-policy-is-read-from-a-landed-revision).
pub fn newest_landed(seams: &Seams, history: &History, branch: &Branch) -> SeamResult<Landed> {
    newest_asked(seams, history, branch, &APPLY)?.map_err(|away| away.not)
}

/// The newest landing of `branch`, another than the one that an act goes by,
/// `stops` naming the act; as last read where the landing's remote does not
/// answer and `as_read` has the act go on so. The checkout need not hold the
/// branch.
pub(crate) fn newest_elsewhere(
    landing: &dyn Landing,
    branch: &Branch,
    stops: &Stops,
    as_read: bool,
) -> SeamResult<Landed> {
    let not = match landing.newest() {
        Ok(answer) => match answer.read.away() {
            Some(away) => not_known(away, branch, stops),
            None => {
                let newest = landed_last(answer, branch)?;
                match landed_now(landing, branch, &newest, stops)? {
                    Ok(landed) => return Ok(landed),
                    Err(away) => away.not,
                }
            }
        },
        Err(not @ SeamError::Unreadable(_)) => not,
        Err(not) => return Err(not),
    };
    if !as_read {
        return Err(not);
    }
    match landing.last_read(branch) {
        Ok(last) => Landed::check(landing, branch, &last.revision),
        Err(SeamError::Absent(_)) => Err(not),
        Err(other) => Err(other),
    }
}

/// [`newest_landed`] for the act that `stops` names, the remote not answering
/// apart from every other answer.
fn newest_asked(
    seams: &Seams,
    history: &History,
    branch: &Branch,
    stops: &Stops,
) -> SeamResult<Result<Landed, Away>> {
    let landing = seams.landing.as_ref();
    // Read before the landing is asked, so the newest landing holds it.
    let head = history.head(branch);
    let answer = match landing.newest() {
        Ok(answer) => answer,
        Err(SeamError::Unreadable(unread)) => {
            return Ok(Err(Away {
                said: unread.said.clone().unwrap_or_default(),
                not: SeamError::Unreadable(unread),
                named: None,
            }))
        }
        Err(not) => return Err(not),
    };
    if let Some(away) = answer.read.away() {
        return Ok(Err(Away {
            said: away.1.into(),
            not: not_known(away, branch, stops),
            named: None,
        }));
    }
    let head = head?;
    let newest = landed_last(answer, branch)?;
    let named = |away| Away {
        named: Some(newest.clone()),
        ..away
    };
    let landed = match landed_now(landing, branch, &newest, stops)? {
        Ok(landed) => landed,
        Err(away) => return Ok(Err(named(away))),
    };
    if head != newest {
        if let Err(away) = landed_now(landing, branch, &head, stops)? {
            return Ok(Err(named(away)));
        }
        if !history.reaches(&newest, &head)? {
            return Err(not_held(branch, &head, &newest, stops.again));
        }
    }
    Ok(Ok(landed))
}

/// `revision` as landed on `branch`, read from the landing's source: asked once
/// more where the landing answers as last fetched, since its remote answered
/// just before, and what an act reads beside a landing as last fetched is as
/// last read too.
fn landed_now(
    landing: &dyn Landing,
    branch: &Branch,
    revision: &Revision,
    stops: &Stops,
) -> SeamResult<Result<Landed, Away>> {
    let mut again = true;
    loop {
        let (when, said) = match Landed::check(landing, branch, revision) {
            Ok(landed) => match landed.read().away() {
                None => return Ok(Ok(landed)),
                Some((when, said)) => (when, said.to_string()),
            },
            Err(SeamError::Refused(Refusal {
                why: Why::NotLandedAsFetched { fetched, .. },
                said,
                ..
            })) => (ProvenAt::Read(fetched), said.unwrap_or_default()),
            Err(not) => return Err(not),
        };
        if !again {
            return Ok(Err(Away {
                not: not_known((when, &said), branch, stops),
                said,
                named: None,
            }));
        }
        again = false;
    }
}

/// The newest landing of `ask`'s branch published, and then the policy's
/// moves, as this module says. A refusal of the whole publish makes no move,
/// and so does a checkout whose head of the branch has not landed, or that the
/// newest landing does not hold. A component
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

/// The branch's newest landing, whose policy each move is made by, and its
/// publish. The checkout's own head of the branch is read before the landing is
/// asked, so the newest landing holds each one that the checkout held then.
fn published(
    seams: &Seams,
    history: &History,
    ask: &ReleaseAsk,
    caller: &dyn Caller,
) -> SeamResult<(Landed, Publish)> {
    let head = history.head(&ask.branch);
    let revision = newest(seams.landing.as_ref(), &ask.branch, &PUBLISH)?;
    let head = head?;
    let refusing = |revision: &Revision| Refusing {
        branch: Some(ask.branch.clone()),
        revision: Some(revision.clone()),
        component: ask.component.clone(),
        ..Refusing::of(Act::Publish, caller.now())
    };
    let check = |revision: &Revision| {
        let landing = seams.landing.as_ref();
        let landed = landed_now(landing, &ask.branch, revision, &PUBLISH)
            .and_then(|landed| landed.map_err(|away| away.not));
        recorded(seams, landed, refusing(revision))
    };
    let mut landed = check(&head)?;
    if head != revision {
        // The check brings a landing that the checkout does not hold yet.
        landed = check(&revision)?;
        if !history.reaches(&revision, &head)? {
            let not = not_held(&ask.branch, &head, &revision, PUBLISH.again);
            return recorded(seams, Err(not), refusing(&head));
        }
    }
    caller.before(Acting::Publish(&revision))?;
    let publish = publish(seams, history, &ask.at(revision, caller.now()))?;
    Ok((landed, publish))
}

/// The refusal of a checkout whose `branch` landed `head`, which `newest`, the
/// newest landing as the landing answers it, does not hold: which of the two
/// policies is the newer is not known.
fn not_held(branch: &Branch, head: &Revision, newest: &Revision, again: &str) -> SeamError {
    SeamError::refused(
        &Source::new(Seam::Landing, BOUND),
        Why::Said,
        Some(format!(
            "the checkout's {branch} is at {head}, which {newest}, the newest landing of \
             {branch}, does not hold, so which policy is the newest is not known: bring the \
             checkout's {branch} to the landing's, and start {again} again"
        )),
    )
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
            Ok(
                Published::Unchanged {
                    last: Some(tag), ..
                }
                | Published::Waiting {
                    last: Some(tag), ..
                },
            ) => declared.as_ref().ok().and_then(|declared| {
                let of = declared.components.iter().find(|c| c.name == *component)?;
                tag.strip_prefix(&of.prefix).map(Version::new)
            }),
            Ok(Published::Unchanged { .. } | Published::Waiting { .. }) | Err(_) => None,
        };
        let Some(version) = version else {
            continue;
        };
        let acting = Acting::Move {
            policy_at: landed.revision(),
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
                landed,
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
            policy_at: landed.revision(),
            component: component.as_ref(),
            version: None,
        };
        let answer = caller.before(acting).and_then(|()| {
            follow_at(
                seams,
                history,
                &FollowAsk {
                    branch: ask.branch.clone(),
                    component: component.clone(),
                    signer: ask.signer.clone(),
                    at: caller.now(),
                },
                Ok(landed.clone()),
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
