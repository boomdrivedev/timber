//! The gate: an offered version judged under the policy for acceptance
//! at the governed branch's landed head, accepted whole with one claim of
//! the gate's own or refused whole naming the claim found wanting, and
//! each channel that follows each publish moved by the gate itself
//! (only-the-gate-accepts-or-promotes, offering-is-never-trusting,
//! a-version-with-one-refused-artifact-is-refused-whole,
//! the-policy-is-read-from-a-landed-revision,
//! every-act-resolves-a-name-to-a-digest-first,
//! a-claim-counts-only-through-a-signer-the-policy-names). Each artifact
//! is judged against the claims the policy asks of artifacts made its
//! way, built or rendered, its making told once per judgment from its own
//! provenance that counts and read by acceptance and each following
//! channel alike
//! (a-versions-notes-are-rendered-by-the-version-rules-tool). A publish's
//! answer tells it of the index it offered, and the gate judges that
//! index or nothing
//! (the-core-starts-nothing-after-an-offer-or-a-landing). It imports
//! nothing of publish, and publish nothing of it: what calls one and then
//! the other is the host's binding of what tells the gate, never the
//! core.
//!
//! The channels that follow each publish, and the signer the gate
//! accepts as, are learned through the policy seam alone: its channels
//! answer and the policy for each channel listed, never a key of the
//! policy file (a-channel-is-its-component-and-its-name,
//! the-core-names-no-outside-system,
//! each-seam-is-reached-through-one-interface).

use serde::{Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::{
    channel_name, version_name, Act, ActRefused, Audience, Branch, ChannelId, Claim, ClaimKind,
    ComponentName, Digest, Envelope, Held, Manifest, Moves, NamedSigner, Outcome, Promotion,
    Record, Required, RequiredClaim, Revision, Satisfied, Seam, SeamError, SeamResult, Seams,
    SignerId, Source, Version, Why,
};

use crate::ledger::{kept, may_promote, promotion_of};
use crate::{
    answer_json, channels_at, chosen, declared, follow, is_prerelease, policy_at, recorded, tell,
    Followed, History, Landed, Provenance, Refusing, BOUND, LOCAL,
};

/// What told the gate of a version: a publish's answer, naming the
/// index it offered, or an asker or a rule the policy names, naming
/// none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ToldBy {
    /// A publish's answer, and `index` the digest it named for the
    /// version: the gate judges that index, and answers unreadable where
    /// the version's name now resolves to another.
    Publish { index: Digest },
    /// Anything else, judged by what the version's name resolves to.
    Asked,
}

/// What the gate is asked: the version, of the one component named or
/// the only one declared, on the branch; what told it; the identity it
/// signs as, the host's own; and the moment of the act, in seconds
/// since the Unix epoch, so the core reads no clock.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AcceptAsk {
    pub branch: Branch,
    pub component: Option<ComponentName>,
    pub version: Version,
    pub told: ToldBy,
    pub gate: SignerId,
    pub when: u64,
}

/// The gate's one verdict on a version, each naming the index its name
/// resolved to (every-act-resolves-a-name-to-a-digest-first), the
/// version's revision, and the branch's landed head the policy was read
/// at (the-policy-is-read-from-a-landed-revision,
/// a-version-with-one-refused-artifact-is-refused-whole,
/// absent-refused-and-unreadable-are-three-answers).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "judged", rename_all = "snake_case")]
pub enum Judged {
    /// Every artifact satisfies every required claim: `acceptance` is the
    /// envelope of the gate's claim on the index, `already` when it was
    /// there before this judgment, `one_host` when the gate accepted what
    /// its own identity offered, and each channel that follows each
    /// publish answered on its own.
    Accepted {
        component: ComponentName,
        version: Version,
        index: Digest,
        revision: Revision,
        policy_at: Revision,
        acceptance: Digest,
        already: bool,
        one_host: bool,
        #[serde(serialize_with = "each_channel")]
        channels: Vec<(ChannelId, SeamResult<Moved>)>,
    },
    /// `artifact`, the first found wanting in the index's order, lacks
    /// `wanting`, the first required claim in the policy's order it does
    /// not satisfy, for `why`; nothing was written.
    Refused {
        component: ComponentName,
        version: Version,
        index: Digest,
        revision: Revision,
        policy_at: Revision,
        artifact: Digest,
        wanting: RequiredClaim,
        why: WhyWanting,
        /// The keeper's words where it could not record the refusal.
        #[serde(skip_serializing_if = "Option::is_none")]
        unrecorded: Option<String>,
    },
}

