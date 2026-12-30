//! What a person signed, as a file holds it: DSSE's JSON as the cloud's page
//! writes it, read into timber's envelope with no verifying, for the two
//! commands that record a person's act, `timber promote --signed` and
//! `timber policy --signed`
//! (a-person-signs-each-act-with-the-key-itself,
//! a-yes-that-moves-a-channel-is-the-members-signed-ask,
//! a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).

use std::path::Path;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde_json::Value;
use timber_seams::{Envelope, Seam, SeamError, SeamResult, Signature, SignerId, Source};

/// The most characters of a line of an armored SSH signature's body, as
/// `ssh-keygen -Y sign` writes one.
const LINE: usize = 70;

/// The file at `path` read as DSSE's JSON with one signature into timber's
/// envelope. Its `sig` is the base64 of the text of the `.sig` file, as
/// `ssh-keygen -Y sign` writes one and as every record of timber's holds an
/// SSH signature, and the envelope keeps those bytes. Any other form of a
/// signature is refused. The key is taken from the signature, which names the
/// envelope's signer and its key id by the key's fingerprint, and a `keyid` of
/// another key is refused. So one signed act is one envelope, whatever the
/// file leaves out or how its JSON is laid out, and its digest is the same on
/// each read. Nothing is verified: the name decides nothing at any check
/// (core.7). Unreadable naming the path, with the reader's or the parser's
/// words, where the file cannot be read or holds no such envelope, a Sigstore
/// bundle told by name.
pub fn read(path: &Path) -> SeamResult<Envelope> {
    let unreadable = |words: String| {
        SeamError::unreadable(
            &Source::new(Seam::Signer, "signed file"),
            path.display().to_string(),
            Some(words),
        )
    };
    let text = std::fs::read_to_string(path).map_err(|e| unreadable(e.to_string()))?;
    let dsse: Value = serde_json::from_str(&text).map_err(|e| unreadable(e.to_string()))?;
    envelope(&dsse).map_err(unreadable)
}

/// `dsse`, one parsed JSON document, as timber's envelope, or why it is
/// none.
fn envelope(dsse: &Value) -> Result<Envelope, String> {
    if dsse.get("dsseEnvelope").is_some() || dsse.get("verificationMaterial").is_some() {
        return Err(
            "this is a Sigstore bundle, and a signed move is a DSSE envelope, as a signed \
             policy is"
                .into(),
        );
    }
    let payload_type = field(dsse, "payloadType")?;
    let payload = decoded(dsse, "payload")?;
    let signatures = dsse["signatures"]
        .as_array()
        .ok_or("the DSSE envelope names no signatures")?;
    let [held] = signatures.as_slice() else {
        return Err(format!(
            "the DSSE envelope holds {} signatures, and a person's act holds one signature",
            signatures.len()
        ));
    };
    let sig = decoded(held, "sig")?;
    let sig = as_written(&sig).ok_or(
        "the DSSE envelope's sig is not the text of a .sig file as ssh-keygen writes it, in base64",
    )?;
    let key = weir_sign::signing_key(sig).ok_or("the DSSE envelope's sig is no SSH signature")?;
    let key = weir_sign::fingerprint(&key);
    match held.get("keyid") {
        None | Some(Value::Null) => {}
        Some(Value::String(named)) if named.is_empty() || *named == key => {}
        Some(named) => {
            return Err(format!(
                "the DSSE envelope's keyid is {}, and the key {key} made its signature",
                named.as_str().map_or_else(|| named.to_string(), Into::into)
            ))
        }
    }
    Ok(Envelope::signed(
        &payload_type,
        payload,
        Signature {
            signer: SignerId::new(&key),
            keyid: key,
            sig: sig.as_bytes().to_vec(),
            material: None,
        },
    ))
}

/// The text `value` names as `what`.
fn field(value: &Value, what: &str) -> Result<String, String> {
    value[what]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| format!("the DSSE envelope names no {what}"))
}

/// The bytes whose standard base64 `value` names as `what`.
fn decoded(value: &Value, what: &str) -> Result<Vec<u8>, String> {
    STANDARD
        .decode(field(value, what)?)
        .map_err(|e| format!("the DSSE envelope's {what} is no base64: {e}"))
}

/// `sig` as text, where it is an armored signature byte for byte as
/// `ssh-keygen` writes that one: in lines of another length it would be
/// another envelope of the same act.
fn as_written(sig: &[u8]) -> Option<&str> {
    let text = std::str::from_utf8(sig).ok()?;
    let body: String = text
        .lines()
        .filter(|line| !line.starts_with("-----"))
        .collect();
    let blob = STANDARD.decode(body).ok()?;
    (armored(&blob) == text).then_some(text)
}

