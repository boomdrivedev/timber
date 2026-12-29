//! `timber verify`: which signer the policy names made each
//! attestation attached to a version's index and artifacts, and each
//! verdict a provenance carries, and whether each counts
//! (every-act-resolves-a-name-to-a-digest-first,
//! a-claim-counts-only-through-a-signer-the-policy-names,
//! a-lapsed-signers-signature-is-made-and-expired), and the notes the
//! index names, read from the store
//! (a-versions-notes-are-rendered-by-the-version-rules-tool). An
//! acceptance a store holds from before timber signed none is named as
//! made and counted for no check
//! (verify-answers-a-claim-signed-under-timbers-old-type). It writes
//! nothing.

use serde::{Serialize, Serializer};
use timber_seams::{
    Artifact, Audience, Branch, Claim, Component, ComponentName, Declarations, Digest, Held,
    Manifest, Promotion, Revision, Seam, SeamError, SeamResult, Seams, Source, Store, UnknownKey,
    Version,
};

use crate::promotion::listed;
use crate::{
    also, answer_json, as_of, channels_at, check, counted, declared, landed, merged, names, stored,
    tell_carried, At, History, Landed, Names, Provenance, SignerEntries, Told, Vouchers, Vouching,
    BOUND, LOCAL, NOTES,
};

/// What verify is asked: the version, of the one component named or the
/// only one declared, on the branch, under the policy for an audience; a
/// channel by its name, whose component is the version's
/// (a-channel-is-its-component-and-its-name).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifyAsk {
    pub branch: Branch,
    pub component: Option<ComponentName>,
    pub version: Version,
    pub audience: Audience,
}

/// A version's attestations, each told by the signer that made it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Verified {
    pub component: ComponentName,
    pub version: Version,
    pub tag: String,
    /// The revision the version's tag names.
    pub revision: Revision,
    /// The revision the audience's policy was read at: the judging
    /// revision of the version's landed one, or, for a channel, the
    /// branch's landed head
    /// (each-check-of-a-move-works-out-the-acceptance,
    /// the-policy-is-read-from-a-landed-revision).
    pub policy_at: Revision,
    /// The digest the version's name resolved to
    /// (every-act-resolves-a-name-to-a-digest-first).
    pub index: Digest,
    pub artifacts: Vec<Artifact>,
    pub audience: Audience,
    pub claims: Vec<Told>,
    /// The notes the index names, in the one answer form; none for an
    /// index that names none
    /// (a-versions-notes-are-rendered-by-the-version-rules-tool).
    #[serde(serialize_with = "notes_json", skip_serializing_if = "Option::is_none")]
    pub notes: Option<SeamResult<VerifiedNotes>>,
    /// Each key that timber does not know and that a policy below the
    /// branch's head was read without: at the judging revision, at the
    /// revision of a move that counted a claim, or the counted policy of a
    /// person's move
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unknown_keys: Vec<UnknownKey>,
}

/// A version's notes as verify shows them: the digest of their artifact,
/// which the index names, and their text as the store holds it
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VerifiedNotes {
    pub digest: Digest,
    pub text: String,
}

fn notes_json<S: Serializer>(
    notes: &Option<SeamResult<VerifiedNotes>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    notes.as_ref().map(answer_json).serialize(serializer)
}

fn local() -> Source {
    Source::history(LOCAL)
}