/// What a channel that follows each publish came to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "moved", rename_all = "snake_case")]
pub enum Moved {
    /// The channel moved `from` the version its chain's head was about,
    /// none for an empty chain, `to` the index, by the promotion whose
    /// envelope is `promotion`; `name` is how the store's name followed
    /// (a-store-profile-declares-whether-its-names-take-a-condition).
    Promoted {
        from: Option<Digest>,
        to: Digest,
        promotion: Digest,
        name: Followed,
    },
    /// The chain's head was about the index already, and nothing was
    /// written.
    There { at: Digest },
    /// The channel's own policy refused the version: `artifact` lacks
    /// `wanting` for `why`, and the channel did not move.
    Held {
        artifact: Digest,
        wanting: RequiredClaim,
        why: WhyWanting,
        /// The keeper's words where it could not record the refusal.
        #[serde(skip_serializing_if = "Option::is_none")]
        unrecorded: Option<String>,
    },
}

/// Why a required claim found no claim that counts for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WhyWanting {
    /// No claim attached counts for it
    /// (a-claim-counts-only-through-a-signer-the-policy-names,
    /// every-claim-names-its-revision-and-its-build).
    Missing,
    /// The one claim that would count was made by `signer`, whose
    /// identity has expired
    /// (a-lapsed-signers-signature-is-made-and-expired).
    Expired { signer: SignerId },
    /// The provenance that counts was made by `signer`, the gate's own
    /// identity, which the policy does not let claim acceptance too
    /// (offering-is-never-trusting).
    OfferedByGate { signer: SignerId },
    /// The rebuild that would count was made by `signer`, the maker of
    /// the artifact's provenance, or said the digests did not match.
    Unmatched { signer: SignerId },
}

/// Each channel's answer in the one form, naming its channel with its
/// component (a-channel-is-its-component-and-its-name), as a publish
/// names each component's.
fn each_channel<S: Serializer>(
    channels: &[(ChannelId, SeamResult<Moved>)],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let answers: Vec<Value> = channels
        .iter()
        .map(|(channel, answer)| {
            let mut value = answer_json(answer);
            value["channel"] = json!(channel);
            value
        })
        .collect();
    answers.serialize(serializer)
}

/// The version `ask` names, resolved to its index, judged under the
/// policy for acceptance at the branch's landed head, in this order:
/// nothing of the version is read before its name resolves, and nothing
/// is written before the verdict (only-the-gate-accepts-or-promotes,
/// offering-is-never-trusting,
/// a-version-with-one-refused-artifact-is-refused-whole,
/// the-policy-is-read-from-a-landed-revision).
///
/// Each refusal of the judgment is recorded through the keeper as a
/// refusal of the act `accept`, naming the component, the version, its
/// revision, and in its words the artifact and the claim found wanting;
/// each refusal of a following channel's move as a refusal of the act
/// `promote` (timbers-records-are-events-of-its-store-for-each-drive).
/// A record that fails leaves the answer as it is, the keeper's words
/// beside the refusal.
pub fn accept(seams: &Seams, history: &History, ask: &AcceptAsk) -> SeamResult<Judged> {
    let refusing = Refusing {
        branch: Some(ask.branch.clone()),
        revision: history.head(&ask.branch).ok(),
        component: ask.component.clone(),
        version: Some(ask.version.clone()),
        ..Refusing::of(Act::Accept, ask.when)
    };
    let judged = recorded(seams.ledger.as_ref(), judged(seams, history, ask), refusing)?;
    let Judged::Refused {
        component,
        version,
        index,
        revision,
        policy_at,
        artifact,
        wanting,
        why,
        ..
    } = judged
    else {
        return Ok(judged);
    };
    let record = Record::Refusal(ActRefused {
        act: Act::Accept,
        branch: Some(ask.branch.clone()),
        revision: Some(revision.clone()),
        component: Some(component.clone()),
        version: Some(version.clone()),
        channel: None,
        environment: None,
        index: Some(index.clone()),
        source: Source::new(Seam::Policy, BOUND),
        words: format!(
            "the gate refused {component} {version}: the artifact {artifact} lacks {}",
            wanting_words(&wanting, &why)
        ),
        at: ask.when,
    });
    let unrecorded = seams
        .ledger
        .record(&record)
        .err()
        .map(|not| not.to_string());
    Ok(Judged::Refused {
        component,
        version,
        index,
        revision,
        policy_at,
        artifact,
        wanting,
        why,
        unrecorded,
    })
}

