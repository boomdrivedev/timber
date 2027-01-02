//! The check of a version's proof with the reader's own policy and nothing
//! else: what `timber verify --proof` answers. The proof names nobody to
//! trust, so the reader gives the policy file or one signer, the repository's
//! address, the component, the channel and the governed branch, and each
//! record counts by them alone
//! (a-bundle-is-verified-under-a-given-root-with-no-service). A file that the
//! reader has is compared with the version's file of its name.
//!
//! The last move is judged by the one check of a move,
//! [`check::head`], over the file's own records. What no file can show is
//! taken out of that judgment and named, so it never counts and hides no
//! refusal beside it: a soak, a required check, what a bound channel held, a
//! landing that a key's record rests on, a key service's key, and whether a
//! key is a person's. Each earlier move is told and not judged, since the
//! file holds one version's index and claims alone.
//!
//! It reads no file, clock, store or service.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use serde_json::Value;
use timber_seams::once::two_ways;
use timber_seams::{
    utc, ActRefused, Address, Asker, Audience, Branch, Chain, ChannelId, ChannelName, Check, Claim,
    ClaimKind, ComponentName, DeclaredChannel, Digest, EcosystemName, Envelope, HeldReports,
    IndexMeta, InstallationName, Made, NamedSigner, Outcome, Promotion, Proof, Read, Required,
    RequiredClaim, Revision, Satisfied, SeamError, SeamResult, SignedAs, Signer, SignerId, Source,
    Unbuilt, Verdicts, Version, Why, FILE, IN_TOTO, NOTES,
};

use crate::check::{self, Count, Found, Head, Judging, Placing, Reading};
use crate::checking::{Bound, Chains, Checking, HeldBefore, Versions, Withdrawal};
use crate::entries::{Names, SignerEntries, Vouchers};
use crate::followed::{bytes_of, order};
use crate::index;
use crate::landed::{self, policy_at, Landed};
use crate::names::{self, tell_for, ReadFor, Repository};
use crate::policy::{Blob, Givens, Parsed, ReadFrom};
use crate::profiles::signer::kms::{Kms, NO_SERVICE};
use crate::profiles::signer::workflow::{named_identity, Root};
use crate::profiles::signer::{ends, following, public_key, public_key::PublicKey};
use crate::provenance::Provenance;
use crate::told::{tell_carried, tell_run, Recorded, Told, Vouching};

/// The source that an answer about the proof names.
fn source() -> Source {
    Source::host("proof")
}

fn refused(said: String) -> SeamError {
    SeamError::refused(&source(), Why::Said, Some(said))
}

/// The one signer that a reader names in place of a policy file
/// (what-a-proofs-reader-says-for-itself).
pub enum OneSigner<'a> {
    /// A workflow by its identity with its branch, as the certificate of a run
    /// has it.
    Workflow(&'a str),
    /// The bytes of a file that holds a public key, and the name that the
    /// reader gives the file.
    Key { file: &'a str, bytes: &'a [u8] },
}

/// The name that a policy of [`OneSigner`] gives its signer, and an answer
/// with it.
pub const ONE_SIGNER: &str = "signer";

impl OneSigner<'_> {
    /// Its key in a table of `[signers]` with that key's value, and the PEM
    /// that a file beside the policy would hold; or the words why the file
    /// holds no public key, which quote nothing of it.
    fn listed(&self) -> Result<(&'static str, String, Option<&[u8]>), String> {
        const PEM: &str = "signer.pem";
        let bytes = match self {
            OneSigner::Workflow(identity) => return Ok(("workflow", identity.to_string(), None)),
            OneSigner::Key { bytes, .. } => *bytes,
        };
        if public_key::listing(bytes, None).is_ok() {
            return Ok(("public_key", PEM.into(), Some(bytes)));
        }
        let line = std::str::from_utf8(bytes).ok().map(str::trim);
        let ssh = line.filter(|line| ssh_key::PublicKey::from_openssh(line).is_ok());
        let line = ssh.ok_or(
            "it holds no public key, which is a P-256 key in PEM or an SSH key in one line, as a \
             .pub file has it",
        )?;
        Ok(("ssh", line.into(), None))
    }
}

/// The reader's own policy file. Nothing of it landed anywhere that the
/// reader can show, so an answer names the file where another check names a
/// revision.
pub struct Given {
    policy: Parsed,
    named: Revision,
}

impl Given {
    /// `text`, the policy file named `file`, with each root file that it
    /// names read through `blob`; unreadable as the policy's reader answers.
    pub fn read(file: &str, text: Vec<u8>, blob: Blob) -> SeamResult<Given> {
        let named = Revision::new(file);
        let from = ReadFrom::Reader(file.to_string());
        let policy = Parsed::new(from, Givens::shipped()?, Some(text), blob)?;
        Ok(Given { policy, named })
    }

    /// The policy of a reader who trusts `signer` alone: for build records and
    /// for the moves of `channel` of `component`, which is bound to no other,
    /// and each artifact has to have a build record by it. It takes no key's
    /// word for a landing. Unreadable naming the signer as the reader gave it.
    pub fn of_one(
        signer: &OneSigner<'_>,
        component: &ComponentName,
        channel: &ChannelName,
    ) -> SeamResult<Given> {
        let named = match signer {
            OneSigner::Workflow(identity) => identity,
            OneSigner::Key { file, .. } => file,
        };
        let (key, value, pem) = signer.listed().map_err(|said| {
            SeamError::unreadable(&Source::host(named), "the signer's file", Some(said))
        })?;
        let text = |text: &str| toml::Value::String(text.into()).to_string();
        let policy = format!(
            "[[component]]\nname = {}\noutputs = [\"any\"]\npaths = [\"**\"]\nprefix = \"v\"\n\
             [signers.{ONE_SIGNER}]\n{key} = {}\nkinds = [\"provenance\", \"promotion\"]\n\
             [acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"{ONE_SIGNER}\"] }}]\n",
            text(component.as_str()),
            text(&value)
        );
        let from = ReadFrom::Reader(format!("--signer {named}"));
        let named = Revision::new(format!("--signer {named}"));
        let beside = |_: &str| Ok(pem.map(<[u8]>::to_vec));
        let policy = Parsed::new(
            from,
            Givens::one(channel),
            Some(policy.into_bytes()),
            &beside,
        )?;
        Ok(Given { policy, named })
    }
}

/// What the reader gives beside the proof, and never takes from it: whom
/// they trust, whose version it has to be, the channel that they follow, and
/// the move that they last took; and the files that they have.
#[derive(Clone, Copy)]
pub struct Anchors<'a> {
    pub policy: &'a Given,
    pub repository: &'a Address,
    pub component: &'a ComponentName,
    pub channel: &'a ChannelName,
    pub branch: &'a Branch,
    pub taken: Taken<'a>,
    pub files: &'a [Had],
}

/// A file that the reader has: its name, which has to be the one that the
/// version gives it, and the SHA-256 of its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Had {
    pub name: String,
    pub digest: Digest,
}

/// What the reader says of the move that they last took. There is no third
/// way, so an old proof never passes in silence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken<'a> {
    /// The move by its signed payload's digest ([`Checked::last_move`]).
    Move(&'a Digest),
    /// The reader says that they take their first, or their first since the
    /// repository has a new address.
    First,
}

impl<'a> Taken<'a> {
    fn given(self) -> Option<&'a Digest> {
        match self {
            Taken::Move(digest) => Some(digest),
            Taken::First => None,
        }
    }
}

