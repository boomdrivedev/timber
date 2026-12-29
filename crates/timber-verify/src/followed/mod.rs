//! One channel's moves checked from signed records alone, with no
//! checkout, cloud or registry of the publisher's: what a following drive
//! and timber's page run
//! (a-follower-counts-only-what-a-signature-or-an-anchored-head-proves).
//! A move counts here only where the publisher's own check would count it,
//! since both ask the one judgment, [`check::head`](crate::check::head)
//! (a-follower-counts-a-followed-move-only-where-the-publishers-check-would).
//!
//! The first four fields of [`Records`], the repository, its governed
//! branch, the component and the channel, are the reader's own anchors,
//! as Sigstore's trusted root and the moment beside them are: a caller
//! takes them from its own follow and never from the answer that carried
//! the records. Everything else may come from anyone, and counts only by
//! its maker's signature or by the digest that a signed record names.
//!
//! 1. The policy is the newest policy record's ([`policy`]): each record
//!    signed by the repository's timber workflow in a run on the branch,
//!    in one chain without a gap, and each file held to the digest it
//!    names. A fault of these is the whole answer.
//! 2. The moves are ordered by the predecessor each one names
//!    ([`order`]). A fork is the whole answer.
//! 3. Each move is judged on its own ([`judged`]).
//!
//! A person's move, a soak and a required check are refused for want of a
//! signed head of the publisher's store and ledger: whose approval counts,
//! whether an apply failed since, and whether a check failed at the
//! version's revision, rest on records that no signature shows to be all
//! there
//! (a-follower-counts-a-move-only-under-a-head-that-proves-it-holds-every-record).

use std::collections::BTreeMap;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use timber_seams::{
    answer_json, Branch, ChannelName, ComponentName, DeclaredChannel, Digest, Envelope, Revision,
    SeamError, SeamResult, Signer, Source, Version, Why,
};

use crate::landed;
use crate::profiles::signer::{following, workflow::Root};

mod judged;
mod order;
mod policy;
mod reader;
#[cfg(test)]
mod world;

/// What the check of a channel is given: the reader's own anchors, and the
/// records they are to be held against, in any order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Records {
    /// The publisher's repository, `<owner>/<repo>`: the reader's own.
    pub repository: String,
    /// The branch whose landed head holds the policy: the reader's own.
    pub branch: Branch,
    /// The component followed, none for the only one that the policy
    /// declares: the reader's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<ComponentName>,
    /// The channel followed: the reader's own.
    pub channel: ChannelName,
    /// The moves of the channel, and of each channel that it is bound to.
    #[serde(with = "envelopes")]
    pub moves: Vec<Envelope>,
    /// The records of the policy's landings, every one.
    #[serde(with = "envelopes")]
    pub policies: Vec<Envelope>,
    /// The policy file and each root file of the newest record, each by
    /// the digest asked.
    pub files: BTreeMap<Digest, Bytes>,
    /// Each version's index as its store holds it, by the digest asked.
    pub indexes: BTreeMap<Digest, Bytes>,
    /// The claims of the versions, each about what its own payload names.
    #[serde(with = "envelopes")]
    pub claims: Vec<Envelope>,
}

/// Bytes as a record holds them, base64 in its JSON.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bytes(pub Vec<u8>);

impl Serialize for Bytes {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        STANDARD.encode(&self.0).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Bytes {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Bytes, D::Error> {
        let text = String::deserialize(deserializer)?;
        STANDARD
            .decode(&text)
            .map(Bytes)
            .map_err(|e| serde::de::Error::custom(format!("bytes that are no base64: {e}")))
    }
}

/// Envelopes in a record's JSON, each its canonical JSON in base64, as an
/// export of a drive writes one.
mod envelopes {
    use serde::{Deserialize as _, Deserializer, Serialize as _, Serializer};
    use timber_seams::{canonical, Envelope};

    use super::Bytes;

