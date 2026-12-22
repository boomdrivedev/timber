//! A member's signature as a file holds it: a Sigstore bundle holding a
//! DSSE envelope, read into timber's envelope with no verifying, for the
//! two commands that record what a member signed, `timber promote
//! --signed` and `timber policy --signed`
//! (a-members-signature-is-a-sigstore-bundle-with-its-passkey-assertion,
//! a-yes-that-moves-a-channel-is-the-members-signed-ask,
//! a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).

use std::path::Path;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use timber_seams::{Envelope, Seam, SeamError, SeamResult, Signature, SignerId, Source};

use crate::profiles::signer::passkey;

/// The signer the one signature of `envelope` names.
pub fn member_of(envelope: &Envelope) -> SignerId {
    envelope
        .sole()
        .map_or_else(|| SignerId::new(""), |s| s.signer.clone())
}

/// The file at `path` read as a Sigstore bundle holding a DSSE envelope
/// with one signature, into timber's envelope: its payload type and
/// payload, and one signature carrying the bundle's verification material,
/// its key id as written, named for the member its certificate's passkey
/// extension names, or the public key's hint where the bundle names a key
/// and no certificate. Nothing is verified: the name decides nothing at
/// any check (core.7). Unreadable naming the path, with the reader's or
/// the parser's words, where the file cannot be read or holds no such
/// bundle.
pub fn read_bundle(path: &Path) -> SeamResult<Envelope> {
    let source = Source::new(Seam::Signer, "bundle");
    let unreadable =
        |words: String| SeamError::unreadable(&source, path.display().to_string(), Some(words));
    let text = std::fs::read_to_string(path).map_err(|e| unreadable(e.to_string()))?;
    let bundle = sigstore_types::Bundle::from_json(&text).map_err(|e| unreadable(e.to_string()))?;
    let json: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| unreadable(e.to_string()))?;
    let dsse = &json["dsseEnvelope"];
    if !dsse.is_object() {
        return Err(unreadable(
            "the bundle holds no DSSE envelope, and a member's signature is one".into(),
        ));
    }
    let field = |value: &serde_json::Value, what: &str| -> SeamResult<String> {
        value
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| unreadable(format!("the bundle's DSSE envelope names no {what}")))
    };
    let decoded = |value: &serde_json::Value, what: &str| -> SeamResult<Vec<u8>> {
        STANDARD
            .decode(field(value, what)?)
            .map_err(|e| unreadable(format!("the bundle's DSSE {what} is no base64: {e}")))
    };
    let signatures = dsse["signatures"].as_array().map_or(&[][..], Vec::as_slice);
    let [held] = signatures else {
        return Err(unreadable(format!(
            "the bundle's DSSE envelope holds {} signatures, and a member's signature holds one",
            signatures.len()
        )));
    };
    let signer = passkey::named_member(&bundle)
        .map(|member| SignerId::new(member.as_str()))
        .or_else(|| {
            json["verificationMaterial"]["publicKey"]["hint"]
                .as_str()
                .filter(|hint| !hint.is_empty())
                .map(SignerId::new)
        })
        .unwrap_or_else(|| SignerId::new(""));
    Ok(Envelope::signed(
        &field(&dsse["payloadType"], "payload type")?,
        decoded(&dsse["payload"], "payload")?,
        Signature {
            signer,
            keyid: held["keyid"].as_str().unwrap_or_default().to_string(),
            sig: decoded(&held["sig"], "signature")?,
            material: Some(json["verificationMaterial"].clone()),
        },
    ))
}