/// The version `ask` names, its index taken from its record and read in
/// the store the record names, or resolved in the bound store where no
/// record names it, each attestation on
/// it told by the signer that made it under the audience's policy: a
/// channel's as the branch's landed head holds it, and any other as the
/// judging revision of the version's landed one does, as each check of a
/// move reads them. Each claim's signer is told by its entry at the head,
/// or, for a claim that a move of the version counted, at the revision that
/// move names ([`counted_entries`]), and a carried verdict that no move
/// counted by the entry in the policy read too ([`tell_carried`]) (each-check-of-a-move-works-out-the-acceptance,
/// the-policy-is-read-from-a-landed-revision,
/// every-act-resolves-a-name-to-a-digest-first,
/// a-lapsed-signers-signature-is-made-and-expired,
/// a-claim-counts-only-through-a-signer-the-policy-names). A claim that names
/// another repository, another component or none is listed with its signer and
/// why it does not count
/// (each-claim-that-timber-signs-names-its-repository-and-its-component).
pub fn verify(seams: &Seams, history: &History, ask: &VerifyAsk) -> SeamResult<Verified> {
    // The component, as the branch's head declares it.
    let head = history.head(&ask.branch)?;
    let at_head = Landed::check(seams.landing.as_ref(), &ask.branch, &head)?;
    let declared = declared(seams.policy.as_ref(), &at_head)?;
    let component = chosen(&declared, ask.component.as_ref(), &head)?;
    let tag = format!("{}{}", component.prefix, ask.version);

    // The index taken from the version's record, and read in the store
    // the record names; where no record names it, its name resolved in
    // the bound store, absent naming it where that holds none
    // (every-act-resolves-a-name-to-a-digest-first,
    // a-published-version-stays-where-it-was-published).
    let stored = stored::of_version(seams, component, &ask.version)?;
    let store = stored.store();
    let index = stored.index.clone();

    // The tag's revision, landed
    // (the-policy-is-read-from-a-landed-revision).
    let revision = history
        .tags(&at_head, &component.prefix)?
        .into_iter()
        .find(|t| t.name == tag)
        .map(|t| t.revision)
        .ok_or_else(|| SeamError::absent(&local(), format!("tag {tag} reached from {head}")))?;
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &revision)?;
    // The audience's policy: a channel's at the head, a channel asked by its
    // name alone being the version's component's as the head lists it, and
    // any other's at the judging revision
    // (each-check-of-a-move-works-out-the-acceptance,
    // a-channel-is-its-component-and-its-name).
    let judging = landed.judging();
    let (audience, read_at): (Audience, &dyn At) = match &ask.audience {
        Audience::Channel(asked) => (
            Audience::Channel(listed(seams, &at_head, &asked.name, &component.name)?.channel),
            &at_head,
        ),
        other => (other.clone(), &judging),
    };
    let policy_at = read_at.revision().clone();
    let policy = as_of(seams.policy.as_ref(), &head, &policy_at);
    let required =
        landed::policy_at(policy.as_ref(), read_at, &audience).map_err(|not| match not {
            SeamError::Absent(a) => {
                SeamError::absent(&a.source, format!("{} at {policy_at}", a.what))
            }
            other => other,
        })?;
    let mut unknown_keys = if policy_at == head {
        Vec::new()
    } else {
        policy.unknown_keys(&policy_at)?
    };

    // The signers it names, one each, with all it lets each claim, and the
    // entry each claim is told by.
    let signers = merged(&required);
    let names = Names {
        signers: &signers,
        read_at: &policy_at,
    };
    let (entries, left_out) = counted_entries(
        seams,
        history,
        &at_head,
        &component.name,
        (&index, &revision),
        &policy_at,
    )?;
    also(&mut unknown_keys, left_out);

    // The index and each artifact, each attestation told.
    let Held::Manifest(Manifest::Index(meta)) = store.read(&index)? else {
        return Err(SeamError::unreadable(
            &Source::new(Seam::Store, BOUND),
            format!("{index} as an index"),
            Some(format!("{index} holds no index")),
        ));
    };
    let own = names::own(seams);
    let read_for = names::ReadFor {
        repository: &own,
        component: Some(&component.name),
        version: Some(&index),
    };
    let mut claims = Vec::new();
    let mut vouchers: Option<Vouchers> = None;
    let subjects =
        std::iter::once(index.clone()).chain(meta.artifacts().iter().map(|a| a.digest.clone()));
    for subject in subjects {
        for envelope in store.claims_of(&subject)? {
            let claim = Claim::from_envelope(&envelope);
            let (told, _) = names::tell_for(
                &seams.signers,
                &entries.of(names, &envelope),
                &subject,
                &envelope,
                claim.as_ref().map(|c| c.kind),
                &read_for,
            )?;
            claims.push(told);
            let Some(provenance) = claim.as_ref().and_then(Provenance::of) else {
                continue;
            };
            let Some(claim) = claim.as_ref().filter(|_| !provenance.carried.is_empty()) else {
                continue;
            };
            let vouchers = match &mut vouchers {
                Some(vouchers) => vouchers,
                // As each check of a move asks them, whatever the audience.
                none => {
                    let policy = seams.policy.as_ref();
                    let read_at = judging.revision();
                    let own = as_of(policy, &head, read_at);
                    let acceptance = match &audience {
                        Audience::Acceptance => Ok(required.clone()),
                        _ => landed::policy_at(own.as_ref(), &judging, &Audience::Acceptance),
                    };
                    let named = match acceptance {
                        Ok(required) => check::publishers(required.claims()),
                        Err(SeamError::Absent(_)) => Vec::new(),
                        Err(not) => return Err(not),
                    };
                    let names = Names {
                        signers: &named,
                        read_at,
                    };
                    none.insert(entries.vouchers(policy, names)?)
                }
            };
            let vouching = Vouching {
                bound: &seams.signers,
                entries: &entries,
                vouchers,
                on: &subject,
                revision: &revision,
                envelope: &envelope,
                claim,
                read_for,
            };
            for (carried, carrier) in vouching.each(&provenance.carried)? {
                let of = (&entries, names);
                claims.push(tell_carried(
                    &seams.signers,
                    of,
                    &subject,
                    &carrier,
                    carried,
                )?);
            }
        }
    }

    // The notes the index names, their claims told with the rest.
    let notes = meta
        .artifacts()
        .iter()
        .find(|a| a.meta.ecosystem().as_str() == NOTES)
        .map(|a| notes_at(store, &a.digest));

    Ok(Verified {
        component: component.name.clone(),
        version: ask.version.clone(),
        tag,
        revision,
        policy_at,
        index,
        artifacts: meta.artifacts().to_vec(),
        audience,
        claims,
        notes,
        unknown_keys,
    })
}