/// What the check answers for a proof whose moves are one chain and whose
/// index is the last move's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Checked {
    pub repository: Address,
    pub component: ComponentName,
    pub channel: ChannelName,
    /// The governed branch.
    pub branch: Branch,
    pub version: Version,
    pub index: Digest,
    /// The digest of the last move's signed payload, which the reader gives as
    /// the last one taken the next time. No byte outside the payload is
    /// signed, so an envelope altered on the way gives the same.
    #[serde(rename = "move")]
    pub last_move: Digest,
    /// Whether the last move counts, which it does only where `not_checked` is
    /// empty, and each file that the reader gave matches.
    pub holds: bool,
    pub start: Start,
    /// Each file of the version, in the index's order.
    pub files: Vec<File>,
    /// Each file that the reader gave, in their order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub given: Vec<Compared>,
    /// The manifest of the version's notes, which are no file to install,
    /// where the index names them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<Digest>,
    pub claims: Vec<ClaimTold>,
    /// Each record that holds no claim that this timber knows.
    pub unknown: Vec<Unknown>,
    /// The moves before the last, oldest first.
    pub earlier: Vec<Earlier>,
    pub last: Last,
    /// Each thing that no file can show and that the policy asks for or the
    /// last move needs; empty wherever that move counts. A claim that nothing
    /// asks for says at its own place in `claims` that it is not checked.
    pub not_checked: Vec<Unshown>,
    /// Each signer of a record here whose key the policy reads from a file:
    /// no service was asked whether the key was disabled.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub disabled_not_asked: Vec<SignerId>,
    /// The time that the last move names: a newer one cannot be seen.
    pub as_of: String,
}

/// A file of the version, which whoever installs it compares its bytes with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct File {
    pub name: EcosystemName,
    /// The SHA-256 of the file's own bytes, as its manifest names it.
    pub digest: Digest,
}

/// A file that the reader gave, held to the proof. It says nothing of the
/// version: right bytes of one that does not count match too.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Compared {
    pub name: String,
    /// The SHA-256 of the reader's bytes.
    pub digest: Digest,
    #[serde(flatten)]
    pub answer: Match,
}

/// Whether a reader's file is the version's, in words of its own, since what
/// counts is a record or a move.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "answer", rename_all = "snake_case")]
pub enum Match {
    Matches,
    Refused { why: String },
}

impl Compared {
    /// `had` held to `files`, the version's, by its name and its bytes: the
    /// bytes alone would pass one system's program under another's name.
    fn with(had: &Had, files: &[File]) -> Compared {
        let named = files.iter().find(|file| file.name.as_str() == had.name);
        let answer = match named {
            Some(file) if file.digest == had.digest => Match::Matches,
            _ => {
                let mut why = match named {
                    Some(file) => format!(
                        "its SHA-256 is {}, and the proof gives {} for {}",
                        had.digest.hex(),
                        file.digest.hex(),
                        had.name
                    ),
                    None if files.is_empty() => "the version has no file".into(),
                    None => {
                        let names: Vec<&str> =
                            files.iter().map(|file| file.name.as_str()).collect();
                        let names = names.join(", ");
                        format!("the version has no file {}; it has {names}", had.name)
                    }
                };
                if let Some(other) = files.iter().find(|file| file.digest == had.digest) {
                    why += &format!("; its bytes are those of {}", other.name);
                }
                Match::Refused { why }
            }
        };
        Compared {
            name: had.name.clone(),
            digest: had.digest.clone(),
            answer,
        }
    }
}

/// A kind of record of a proof, and who signed one, as the record itself names
/// them, which nothing has checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub record: String,
    pub by: String,
}

/// Who signed the records of `proof`, by what each names itself: a workflow by
/// its certificate's identity, and any other by its signer's name and its
/// key's. Each once, the claims in the proof's order and then the moves.
pub fn named(proof: &Proof) -> Vec<Named> {
    let kind = |envelope: &Envelope| match Claim::from_envelope(envelope) {
        Some(claim) => claim.kind.name().to_string(),
        None => Unknown::of(envelope).named,
    };
    let claims = proof
        .claims
        .iter()
        .map(|envelope| (kind(envelope), envelope));
    let moves = proof.moves.iter().map(|envelope| ("move".into(), envelope));
    let mut told: Vec<Named> = Vec::new();
    for (record, envelope) in claims.chain(moves) {
        let by = match (named_identity(envelope), envelope.sole()) {
            (Some(identity), _) => identity,
            (None, Some(signature)) => format!("{}, key {}", signature.signer, signature.keyid),
            (None, None) => "no one signer".into(),
        };
        let one = Named { record, by };
        if !told.contains(&one) {
            told.push(one);
        }
    }
    told
}

/// Where the proof's moves begin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Start {
    pub version: Version,
    pub index: Digest,
    /// Whether that move is the channel's first.
    pub first: bool,
    /// Whether the reader gave the move that they last took, which is then one
    /// of the proof's.
    pub compared: bool,
}

/// One of three answers, which no reader takes for another.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "answer", rename_all = "snake_case")]
pub enum Answer {
    Counts,
    Refused { why: String },
    NotChecked { why: String },
}

/// One claim of the proof, or a result that a build record carries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ClaimTold {
    /// The file or index that it is about, by its name in the index.
    pub about: String,
    pub on: Digest,
    pub claim: Digest,
    pub kind: ClaimKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check: Option<Check>,
    /// The signer of the policy that made it, none where none did.
    pub signer: Option<SignerId>,
    pub expired: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carried_in: Option<Digest>,
    #[serde(flatten)]
    pub answer: Answer,
    /// The signer that its envelope names, whoever made it.
    #[serde(skip)]
    named: Option<SignerId>,
}

/// A record of the proof that holds no claim that this timber knows, told by
/// the type that it names and never as counting. It decides nothing
/// (timbers-verify-checks-its-own-steps-and-tells-another-tools-as-not-checked).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Unknown {
    pub claim: Digest,
    /// Its statement's `predicateType`, or its payload's type where it holds
    /// no statement.
    #[serde(rename = "type")]
    pub named: String,
    /// Always [`Answer::NotChecked`].
    #[serde(flatten)]
    pub answer: Answer,
}

impl Unknown {
    fn of(envelope: &Envelope) -> Unknown {
        let statement = serde_json::from_slice::<Value>(&envelope.payload).ok();
        let named = statement
            .as_ref()
            .and_then(|statement| statement["predicateType"].as_str())
            .unwrap_or(&envelope.payload_type);
        Unknown {
            claim: envelope.digest(),
            named: named.to_string(),
            answer: Answer::NotChecked {
                why: "this timber knows no claim of its type and form".into(),
            },
        }
    }
}

/// A move before the last: who signed it, where the policy given tells that.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Earlier {
    pub claim: Digest,
    pub version: Version,
    pub index: Digest,
    pub signer: Option<SignerId>,
}

/// The last move, judged.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Last {
    pub claim: Digest,
    pub version: Version,
    pub index: Digest,
    pub signer: Option<SignerId>,
    /// The person who signed it, none where it is no person's move.
    pub person: Option<SignerId>,
    /// The claims that met the policy.
    pub met: Vec<Digest>,
    /// What shows that the version was built from a merged commit, where the
    /// move counts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub landing: Option<LandingBy>,
    /// The signers whose word that is, none where it is a run's certificate.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub vouched_by: Vec<SignerId>,
    #[serde(flatten)]
    pub answer: Answer,
}

/// A thing that no file can show: its fixed word, which a program reads, and
/// the words for a person.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Unshown {
    pub kind: UnshownKind,
    pub why: String,
}

