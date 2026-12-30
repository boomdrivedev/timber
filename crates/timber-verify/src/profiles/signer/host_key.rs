//! The verify half of the host key signer: a claim's SSH signature over
//! the envelope's DSSE pre-authentication encoding, in the one signing
//! name of what it is told as, timber's own for a claim and the merge
//! queue's for its result, told apart by the public key the policy lists for each
//! signer, and a listing's `valid-before` told against a moment it is
//! given, in seconds since the epoch. It reads no key file and no clock:
//! the binary gives its clock's moment, and the page gives the moment of
//! its check (a-lapsed-signers-signature-is-made-and-expired). The
//! binary's host key profile signs, and calls this half for `verify`,
//! `listing_of` and `reads`.

use ssh_key::public::EcdsaPublicKey;
use ssh_key::{HashAlg, LineEnding, PublicKey, SshSig};
use timber_seams::{
    Claim, Envelope, Made, NamedSigner, Seam, SeamError, SeamResult, Signature, SignedAs, Signer,
    SignerId, Source, Why,
};

mod listed;
pub(super) use listed::seconds;
#[cfg(test)]
mod tests;

/// The SSH signature namespace every claim is signed in, so a signature
/// made for anything else, a run of sluice's or a commit of git's, never
/// verifies as a claim.
pub const NAMESPACE: &str = "timber-claim";

/// The SSH signature namespace that the merge queue, sluice, signs each
/// result in, so a result counts in it alone and nothing that timber signs
/// verifies as one.
pub const RESULT_NAMESPACE: &str = "sluice-run";

/// The one namespace that a signature is told in for what its envelope is
/// told as.
pub fn namespace_of(signed_as: SignedAs) -> &'static str {
    match signed_as {
        SignedAs::Claim => NAMESPACE,
        SignedAs::Result => RESULT_NAMESPACE,
    }
}

/// The host key profile bound to verify only, telling a listing's
/// `valid-before` against the moment `at`, in seconds since the epoch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostKey {
    at: i64,
}

impl HostKey {
    /// The profile telling a listing's `valid-before` against `at`, in
    /// seconds since the epoch.
    pub fn at(at: i64) -> HostKey {
        HostKey { at }
    }

    /// The signer seam and this profile, which every answer names.
    pub fn source() -> Source {
        Source::new(Seam::Signer, "host key")
    }
}

impl Signer for HostKey {
    /// Absent for every identity: this half binds no key, and reads no
    /// file.
    fn sign(&self, _claim: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
        Err(SeamError::absent(
            &HostKey::source(),
            format!("identity {identity}: no identity is at hand, since this host binds no key"),
        ))
    }

