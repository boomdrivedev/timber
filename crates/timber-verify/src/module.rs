//! The WebAssembly module's two functions as plain Rust, so the crate's
//! native tests run them. [`moves`] checks one channel's moves from their
//! signed records. [`verify`] checks a drive's export: its documents, the trusted root and the
//! moment of the check, each as text, checked by the one check of an
//! export, with the answer as the text that `timber verify --export
//! --json` prints for the same three
//! (the-page-checks-each-link-of-a-history-as-it-opens,
//! booms-webassembly-judge-speaks-json-text-to-a-javascript-host). It
//! reads no file, no clock and no network: the host key's `valid-before`
//! is told against `at`, and the workflow identity's bundle under
//! Sigstore's public-good instance, which sigstore-rust carries. Every
//! input of no form is an answer, never a throw.

use std::collections::BTreeMap;

use serde::Serialize;
use timber_seams::{answer_json, SeamError, SeamResult, Source};

use crate::export::{verify_export, ExportDocument, ExportVerified};
use crate::followed::{self, Followed, Records};
use crate::policy::trusted;
use crate::profiles::signer::{unreaching, workflow::Root};
use crate::trust::{self, unreadable};

/// The name an answer gives the trusted root, which the module is given
/// as text.
const TRUST: &str = "trust";

/// The name an answer gives the export, which the module is given as the
/// text of an object of its documents.
const EXPORT: &str = "export";

/// The name an answer gives the moment of the check.
const AT: &str = "at";

/// The name an answer gives the records of a channel's moves, which the
/// module is given as JSON text.
const RECORDS: &str = "records";

/// The name an answer gives Sigstore's trusted root, which the module is
/// given as text.
const SIGSTORE: &str = "sigstore";

/// `answer` as the module gives each: the pretty JSON of its one form and
/// a newline, as the binary prints it.
fn text_of<T: Serialize>(answer: &SeamResult<T>) -> String {
    let mut text = serde_json::to_string_pretty(&answer_json(answer))
        .expect("an answer's JSON value writes as text");
    text.push('\n');
    text
}

/// `at` as the moment of the check; unreadable naming it where it is none.
fn moment_of(at: &str) -> SeamResult<jiff::Timestamp> {
    at.parse().map_err(|e| {
        SeamError::unreadable(
            &Source::host(AT),
            AT,
            Some(format!("{at:?} is no RFC 3339 moment: {e}")),
        )
    })
}

/// The moves of one channel, checked from signed records alone
/// ([`followed::moves`]): `records`, the JSON text of [`Records`], under
/// `sigstore`, the text of Sigstore's trusted root, empty for the
/// public-good instance, at the moment `at`, in RFC 3339; the answer as
/// [`verify`] gives its own.
///
/// The anchors are the caller's own: the repository, its branch, the
/// component and the channel in `records`, and `sigstore` and `at` beside
/// them. A caller takes them from its own follow, never from whoever gave
/// it the records, since a record counts only against them.
pub fn moves(records: &str, sigstore: &str, at: &str) -> String {
    text_of(&check_moves(records, sigstore, at))
}

/// The answer [`moves`] writes: unreadable naming `at`, `sigstore` or
/// `records`, in that order, where one does not read, and otherwise the
/// check of the moves.
fn check_moves(records: &str, sigstore: &str, at: &str) -> SeamResult<Followed> {
    let moment = moment_of(at)?;
    let root = if sigstore.is_empty() {
        Root::public_good()
    } else {
        let trusted = trusted(sigstore.as_bytes()).map_err(|said| {
            let said = format!("it is no trusted root of Sigstore's form: {said}");
            SeamError::unreadable(&Source::host(SIGSTORE), SIGSTORE, Some(said))
        })?;
        Root::new(trusted, "the Sigstore instance of the trusted root given")
    };
    let records: Records = serde_json::from_str(records).map_err(|e| {
        SeamError::unreadable(
            &Source::host(RECORDS),
            RECORDS,
            Some(format!(
                "the records are the JSON text of an object of a channel's anchors and its \
                 signed records: {e}"
            )),
        )
    })?;
    followed::moves(&records, &root, moment.as_second())
}