/// The word of a thing that no file can show, which never changes its meaning
/// (every-tool-prints-an-error-in-one-json-form). A new thing gets a word of
/// its own, and a reader that does not know a word deploys nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UnshownKind {
    /// Whether the key that made the last move, which the policy lists, is a
    /// person's.
    Person,
    /// What the channel that this one is bound to held.
    Bound,
    /// That what a key signed landed, where the policy does not take its word.
    Landing,
    /// A soak.
    Soak,
    /// A check that the channel requires.
    Check,
    /// Whether a key that the policy lists by its name in a key service signed
    /// the last move, or a claim that the policy asks for.
    KeyService,
    /// Who signed the last move, or a claim that the policy asks for, where
    /// the envelope names a person whose keys the policy does not hold.
    Claim,
    /// Whether the last move came before the version was withdrawn, where the
    /// reader's policy withdraws it.
    Withdrawn,
}

impl UnshownKind {
    fn told(self, why: String) -> Unshown {
        Unshown { kind: self, why }
    }
}

/// What shows that a version was built from a commit merged into the governed
/// branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LandingBy {
    /// Each signature's certificate names a run on that branch.
    Run,
    /// The word of a key, which the reader's own policy takes
    /// (what-a-proofs-reader-says-for-itself).
    Key,
}

/// `proof` checked with what `reader` gives under Sigstore's trusted root
/// `root`, as of `at`, in seconds since the Unix epoch, by which a host key's
/// listing is told expired.
pub fn check(proof: &Proof, reader: &Anchors<'_>, root: &Root, at: i64) -> SeamResult<Checked> {
    let mut signers = following(root, at);
    signers.insert(0, Box::new(PublicKey { at }));
    told_by(proof, reader, signers)
}

/// [`check`], each signature told by `signers`, in order.
///
/// Refused as a whole where nothing of the proof can be told: its moves are
/// not one chain of the channel, the one that the reader last took is none of
/// them, its index is not the last move's, its manifests are not the index's,
/// one of them is not the bytes that its digest names, or the index names what
/// is no plain file.
pub fn told_by(
    proof: &Proof,
    reader: &Anchors<'_>,
    signers: Vec<Box<dyn Signer>>,
) -> SeamResult<Checked> {
    let signers: Vec<Box<dyn Signer>> = signers
        .into_iter()
        .map(|signer| Box::new(OfOne(signer)) as Box<dyn Signer>)
        .collect();
    let signers = &signers;
    let Given { policy, named } = reader.policy;
    let word = policy.word();
    let landed = Landed::recorded(reader.branch, named).by_the_word_of(word.vouching);
    read_one_way(proof)?;
    let listed = landed::listed(policy, &landed, reader.channel, reader.component)?;
    let mut given = order::given(&proof.moves, std::slice::from_ref(&listed))?;
    if let Some(stranger) = given.strangers.drain(..).find_map(|told| told.answer.err()) {
        return Err(stranger);
    }
    let links = given.of(&listed.channel);
    let taken = reader.taken.given();
    whole(links, taken)?;
    let Some((last, before)) = links.split_last() else {
        return Err(refused("the proof holds no move".into()));
    };
    let start = start(links, taken)?;
    let to = &last.promotion.to;
    let index = index_of(proof, &to.index)?;
    let (files, notes) = files(proof, &index)?;

    let checker = Checker {
        reader,
        signers,
        landed: &landed,
        listed: &listed,
        revision: index.revision().unwrap_or(&last.revision).clone(),
        index: &index,
        digest: &to.index,
        claims: by_subject(proof),
        repository: Own(reader.repository),
    };
    let (mut claims, unknown) = checker.claims(proof)?;
    let last = &checker.counted_then(last, &claims);
    for told in &mut claims {
        let counted = last.promotion.policy.claims.contains(&told.claim);
        if told.expired && told.answer == Answer::Counts && !counted {
            told.answer = Answer::Refused {
                why: "the listing of its signer has ended, and it is not among the claims that \
                      the last move names and that counted then: one whose signer's listing had \
                      ended before that move did not"
                    .into(),
            };
        }
    }
    let earlier = checker.earlier(before)?;
    // A claim whose signer no file can tell is asked about only where the move
    // is refused without it.
    let (mut last_told, not_checked) = match checker.of_the_told().judged(last, &claims)? {
        (
            Last {
                answer: Answer::Refused { .. },
                ..
            },
            _,
        ) => checker.judged(last, &claims)?,
        judged => judged,
    };
    if last_told.answer == Answer::Counts {
        last_told.vouched_by = checker.vouched_by(last, &last_told, &claims)?;
        last_told.landing = Some(match last_told.vouched_by.is_empty() {
            true => LandingBy::Run,
            false => LandingBy::Key,
        });
    }
    let made = claims.iter().map(|told| &told.signer);
    let made = made.chain(earlier.iter().map(|told| &told.signer));
    let made: BTreeSet<&SignerId> = made.chain([&last_told.signer]).flatten().collect();
    let mut disabled_not_asked = word.unasked;
    disabled_not_asked.retain(|signer| made.contains(signer));
    let had = reader.files.iter();
    let given: Vec<Compared> = had.map(|had| Compared::with(had, &files)).collect();
    let all_match = given.iter().all(|file| file.answer == Match::Matches);
    Ok(Checked {
        repository: reader.repository.clone(),
        component: reader.component.clone(),
        channel: reader.channel.clone(),
        branch: reader.branch.clone(),
        version: to.version.clone(),
        index: to.index.clone(),
        last_move: last.envelope.payload_digest(),
        holds: last_told.answer == Answer::Counts && all_match,
        start,
        files,
        given,
        notes,
        claims,
        unknown,
        earlier,
        last: last_told,
        not_checked: not_checked.0,
        disabled_not_asked,
        as_of: utc(last.promotion.at),
    })
}

