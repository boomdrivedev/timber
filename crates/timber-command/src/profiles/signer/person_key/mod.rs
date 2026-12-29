//! The signer seam over a person's own key: an act that a person signed
//! with their passkey, their security key or their plain key, told apart by
//! the key that the ledger of a pinned domain holds for them
//! (a-person-signs-each-act-with-the-key-itself,
//! each-account-has-one-ledger-of-its-keys-and-its-stores-heads). The
//! policy lists a person by their principal's id under the root that pins
//! their domain, and never by a key.
//!
//! A person's signature is an `sshsig` in the namespace `timber-claim` over
//! DSSE's encoding of the envelope, which `weir-sign` checks. The profile
//! asks the keys of the host's ledgers only once an envelope holds such a
//! signature and a listing may claim its kind, so a claim that a host or a
//! CI job signed opens no ledger. It names who made the signature, whether
//! or not their key was revoked since: whether an act still counts is told
//! by the ledger's order of its place, which the core asks
//! (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
//!
//! The profile signs nothing: a person signs with their own key, and timber
//! holds none that signs as a person.

use std::collections::BTreeMap;

use ssh_key::PublicKey;
use timber_seams::domain::KeyLine;
use timber_seams::keys::{Holder, LedgerKeys};
use timber_seams::{
    Claim, Digest, Envelope, Made, Member, NamedSigner, Root, Seam, SeamError, SeamResult,
    SignedAs, Signer, SignerId, Source, Why,
};
use timber_verify::profiles::signer::host_key::{pae, NAMESPACE};
use weir_sign::{Refusal, Touch};

#[cfg(test)]
mod tests;

/// The signer seam over a person's own key: it verifies by the keys of the
/// host's ledgers, and signs nothing.
pub struct PersonKey {
    keys: Box<dyn LedgerKeys>,
}

/// A listing of a person that may claim the envelope's kind.
struct Listed<'a> {
    named: &'a NamedSigner,
    root: &'a Root,
    principal: Digest,
}

impl PersonKey {
    /// The profile over `keys`, the keys of the host's ledgers, of which
    /// nothing is asked here.
    pub fn new(keys: Box<dyn LedgerKeys>) -> PersonKey {
        PersonKey { keys }
    }

    /// The signer seam and this profile, which every answer names.
    pub fn source() -> Source {
        Source::new(Seam::Signer, "person's key")
    }

    /// Who holds `key` in the domain that `listed` pins: unreadable naming
    /// the signer, the root and the domain where the keys cannot be read.
    fn holder(&self, listed: &Listed<'_>, key: &KeyLine) -> SeamResult<Holder> {
        let domain = &listed.root.domain;
        self.keys.holder(domain, key).map_err(|not| {
            SeamError::unreadable(
                &PersonKey::source(),
                format!(
                    "the keys of the signer {} under the root {}, whose domain is {domain}",
                    listed.named.id, listed.root.name
                ),
                Some(not.to_string()),
            )
        })
    }

