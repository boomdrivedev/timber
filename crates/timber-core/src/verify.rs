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
    Artifact, Audience, Branch, Claim, ClaimKind, Component, ComponentName, Declarations, Digest,
    Held, Manifest, Revision, Seam, SeamError, SeamResult, Seams, Source, Store, Version, Why,
};

use crate::promotion::listed;
use crate::stored;
use crate::{
    answer_json, declared, merged, policy_at, tell, History, Landed, Provenance, Told, BOUND,
    LOCAL, NOTES,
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
    /// The revision the version's tag names, the policy read at it
    /// (the-policy-is-read-from-a-landed-revision).
    pub revision: Revision,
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
/// it told by the signer that made it under the policy at the version's
/// own landed revision (the-policy-is-read-from-a-landed-revision,
/// every-act-resolves-a-name-to-a-digest-first,
/// a-lapsed-signers-signature-is-made-and-expired,
/// a-claim-counts-only-through-a-signer-the-policy-names).
pub fn verify(seams: &Seams, history: &History, ask: &VerifyAsk) -> SeamResult<Verified> {
    // The component, as the branch's head declares it.
    let head = history.head(&ask.branch)?;
    let at_head = Landed::check(seams.landing.as_ref(), &ask.branch, &head)?;
    let declared = declared(seams, &at_head)?;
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

    // The tag's revision, landed, and the policy at it
    // (the-policy-is-read-from-a-landed-revision).
    let revision = history
        .tags(&at_head, &component.prefix)?
        .into_iter()
        .find(|t| t.name == tag)
        .map(|t| t.revision)
        .ok_or_else(|| SeamError::absent(&local(), format!("tag {tag} reached from {head}")))?;
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &revision)?;
    // A channel asked by its name alone is the version's component's, as
    // the policy at the revision lists it
    // (a-channel-is-its-component-and-its-name).
    let audience = match &ask.audience {
        Audience::Channel(asked) => {
            Audience::Channel(listed(seams, &landed, &asked.name, &component.name)?.channel)
        }
        other => other.clone(),
    };
    let required =
        policy_at(seams.policy.as_ref(), &landed, &audience).map_err(|not| match not {
            SeamError::Absent(a) => {
                SeamError::absent(&a.source, format!("{} at {revision}", a.what))
            }
            other => other,
        })?;

    // The signers it names, one each, with all it lets each claim.
    let signers = merged(&required);

    // The index and each artifact, each attestation told.
    let Held::Manifest(Manifest::Index(meta)) = store.read(&index)? else {
        return Err(SeamError::unreadable(
            &Source::new(Seam::Store, BOUND),
            format!("{index} as an index"),
            Some(format!("{index} holds no index")),
        ));
    };
    let mut claims = Vec::new();
    let subjects =
        std::iter::once(index.clone()).chain(meta.artifacts().iter().map(|a| a.digest.clone()));
    for subject in subjects {
        for envelope in store.claims_of(&subject)? {
            let claim = Claim::from_envelope(&envelope);
            let told = tell(
                &seams.signers,
                &signers,
                &subject,
                &envelope,
                claim.as_ref().map(|c| c.kind),
                None,
                None,
            )?;
            let carried_in = told.envelope.clone();
            claims.push(told);
            let Some(provenance) = claim.as_ref().and_then(Provenance::of) else {
                continue;
            };
            for carried in &provenance.carried {
                claims.push(tell(
                    &seams.signers,
                    &signers,
                    &subject,
                    &carried.envelope,
                    Some(ClaimKind::Verdict),
                    Some(carried.check.clone()),
                    Some(carried_in.clone()),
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
        index,
        artifacts: meta.artifacts().to_vec(),
        audience,
        claims,
        notes,
    })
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

/// The component `named`, or the only one `declared` holds at `head`;
/// absent naming it where none is so named, and refused
/// [`Why::WhichComponent`] where several are declared and none named
/// (a-version-belongs-to-a-declared-component).
pub(crate) fn chosen<'d>(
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
                SeamError::absent(
                    &local(),
                    format!("component {name} in the policy at {head}"),
                )
            }),
        None => match declared.components.as_slice() {
            [one] => Ok(one),
            several => Err(SeamError::refused(
                &local(),
                Why::WhichComponent {
                    declared: several.iter().map(|c| c.name.clone()).collect(),
                },
                None,
            )),
        },
    }
}