/// `links`, the proof's moves in their order, are one chain without a gap: a
/// move after the first names no move that the proof lacks, refused
/// [`Why::NoPredecessor`] naming both otherwise. Only the first may name one
/// that lacks. Where two or more do, `from`, the signed payload of the move
/// that the reader last took, says which part the proof begins with; without it the moves cannot
/// say, and the others are named beside the refusal. A proof of one move is
/// whole too, though that one names a move before it: a version that is
/// applied again, and the first move under a new address, are such.
fn whole(links: &[order::Link<'_>], from: Option<&Digest>) -> SeamResult<()> {
    let mut lacking: Vec<(usize, &order::Link<'_>, &Digest)> = links
        .iter()
        .enumerate()
        .filter_map(|(at, link)| Some((at, link, link.before.as_ref().err()?)))
        .collect();
    let rooted = links
        .first()
        .is_some_and(|link| matches!(link.before, Ok(None)));
    if !rooted {
        let given = from.and_then(|from| {
            links
                .iter()
                .position(|link| link.envelope.payload_digest() == *from)
        });
        let begins = given.and_then(|given| lacking.iter().rposition(|(at, ..)| *at <= given));
        if begins.is_some() || lacking.len() == 1 {
            lacking.remove(begins.unwrap_or(0));
        }
    }
    let Some(((_, link, missing), others)) = lacking.split_first() else {
        return Ok(());
    };
    let others: Vec<String> = others
        .iter()
        .map(|(_, link, missing)| {
            format!("{} names {missing}, which is not given either", link.digest)
        })
        .collect();
    Err(SeamError::refused(
        &source(),
        Why::NoPredecessor {
            of: link.digest.clone(),
            missing: (*missing).clone(),
        },
        (!others.is_empty()).then(|| others.join("; ")),
    ))
}

/// A signer that tells an envelope of exactly one signature alone, a result
/// that a build record carries among them: of two, one reader would take the
/// first, and another any that is good.
struct OfOne(Box<dyn Signer>);

impl Signer for OfOne {
    fn sign(&self, claim: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
        self.0.sign(claim, identity)
    }

    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        signed_as: SignedAs,
    ) -> SeamResult<Made> {
        if attestation.sole().is_none() {
            return Err(SeamError::refused(
                &source(),
                Why::NoNamedSigner {
                    checked: signers.iter().map(|named| named.id.clone()).collect(),
                },
                Some(signatures(attestation)),
            ));
        }
        self.0.verify(attestation, signers, signed_as)
    }

    fn listing_of(&self, attestation: &Envelope, signed_as: SignedAs) -> Option<String> {
        self.0.listing_of(attestation, signed_as)
    }

    fn fingerprint_of(&self, listing: &str) -> Option<String> {
        self.0.fingerprint_of(listing)
    }

    fn reads(&self, listing: &NamedSigner) -> bool {
        self.0.reads(listing)
    }

    fn lists_a_key(&self, listing: &NamedSigner) -> bool {
        self.0.lists_a_key(listing)
    }
}

/// Why `envelope`, which has not one signature, counts for nothing.
fn signatures(envelope: &Envelope) -> String {
    let held = envelope.signatures.len();
    format!("its envelope has {held} signatures, and a signed record has one")
}

/// Refused where a payload, an index or a manifest of `proof`, or the payload
/// of a result that a build record carries, gives one member twice, or is not
/// read whole for another reason: two readers would read two records of it,
/// both under one good signature. The proof and its envelopes were held to the
/// same as they were read. A payload of another type than a statement's is
/// asked nothing, since nobody reads it.
fn read_one_way(proof: &Proof) -> SeamResult<()> {
    let one_way = |what: &dyn Fn() -> String, bytes: &[u8]| match two_ways(bytes) {
        Some(said) => Err(refused(format!(
            "two readers may read {} in two ways: {said}",
            what()
        ))),
        None => Ok(()),
    };
    let statement = |envelope: &&Envelope| envelope.payload_type == IN_TOTO;
    for (digest, bytes) in proof.indexes.iter().chain(&proof.manifests) {
        one_way(&|| digest.to_string(), &bytes.0)?;
    }
    let records = proof.claims.iter().chain(&proof.moves);
    for envelope in records.filter(statement) {
        one_way(
            &|| format!("the payload of {}", envelope.digest()),
            &envelope.payload,
        )?;
        let claim = Claim::from_envelope(envelope);
        let record = claim.as_ref().and_then(Provenance::of);
        let carried = record.iter().flat_map(|record| &record.carried);
        for result in carried.map(|result| &result.envelope).filter(statement) {
            one_way(
                &|| format!("the payload of the result {}", result.digest()),
                &result.payload,
            )?;
        }
    }
    Ok(())
}

/// Where the moves begin, at the first of `links`. Refused where `from`, the
/// move that the reader last took, is none of them, naming it and the moves
/// held, each by its signed payload's digest: a move names every one before it, so a proof that lacks it was made
/// before that move, whatever version runs.
fn start(links: &[order::Link<'_>], from: Option<&Digest>) -> SeamResult<Start> {
    let moves = || {
        let named = |link: &order::Link<'_>| {
            (
                link.envelope.payload_digest(),
                link.promotion.to.version.clone(),
            )
        };
        links.iter().map(named)
    };
    if let Some(from) = from.filter(|from| moves().all(|(digest, _)| digest != **from)) {
        let held: Vec<String> = moves()
            .map(|(digest, version)| format!("{digest}, to {version}"))
            .collect();
        return Err(refused(format!(
            "the proof does not hold the move given as the last one taken, {from}: its moves are {}",
            held.join("; ")
        )));
    }
    let first = &links[0].promotion;
    Ok(Start {
        version: first.to.version.clone(),
        index: first.to.index.clone(),
        first: first.predecessor.is_none(),
        compared: from.is_some(),
    })
}

/// The one index of `proof`, which has to be `wanted`, the last move's, and
/// the bytes that its digest names.
fn index_of(proof: &Proof, wanted: &Digest) -> SeamResult<IndexMeta> {
    let held: Vec<&str> = proof.indexes.keys().map(Digest::as_str).collect();
    if held != [wanted.as_str()] {
        return Err(refused(format!(
            "the last move is to the index {wanted}, and the proof holds {}",
            if held.is_empty() {
                "no index".to_string()
            } else {
                held.join(", ")
            }
        )));
    }
    let bytes = bytes_of(&proof.indexes, wanted, &source(), || {
        format!("the index {wanted}")
    })?;
    index::read(bytes).map_err(|said| {
        SeamError::unreadable(&source(), format!("{wanted} as an index"), Some(said))
    })
}

/// Each file that `index` names, by the SHA-256 that its manifest gives, and
/// the manifest of the version's notes, which timber writes and nobody
/// installs. Refused naming it where the index names anything else, since only
/// a plain file is told by the SHA-256 of its own bytes, and where it names two
/// files by one name, since a name then tells neither. The
/// manifests of `proof` have to be those that the index names, each once and
/// no other, and each the bytes that its digest names: so a file's own
/// SHA-256 is as good as the signed record that names the index.
fn files(proof: &Proof, index: &IndexMeta) -> SeamResult<(Vec<File>, Option<Digest>)> {
    let named = |digest: &Digest| index.artifacts().iter().any(|held| held.digest == *digest);
    if let Some(other) = proof.manifests.keys().find(|held| !named(held)) {
        return Err(refused(format!(
            "the proof holds the manifest {other}, which the index does not name"
        )));
    }
    let mut files = Vec::new();
    let mut notes = None;
    for artifact in index.artifacts() {
        let (ecosystem, name) = (artifact.meta.ecosystem(), artifact.meta.name());
        let what = || format!("the manifest {} of {ecosystem} {name}", artifact.digest);
        if !proof.manifests.contains_key(&artifact.digest) {
            return Err(refused(format!(
                "the index names {}, which the proof lacks",
                what()
            )));
        }
        let bytes = bytes_of(&proof.manifests, &artifact.digest, &source(), what)?;
        match ecosystem.as_str() {
            FILE => {}
            NOTES => {
                notes = Some(artifact.digest.clone());
                continue;
            }
            _ => {
                return Err(refused(format!(
                    "the index names {ecosystem} {name}, {}, which is no plain file, so no answer \
                     about this proof tells its bytes",
                    artifact.digest
                )))
            }
        }
        let digest = index::file_of(bytes)
            .map_err(|said| SeamError::unreadable(&source(), what(), Some(said)))?;
        if files.iter().any(|file: &File| file.name == *name) {
            return Err(refused(format!(
                "the index names two files {name}, so the name tells neither's bytes"
            )));
        }
        files.push(File {
            name: name.clone(),
            digest,
        });
    }
    Ok((files, notes))
}

/// The claims of `proof` by each digest that a claim's signed payload names as
/// a subject, each envelope once.
fn by_subject(proof: &Proof) -> BTreeMap<Digest, Vec<&Envelope>> {
    let mut seen = BTreeSet::new();
    let mut claims: BTreeMap<Digest, Vec<&Envelope>> = BTreeMap::new();
    for envelope in &proof.claims {
        if !seen.insert(envelope.digest()) {
            continue;
        }
        for subject in Claim::subjects(envelope) {
            claims.entry(subject).or_default().push(envelope);
        }
    }
    claims
}

/// The repository that the reader names, by the one address given: only a
/// store can say which other address was its own.
struct Own<'a>(&'a Address);

impl Repository for Own<'_> {
    fn called(&self) -> SeamResult<String> {
        Ok(self.0.to_string())
    }

    fn has(&self, named: &Address) -> SeamResult<bool> {
        Ok(named == self.0)
    }

    fn has_result(&self, named: &Address) -> SeamResult<bool> {
        self.has(named)
    }

    fn has_none(&self) -> SeamResult<bool> {
        Ok(false)
    }

    /// A reader of files is on no computer that signs results.
    fn signed_here(&self, _: &Envelope, _: SignedAs) -> SeamResult<bool> {
        Ok(false)
    }
}