/// `export`, the JSON text of an object that maps each document's file
/// name to its text, checked under the trusted root whose text is `trust`
/// at the moment `at`, in RFC 3339; the answer as the pretty JSON of its
/// one form and a newline, as the binary prints it.
pub fn verify(export: &str, trust: &str, at: &str) -> String {
    text_of(&check(export, trust, at))
}

/// The answer [`verify`] writes: unreadable naming `at` where it is no
/// moment; the trusted root's answer where it does not read, naming
/// `trust`, and where its `[sigstore]` names the files of an instance,
/// which the module does not read; unreadable naming `export` where it is
/// not an object of texts; absent where it holds no document, as the
/// binary answers a folder with none; and otherwise the check of its
/// documents, in the order of their file names.
fn check(export: &str, trust: &str, at: &str) -> SeamResult<ExportVerified> {
    let moment = moment_of(at)?;
    if toml::from_str::<toml::Table>(trust).is_ok_and(|table| table.contains_key("sigstore")) {
        return Err(unreadable(
            TRUST,
            Some("[sigstore]"),
            "[sigstore] names the files of a Sigstore instance, and the module reads no file: \
             it verifies under Sigstore's public-good instance alone",
        ));
    }
    let read = trust::trust(trust, TRUST, None)?;
    let documents: BTreeMap<String, String> = serde_json::from_str(export).map_err(|e| {
        SeamError::unreadable(
            &Source::host(EXPORT),
            EXPORT,
            Some(format!(
                "the export is the JSON text of an object of each document's file name and its \
                 text: {e}"
            )),
        )
    })?;
    if documents.is_empty() {
        return Err(SeamError::absent(
            &Source::host(EXPORT),
            "document of the export",
        ));
    }
    let documents: Vec<ExportDocument> = documents
        .iter()
        .map(|(file, text)| ExportDocument::read(file, text.as_bytes()))
        .collect();
    let signers = unreaching(&Root::public_good(), moment.as_second());
    verify_export(&signers, &read.signers, &documents, &read.heads)
}

#[cfg(test)]
mod tests {
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine as _;
    use serde_json::{json, Value};
    use ssh_key::{HashAlg, LineEnding, PrivateKey};
    use timber_seams::{
        Claim, ClaimKind, Digest, Envelope, Revision, Sealed, Signature, SignerId, IN_TOTO,
    };

    use super::*;
    use crate::events::{self as store, v1};
    use crate::export::{chain_of, document_text, Document, Event, HEADS_DOMAIN};
    use crate::profiles::signer::host_key::{pae, NAMESPACE};

    /// The moment of the check: 2026-12-03T12:34:56Z.
    const AT_MOMENT: &str = "2026-12-03T12:34:56Z";

    /// The seed of the stage's key, which signs tree heads.
    const STAGE: [u8; 32] = [3; 32];

    /// The seed of a key that the trusted root does not give.
    const OTHER: [u8; 32] = [4; 32];

    /// The ops host key, made from a fixed seed so each run signs alike.
    fn ops() -> PrivateKey {
        let pair = ssh_key::private::Ed25519Keypair::from_seed(&[5; 32]);
        PrivateKey::from(pair)
    }

    /// The head key of `seed`, in base64, as the trusted root gives it.
    fn head_key(seed: [u8; 32]) -> String {
        let public = ed25519_dalek::SigningKey::from_bytes(&seed).verifying_key();
        STANDARD.encode(public.as_bytes())
    }

    /// The checkpoint of `origin` at `size` with `root`, signed by `seed`
    /// as a C2SP signed note under the origin.
    fn signed_head(origin: &str, size: u64, root: [u8; 32], seed: [u8; 32]) -> String {
        let signing = ed25519_dalek::SigningKey::from_bytes(&seed);
        let public = [&[1u8][..], signing.verifying_key().as_bytes()].concat();
        let skey = format!(
            "PRIVATE+KEY+{origin}+{:08x}+{}",
            signed_note::key_id(origin, &public),
            STANDARD.encode([&[1u8][..], &seed[..]].concat())
        );
        let signer = signed_note::StandardSigner::new(&skey).unwrap();
        let text = format!("{origin}\n{size}\n{}\n", STANDARD.encode(root));
        let mut note = signed_note::Note::new(text.as_bytes(), &[]).unwrap();
        note.add_sigs(&[&signer]).unwrap();
        String::from_utf8(note.to_bytes()).unwrap()
    }