    /// The first of `signers`, in order, whose listed key made a valid
    /// signature over exactly this envelope, in the namespace of what it is
    /// told as and in no other ([`namespace_of`]), whichever of the envelope's signatures that is
    /// (timber-signs-only-what-its-own-party-observed), expired once its
    /// listing's `valid-before` is at or before the moment this half was
    /// given (a-lapsed-signers-signature-is-made-and-expired). No key file
    /// is read and nothing is reached, and the name the envelope gives a
    /// signer decides nothing
    /// (a-claim-counts-only-through-a-signer-the-policy-names). A
    /// signature this profile cannot read is refused, never unreadable, so
    /// the core asks the next signer bound.
    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        signed_as: SignedAs,
    ) -> SeamResult<Made> {
        let source = HostKey::source();
        let namespace = namespace_of(signed_as);
        let mut keys = Vec::new();
        for named in signers {
            if let Some(key) = listed::read(named)? {
                keys.push((named, key));
            }
        }
        let refused = |said: String| {
            SeamError::refused(
                &source,
                Why::NoNamedSigner {
                    checked: signers.iter().map(|n| n.id.clone()).collect(),
                },
                Some(said),
            )
        };
        let signed = pae(&attestation.payload_type, &attestation.payload);
        let sigs: Vec<_> = attestation
            .signatures
            .iter()
            .map(|held| read_sig(held, namespace))
            .collect();
        let made = keys.iter().find(|(_, listed)| {
            sigs.iter().flatten().any(|sig| {
                listed.key.key_data() == sig.public_key()
                    && listed.key.verify(namespace, &signed, sig).is_ok()
            })
        });
        if let Some((named, listed)) = made {
            return Ok(Made {
                signer: named.id.clone(),
                expired: listed.valid_before.is_some_and(|before| self.at >= before),
                ran: None,
                member: None,
            });
        }
        let said: Vec<_> = attestation
            .signatures
            .iter()
            .zip(sigs)
            .map(|(held, sig)| match sig {
                Ok(sig) => format!(
                    "signed by the key {}, which the envelope names {}; no signer checked \
                     lists that key with a signature over this envelope",
                    sig.public_key().fingerprint(HashAlg::Sha256),
                    held.signer
                ),
                Err(said) => said,
            })
            .collect();
        Err(refused(if said.is_empty() {
            "the envelope holds no signature".into()
        } else {
            said.join("; ")
        }))
    }

    /// The public key of the envelope's first SSH signature that is good over
    /// it in the namespace of what it is told as, as an `ssh` line lists it,
    /// its type and its body; none where no signature is good. It reads no
    /// file.
    fn listing_of(&self, attestation: &Envelope, signed_as: SignedAs) -> Option<String> {
        let namespace = namespace_of(signed_as);
        let signed = pae(&attestation.payload_type, &attestation.payload);
        attestation
            .signatures
            .iter()
            .filter_map(|held| read_sig(held, namespace).ok())
            .map(|sig| (PublicKey::new(sig.public_key().clone(), ""), sig))
            .find(|(key, sig)| key.verify(namespace, &signed, sig).is_ok())
            .and_then(|(key, _)| key.to_openssh().ok())
            .map(|listing| listing.trim_end().to_string())
    }

    /// The SHA-256 fingerprint of the key that `listing` lists, as `ssh-keygen
    /// -l` prints it. It reads no file.
    fn fingerprint_of(&self, listing: &str) -> Option<String> {
        listed::key_of(listing).map(|key| key.fingerprint(HashAlg::Sha256).to_string())
    }

    /// Whether `listing` is a host key's: a word of its verifier names an
    /// SSH key type, whether or not the rest of it parses, so verify
    /// answers a broken one unreadable naming its signer. It reads the
    /// listing's text alone, no key file, and reaches nothing
    /// (`a-listed-signer-that-cannot-be-read-is-unreadable`).
    fn reads(&self, listing: &NamedSigner) -> bool {
        listed::of_form(listing)
    }

    /// Each listing of this form names a key, but one under a root, which
    /// is a member's (`a-channels-policy-says-which-executors-it-trusts`).
    fn lists_a_key(&self, listing: &NamedSigner) -> bool {
        listing.root.is_none() && self.reads(listing)
    }
}

/// When the listing `named` ends, in seconds since the epoch; none where it
/// has no end or is no host key's that reads.
pub(super) fn ends(named: &NamedSigner) -> Option<i64> {
    listed::read(named).ok()??.valid_before
}

/// The key that `listing` lists: a P-256 one's point, by which it is the same
/// key in a file of another form, and any other's as SSH writes it.
pub(super) fn bytes_of(listing: &str) -> Option<Vec<u8>> {
    let key = listed::key_of(listing)?;
    match key.key_data().ecdsa() {
        Some(point @ EcdsaPublicKey::NistP256(_)) => Some(point.as_sec1_bytes().to_vec()),
        _ => key.to_bytes().ok(),
    }
}

/// One of an envelope's signatures, read as an SSH signature in
/// `namespace`, or the words saying why it is none. It is the text of the
/// `.sig` file byte for byte as `ssh-keygen` writes it: with other ends of its
/// lines it would be another envelope of the same act.
fn read_sig(held: &Signature, namespace: &str) -> Result<SshSig, String> {
    let (pem, sig) = std::str::from_utf8(&held.sig)
        .ok()
        .and_then(|pem| Some((pem, SshSig::from_pem(pem).ok()?)))
        .ok_or_else(|| "the signature is not an SSH signature".to_string())?;
    if sig.to_pem(LineEnding::LF).ok().as_deref() != Some(pem) {
        return Err("the signature is not the text of a .sig file as ssh-keygen writes it".into());
    }
    if sig.namespace() != namespace {
        return Err(format!(
            "the signature was made in the signing name {}, not {namespace}",
            sig.namespace()
        ));
    }
    Ok(sig)
}

/// DSSE's pre-authentication encoding of a payload and its type, the
/// bytes a signature is made over: `DSSEv1 <len(type)> <type>
/// <len(payload)> <payload>`.
pub fn pae(payload_type: &str, payload: &[u8]) -> Vec<u8> {
    let mut bytes = format!(
        "DSSEv1 {} {payload_type} {} ",
        payload_type.len(),
        payload.len()
    )
    .into_bytes();
    bytes.extend_from_slice(payload);
    bytes
}