/// What a misnamed claim is answered: refused, saying what it names.
fn misnamed(misnamed: &timber_seams::MisnamedClaim) -> Answer {
    Answer::Refused {
        why: misnamed.to_string(),
    }
}

/// What `not`, an answer of the judgment or of a signer, says that no file
/// can show; none where it is a refusal, or unreadable, for another reason.
fn unshown(not: &SeamError) -> Option<Unshown> {
    let landing = |signer: &SignerId, branch: &Branch| {
        let said = format!(
            "a landing's results: {signer} signs by a key, and no file shows that what it signed \
             landed on {branch}"
        );
        UnshownKind::Landing.told(said)
    };
    match not {
        SeamError::Unreadable(u)
            if u.source == Kms::source() && u.said.as_deref() == Some(NO_SERVICE) =>
        {
            let said = format!(
                "{}: the key service holds its public half, and this check reaches no service",
                u.what
            );
            Some(UnshownKind::KeyService.told(said))
        }
        SeamError::Refused(r) => match &r.why {
            Why::LandingUnread { signer, branch } => Some(landing(signer, branch)),
            Why::BuildRecord {
                why: Unbuilt::LandingUnread { signer },
                branch,
                ..
            } => Some(landing(signer, branch)),
            Why::Withdrawn {
                version, reason, ..
            } => {
                let said = format!(
                    "whether the last move came before {version} was withdrawn: the policy \
                     withdraws it ({reason}), and no file shows since when"
                );
                Some(UnshownKind::Withdrawn.told(said))
            }
            Why::NotAMember { signer, .. } => Some(UnshownKind::Person.told(a_persons(signer))),
            _ => None,
        },
        _ => None,
    }
}

/// `not` in one line of words, with what its source said.
fn words(not: &SeamError) -> String {
    let SeamError::Refused(refused) = not else {
        return not.to_string();
    };
    match (&refused.why, &refused.said) {
        (Why::Said, Some(said)) => said.clone(),
        (why, Some(said)) => format!("{why}: {said}"),
        (why, None) => why.to_string(),
    }
}

/// The words of a move or a claim that no listed signer made, whatever name
/// its signature gives.
fn made_by_none(envelope: &Envelope) -> String {
    let named = named_by(envelope).map_or("nobody", SignerId::as_str);
    format!("it names {named} as its signer, and no signer that the policy lists made it")
}

/// Why `made`, the last move's signature, does not count where its signer's
/// listing has ended; none where it stands. An ended listing signs no new
/// move, and the moment that a move gives itself is its signer's own word.
fn ended(made: &Made) -> Option<String> {
    made.expired.then(|| {
        format!(
            "the listing [signers.{}] has ended, and no file shows that its key signed this move \
             before it did",
            made.signer
        )
    })
}

/// The words of a person's move by a key that the policy lists for `signer`.
fn a_persons(signer: &SignerId) -> String {
    format!(
        "whether the key of {signer} is a person's: the ledger of the trust domain says that, and \
         the file holds none"
    )
}

/// The signer that `envelope` names, where it names one.
fn named_by(envelope: &Envelope) -> Option<&SignerId> {
    envelope.sole().map(|signature| &signature.signer)
}

/// The words of a claim of `signer`, a person whom the policy lists by their
/// principal's id.
fn keys_of(signer: &SignerId) -> String {
    format!(
        "whether a key of {signer} signed it: the ledger of the trust domain holds a person's \
         keys, and the file holds none"
    )
}

/// The things that the policy asks for and that no file can show, each once.
#[derive(Default)]
struct Notes(Vec<Unshown>);

impl Notes {
    fn add(&mut self, what: Unshown) {
        if !self.0.contains(&what) {
            self.0.push(what);
        }
    }
}

/// What one check of a proof is made with.
struct Checker<'a> {
    reader: &'a Anchors<'a>,
    signers: &'a [Box<dyn Signer>],
    landed: &'a Landed,
    listed: &'a DeclaredChannel,
    /// The version's revision, as its index names it.
    revision: Revision,
    index: &'a IndexMeta,
    digest: &'a Digest,
    claims: BTreeMap<Digest, Vec<&'a Envelope>>,
    repository: Own<'a>,
}

/// Whom the claims of the version are told by.
struct Tellers {
    listed: Vec<NamedSigner>,
    entries: SignerEntries,
    vouchers: Vouchers,
}