    fn event(number: u64) -> Event {
        Event {
            number,
            parent: number - 1,
            name: "v1.Noted".into(),
            args: json!({ "n": number }),
            client: "c1".into(),
            session: "s1".into(),
        }
    }

    /// A promotion of `stable` to `index`, signed by the ops host key, as
    /// event `number`.
    fn promoted(number: u64, index: &Digest) -> Event {
        let claim = Claim {
            subject: index.clone(),
            kind: ClaimKind::Promotion,
            revision: Revision::new("4f2a9c1"),
            build: None,
            body: json!({
                "repository": "https://github.com/acme/app",
                "channel": "stable",
            }),
        };
        let payload = claim.payload();
        let sig = ops()
            .sign(NAMESPACE, HashAlg::Sha512, &pae(IN_TOTO, &payload))
            .and_then(|sig| sig.to_pem(LineEnding::LF))
            .unwrap();
        let envelope = Envelope::of(Sealed {
            payload_type: IN_TOTO.into(),
            payload,
            signatures: vec![Signature {
                signer: SignerId::new("ops"),
                keyid: String::new(),
                sig: sig.into_bytes(),
                material: None,
            }],
        });
        as_written(
            number,
            v1::Promoted {
                channel: v1::Channel("stable".into()),
                component: v1::Component("lib".into()),
                digest: v1::Digest(envelope.digest().to_string()),
                envelope: v1::Envelope(envelope.to_string()),
                index: v1::Digest(index.to_string()),
                predecessor: None,
                repository: v1::Repository("acme/app".into()),
            },
        )
    }

    /// `written`, an event of timber's store, as event `number` of an
    /// export: its name and its arguments as the store writes them.
    fn as_written(number: u64, written: impl Into<store::Event>) -> Event {
        let written: store::Event = written.into();
        Event {
            name: written.name().into(),
            args: written.args(),
            ..event(number)
        }
    }

    /// Event `number` of timber's store that carries no claim, as the store
    /// writes it: the start of an apply of `production`.
    fn no_step(number: u64) -> Event {
        as_written(
            number,
            v1::ApplyStarted {
                asked: None,
                at: "2026-12-07T09:25:07Z".into(),
                by: v1::ApplyStartedBy::Cloud,
                channel: v1::Channel("stable".into()),
                component: v1::Component("lib".into()),
                id: v1::Start("0194f3c2-7a10-7c3e-9b52-3d6f1a2b4c5d".into()),
                index: v1::Digest(Digest::of(b"an index").to_string()),
                installation: v1::Installation("production".into()),
                replaces: None,
                repository: v1::Repository("acme/app".into()),
                try_: 1,
                wait_until: "2026-12-07T09:30:07Z".into(),
            },
        )
    }

    /// The document of `store`, of `class`, with `events`, and a head at
    /// each of `heads`' sizes signed by its seed, as its text.
    fn document(store: &str, class: &str, events: Vec<Event>, heads: &[(u64, [u8; 32])]) -> String {
        let mut document = Document {
            store: store.into(),
            class: class.into(),
            events,
            heads: Vec::new(),
            before: Vec::new(),
            consistency: Vec::new(),
            included: Vec::new(),
        };
        let roots = chain_of(&document).roots;
        let origin = document.origin(HEADS_DOMAIN);
        document.heads = heads
            .iter()
            .map(|(size, seed)| {
                let root = roots.get(size).map_or([0; 32], |root| root.0);
                signed_head(&origin, *size, root, *seed)
            })
            .collect();
        document_text(&document)
    }

    /// timber's store: a promotion signed by ops at event 2, of 3, its
    /// heads at 2 and 3 signed by `seed` for the second.
    fn timber(second: [u8; 32]) -> String {
        let events = vec![
            no_step(1),
            promoted(2, &Digest::of(b"an index")),
            no_step(3),
        ];
        document(
            "timber_d1",
            "TimberStore",
            events,
            &[(2, STAGE), (3, second)],
        )
    }