    pub fn serialize<S: Serializer>(held: &[Envelope], serializer: S) -> Result<S::Ok, S::Error> {
        let written: Vec<Bytes> = held.iter().map(|e| Bytes(canonical(e))).collect();
        written.serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<Envelope>, D::Error> {
        Vec::<Bytes>::deserialize(deserializer)?
            .iter()
            .map(|Bytes(bytes)| {
                serde_json::from_slice(bytes).map_err(|e| {
                    serde::de::Error::custom(format!("an envelope that does not read: {e}"))
                })
            })
            .collect()
    }
}

/// What the check of a channel answers: the policy record it judged under,
/// by its digest and the revision it names, the policy file's digest, and
/// each move of the channel, oldest first, then each move given that is
/// none of the channel's. A reader can hold the record against the last
/// one it was given, since a newer record that it is not given leaves no
/// trace.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Followed {
    pub record: Digest,
    pub revision: Revision,
    pub policy: Digest,
    pub moves: Vec<MoveTold>,
}

/// One move given: its envelope's digest, the version and index it moves
/// to where it reads as a move, and whether it counts, with the claims
/// that met the policy, or why not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveTold {
    pub claim: Digest,
    pub version: Option<Version>,
    pub index: Option<Digest>,
    pub answer: SeamResult<Met>,
}

/// The claims that met the policy for a move that counts, each by its
/// envelope's digest, once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Met {
    pub claims: Vec<Digest>,
}

/// A move in the one form of an answer, naming its digest, version and
/// index beside it.
impl Serialize for MoveTold {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut value = answer_json(&self.answer);
        value["claim"] = serde_json::json!(self.claim);
        if let Some(version) = &self.version {
            value["version"] = serde_json::json!(version);
        }
        if let Some(index) = &self.index {
            value["index"] = serde_json::json!(index);
        }
        value.serialize(serializer)
    }
}

/// The moves of the channel that `records` names, each checked from the
/// records alone under Sigstore's trusted root `root`, as of `at`, in
/// seconds since the Unix epoch, by which a host key's listing is told
/// expired. No file, clock or service is read.
pub fn moves(records: &Records, root: &Root, at: i64) -> SeamResult<Followed> {
    moves_told_by(records, &following(root, at))
}

/// [`moves`], each signature told by `signers`, in order.
pub fn moves_told_by(records: &Records, signers: &[Box<dyn Signer>]) -> SeamResult<Followed> {
    let policy = policy::newest(records, signers)?;
    let channels = channels(records, &policy)?;
    let given = order::given(&records.moves, &channels)?;
    let judge = judged::Judge::of(records, &policy, &channels, &given, signers)?;
    let mut moves: Vec<MoveTold> = given
        .of(&channels[0].channel)
        .iter()
        .map(|link| MoveTold {
            claim: link.digest.clone(),
            version: Some(link.promotion.to.version.clone()),
            index: Some(link.promotion.to.index.clone()),
            answer: judge
                .counted(&channels[0], link)
                .map(|claims| Met { claims }),
        })
        .collect();
    moves.extend(given.strangers);
    Ok(Followed {
        record: policy.record,
        revision: policy.landed.revision().clone(),
        policy: policy.file,
        moves,
    })
}

/// The channel that `records` asks, as the policy lists it, then the
/// channel it is bound to, and so on to one that is bound to none.
fn channels(records: &Records, policy: &policy::Newest) -> SeamResult<Vec<DeclaredChannel>> {
    let landed = &policy.landed;
    let declared = policy.policy.declarations()?;
    let component = landed::chosen(
        &policy::source(),
        &declared,
        records.component.as_ref(),
        landed.revision(),
    )?;
    let mut channels = vec![landed::listed(
        &policy.policy,
        landed,
        &records.channel,
        &component.name,
    )?];
    while let Some(bound_to) = channels.last().and_then(DeclaredChannel::bound_channel) {
        // The policy file refuses a binding that comes back to itself.
        if channels.iter().any(|c| c.channel == bound_to) {
            break;
        }
        channels.push(landed::listed(
            &policy.policy,
            landed,
            &bound_to.name,
            &component.name,
        )?);
    }
    Ok(channels)
}

/// The bytes `held` gives for `digest`, which `what` names in an answer:
/// absent naming it where none are given, and refused
/// [`Why::OtherBytes`] naming both digests where they have another.
fn bytes_of<'a>(
    held: &'a BTreeMap<Digest, Bytes>,
    digest: &Digest,
    source: &Source,
    what: impl FnOnce() -> String,
) -> SeamResult<&'a [u8]> {
    let Some(Bytes(bytes)) = held.get(digest) else {
        return Err(SeamError::absent(source, what()));
    };
    let found = Digest::of(bytes);
    if found != *digest {
        return Err(SeamError::refused(
            source,
            Why::OtherBytes {
                expected: digest.clone(),
                answered: found,
            },
            Some(format!("they are given as {}", what())),
        ));
    }
    Ok(bytes)
}