impl Checker<'_> {
    fn policy(&self) -> &Parsed {
        &self.reader.policy.policy
    }

    fn read_for(&self) -> ReadFor<'_> {
        ReadFor {
            repository: &self.repository,
            component: Some(self.reader.component),
        }
    }

    fn required(&self) -> SeamResult<Required> {
        let audience = Audience::Channel(self.listed.channel.clone());
        policy_at(self.policy(), self.landed, &audience)
    }

    /// This check without each claim whose signer no file can tell.
    fn of_the_told(&self) -> Checker<'_> {
        let listed = self.policy().signers();
        let mut claims = self.claims.clone();
        for (subject, envelopes) in &mut claims {
            envelopes.retain(|envelope| {
                let told = tell_run(self.signers, &listed, subject, envelope, None);
                !told.is_err_and(|not| unshown(&not).is_some())
            });
        }
        Checker {
            claims,
            revision: self.revision.clone(),
            repository: Own(self.repository.0),
            ..*self
        }
    }

    /// Every signer that the policy lists, a promoter of the channel let claim
    /// a provenance as the check of a build record lets it, and who may vouch
    /// for a result that a build record carries.
    fn tellers(&self) -> SeamResult<Tellers> {
        let named = &self.reader.policy.named;
        let required = self.required()?;
        let mut listed = self.policy().signers();
        for signer in &mut listed {
            let promotes = required.promoted_by().iter().any(|p| p.id == signer.id);
            if promotes && !signer.kinds.contains(&ClaimKind::Provenance) {
                signer.kinds.push(ClaimKind::Provenance);
            }
        }
        let publishers = match policy_at(self.policy(), self.landed, &Audience::Acceptance) {
            Ok(required) => check::publishers(required.claims()),
            Err(SeamError::Absent(_)) => Vec::new(),
            Err(not) => return Err(not),
        };
        let entries = SignerEntries::at_head(self.policy(), named, named)?;
        let publishers = Names {
            signers: &publishers,
            read_at: named,
        };
        let vouchers = entries.vouchers(self.policy(), publishers)?;
        Ok(Tellers {
            listed,
            entries,
            vouchers,
        })
    }

    /// Each claim of the proof told, those on the index first and then those
    /// on each file in the index's order, each build record's results after
    /// it, and last those about something else; and each record that holds no
    /// claim that this timber knows, once.
    fn claims(&self, proof: &Proof) -> SeamResult<(Vec<ClaimTold>, Vec<Unknown>)> {
        let tellers = self.tellers()?;
        let mut told = Vec::new();
        let artifacts = self.index.artifacts().iter().map(|artifact| {
            let (ecosystem, name) = (artifact.meta.ecosystem(), artifact.meta.name());
            let about = if ecosystem.as_str() == FILE {
                name.to_string()
            } else {
                format!("{ecosystem} {name}")
            };
            (artifact.digest.clone(), about)
        });
        let mut subjects = vec![(self.digest.clone(), "index".to_string())];
        subjects.extend(artifacts);
        for (subject, about) in &subjects {
            for envelope in self.claims.get(subject).into_iter().flatten() {
                self.told(&tellers, (subject, about), envelope, &mut told)?;
            }
        }
        let of_it = |subject: &Digest| subjects.iter().any(|(held, _)| held == subject);
        for (subject, envelopes) in self.claims.iter().filter(|(subject, _)| !of_it(subject)) {
            for envelope in envelopes {
                if Claim::subjects(envelope).iter().any(of_it) {
                    continue;
                }
                let claim = Claim::on(envelope, subject).expect("a claim that was read");
                told.push(ClaimTold {
                    about: "nothing of this version".into(),
                    on: subject.clone(),
                    claim: envelope.digest(),
                    kind: claim.kind,
                    check: None,
                    signer: None,
                    expired: false,
                    carried_in: None,
                    named: named_by(envelope).cloned(),
                    answer: Answer::Refused {
                        why: format!("it is about {subject}, which the index does not name"),
                    },
                });
            }
        }
        let mut unknown: Vec<Unknown> = Vec::new();
        for envelope in &proof.claims {
            if Claim::from_envelope(envelope).is_none() {
                let record = Unknown::of(envelope);
                if !unknown.contains(&record) {
                    unknown.push(record);
                }
            }
        }
        Ok((told, unknown))
    }

    /// `envelope`, a claim on `on`, told, and then each result that it
    /// carries where it is a build record.
    fn told(
        &self,
        tellers: &Tellers,
        (on, about): (&Digest, &str),
        envelope: &Envelope,
        all: &mut Vec<ClaimTold>,
    ) -> SeamResult<()> {
        let claim = Claim::on(envelope, on).expect("a claim that was read");
        let read_for = self.read_for();
        let one = |told: Option<Told>, kind, check, answer| ClaimTold {
            about: about.to_string(),
            on: on.clone(),
            claim: told
                .as_ref()
                .map_or_else(|| envelope.digest(), |told| told.envelope.clone()),
            kind,
            check,
            signer: told.as_ref().and_then(|told| told.made_by.clone()),
            expired: told.as_ref().is_some_and(|told| told.expired),
            carried_in: told.and_then(|told| told.carried_in),
            named: named_by(envelope).cloned(),
            answer,
        };
        let kind = Some(claim.kind);
        let told = tell_for(self.signers, &tellers.listed, on, envelope, kind, &read_for);
        let (told, answer) = match told {
            Ok((told, _)) => {
                let answer = match told.is_misnamed() {
                    _ if told.counts => Answer::Counts,
                    Some(claim) => misnamed(&claim),
                    None => tellers.uncounted(&told, envelope, claim.kind.name()),
                };
                (Some(told), answer)
            }
            Err(not) => match unshown(&not) {
                Some(Unshown { why, .. }) => (None, Answer::NotChecked { why }),
                None => return Err(not),
            },
        };
        all.push(one(told, claim.kind, None, answer));

        let Some(provenance) = Provenance::of(&claim) else {
            return Ok(());
        };
        let names = Names {
            signers: &tellers.listed,
            read_at: &self.reader.policy.named,
        };
        let vouching = Vouching {
            bound: self.signers,
            entries: &tellers.entries,
            vouchers: &tellers.vouchers,
            on,
            revision: &self.revision,
            envelope,
            claim: &claim,
            read_for,
        };
        for result in &provenance.carried {
            let told = vouching.each([result]).and_then(|each| {
                let (_, carrier) = &each[0];
                let of = (&tellers.entries, names);
                let told = tell_carried(self.signers, of, &self.repository, on, carrier, result)?;
                Ok((told, carrier.clone()))
            });
            let (told, answer) = match told {
                Ok((told, _)) if told.counts => (Some(told), Answer::Counts),
                Ok((told, carrier)) => {
                    let answer = match &carrier.misnamed {
                        Some(claim) => misnamed(claim),
                        None if !carrier.vouches(result) => Answer::Refused {
                            why: "the build record that carries it does not vouch for it: it does \
                                  not count, or it is of another build"
                                .into(),
                        },
                        None if result.envelope.sole().is_none() => Answer::Refused {
                            why: signatures(&result.envelope),
                        },
                        None => match told.is_misnamed() {
                            Some(claim) => misnamed(&claim),
                            None if !Recorded::from(result).is_said() => Answer::Refused {
                                why: format!(
                                    "the signed result does not say that {} came to {} on that \
                                     build, as the words beside it do",
                                    result.check,
                                    match result.outcome {
                                        Outcome::Pass => "a pass",
                                        Outcome::Fail => "a failure",
                                    }
                                ),
                            },
                            None => {
                                let what = format!("verdict of {}", result.check);
                                tellers.uncounted(&told, &result.envelope, &what)
                            }
                        },
                    };
                    (Some(told), answer)
                }
                Err(not) => match unshown(&not) {
                    Some(Unshown { why, .. }) => (None, Answer::NotChecked { why }),
                    None => return Err(not),
                },
            };
            let mut told = one(told, ClaimKind::Verdict, Some(result.check.clone()), answer);
            told.claim = result.envelope.digest();
            told.named = named_by(&result.envelope).cloned();
            told.carried_in = Some(envelope.digest());
            all.push(told);
        }
        Ok(())
    }

    /// `before`, the moves before the last, oldest first, each with who signed
    /// it. Refused where one names another repository or another component than
    /// the reader's.
    fn earlier(&self, before: &[order::Link<'_>]) -> SeamResult<Vec<Earlier>> {
        let mut told = Vec::new();
        for link in before {
            names::held(link.envelope, &self.read_for())?;
            told.push(Earlier {
                claim: link.digest.clone(),
                version: link.promotion.to.version.clone(),
                index: link.promotion.to.index.clone(),
                signer: self.maker(link)?.map(|made| made.signer),
            });
        }
        Ok(told)
    }

    /// `link`, the last move, naming of the claims that it counted those alone
    /// that did count then: one whose signer's listing had ended by the time
    /// that the move names did not, though the move names it
    /// (a-lapsed-signers-signature-is-made-and-expired).
    fn counted_then<'l>(&self, link: &order::Link<'l>, claims: &[ClaimTold]) -> order::Link<'l> {
        let listed = self.policy().signers();
        let at = i64::try_from(link.promotion.at).unwrap_or(i64::MAX);
        let had_ended = |told: &&ClaimTold| {
            let by = |named: &&NamedSigner| Some(&named.id) == told.signer.as_ref();
            let end = listed.iter().find(by).and_then(ends);
            told.expired && end.is_some_and(|end| end <= at)
        };
        let ended: BTreeSet<&Digest> = claims
            .iter()
            .filter(had_ended)
            .map(|told| &told.claim)
            .collect();
        let named = &link.promotion.policy;
        let counted = named.claims.iter().filter(|claim| !ended.contains(claim));
        order::Link {
            digest: link.digest.clone(),
            envelope: link.envelope,
            promotion: Promotion {
                policy: Satisfied {
                    revision: named.revision.clone(),
                    claims: counted.cloned().collect(),
                },
                ..link.promotion.clone()
            },
            revision: link.revision.clone(),
            before: link.before.clone(),
        }
    }

    /// The signers by whose word alone `last`, the move `link` that counts, is
    /// of a version built from a merged commit: the move's own, and for each
    /// artifact whose landing no run's record shows, the signer of the record
    /// that shows it. A record shows it where the check of a build record takes
    /// it alone, so one of another commit's run is none.
    fn vouched_by(
        &self,
        link: &order::Link<'_>,
        last: &Last,
        claims: &[ClaimTold],
    ) -> SeamResult<Vec<SignerId>> {
        let vouched = self.landed.vouched();
        let own = last.signer.iter().filter(|signer| vouched.contains(signer));
        let mut by: BTreeSet<SignerId> = own.cloned().collect();
        let required = self.required()?;
        for artifact in self.index.artifacts() {
            let records = self.claims.get(&artifact.digest);
            let shown = |vouched: &[SignerId]| {
                let landing = check::Landing {
                    branch: self.reader.branch,
                    revision: &self.revision,
                    results: None,
                    vouched,
                    counted: &link.promotion.policy.claims,
                };
                records.into_iter().flatten().find(|record| {
                    let own = std::slice::from_ref(**record);
                    let (read_for, promoters) = (self.read_for(), required.promoted_by());
                    let artifacts = [(&artifact.digest, own)];
                    check::build_record(self.signers, &read_for, &landing, promoters, &artifacts)
                        .is_ok()
                })
            };
            if shown(&[]).is_some() {
                continue;
            }
            if let Some(record) = shown(vouched) {
                let digest = record.digest();
                let mut told = claims.iter().filter(|told| told.claim == digest);
                by.extend(told.find_map(|told| told.signer.clone()));
            }
        }
        Ok(by.into_iter().collect())
    }

    /// Which signer of the policy made `link`, whatever it may sign; none
    /// where none did, or where no file can show it.
    fn maker(&self, link: &order::Link<'_>) -> SeamResult<Option<Made>> {
        let (kind, index) = (Some(ClaimKind::Promotion), &link.promotion.to.index);
        let listed = self.policy().signers();
        match tell_run(self.signers, &listed, index, link.envelope, kind) {
            Ok((_, made)) => Ok(made),
            Err(not) if unshown(&not).is_some() => Ok(None),
            Err(not) => Err(not),
        }
    }

    /// What no file can show of `link`, a person's move that `not` refuses
    /// for its signer. Where the key that the policy lists for `maker`, and
    /// lets sign a move, made it: whether that key is a person's. Where no
    /// listed key made it: whether a key of the person whom it names did,
    /// which is a claim alone, since no signature was told.
    fn who_moved(
        &self,
        link: &order::Link<'_>,
        not: &SeamError,
        maker: Option<&SignerId>,
    ) -> Option<Unshown> {
        let SeamError::Refused(refused) = not else {
            return None;
        };
        if !matches!(refused.why, Why::NotApprover { .. }) {
            return None;
        }
        let mut listed = self.policy().signers();
        listed.retain(|signer| signer.kinds.contains(&ClaimKind::Promotion));
        match maker {
            Some(maker) => {
                let may = listed.iter().any(|signer| signer.id == *maker);
                may.then(|| UnshownKind::Person.told(a_persons(maker)))
            }
            None => {
                let person = person_of(link.envelope, &listed)?;
                let said = format!("the last move: {}", keys_of(person));
                Some(UnshownKind::Claim.told(said))
            }
        }
    }

    /// The last move, `link`, judged, and each thing that no file can show of
    /// what the policy asks. It counts where the one check of a move counts it
    /// and there is no such thing; a refusal stands before them.
    fn judged(&self, link: &order::Link<'_>, claims: &[ClaimTold]) -> SeamResult<(Last, Notes)> {
        let mut notes = Notes::default();
        let mut required = self.required()?;
        self.taken_out(&mut required, &mut notes);
        let (signer, answer) = self.asked(link, &required, claims, &mut notes)?;
        let (met, answer) = match answer {
            Err(why) => (Vec::new(), Answer::Refused { why }),
            Ok(met) if notes.0.is_empty() => (met, Answer::Counts),
            Ok(met) => {
                let words: Vec<&str> = notes.0.iter().map(|what| what.why.as_str()).collect();
                let why = words.join("; ");
                (met, Answer::NotChecked { why })
            }
        };
        let last = Last {
            claim: link.digest.clone(),
            version: link.promotion.to.version.clone(),
            index: link.promotion.to.index.clone(),
            person: signer
                .clone()
                .filter(|_| link.promotion.asker == Asker::Person),
            signer,
            met,
            landing: None,
            vouched_by: Vec::new(),
            answer,
        };
        Ok((last, notes))
    }

    /// Each soak and each required check taken out of `required` and noted,
    /// and a bound channel noted, which the judgment is then answered yes for.
    fn taken_out(&self, required: &mut Required, notes: &mut Notes) {
        if let Required::Channel { claims, .. } = required {
            let shown =
                |claim: &RequiredClaim| claim.soak_time.is_none() && claim.kind != ClaimKind::Check;
            for claim in claims.iter().filter(|claim| !shown(claim)) {
                let kind = match claim.kind {
                    ClaimKind::Check => UnshownKind::Check,
                    _ => UnshownKind::Soak,
                };
                notes.add(kind.told(claim.words()));
            }
            claims.retain(shown);
        }
        if let Some(promotes_from) = self.listed.bound_channel() {
            let said = format!(
                "whether {promotes_from}, which {} is bound to, held this version",
                self.listed.channel
            );
            notes.add(UnshownKind::Bound.told(said));
        }
    }

    /// Who signed `link`, where the policy tells that, and the claims that met
    /// `required`, or why the move is refused. What no file can show is noted
    /// and the rest is asked all the same, so no refusal hides behind it.
    fn asked(
        &self,
        link: &order::Link<'_>,
        required: &Required,
        claims: &[ClaimTold],
        notes: &mut Notes,
    ) -> SeamResult<(Option<SignerId>, Result<Vec<Digest>, String>)> {
        let (envelope, promotion) = (link.envelope, &link.promotion);
        let told = check::signed(
            self.signers,
            self.listed,
            required,
            envelope,
            promotion,
            None,
        );
        let (signer, made) = match told {
            Ok((_, made)) => match ended(&made) {
                Some(why) => return Ok((Some(made.signer), Err(why))),
                None => (Some(made.signer.clone()), Some(made)),
            },
            Err(not) => {
                let maker = self.maker(link)?;
                if let Some(why) = maker.as_ref().and_then(ended) {
                    return Ok((maker.map(|made| made.signer), Err(why)));
                }
                let maker = maker.map(|made| made.signer);
                let what = unshown(&not).or_else(|| self.who_moved(link, &not, maker.as_ref()));
                let unmade = matches!(
                    &not,
                    SeamError::Refused(refused)
                        if matches!(refused.why, Why::NotApprover { .. } | Why::NotPromoter { .. })
                );
                match what {
                    Some(what) => notes.add(what),
                    None if maker.is_none() && unmade => {
                        return Ok((None, Err(made_by_none(envelope))));
                    }
                    None => return self.refusal(maker, not),
                }
                (maker, None)
            }
        };
        if let Err(not) = names::held(envelope, &self.read_for()) {
            match unshown(&not) {
                Some(what) => notes.add(what),
                None => return self.refusal(signer, not),
            }
        }
        match self.over(link, required, claims, made.as_ref(), notes) {
            Ok(met) => Ok((signer, Ok(met))),
            Err(not) => self.refusal(signer, not),
        }
    }

    /// `not` as the refusal of the last move by `signer`; the whole answer
    /// where it is no refusal, since a part of the reader's policy or of the
    /// file then could not be read.
    fn refusal(
        &self,
        signer: Option<SignerId>,
        not: SeamError,
    ) -> SeamResult<(Option<SignerId>, Result<Vec<Digest>, String>)> {
        match not {
            SeamError::Refused(_) => Ok((signer, Err(words(&not)))),
            not => Err(not),
        }
    }

    /// The claims that met `required` for `link`, by the one check of a move,
    /// where `made` tells who signed it. Where that check, or the signature,
    /// stopped at what no file can show, each of its parts is asked by itself
    /// and in its order, and what else no file can show is noted.
    fn over(
        &self,
        link: &order::Link<'_>,
        required: &Required,
        claims: &[ClaimTold],
        made: Option<&Made>,
        notes: &mut Notes,
    ) -> SeamResult<Vec<Digest>> {
        let asker = link.promotion.asker;
        let unshown = |not: &SeamError| unshown(not).or_else(|| self.unshown_claim(not, claims));
        let checking = Checking {
            versions: self,
            chains: self,
            repository: &self.repository,
            bound: self,
            policy: self.policy(),
            signers: self.signers,
        };
        let promotion = &link.promotion;
        // Where the proof begins with the last move, the move before it is not
        // held, and where that one went is what the last one says itself.
        let stands_in = || Promotion {
            to: promotion.from.clone().unwrap_or(promotion.to.clone()),
            ..promotion.clone()
        };
        let lacks = link.before.is_err() && promotion.from.is_some();
        let stands_in = lacks.then(stands_in);
        let held = link.before.as_ref().ok().and_then(Option::as_ref);
        let before = held.or(stands_in.as_ref());
        let found = || {
            Ok(Found {
                revision: self.revision.clone(),
                results: None,
                store: source(),
            })
        };
        if let Some(made) = made {
            let head = Head {
                at_head: self.landed,
                listed: self.listed,
                required,
                asker,
                envelope: link.envelope,
                made,
                promotion,
                revision: &link.revision,
                before,
                found: &found,
            };
            match check::head(&checking, &head) {
                Ok(counted) => return Ok(counted.claims),
                Err(not) => notes.add(unshown(&not).ok_or(not)?),
            }
        }
        let mut passed = |answer: SeamResult<()>| match answer {
            Ok(()) => Ok(()),
            Err(not) => unshown(&not).map(|what| notes.add(what)).ok_or(not),
        };
        let placing = Placing {
            listed: self.listed,
            promotion,
            revision: &link.revision,
            before,
        };
        let found = check::placed(self, &placing, &found)?;
        let judging = Judging::read(
            &checking,
            Reading {
                at_head: self.landed,
                component: self.reader.component,
                version: &promotion.to.version,
                index: self.digest,
                found,
                counted: Some(&promotion.policy),
                at: promotion.at,
                acted: false,
            },
        );
        let mut judging = match judging {
            Ok(judging) => judging,
            Err(not) => return passed(Err(not)).map(|()| Vec::new()),
        };
        let (channel, named) = (&self.listed.channel, Some(&promotion.policy.revision));
        passed(judging.not_withdrawn(&checking, channel, named))?;
        passed(judging.addressed(&checking))?;
        passed(judging.built_for(
            self.signers,
            &self.repository,
            self.reader.branch,
            self.listed,
            required,
            asker,
        ))?;
        let back = check::back(promotion.from.as_ref(), &promotion.to);
        let mut under = check::for_cause(required, promotion.cause.as_ref(), back);
        loop {
            let count = match judging.judge(&checking, (channel, &under)) {
                Ok(count) => count,
                Err(not) => return passed(Err(not)).map(|()| Vec::new()),
            };
            let wanting = match &count {
                Count::Wanting { wanting, .. } => Some(wanting.clone()),
                _ => None,
            };
            match (count.counted(channel), wanting) {
                (Ok(met), _) => return Ok(met),
                // What else the policy asks for is judged without it.
                (Err(not), Some(wanting)) => {
                    passed(Err(not))?;
                    judging.ask_no_more(&wanting, &mut under);
                }
                (Err(not), None) => return passed(Err(not)).map(|()| Vec::new()),
            }
        }
    }

    /// What `not` wants where a claim of its kind that the proof holds names a
    /// person whom the requirement lists, and whose keys the file does not
    /// hold: that claim is not checked, so the move is not refused for want of
    /// it.
    fn unshown_claim(&self, not: &SeamError, claims: &[ClaimTold]) -> Option<Unshown> {
        let SeamError::Refused(refused) = not else {
            return None;
        };
        let Why::Wanting {
            kind,
            check,
            signers,
            ..
        } = &refused.why
        else {
            return None;
        };
        // The refusal's words name the file that lacks it, and a claim on the
        // index is every file's.
        let said = refused.said.as_deref().unwrap_or_default();
        claims
            .iter()
            .filter(|told| told.on == *self.digest || said.contains(told.on.as_str()))
            .filter(|told| told.kind == *kind && (check.is_none() || told.check == *check))
            .filter(|told| told.named.as_ref().is_some_and(|by| signers.contains(by)))
            .find_map(|told| match &told.answer {
                Answer::NotChecked { why } => Some(of_a_claim(told, why)),
                _ => None,
            })
    }
}