    /// The answer of [`Signer::verify`], the envelope's one signature read by
    /// `signed`, which is asked once a listing may claim the envelope's kind.
    fn told(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        signed: &dyn Fn(&Envelope) -> Checked,
    ) -> SeamResult<Made> {
        let refused = |said: String| {
            SeamError::refused(
                &PersonKey::source(),
                Why::NoNamedSigner {
                    checked: signers.iter().map(|named| named.id.clone()).collect(),
                },
                Some(said),
            )
        };
        let kind = Claim::from_envelope(attestation).map(|claim| claim.kind);
        let mut listed = Vec::new();
        for named in signers {
            let Some(root) = &named.root else { continue };
            if !kind.is_some_and(|kind| named.kinds.contains(&kind)) {
                continue;
            }
            let principal = named.principal().ok_or_else(|| {
                SeamError::unreadable(
                    &PersonKey::source(),
                    format!(
                        "the listing {} of the signer {}",
                        named.verified_by, named.id
                    ),
                    Some(format!(
                        "it names no principal's id before @{}: sha256: and 64 hexadecimal digits",
                        root.name
                    )),
                )
            })?;
            listed.push(Listed {
                named,
                root,
                principal,
            });
        }
        if listed.is_empty() {
            return Err(refused(match kind {
                Some(kind) => format!(
                    "no person among the signers checked may claim {}",
                    kind.name()
                ),
                None => "the envelope holds no claim that a person may make".into(),
            }));
        }
        let (public, touch) = signed(attestation).map_err(refused)?;
        let key = KeyLine::new(weir_sign::key_line(&public));
        let mut holders: BTreeMap<&Digest, Holder> = BTreeMap::new();
        for person in &listed {
            let domain = &person.root.domain;
            if !holders.contains_key(domain) {
                holders.insert(domain, self.holder(person, &key)?);
            }
            match &holders[domain] {
                Holder::Held {
                    principal, kind, ..
                } if *principal == person.principal && kind.is_person() => {
                    return Ok(Made {
                        signer: person.named.id.clone(),
                        expired: false,
                        ran: None,
                        member: Some(Member {
                            principal: principal.clone(),
                            key,
                            touch: touch == Touch::Yes,
                        }),
                    });
                }
                _ => {}
            }
        }
        let found: Vec<String> = holders
            .iter()
            .map(|(domain, holder)| match holder {
                Holder::Held {
                    principal, kind, ..
                } if kind.is_person() => {
                    format!("the domain {domain} holds it for the principal {principal}")
                }
                Holder::Held {
                    principal, kind, ..
                } => format!(
                    "the domain {domain} holds it for the {kind} {principal}, which is no person"
                ),
                Holder::Never => format!("the domain {domain} never held it"),
            })
            .collect();
        Err(refused(format!(
            "signed by the key {}, and {}",
            weir_sign::fingerprint(&public),
            found.join(", and ")
        )))
    }

    /// [`PersonKey::told`] for a test, whose `signed` answers for a signature
    /// that no key made.
    #[cfg(test)]
    pub(crate) fn told_by_a_fake(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        signed: &dyn Fn(&Envelope) -> Checked,
    ) -> SeamResult<Made> {
        self.told(attestation, signers, signed)
    }
}

/// What an envelope's one signature is as a person's, once checked: its key
/// and whether a touch made it, or why it is none.
type Checked = Result<(PublicKey, Touch), String>;

/// The one signature that `attestation` holds as a person makes it, checked
/// over the envelope: its key and whether a touch made it, or why it is
/// none.
fn signed(attestation: &Envelope) -> Checked {
    let held = attestation.sole().ok_or_else(|| {
        format!(
            "the envelope holds {} signatures, and a person's holds one",
            attestation.signatures.len()
        )
    })?;
    let text = std::str::from_utf8(&held.sig)
        .map_err(|_| "the signature is not an SSH signature".to_string())?;
    let key = weir_sign::signing_key(text)
        .ok_or_else(|| "the signature is not an SSH signature".to_string())?;
    let act = pae(&attestation.payload_type, &attestation.payload);
    let touch = weir_sign::verify(NAMESPACE, &key, &act, text).map_err(|refusal| {
        let by = weir_sign::fingerprint(&key);
        match refusal {
            Refusal::NotPresent => format!(
                "the signature carries no presence flag: the key {by} signed with no one present"
            ),
            other => format!("signed by the key {by}: {other}"),
        }
    })?;
    Ok((key, touch))
}

impl Signer for PersonKey {
    /// Absent for every identity, reaching nothing: a person signs with
    /// their own key, and no host holds one that signs as a person.
    fn sign(&self, _claim: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
        Err(SeamError::absent(
            &PersonKey::source(),
            format!(
                "identity {identity}: a person signs with their own key, and this host holds \
                 none that signs as one"
            ),
        ))
    }

    /// The first of `signers`, in order, that lists the person, a domain's
    /// owner or an account's member and never a machine or a host, for whom
    /// the domain its root pins holds the key that made the envelope's one
    /// signature, with that principal, the key and whether a touch made it.
    /// It is never told expired, and is named though its key was revoked
    /// since. The name the envelope gives its signer decides nothing. The
    /// keys are asked only of a signature in timber's namespace that
    /// verifies over the envelope, and only for a listing that may claim
    /// its kind.
    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        _signed_as: SignedAs,
    ) -> SeamResult<Made> {
        self.told(attestation, signers, &signed)
    }

    /// Whether `listing` is a person's, a principal's id under a root that
    /// pins a trust domain. It reads the listing alone, and reaches no
    /// ledger (a-listed-signer-that-cannot-be-read-is-unreadable).
    fn reads(&self, listing: &NamedSigner) -> bool {
        listing.root.is_some()
    }
}