    /// Boom's store, its head at 2 signed by the stage.
    fn boom() -> String {
        document(
            "boom_d1",
            "BoomStore",
            vec![event(1), event(2)],
            &[(2, STAGE)],
        )
    }

    /// An export of `documents`, each a file name and its text.
    fn export(documents: &[(&str, String)]) -> String {
        let object: serde_json::Map<String, Value> = documents
            .iter()
            .map(|(file, text)| ((*file).to_string(), Value::String(text.clone())))
            .collect();
        serde_json::to_string(&object).unwrap()
    }

    /// A trusted root giving the stage's key and ops, its listing valid
    /// before `before` where one is given.
    fn trust(before: Option<&str>) -> String {
        let public = ops().public_key().to_openssh().unwrap();
        let listing = match before {
            Some(time) => format!("valid-before=\\\"{time}\\\" {public} ops"),
            None => format!("{public} ops"),
        };
        format!(
            "[heads]\nkeys = [\"{}\"]\n\n[signers.ops]\nssh = \"{listing}\"\nkinds = [\"promotion\"]\n",
            head_key(STAGE)
        )
    }

    fn answer(text: &str) -> Value {
        assert!(text.ends_with("}\n"), "{text}");
        serde_json::from_str(text).unwrap()
    }

    #[test]
    fn answers_as_the_binary_prints() {
        let (export, trust) = (
            export(&[("timber_d1.json", timber(STAGE)), ("boom_d1.json", boom())]),
            trust(None),
        );
        let text = verify(&export, &trust, AT_MOMENT);
        let read = trust::trust(&trust, "trust", None).unwrap();
        let documents = [
            ExportDocument::read("boom_d1.json", boom().as_bytes()),
            ExportDocument::read("timber_d1.json", timber(STAGE).as_bytes()),
        ];
        let at = AT_MOMENT.parse::<jiff::Timestamp>().unwrap().as_second();
        let core = verify_export(
            &unreaching(&Root::public_good(), at),
            &read.signers,
            &documents,
            &read.heads,
        );
        let mut printed = Vec::new();
        serde_json::to_writer_pretty(&mut printed, &answer_json(&core)).unwrap();
        printed.push(b'\n');
        assert_eq!(text, String::from_utf8(printed).unwrap());
    }

    #[test]
    fn holds_where_every_check_holds() {
        let json = answer(&verify(
            &export(&[("timber_d1.json", timber(STAGE)), ("boom_d1.json", boom())]),
            &trust(None),
            AT_MOMENT,
        ));
        assert_eq!(json["answer"], "ok", "{json}");
        assert_eq!(json["value"]["holds"], true, "{json}");
        let stores = json["value"]["stores"].as_array().unwrap();
        assert_eq!(stores[0]["value"]["file"], "boom_d1.json", "{json}");
        assert_eq!(stores[1]["value"]["file"], "timber_d1.json", "{json}");
        let step = &stores[1]["value"]["steps"]["checked"][0];
        assert_eq!(step["made_by"], "ops", "{json}");
        assert_eq!(step.get("expired"), None, "{json}");
        assert_eq!(step["answer"], "holds", "{json}");
    }

    #[test]
    fn names_a_head_of_another_key() {
        let json = answer(&verify(
            &export(&[("timber_d1.json", timber(OTHER))]),
            &trust(None),
            AT_MOMENT,
        ));
        assert_eq!(json["value"]["holds"], false, "{json}");
        let store = &json["value"]["stores"][0]["value"];
        assert_eq!(store["store"], "timber_d1", "{json}");
        assert_eq!(store["heads"][1]["size"], 3, "{json}");
        assert_eq!(store["heads"][1]["answer"], "fails", "{json}");
        assert_eq!(
            store["heads"][1]["why"], "no head key that the trusted root gives signed it",
            "{json}"
        );
    }