/// The `SSHSIG` `blob` in the armored form `ssh-keygen -Y sign` writes
/// (PROTOCOL.sshsig).
fn armored(blob: &[u8]) -> String {
    let body = STANDARD.encode(blob);
    let mut text = String::from("-----BEGIN SSH SIGNATURE-----\n");
    for (at, letter) in body.chars().enumerate() {
        if at > 0 && at % LINE == 0 {
            text.push('\n');
        }
        text.push(letter);
    }
    text.push_str("\n-----END SSH SIGNATURE-----\n");
    text
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;
    use tempfile::TempDir;

    use super::*;

    /// A committed vector: a person's answer signed by a plain key, its
    /// statement, its key's fingerprint, the armored signature that
    /// `ssh-keygen -Y sign` wrote in `timber-claim`, and the envelope of
    /// them, whose `sig` is that armored text in base64.
    fn vector() -> Value {
        serde_json::from_str(include_str!("fixtures/a-persons-answer.json")).unwrap()
    }

    /// `file` written as `yes.json` and read.
    fn read_as(file: &str) -> SeamResult<Envelope> {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("yes.json");
        fs::write(&path, file).unwrap();
        read(&path)
    }

    /// The words beside `file` unreadable, which names its path.
    fn unread(file: &str) -> String {
        match read_as(file) {
            Err(SeamError::Unreadable(not)) => {
                assert!(not.what.ends_with("yes.json"), "{}", not.what);
                not.said.expect("the reason")
            }
            other => panic!("read as {other:?}"),
        }
    }

    /// The vector's envelope with `change` made to it.
    fn changed(change: impl Fn(&mut Value)) -> String {
        let mut envelope = vector()["envelope"].clone();
        change(&mut envelope);
        envelope.to_string()
    }

    /// The committed vector: its payload, its one signature and its
    /// key's fingerprint; and one envelope whether or not the file names
    /// the key.
    #[test]
    fn a_signed_answer_is_read_with_the_key_its_signature_carries() {
        let vector = vector();
        let read = read_as(&vector["envelope"].to_string()).unwrap();
        assert_eq!(read.payload_type, timber_seams::IN_TOTO);
        assert_eq!(
            String::from_utf8(read.payload.clone()).unwrap(),
            vector["statement"]
        );
        let made = read.sole().expect("one signature");
        assert_eq!(
            String::from_utf8(made.sig.clone()).unwrap(),
            vector["armored"]
        );
        assert_eq!(made.signer.as_str(), vector["keyid"]);
        assert_eq!(made.material, None);
        let unnamed = changed(|envelope| {
            envelope["signatures"][0]
                .as_object_mut()
                .unwrap()
                .remove("keyid");
        });
        assert_eq!(read_as(&unnamed).unwrap().digest(), read.digest());
    }

    #[test]
    fn two_signatures_are_unreadable_saying_a_persons_act_holds_one() {
        let words = unread(&changed(|envelope| {
            let one = envelope["signatures"][0].clone();
            envelope["signatures"].as_array_mut().unwrap().push(one);
        }));
        assert!(
            words.contains("holds 2 signatures") && words.contains("a person's act holds one"),
            "{words}"
        );
    }

    /// One form alone: neither the signature's bare bytes, nor its text with
    /// lines of another length, or with no last line break.
    #[test]
    fn a_signature_in_another_form_than_ssh_keygens_file_is_unreadable() {
        let written = vector()["armored"].as_str().unwrap().to_string();
        let body: String = written.lines().filter(|l| !l.starts_with("--")).collect();
        let (begin, end) = (
            "-----BEGIN SSH SIGNATURE-----",
            "-----END SSH SIGNATURE-----",
        );
        for sig in [
            body.clone(),
            STANDARD.encode(format!("{begin}\n{body}\n{end}\n")),
            STANDARD.encode(written.trim_end()),
            STANDARD.encode(written.replace('\n', "\r\n")),
        ] {
            let words = unread(&changed(|envelope| {
                envelope["signatures"][0]["sig"] = json!(sig);
            }));
            assert!(words.contains("as ssh-keygen writes it"), "{words}");
        }
    }

    #[test]
    fn a_key_id_of_another_key_is_unreadable_naming_both() {
        let words = unread(&changed(|envelope| {
            envelope["signatures"][0]["keyid"] = json!("SHA256:another");
        }));
        let key = vector()["keyid"].as_str().unwrap().to_string();
        assert!(
            words.contains("SHA256:another") && words.contains(&key),
            "{words}"
        );
    }

    #[test]
    fn a_sigstore_bundle_is_unreadable_saying_a_signed_move_is_a_dsse_envelope() {
        let bundle = json!({
            "mediaType": "application/vnd.dev.sigstore.bundle.v0.3+json",
            "verificationMaterial": { "tlogEntries": [] },
            "dsseEnvelope": vector()["envelope"],
        });
        let words = unread(&bundle.to_string());
        assert!(
            words.contains("Sigstore bundle") && words.contains("a signed move is a DSSE envelope"),
            "{words}"
        );
    }

    /// A file that is no JSON has the parser's words; one that lacks a part,
    /// or whose signature is no SSH signature, says which.
    #[test]
    fn a_file_that_is_no_envelope_says_what_it_lacks() {
        assert!(unread("a release's notes").contains("line 1"));
        for part in ["payloadType", "payload", "signatures"] {
            let words = unread(&changed(|envelope| {
                envelope.as_object_mut().unwrap().remove(part);
            }));
            assert!(words.contains(part), "{words}");
        }
        for (sig, said) in [
            (json!("%"), "sig is no base64"),
            (
                json!(STANDARD.encode(armored(b"no signature"))),
                "sig is no SSH signature",
            ),
        ] {
            let words = unread(&changed(|envelope| {
                envelope["signatures"][0]["sig"] = sig.clone();
            }));
            assert!(words.contains(said), "{words}");
        }
        assert!(matches!(
            read(Path::new("/nonexistent/yes.json")),
            Err(SeamError::Unreadable(_))
        ));
    }
}