/// A required claim found wanting and why, in words, as the command line
/// prints it and a refusal records it.
pub fn wanting_words(wanting: &RequiredClaim, why: &WhyWanting) -> String {
    let claim = match &wanting.check {
        Some(check) => format!("{} of {check}", wanting.kind),
        None => wanting.kind.to_string(),
    };
    let why = match why {
        WhyWanting::Missing => "no claim attached counts for it".to_string(),
        WhyWanting::Expired { signer } => format!("{signer}'s identity has expired"),
        WhyWanting::OfferedByGate { signer } => format!(
            "its provenance is {signer}'s, the gate's own identity, which the policy does not let accept too"
        ),
        WhyWanting::Unmatched { signer } => {
            format!("the rebuild by {signer} is the offerer's or did not match")
        }
    };
    format!("{claim}: {why}")
}

/// The gate's judgment `ask` names, unrecorded.
fn judged(seams: &Seams, history: &History, ask: &AcceptAsk) -> SeamResult<Judged> {
    // 1: the branch's head, landed
    // (the-policy-is-read-from-a-landed-revision), and the component it
    // declares.
    let head = history.head(&ask.branch)?;
    let at_head = Landed::check(seams.landing.as_ref(), &ask.branch, &head)?;
    let declared = declared(seams, &at_head)?;
    let component = chosen(&declared, ask.component.as_ref(), &head)?;
    let tag = format!("{}{}", component.prefix, ask.version);

    // 2: the name resolved in the store
    // (every-act-resolves-a-name-to-a-digest-first), and the index a
    // publish told the gate of, or nothing is read further.
    let index = seams.store.resolve(&version_name(&component.name, &tag))?;
    if let ToldBy::Publish { index: told } = &ask.told {
        if *told != index {
            return Err(SeamError::unreadable(
                &Source::new(Seam::Store, BOUND),
                format!("{tag} as the index a publish named"),
                Some(format!(
                    "{tag} resolves to {index}, and the publish named {told}"
                )),
            ));
        }
    }

    // 3: the tag's revision, landed
    // (publish-refuses-a-revision-that-has-not-landed).
    let revision = history
        .tags(&at_head, &component.prefix)?
        .into_iter()
        .find(|t| t.name == tag)
        .map(|t| t.revision)
        .ok_or_else(|| {
            SeamError::absent(
                &Source::history(LOCAL),
                format!("tag {tag} reached from {head}"),
            )
        })?;
    Landed::check(seams.landing.as_ref(), &ask.branch, &revision)?;

    // 4: the policy for acceptance at the head, never at the version's
    // revision (the-policy-is-read-from-a-landed-revision).
    let required = required_at(seams, &at_head, &Audience::Acceptance)?;
    // The channels that follow each publish, read from the policy seam
    // before anything is written and followed only when a publish told
    // the gate (a-channel-is-its-component-and-its-name).
    let followed = match ask.told {
        ToldBy::Publish { .. } => following(seams, &at_head, &component.name, &ask.version)?,
        ToldBy::Asked => Vec::new(),
    };

    // 5: the index, the claims of it and of each artifact, and how each
    // artifact was made, told once under the acceptance policy
    // (a-versions-notes-are-rendered-by-the-version-rules-tool).
    let Held::Manifest(Manifest::Index(meta)) = seams.store.read(&index)? else {
        return Err(SeamError::unreadable(
            &Source::new(Seam::Store, BOUND),
            format!("{index} as an index"),
            Some(format!("{index} holds no index")),
        ));
    };
    let on_index = seams.store.claims_of(&index)?;
    let mut artifacts = Vec::new();
    for artifact in meta.artifacts() {
        let claims = seams.store.claims_of(&artifact.digest)?;
        let made = made(seams, &required, &revision, &artifact.digest, &claims)?;
        artifacts.push((artifact.digest.clone(), made, claims));
    }
    let mut judging = Judging {
        seams,
        gate: &ask.gate,
        component: &component.name,
        version: &ask.version,
        revision: &revision,
        index: &index,
        on_index,
        artifacts,
    };

    // 6: an acceptance the gate's identity made already answers the
    // version accepted, whatever the head's policy now requires.
    let mut found = None;
    if judging.holds_acceptance() {
        if let Some(named) = gate_named(seams, &at_head, &required, &ask.gate)? {
            found = judging.already(&named)?;
        }
    }
    let (acceptance, already, one_host) = match found {
        Some((acceptance, one_host)) => (acceptance, true, one_host),
        None => {
            // 7: every artifact against every required claim
            // (a-version-with-one-refused-artifact-is-refused-whole).
            let (claims, offered_by, one_host) = match judging.count(&required)? {
                Count::Satisfied {
                    claims,
                    offered_by,
                    one_host,
                } => (claims, offered_by, one_host),
                Count::Wanting {
                    artifact,
                    wanting,
                    why,
                } => {
                    return Ok(Judged::Refused {
                        component: component.name.clone(),
                        version: ask.version.clone(),
                        index: index.clone(),
                        revision: revision.clone(),
                        policy_at: head.clone(),
                        artifact,
                        wanting,
                        why,
                        unrecorded: None,
                    })
                }
            };

            // 8: the gate's own identity one that the policy at the head
            // lets claim acceptance, or the gate refuses and writes
            // nothing, since a claim by any other never counts
            // (only-the-gate-accepts-or-promotes).
            if gate_named(seams, &at_head, &required, &ask.gate)?.is_none() {
                return Err(SeamError::refused(
                    &Source::new(Seam::Policy, BOUND),
                    Why::Said,
                    Some(format!(
                        "the gate signs as {}, which the policy at {head} lets claim no \
                         acceptance, for acceptance or for any channel it lists, so the gate \
                         accepts nothing",
                        ask.gate
                    )),
                ));
            }

            // 9: the acceptance signed before the one write, then attached
            // to the index alone, saying who offered what it accepts and
            // whether that was the gate's own identity.
            let acceptance = Claim {
                subject: index.clone(),
                kind: ClaimKind::Acceptance,
                revision: revision.clone(),
                build: None,
                body: json!({
                    "component": component.name,
                    "version": ask.version,
                    "policy": { "audience": Audience::Acceptance, "revision": head },
                    "claims": claims,
                    "offered": { "by": offered_by, "one_host": one_host },
                }),
            };
            let envelope = sign(seams, &acceptance, &ask.gate)?;
            seams.store.attach(&index, &envelope)?;
            let digest = envelope.digest();
            judging.on_index.push(envelope);
            (digest, false, one_host)
        }
    };

    // 10: each following channel judged under its own policy and moved
    // by the gate, each answered on its own.
    let channels = followed
        .into_iter()
        .map(|channel| {
            // A refusal of the move names the revision the channel's
            // policy was read at, the branch's landed head.
            let refusing = Refusing {
                branch: Some(ask.branch.clone()),
                revision: Some(head.clone()),
                component: Some(component.name.clone()),
                version: Some(ask.version.clone()),
                channel: Some(channel.name.clone()),
                index: Some(index.clone()),
                ..Refusing::of(Act::Promote, ask.when)
            };
            let moved = recorded(
                seams.ledger.as_ref(),
                judging.promote(&at_head, &channel, ask.when),
                refusing.clone(),
            )
            .map(|moved| held_recorded(seams, &channel, &refusing, moved));
            (channel, moved)
        })
        .collect();

    Ok(Judged::Accepted {
        component: component.name.clone(),
        version: ask.version.clone(),
        index: index.clone(),
        revision: revision.clone(),
        policy_at: head.clone(),
        acceptance,
        already,
        one_host,
        channels,
    })
}