/// The entries that verify tells each claim of the version at `index`, which
/// is of the landed revision `landing`, by:
/// the head's, and those at the revision named by each move to it of a
/// channel the head lists for `component`, for the claims that move
/// counted, the newest move first and then the head's order of channels.
/// `read_at` is the revision the audience's policy was read at. A move is
/// taken only where it counts as an apply tells it ([`counted::move_counts`]) and the
/// policy it names is of `landing` or later ([`check::policy_of_move`]); any other is passed over, since a
/// chain can hold a forged one (offering-is-never-trusting). A chain that
/// the drive store answers as last read serves, since verify moves nothing;
/// one it cannot read ends verify unreadable
/// (each-check-of-a-move-works-out-the-acceptance,
/// a-read-of-what-timber-holds-reaches-no-signer-and-no-target). Beside
/// them, each key that a policy below the head was read without.
fn counted_entries(
    seams: &Seams,
    history: &History,
    at_head: &Landed,
    component: &ComponentName,
    (index, landing): (&Digest, &Revision),
    read_at: &Revision,
) -> SeamResult<(SignerEntries, Vec<UnknownKey>)> {
    let policy = seams.policy.as_ref();
    let mut entries = SignerEntries::at_head(policy, at_head.revision(), read_at)?;
    let mut counting: Vec<(Promotion, Landed)> = Vec::new();
    let mut unknown_keys = Vec::new();
    // The last given that counted a claim says its entry, so the channels
    // are taken from the last, and the moves sorted by their moment after.
    for channel in channels_at(policy, at_head)?.iter().rev() {
        if channel.channel.component_name() != *component {
            continue;
        }
        let chain = match seams.drive_store.chain(&channel.channel) {
            Ok(chain) => chain.claims,
            Err(SeamError::Absent(_)) => continue,
            Err(not) => return Err(not),
        };
        for envelope in &chain {
            let Ok(promotion) = check::promotion_of(&channel.channel, envelope) else {
                continue;
            };
            if promotion.to.index != *index || promotion.policy.claims.is_empty() {
                continue;
            }
            let landed = match counted::move_counts(
                seams, history, at_head, channel, envelope, &promotion,
            ) {
                Ok(left_out) => {
                    also(&mut unknown_keys, left_out);
                    check::policy_of_move(
                        seams,
                        history,
                        at_head,
                        &promotion.policy.revision,
                        landing,
                    )
                }
                Err(not) => Err(not),
            };
            match landed {
                Ok(landed) => counting.push((promotion, landed)),
                Err(SeamError::Refused(_)) => continue,
                Err(not) => return Err(not),
            }
        }
    }
    counting.sort_by_key(|(promotion, _)| promotion.at);
    for (promotion, landed) in &counting {
        entries.counted_by(policy, landed, &promotion.policy.claims)?;
    }
    also(&mut unknown_keys, entries.unknown_keys().to_vec());
    Ok((entries, unknown_keys))
}

/// The notes whose artifact is `digest`, its one layer read from `read`,
/// the version's store, as text; unreadable naming the digest when the store holds no
/// artifact of one layer there, or bytes that are not text
/// (absent-refused-and-unreadable-are-three-answers,
/// a-versions-notes-are-rendered-by-the-version-rules-tool).
fn notes_at(read: &dyn Store, digest: &Digest) -> SeamResult<VerifiedNotes> {
    let store = Source::new(Seam::Store, BOUND);
    let what = format!("the notes {digest}");
    let layer = match read.read(digest)? {
        Held::Manifest(Manifest::Artifact { layers, .. }) if layers.len() == 1 => layers[0].clone(),
        _ => {
            return Err(SeamError::unreadable(
                &store,
                what,
                Some(format!("{digest} holds no artifact of one layer")),
            ))
        }
    };
    let Held::Bytes(bytes) = read.read(&layer)? else {
        return Err(SeamError::unreadable(
            &store,
            what,
            Some(format!("{layer} holds no bytes")),
        ));
    };
    let text = String::from_utf8(bytes).map_err(|e| {
        SeamError::unreadable(&store, what, Some(format!("{layer} is not text: {e}")))
    })?;
    Ok(VerifiedNotes {
        digest: digest.clone(),
        text,
    })
}

/// The component `named`, or the only one `declared` holds at `head`, as
/// [`landed::chosen`] finds it.
pub(crate) fn chosen<'d>(
    declared: &'d Declarations,
    named: Option<&ComponentName>,
    head: &Revision,
) -> SeamResult<&'d Component> {
    landed::chosen(&local(), declared, named, head)
}