/// `told`, a claim that is not checked for `why`, as a thing that no file can
/// show.
fn of_a_claim(told: &ClaimTold, why: &str) -> Unshown {
    UnshownKind::Claim.told(format!("the {} on {}: {why}", told.kind, told.about))
}

/// The person among `listed` whom `envelope` names as its signer, listed by
/// their principal's id, whose keys a ledger tells.
fn person_of<'a>(envelope: &Envelope, listed: &'a [NamedSigner]) -> Option<&'a SignerId> {
    let named = named_by(envelope)?;
    let person = |signer: &&NamedSigner| signer.root.is_some() && signer.id == *named;
    listed.iter().find(person).map(|signer| &signer.id)
}

impl Tellers {
    /// Why `told`, which `envelope` holds and which is `what`, does not count
    /// by its signer.
    fn uncounted(&self, told: &Told, envelope: &Envelope, what: &str) -> Answer {
        if let Some(signer) = &told.made_by {
            return Answer::Refused {
                why: format!("{signer} made it, and the policy counts no such {what} by {signer}"),
            };
        }
        if let Some(person) = person_of(envelope, &self.listed) {
            return Answer::NotChecked {
                why: keys_of(person),
            };
        }
        Answer::Refused {
            why: made_by_none(envelope),
        }
    }
}