/// `moved` as it is, a channel its own policy held recorded through the
/// keeper as a refusal of the act `promote`, the keeper's words beside
/// it where the record fails.
fn held_recorded(seams: &Seams, channel: &ChannelId, refusing: &Refusing, moved: Moved) -> Moved {
    let Moved::Held {
        artifact,
        wanting,
        why,
        ..
    } = moved
    else {
        return moved;
    };
    let version = refusing
        .version
        .as_ref()
        .map_or_else(String::new, ToString::to_string);
    let record = Record::Refusal(ActRefused {
        act: Act::Promote,
        branch: refusing.branch.clone(),
        revision: refusing.revision.clone(),
        component: refusing.component.clone(),
        version: refusing.version.clone(),
        channel: refusing.channel.clone(),
        environment: None,
        index: refusing.index.clone(),
        source: Source::new(Seam::Policy, BOUND),
        words: format!(
            "{channel} held {version}: the artifact {artifact} lacks {}",
            wanting_words(&wanting, &why)
        ),
        at: refusing.at,
    });
    let unrecorded = seams
        .ledger
        .record(&record)
        .err()
        .map(|not| not.to_string());
    Moved::Held {
        artifact,
        wanting,
        why,
        unrecorded,
    }
}

/// The channels of `component` that the policy's channels answer at the
/// landed head says move on each publish, each as its identity, in the
/// answer's order, leaving out those that take releases alone where
/// `version` is a prerelease
/// (the-version-is-derived-from-history-after-the-landing); the answer's
/// own where it cannot be read, so nothing is accepted or moved
/// (a-channel-is-its-component-and-its-name).
pub fn following(
    seams: &Seams,
    landed: &Landed,
    component: &ComponentName,
    version: &Version,
) -> SeamResult<Vec<ChannelId>> {
    let prerelease = is_prerelease(version);
    Ok(channels_at(seams.policy.as_ref(), landed)?
        .into_iter()
        .filter(|c| match c.moves {
            Moves::EachPublish { prereleases } => {
                c.channel.component_name() == *component && (prereleases || !prerelease)
            }
            Moves::Promotion | Moves::Bound { .. } => false,
        })
        .map(|c| c.channel)
        .collect())
}