    #[test]
    fn tells_boom_steps_as_not_checked() {
        let json = answer(&verify(
            &export(&[("boom_d1.json", boom())]),
            &trust(None),
            AT_MOMENT,
        ));
        let store = &json["value"]["stores"][0]["value"];
        assert_eq!(store["chain"]["answer"], "holds", "{json}");
        assert_eq!(store["heads"][0]["answer"], "holds", "{json}");
        assert_eq!(store["steps"], "not_checked_here", "{json}");
    }

    #[test]
    fn names_an_unreadable_document_by_its_file_name() {
        let json = answer(&verify(
            &export(&[
                ("timber_d1.json", "no JSON".into()),
                ("boom_d1.json", boom()),
            ]),
            &trust(None),
            AT_MOMENT,
        ));
        let unread = &json["value"]["stores"][1];
        assert_eq!(unread["error"]["kind"], "unreadable", "{json}");
        assert_eq!(
            unread["error"]["source"],
            json!({ "seam": "host", "profile": "timber_d1.json" }),
            "{json}"
        );
        assert_eq!(
            unread["error"]["what"], "the export's document timber_d1.json",
            "{json}"
        );
    }

    #[test]
    fn format_later_beside_one_that_reads() {
        let later = r#"{"format": "boomdrive-export/2", "store": "timber_d1", "anchors": []}"#;
        let json = answer(&verify(
            &export(&[("timber_d1.json", later.into()), ("boom_d1.json", boom())]),
            &trust(None),
            AT_MOMENT,
        ));
        assert_eq!(json["answer"], "ok", "{json}");
        assert_eq!(json["value"]["holds"], false, "{json}");
        let stores = json["value"]["stores"].as_array().unwrap();
        assert_eq!(stores[0]["value"]["store"], "boom_d1", "{json}");
        assert_eq!(stores[0]["value"]["holds"], true, "{json}");
        let unread = &stores[1]["error"];
        assert_eq!(unread["kind"], "unreadable", "{json}");
        assert_eq!(
            unread["what"], "the export's document timber_d1.json",
            "{json}"
        );
        assert_eq!(
            unread["said"],
            "its format is `boomdrive-export/2`, and this timber reads `boomdrive-export/1`: \
             check the export with a newer timber",
            "{json}"
        );
    }

    #[test]
    fn tells_valid_before_at_the_moment_given() {
        let export = export(&[("timber_d1.json", timber(STAGE))]);
        let trust = trust(Some("20270101Z"));
        let step = |at: &str| {
            answer(&verify(&export, &trust, at))["value"]["stores"][0]["value"]["steps"]["checked"]
                [0]
            .clone()
        };
        let after = step("2027-06-01T00:00:00Z");
        assert_eq!(
            (&after["made_by"], &after["expired"]),
            (&json!("ops"), &json!(true))
        );
        let before = step(AT_MOMENT);
        assert_eq!(before["made_by"], "ops");
        assert_eq!(before.get("expired"), None, "{before}");
    }

    /// What an unreadable answer names, and its source's profile.
    fn unread(text: &str) -> (String, String) {
        let json = answer(text);
        assert_eq!(json["error"]["kind"], "unreadable", "{json}");
        (
            json["error"]["what"].as_str().unwrap().to_string(),
            json["error"]["source"]["profile"]
                .as_str()
                .unwrap()
                .to_string(),
        )
    }

    #[test]
    fn at_that_is_no_moment_is_unreadable() {
        let export = export(&[("timber_d1.json", timber(STAGE))]);
        assert_eq!(
            unread(&verify(&export, &trust(None), "yesterday")),
            ("at".into(), "at".into())
        );
    }

    #[test]
    fn export_that_is_an_array_is_unreadable() {
        for export in ["[]", "{\"timber_d1.json\": 1}", "no JSON"] {
            assert_eq!(
                unread(&verify(export, &trust(None), AT_MOMENT)),
                ("export".into(), "export".into()),
                "{export}"
            );
        }
    }

    #[test]
    fn export_with_no_document_is_absent() {
        let json = answer(&verify("{}", &trust(None), AT_MOMENT));
        assert_eq!(json["error"]["kind"], "absent", "{json}");
        assert_eq!(json["error"]["what"], "document of the export", "{json}");
        assert_eq!(json["error"]["source"]["profile"], "export", "{json}");
    }