impl Versions for Checker<'_> {
    fn index(&self, _digest: &Digest) -> SeamResult<IndexMeta> {
        Ok(self.index.clone())
    }

    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        let claims = self.claims.get(digest).into_iter().flatten();
        Ok(claims.map(|envelope| (*envelope).clone()).collect())
    }

    /// By the reader's own policy, which is no revision that a move can name,
    /// so whether a withdrawal there came first is never shown ([`unshown`]).
    fn withdrawn(
        &self,
        component: &ComponentName,
        version: &Version,
        _named: Option<&Revision>,
    ) -> SeamResult<Option<Withdrawal>> {
        let read_at = self.landed.revision();
        Withdrawal::at(self.policy(), read_at, (component, version))
    }

    /// Never asked, since each required check is taken out before the
    /// judgment.
    fn checks_at(&self, revision: &Revision, _checks: &[Check]) -> SeamResult<Verdicts> {
        Err(refused(format!(
            "the file shows no results of checks at {revision}"
        )))
    }
}

impl Bound for Checker<'_> {
    /// Answered as held, since what the bound channel held is noted as not
    /// checked.
    fn held(&self, _bound: &ChannelId, _index: &Digest) -> SeamResult<bool> {
        Ok(true)
    }

    /// Refused, since no file shows that an earlier move counted, so a
    /// person's move is held to everything that the policy asks.
    fn held_before(
        &self,
        channel: &ChannelId,
        _index: &Digest,
        _last: &Digest,
    ) -> SeamResult<Option<HeldBefore>> {
        Err(refused(format!(
            "the file does not show whether {channel} held this version before"
        )))
    }
}

/// Never asked, since each soak is taken out before the judgment.
impl Chains for Checker<'_> {
    fn chain(&self, channel: &ChannelId) -> SeamResult<Chain> {
        Err(refused(format!("the file shows no chain of {channel}")))
    }

    fn reports(
        &self,
        installation: &InstallationName,
        _component: &ComponentName,
    ) -> SeamResult<HeldReports> {
        Err(refused(format!(
            "the file shows no report of {installation}"
        )))
    }

    fn refusals(&self) -> SeamResult<Vec<ActRefused>> {
        Err(refused("the file shows no failed apply".into()))
    }

    fn read(&self) -> SeamResult<Read> {
        Ok(Read::Source)
    }
}

#[cfg(test)]
mod tests;