/// What `audience` requires at the landed head; absent naming the head
/// where no policy is declared for it
/// (the-policy-is-read-from-a-landed-revision).
fn required_at(seams: &Seams, at_head: &Landed, audience: &Audience) -> SeamResult<Required> {
    policy_at(seams.policy.as_ref(), at_head, audience).map_err(|not| match not {
        SeamError::Absent(a) => {
            SeamError::absent(&a.source, format!("{} at {}", a.what, at_head.revision()))
        }
        other => other,
    })
}

/// The signer the policy at the head names by the gate's identity and
/// lets claim acceptance, looked for in what acceptance requires and
/// then in what each channel the policy lists requires, since a channel
/// is what asks for the gate's acceptance; none where no policy names
/// one (a-channel-is-its-component-and-its-name,
/// a-claim-counts-only-through-a-signer-the-policy-names).
fn gate_named(
    seams: &Seams,
    at_head: &Landed,
    acceptance: &Required,
    gate: &SignerId,
) -> SeamResult<Option<NamedSigner>> {
    let named = |required: &Required| {
        required
            .claims()
            .iter()
            .flat_map(|c| &c.signers)
            .find(|s| s.id == *gate && s.kinds.contains(&ClaimKind::Acceptance))
            .cloned()
    };
    if let Some(found) = named(acceptance) {
        return Ok(Some(found));
    }
    for listed in channels_at(seams.policy.as_ref(), at_head)? {
        match required_at(seams, at_head, &Audience::Channel(listed.channel)) {
            Ok(required) => {
                if let Some(found) = named(&required) {
                    return Ok(Some(found));
                }
            }
            Err(SeamError::Absent(_)) => continue,
            Err(not) => return Err(not),
        }
    }
    Ok(None)
}

/// `claim` signed as `gate` by the first bound signer that holds it at
/// hand; absent naming the identity where none does.
fn sign(seams: &Seams, claim: &Claim, gate: &SignerId) -> SeamResult<Envelope> {
    for signer in &seams.signers {
        match signer.sign(claim, gate) {
            Ok(envelope) => return Ok(envelope),
            Err(SeamError::Absent(_)) => continue,
            Err(not) => return Err(not),
        }
    }
    Err(SeamError::absent(
        &Source::new(Seam::Signer, BOUND),
        format!("identity {gate}"),
    ))
}

/// How an artifact of a version was made, as the gate tells it
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Made {
    /// A build made it: a provenance that counts names its build, or none
    /// says it was rendered.
    Built,
    /// Rendered with no build behind it, as a version's notes are: a
    /// provenance that counts names no build, and none names one.
    Rendered,
}