    #[test]
    fn trust_with_a_short_key_names_trust() {
        let export = export(&[("timber_d1.json", timber(STAGE))]);
        let short = "[heads]\nkeys = [\"fyONZHWdVX+QlNmJn6F7885mcFV/8LrfJ4cXLjNP0w==\"]\n";
        assert_eq!(
            unread(&verify(&export, short, AT_MOMENT)),
            ("trust, [heads] keys".into(), "trust".into())
        );
    }

    #[test]
    fn sigstore_in_files_is_unreadable() {
        let export = export(&[("timber_d1.json", timber(STAGE))]);
        for sigstore in [
            "[sigstore]\nroot = \"/etc/sigstore/root.json\"\nsigning = \"/etc/sigstore/signing.json\"\n",
            "[sigstore]\nroot = \"~/root.json\"\nsigning = \"~/signing.json\"\n",
        ] {
            let text = verify(&export, &format!("{}\n{sigstore}", trust(None)), AT_MOMENT);
            assert_eq!(
                unread(&text),
                ("trust, [sigstore]".into(), "trust".into()),
                "{sigstore}"
            );
            assert!(text.contains("the module reads no file"), "{text}");
        }
    }

    /// Records of no moves and no policy record.
    const NO_RECORDS: &str = r#"{"repository": "acme/shop", "branch": "main",
        "channel": "beta", "moves": [], "policies": [], "files": {},
        "indexes": {}, "claims": []}"#;

    /// A trusted root of Sigstore's form: the public-good instance's.
    const TRUSTED: &str = sigstore_trust_root::SIGSTORE_PRODUCTION_TRUSTED_ROOT;

    #[test]
    fn records_that_do_not_read_are_unreadable() {
        let with = |from: &str, to: &str| {
            assert!(NO_RECORDS.contains(from), "{from}");
            NO_RECORDS.replace(from, to)
        };
        for records in [
            "[]".into(),
            "no JSON".into(),
            String::new(),
            "{}".into(),
            with("\"moves\": []", "\"moves\": [\"no envelope\"]"),
            with("\"moves\": []", "\"moves\": [\"e30=\"]"),
            with("\"files\": {}", "\"files\": {\"no digest\": \"\"}"),
            with("\"claims\": []", "\"claims\": [], \"another\": 1"),
        ] {
            assert_eq!(
                unread(&moves(&records, "", AT_MOMENT)),
                ("records".into(), "records".into()),
                "{records}"
            );
        }
    }

    #[test]
    fn a_sigstore_root_of_no_form_is_unreadable() {
        for sigstore in ["{", "{}", "[]", "no JSON"] {
            assert_eq!(
                unread(&moves(NO_RECORDS, sigstore, AT_MOMENT)),
                ("sigstore".into(), "sigstore".into()),
                "{sigstore}"
            );
        }
    }

    #[test]
    fn a_moves_moment_that_is_none_is_unreadable() {
        assert_eq!(
            unread(&moves(NO_RECORDS, "", "yesterday")),
            ("at".into(), "at".into())
        );
    }

    /// Records that read are checked, under the public-good instance where
    /// `sigstore` is empty and under the root given otherwise.
    #[test]
    fn records_that_read_are_checked() {
        for sigstore in ["", TRUSTED] {
            let json = answer(&moves(NO_RECORDS, sigstore, AT_MOMENT));
            assert_eq!(json["error"]["kind"], "absent", "{json}");
            assert_eq!(
                json["error"]["what"], "the policy records of acme/shop on main",
                "{json}"
            );
        }
    }

    /// Text put in an anchor is an answer, never a throw.
    #[test]
    fn anchors_of_no_form_are_answers() {
        for (from, to) in [
            ("acme/shop", ""),
            ("acme/shop", "a/b/c"),
            ("acme/shop", "a b/@"),
            ("\"main\"", "\"\""),
            ("beta", ""),
        ] {
            let json = answer(&moves(&NO_RECORDS.replace(from, to), "", AT_MOMENT));
            assert_ne!(json["answer"], "ok", "{json}");
        }
    }
}