/// How `artifact` was made, told from the provenance of `revision`
/// attached to it alone (never to the index), counting only through a
/// signer `required` names for a provenance, within its reach, and not
/// expired (a-claim-counts-only-through-a-signer-the-policy-names):
/// rendered where such a provenance counts and none that counts names a
/// build, built otherwise, so a policy that asks no provenance judges
/// every artifact as built (every-claim-names-its-revision-and-its-build,
/// a-versions-notes-are-rendered-by-the-version-rules-tool).
fn made(
    seams: &Seams,
    required: &Required,
    revision: &Revision,
    artifact: &Digest,
    own: &[Envelope],
) -> SeamResult<Made> {
    let mut signers: Vec<NamedSigner> = Vec::new();
    for signer in required
        .claims()
        .iter()
        .filter(|c| c.kind == ClaimKind::Provenance)
        .flat_map(|c| &c.signers)
    {
        if !signers.iter().any(|s| s.id == signer.id) {
            signers.push(signer.clone());
        }
    }
    if signers.is_empty() {
        return Ok(Made::Built);
    }
    let mut rendered = false;
    for envelope in own {
        let Some(claim) = Claim::from_envelope(envelope) else {
            continue;
        };
        if claim.kind != ClaimKind::Provenance || claim.revision != *revision {
            continue;
        }
        let told = tell(
            seams,
            &signers,
            artifact,
            envelope,
            Some(claim.kind),
            None,
            None,
        )?;
        if !told.counts || told.expired {
            continue;
        }
        if claim.build.is_some() {
            return Ok(Made::Built);
        }
        rendered = true;
    }
    Ok(if rendered {
        Made::Rendered
    } else {
        Made::Built
    })
}

/// Every signer `required` names, once each, as it first names it.
fn named_in(required: &Required) -> Vec<NamedSigner> {
    let mut named: Vec<NamedSigner> = Vec::new();
    for signer in required.claims().iter().flat_map(|c| &c.signers) {
        if !named.iter().any(|n| n.id == signer.id) {
            named.push(signer.clone());
        }
    }
    named
}

/// Whether `wanted` names `signer` as one that may claim both
/// provenance and acceptance, the one host that offers and accepts.
fn offers_and_accepts(wanted: &RequiredClaim, signer: &SignerId) -> bool {
    wanted.signers.iter().any(|s| {
        s.id == *signer
            && s.kinds.contains(&ClaimKind::Provenance)
            && s.kinds.contains(&ClaimKind::Acceptance)
    })
}

/// One version of `component` being judged by the gate signing as
/// `gate`: its revision, its index, the claims attached to the index,
/// and each artifact in the index's order with how it was made and the
/// claims attached to it.
struct Judging<'a> {
    seams: &'a Seams,
    gate: &'a SignerId,
    component: &'a ComponentName,
    version: &'a Version,
    revision: &'a Revision,
    index: &'a Digest,
    on_index: Vec<Envelope>,
    artifacts: Vec<(Digest, Made, Vec<Envelope>)>,
}

/// What one policy's judgment of every artifact came to.
enum Count {
    /// Every required claim found, for every artifact: the envelopes that
    /// satisfied each, in order; the makers of the provenance counted;
    /// and whether the gate's own identity made one.
    Satisfied {
        claims: Vec<Digest>,
        offered_by: Vec<SignerId>,
        one_host: bool,
    },
    /// The first artifact and the first required claim found wanting.
    Wanting {
        artifact: Digest,
        wanting: RequiredClaim,
        why: WhyWanting,
    },
}

impl Judging<'_> {
    /// Whether the index holds any claim of acceptance of timber's form,
    /// whoever made it.
    fn holds_acceptance(&self) -> bool {
        self.on_index
            .iter()
            .filter_map(Claim::from_envelope)
            .any(|c| c.kind == ClaimKind::Acceptance)
    }

    /// The envelope of an acceptance of the index that `named`, the
    /// gate's identity, made and may make, and whether it said one host;
    /// none where the gate made none, a forged one by another signer
    /// among them.
    fn already(&self, named: &NamedSigner) -> SeamResult<Option<(Digest, bool)>> {
        for envelope in &self.on_index {
            let Some(claim) = Claim::from_envelope(envelope) else {
                continue;
            };
            if claim.kind != ClaimKind::Acceptance || claim.subject != *self.index {
                continue;
            }
            let told = tell(
                self.seams,
                std::slice::from_ref(named),
                self.index,
                envelope,
                Some(claim.kind),
                None,
                None,
            )?;
            if told.counts && told.made_by.as_ref() == Some(self.gate) {
                let one_host = claim.body["offered"]["one_host"].as_bool();
                return Ok(Some((told.envelope, one_host.unwrap_or(false))));
            }
        }
        Ok(None)
    }

    /// Each artifact, in the index's order, against each claim required
    /// of artifacts made its way, in the policy's order; the first
    /// wanting refuses the whole
    /// (a-version-with-one-refused-artifact-is-refused-whole,
    /// a-versions-notes-are-rendered-by-the-version-rules-tool).
    fn count(&self, required: &Required) -> SeamResult<Count> {
        let named = named_in(required);
        let (mut claims, mut offered_by, mut one_host) = (Vec::new(), Vec::new(), false);
        for (artifact, made, own) in &self.artifacts {
            let asked = required
                .claims()
                .iter()
                .filter(|c| c.asked_of.asks(*made == Made::Built));
            for wanted in asked {
                match self.found(wanted, artifact, own, &named)? {
                    Ok((envelope, maker)) => {
                        claims.push(envelope);
                        if wanted.kind == ClaimKind::Provenance {
                            one_host |= maker == *self.gate;
                            if !offered_by.contains(&maker) {
                                offered_by.push(maker);
                            }
                        }
                    }
                    Err(why) => {
                        return Ok(Count::Wanting {
                            artifact: artifact.clone(),
                            wanting: wanted.clone(),
                            why,
                        })
                    }
                }
            }
        }
        Ok(Count::Satisfied {
            claims,
            offered_by,
            one_host,
        })
    }

    /// The envelope of the first claim that counts for `wanted`, among
    /// those attached to `artifact` and then to the index, which a claim
    /// about the version is, or why none does: a claim counts only for
    /// the revision it names
    /// (every-claim-names-its-revision-and-its-build), through a signer
    /// `wanted` names within its reach
    /// (a-claim-counts-only-through-a-signer-the-policy-names), and never
    /// from an identity that has expired
    /// (a-lapsed-signers-signature-is-made-and-expired). A rebuild counts
    /// only from a signer other than the provenance's maker, saying the
    /// digests matched. A provenance the gate's own identity made refuses
    /// the version unless the policy lets that signer claim acceptance
    /// too (offering-is-never-trusting), so every provenance is read
    /// before the first that counts is answered.
    fn found(
        &self,
        wanted: &RequiredClaim,
        artifact: &Digest,
        own: &[Envelope],
        named: &[NamedSigner],
    ) -> SeamResult<Result<(Digest, SignerId), WhyWanting>> {
        let attached = own
            .iter()
            .map(|e| (artifact, e))
            .chain(self.on_index.iter().map(|e| (self.index, e)));
        let (mut near, mut first) = (None, None);
        for (on, envelope) in attached {
            let Some(claim) = Claim::from_envelope(envelope) else {
                continue;
            };
            if claim.revision != *self.revision {
                continue;
            }
            let told = match wanted.kind {
                // A verdict counts carried in the provenance, for the
                // check required and the provenance's build, passing
                // (every-claim-names-its-revision-and-its-build).
                ClaimKind::Verdict => {
                    let Some(provenance) = Provenance::of(&claim) else {
                        continue;
                    };
                    let mut told = Vec::new();
                    for carried in &provenance.carried {
                        if wanted.check.as_ref() != Some(&carried.check)
                            || claim.build.as_ref() != Some(&carried.build)
                            || carried.outcome != Outcome::Pass
                        {
                            continue;
                        }
                        told.push(tell(
                            self.seams,
                            &wanted.signers,
                            on,
                            &carried.envelope,
                            Some(ClaimKind::Verdict),
                            Some(carried.check.clone()),
                            Some(envelope.digest()),
                        )?);
                    }
                    told
                }
                kind if kind == claim.kind => vec![tell(
                    self.seams,
                    &wanted.signers,
                    on,
                    envelope,
                    Some(kind),
                    None,
                    None,
                )?],
                _ => continue,
            };
            for told in told {
                let (true, Some(maker)) = (told.counts, told.made_by) else {
                    continue;
                };
                if told.expired {
                    near.get_or_insert(WhyWanting::Expired { signer: maker });
                    continue;
                }
                if wanted.kind == ClaimKind::Rebuild
                    && (self.offerers(artifact, own, named)?.contains(&maker)
                        || claim.body.get("matched") != Some(&Value::Bool(true)))
                {
                    near.get_or_insert(WhyWanting::Unmatched { signer: maker });
                    continue;
                }
                if wanted.kind != ClaimKind::Provenance {
                    return Ok(Ok((told.envelope, maker)));
                }
                if maker == *self.gate && !offers_and_accepts(wanted, &maker) {
                    return Ok(Err(WhyWanting::OfferedByGate { signer: maker }));
                }
                first.get_or_insert((told.envelope, maker));
            }
        }
        Ok(first.ok_or_else(|| near.unwrap_or(WhyWanting::Missing)))
    }

    /// `channel` judged under its own policy at the head, each artifact by
    /// the making told under acceptance
    /// (a-versions-notes-are-rendered-by-the-version-rules-tool), and,
    /// where the gate is among its promoters and the policy is satisfied,
    /// moved to the index: a promotion in the one body every promotion
    /// holds, signed as the gate naming the chain's head as its
    /// predecessor, appended to the chain, attached to the index, and only
    /// then the channel's name in the store moved from where the old head
    /// left it (a-name-moves-only-from-the-digest-it-is-expected-at,
    /// a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
    /// a-promotion-is-appended-only-after-its-predecessor-is-the-head,
    /// a-channel-moves-only-from-the-version-it-is-at). A refused append,
    /// a fork or any other answer is the channel's, and nothing after it
    /// is done or retried.
    fn promote(&self, at_head: &Landed, channel: &ChannelId, when: u64) -> SeamResult<Moved> {
        // 1: the channel's own policy at the head
        // (the-policy-is-read-from-a-landed-revision), and the gate one
        // of the signers whose promotion of it counts
        // (offering-is-never-trusting,
        // a-claim-counts-only-through-a-signer-the-policy-names).
        let audience = Audience::Channel(channel.clone());
        let required = required_at(self.seams, at_head, &audience)?;
        may_promote(&required, self.gate)?;
        let claims = match self.count(&required)? {
            Count::Satisfied { claims, .. } => claims,
            Count::Wanting {
                artifact,
                wanting,
                why,
            } => {
                return Ok(Moved::Held {
                    artifact,
                    wanting,
                    why,
                    unrecorded: None,
                })
            }
        };

        // 2: the chain's head, read from the ledger itself, or, where the
        // keeper holds none of it while the channel's name in the store
        // names an index, from the claims attached there, each counted as
        // `timber promote` counts them: what the channel moves from, and
        // the promotion the next one follows
        // (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
        // a-promotion-is-appended-only-after-its-predecessor-is-the-head,
        // timbers-gate-brings-a-channels-attached-chain-before-its-first-append).
        let kept = kept(self.seams, &required, channel)?;
        let head = match kept.chain.last() {
            Some(envelope) => Some((envelope.digest(), promotion_of(channel, envelope)?)),
            None => None,
        };
        let from = head.as_ref().map(|(_, p)| p.to.clone());
        if from.as_ref().is_some_and(|m| m.index == *self.index) {
            kept.bring(self.seams.ledger.as_ref(), channel)?;
            return Ok(Moved::There {
                at: self.index.clone(),
            });
        }

        // 3: the promotion, signed as the gate and asked by it, its own
        // act on the publish that told it, whatever approvers the channel
        // names
        // (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
        // the-asker-of-a-promotion-is-a-signer-the-gate-verified).
        let promotion = Promotion {
            channel: channel.name.clone(),
            component: self.component.clone(),
            to: timber_seams::Moved {
                version: self.version.clone(),
                index: self.index.clone(),
            },
            from,
            predecessor: head.map(|(digest, _)| digest),
            asked_by: self.gate.clone(),
            asker: None,
            cause: None,
            policy: Satisfied {
                revision: at_head.revision().clone(),
                claims,
            },
            at: when,
        };
        let envelope = sign(
            self.seams,
            &promotion.claim(self.revision.clone()),
            self.gate,
        )?;

        // 4 to 6: the ledger first, the chain brought before the gate's
        // own claim, then the index, then the name.
        kept.bring(self.seams.ledger.as_ref(), channel)?;
        self.seams
            .ledger
            .append(channel, &envelope, promotion.predecessor.as_ref())?;
        self.seams.store.attach(self.index, &envelope)?;
        let from = promotion.from.map(|from| from.index);
        let name = follow(
            self.seams.store.as_ref(),
            self.seams.ledger.as_ref(),
            channel,
            &channel_name(channel),
            from.as_ref(),
        )?;
        Ok(Moved::Promoted {
            from,
            to: self.index.clone(),
            promotion: envelope.digest(),
            name,
        })
    }

    /// Which of `named` made each provenance of the version's revision
    /// attached to `artifact`.
    fn offerers(
        &self,
        artifact: &Digest,
        own: &[Envelope],
        named: &[NamedSigner],
    ) -> SeamResult<Vec<SignerId>> {
        let mut makers = Vec::new();
        for envelope in own {
            let Some(claim) = Claim::from_envelope(envelope) else {
                continue;
            };
            if claim.kind != ClaimKind::Provenance || claim.revision != *self.revision {
                continue;
            }
            let told = tell(
                self.seams,
                named,
                artifact,
                envelope,
                Some(claim.kind),
                None,
                None,
            )?;
            makers.extend(told.made_by);
        }
        Ok(makers)
    }
}
