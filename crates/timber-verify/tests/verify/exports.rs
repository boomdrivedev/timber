//! The example exports under `tests/exports/<case>/`: each the folder
//! `export/` of an export's documents, the trusted root `trust.toml`, the
//! moment `at` and the answer `answer.json`, the text that
//! `timber verify --export --json` prints for them. Each case is replayed
//! through `module::verify`, and its text compared with `answer.json`.
//!
//! With `TIMBER_VERIFY_EXPORTS=write`, the program writes every case again
//! first: it makes each key in memory, signs the documents' heads and
//! steps with it, writes the documents, the root, the moment and the
//! answer, and keeps no private key (no-credential-in-the-repository).
//! Each moment is the one the `timber` crate's unit tests read their clock
//! at, so the binary's answer is the example's too.

use std::fs;
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::{json, Value};
use ssh_key::rand_core::{OsRng, RngCore};
use ssh_key::{Algorithm, HashAlg, LineEnding, PrivateKey};
use timber_seams::{
    Address, Branch, Claim, ClaimKind, ComponentName, Digest, Envelope, Origin, Revision,
    Signature, SignerId, IN_TOTO,
};
use timber_verify::events::{self as store, v1};
use timber_verify::export::{chain_of, document_text, Document, Event, HEADS_DOMAIN};
use timber_verify::profiles::signer::host_key::{pae, NAMESPACE};

/// The moment of every case, the one the `timber` crate's unit tests read
/// their clock at.
const AT: &str = "2026-12-03T12:34:56Z";

/// The folder of the cases.
fn cases_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/exports")
}

/// Each case's folder, in the order of its name.
fn cases() -> Vec<PathBuf> {
    let mut cases: Vec<PathBuf> = fs::read_dir(cases_folder())
        .expect("the example exports are there")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .collect();
    cases.sort();
    cases
}

/// A case's export as the module takes it: the JSON text of an object of
/// each document's file name and its text.
pub fn export_of(case: &Path) -> String {
    let mut documents = serde_json::Map::new();
    for entry in fs::read_dir(case.join("export")).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        documents.insert(name, Value::String(fs::read_to_string(&path).unwrap()));
    }
    serde_json::to_string(&documents).unwrap()
}

/// The first line at which `text` and `written` differ, by its number and
/// each side of it; none where they are the same text.
pub fn first_difference(text: &str, written: &str) -> Option<String> {
    if text == written {
        return None;
    }
    let (ours, theirs): (Vec<&str>, Vec<&str>) =
        (text.split('\n').collect(), written.split('\n').collect());
    let at = (0..ours.len().max(theirs.len()))
        .find(|&n| ours.get(n) != theirs.get(n))
        .unwrap_or(0);
    Some(format!(
        "line {}: answered {:?}, written {:?}",
        at + 1,
        ours.get(at).unwrap_or(&"(no line)"),
        theirs.get(at).unwrap_or(&"(no line)")
    ))
}

#[test]
fn each_example_answers_as_written() {
    if std::env::var("TIMBER_VERIFY_EXPORTS").as_deref() == Ok("write") {
        write_every_case();
    }
    let cases = cases();
    assert!(!cases.is_empty(), "no example export");
    let mut differ = Vec::new();
    for case in &cases {
        let name = case.file_name().unwrap().to_string_lossy();
        let trust = fs::read_to_string(case.join("trust.toml")).unwrap();
        let at = fs::read_to_string(case.join("at")).unwrap();
        let written = fs::read_to_string(case.join("answer.json")).unwrap();
        let text = timber_verify::module::verify(&export_of(case), &trust, at.trim_end());
        if let Some(line) = first_difference(&text, &written) {
            differ.push(format!("{name}: {line}"));
        }
    }
    assert!(
        differ.is_empty(),
        "each answer is not its example's:\n{}",
        differ.join("\n")
    );
}

/// An Ed25519 key that signs tree heads, made in memory.
fn stage_key() -> ed25519_dalek::SigningKey {
    let mut seed = [0u8; 32];
    OsRng.fill_bytes(&mut seed);
    ed25519_dalek::SigningKey::from_bytes(&seed)
}

/// `key`'s public half in base64, as the trusted root gives a head key.
fn head_key(key: &ed25519_dalek::SigningKey) -> String {
    STANDARD.encode(key.verifying_key().as_bytes())
}

/// The checkpoint of `origin` at `size` with `root`, signed by `key` as a
/// C2SP signed note under the origin, as the cloud's object signs one.
fn signed_head(origin: &str, size: u64, root: [u8; 32], key: &ed25519_dalek::SigningKey) -> String {
    let public = [&[1u8][..], key.verifying_key().as_bytes()].concat();
    let skey = format!(
        "PRIVATE+KEY+{origin}+{:08x}+{}",
        signed_note::key_id(origin, &public),
        STANDARD.encode([&[1u8][..], &key.to_bytes()[..]].concat())
    );
    let signer = signed_note::StandardSigner::new(&skey).unwrap();
    let text = format!("{origin}\n{size}\n{}\n", STANDARD.encode(root));
    let mut note = signed_note::Note::new(text.as_bytes(), &[]).unwrap();
    note.add_sigs(&[&signer]).unwrap();
    String::from_utf8(note.to_bytes()).unwrap()
}

/// An event of Boom's store, numbered `number`.
fn noted(number: u64) -> Event {
    Event {
        number,
        parent: number - 1,
        name: "v1.Noted".into(),
        args: json!({ "n": number }),
        client: "c1".into(),
        session: "s1".into(),
    }
}

/// A claim of `kind` about `index`, of `acme/app`.
fn claim(kind: ClaimKind, index: &Digest) -> Claim {
    Claim {
        subject: index.clone(),
        kind,
        revision: Revision::new("4f2a9c1"),
        build: None,
        body: json!({
            "repository": "https://github.com/acme/app",
            "channel": "stable",
        }),
    }
}

/// `claim` signed with the host key `key` as timber's host key profile
/// signs it, the signature naming `signer`.
fn host_signed(claim: &Claim, key: &PrivateKey, signer: &str) -> Envelope {
    let payload = claim.payload();
    let sig = key
        .sign(NAMESPACE, HashAlg::Sha512, &pae(IN_TOTO, &payload))
        .and_then(|sig| sig.to_pem(LineEnding::LF))
        .unwrap();
    Envelope::signed(
        IN_TOTO,
        payload,
        Signature {
            signer: SignerId::new(signer),
            keyid: String::new(),
            sig: sig.into_bytes(),
            material: None,
        },
    )
}

/// `written`, an event of timber's store, as event `number` of an
/// export: its name and its arguments as the store writes them, built
/// through the store's own definition and held to the store's check.
fn as_written(number: u64, written: impl Into<store::Event>) -> Event {
    let written: store::Event = written.into();
    if let Err(refused) = written.check() {
        panic!("the store would not write {}: {refused}", written.name());
    }
    Event {
        name: written.name().into(),
        args: written.args(),
        ..noted(number)
    }
}

/// Event `number` of timber's store that carries no claim: the start of
/// an apply of `production` to `index`.
fn apply_started(number: u64, index: &Digest) -> Event {
    as_written(
        number,
        v1::ApplyStarted {
            asked: None,
            at: AT.into(),
            by: v1::ApplyStartedBy::Cloud,
            channel: v1::Channel("stable".into()),
            component: v1::Component("lib".into()),
            id: v1::Start("0194f3c2-7a10-7c3e-9b52-3d6f1a2b4c5d".into()),
            index: v1::Digest(index.to_string()),
            installation: v1::Installation("production".into()),
            replaces: None,
            repository: v1::Repository("acme/app".into()),
            try_: 1,
            wait_until: AT.into(),
        },
    )
}

/// The promotion of `stable` to `index` by `envelope`, as event `number`.
fn promoted(number: u64, index: &Digest, envelope: &Envelope) -> Event {
    promoted_in("acme/app", number, index, envelope)
}

/// [`promoted`], an event of the repository `of`.
fn promoted_in(of: &str, number: u64, index: &Digest, envelope: &Envelope) -> Event {
    as_written(
        number,
        v1::Promoted {
            channel: v1::Channel("stable".into()),
            component: v1::Component("lib".into()),
            digest: v1::Digest(envelope.digest().to_string()),
            envelope: v1::Envelope(envelope.to_string()),
            index: v1::Digest(index.to_string()),
            predecessor: None,
            repository: v1::Repository(of.into()),
        },
    )
}

/// The report of `index` running in production by `envelope`, as event
/// `number`.
fn reported(number: u64, index: &Digest, envelope: &Envelope) -> Event {
    as_written(
        number,
        v1::Reported {
            channel: v1::Channel("stable".into()),
            component: v1::Component("lib".into()),
            digest: v1::Digest(envelope.digest().to_string()),
            envelope: v1::Envelope(envelope.to_string()),
            index: v1::Digest(index.to_string()),
            installation: v1::Installation("production".into()),
            repository: v1::Repository("acme/app".into()),
        },
    )
}

/// The document of `store`, of `class`, with `events` and a head at each
/// of `heads`' sizes signed by its key, its root the tree's at that size
/// where the events give one, and none of the tree's otherwise.
fn document(
    store: &str,
    class: &str,
    events: Vec<Event>,
    heads: &[(u64, &ed25519_dalek::SigningKey)],
) -> Document {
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
        .map(|(size, key)| {
            let root = roots.get(size).map_or([0; 32], |root| root.0);
            signed_head(&origin, *size, root, key)
        })
        .collect();
    document
}

/// The keys every case is made with, made in memory for one write.
pub struct Keys {
    stage: ed25519_dalek::SigningKey,
    stranger: ed25519_dalek::SigningKey,
    ops: PrivateKey,
}

impl Keys {
    pub fn new() -> Keys {
        Keys {
            stage: stage_key(),
            stranger: stage_key(),
            ops: PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap(),
        }
    }

    /// A trusted root giving the stage's key, `ops` with `options` before
    /// its key, and `more`.
    fn trust(&self, options: &str, more: &str) -> String {
        let public = self.ops.public_key().to_openssh().unwrap();
        format!(
            "[heads]\nkeys = [\"{}\"]\n\n[signers.ops]\nssh = \"{options}{public} ops\"\nkinds = [\"promotion\", \"report\"]\n{more}",
            head_key(&self.stage)
        )
    }

    /// timber's store: an apply's start, a promotion and a report by ops
    /// at events 2 and 3, and an apply's start again, as the store writes
    /// them.
    fn timber(&self) -> Vec<Event> {
        let index = Digest::of(b"an index");
        let promotion = host_signed(&claim(ClaimKind::Promotion, &index), &self.ops, "ops");
        let report = host_signed(&claim(ClaimKind::Report, &index), &self.ops, "ops");
        vec![
            apply_started(1, &index),
            promoted(2, &index, &promotion),
            reported(3, &index, &report),
            apply_started(4, &index),
        ]
    }

    /// Boom's store, its head at 3 signed by the stage.
    fn boom(&self) -> Document {
        document(
            "boom_d1",
            "BoomStore",
            vec![noted(1), noted(2), noted(3)],
            &[(3, &self.stage)],
        )
    }
}

/// The envelope a GitHub Actions job signed under Sigstore's public-good
/// instance, as timber carries it, signed as `ci`:
/// `crates/timber-command/tests/keyless/public_good_attestation.sigstore.json`,
/// sigstore-verify 0.18's own test bundle
/// `test_data/bundles/conda-attestation.sigstore.json`
/// (sigstore/sigstore-rust, Apache-2.0), read as it is. It holds no
/// credential: its certificate lived ten minutes in 2025, and its entry is
/// in the public log for good. Its statement is a conda package's
/// attestation, no claim of timber's form, so a step that carries it is
/// told as failing at its claim before any signer is asked, in both
/// builds alike.
fn public_good() -> Envelope {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../timber-command/tests/keyless/public_good_attestation.sigstore.json");
    let bundle: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    let dsse = &bundle["dsseEnvelope"];
    let decode = |field: &Value| STANDARD.decode(field.as_str().unwrap()).unwrap();
    Envelope::signed(
        dsse["payloadType"].as_str().unwrap(),
        decode(&dsse["payload"]),
        Signature {
            signer: SignerId::new("ci"),
            keyid: String::new(),
            sig: decode(&dsse["signatures"][0]["sig"]),
            material: Some(serde_json::json!({
                "mediaType": bundle["mediaType"],
                "verificationMaterial": bundle["verificationMaterial"],
            })),
        },
    )
}

/// The case `name`: its documents, each a file name and its text, and its
/// trusted root; written with its moment and its answer.
fn write_case(name: &str, documents: &[(&str, String)], trust: &str) {
    let case = cases_folder().join(name);
    let export = case.join("export");
    if export.exists() {
        fs::remove_dir_all(&export).unwrap();
    }
    fs::create_dir_all(&export).unwrap();
    for (file, text) in documents {
        fs::write(export.join(file), text).unwrap();
    }
    fs::write(case.join("trust.toml"), trust).unwrap();
    fs::write(case.join("at"), format!("{AT}\n")).unwrap();
    let answer = timber_verify::module::verify(&export_of(&case), trust, AT);
    fs::write(case.join("answer.json"), answer).unwrap();
}

/// The case whose moves are of `acme/shop` before and after it became
/// `acme/store`: one of the repository and one of its new name, each of which
/// holds; and one of another repository and one that says that there is no
/// address, each of which fails.
const NAMES: &str = "names-of-a-repository";

/// [`NAMES`], written.
pub fn write_names(keys: &Keys) {
    let index = Digest::of(b"an index");
    let at = |address: &str| Origin {
        address: Address::parse(address),
        branch: Some(Branch::new("main")),
    };
    let shop = at("https://github.com/acme/shop");
    let store = at("https://github.com/acme/store");
    let site = at("https://github.com/acme/site");
    let moves = [
        ("acme/shop", &shop),
        ("acme/shop", &site),
        ("acme/shop", &Origin::NONE),
        ("acme/store", &store),
    ];
    let mut events = vec![apply_started(1, &index)];
    for ((of, origin), at) in moves.into_iter().zip(0..) {
        // Each at a moment of its own, so no two are one envelope.
        let mut moved = claim(ClaimKind::Promotion, &index);
        moved.body["at"] = json!(timber_seams::utc(1_796_000_000 + at));
        let moved = moved.naming(origin, Some(&ComponentName::new("lib")));
        let signed = host_signed(&moved, &keys.ops, "ops");
        events.push(promoted_in(of, events.len() as u64 + 1, &index, &signed));
    }
    let size = events.len() as u64;
    let named = document("timber_d1", "TimberStore", events, &[(size, &keys.stage)]);
    write_case(
        NAMES,
        &[("timber_d1.json", document_text(&named))],
        &keys.trust("", ""),
    );
}

/// Each step of [`NAMES`]'s example, as its answer has it: that of a move
/// that names the event's repository and that of one that names its new name
/// hold, and each other fails naming the event's.
#[test]
fn names_of_each_step_are_its_events() {
    let answer = fs::read_to_string(cases_folder().join(NAMES).join("answer.json")).unwrap();
    let answer: Value = serde_json::from_str(&answer).unwrap();
    let steps = &answer["value"]["stores"][0]["value"]["steps"]["checked"];
    let steps: Vec<(u64, &str, &str)> = steps
        .as_array()
        .unwrap()
        .iter()
        .map(|step| {
            (
                step["event"].as_u64().unwrap(),
                step["answer"].as_str().unwrap(),
                step["why"].as_str().unwrap_or_default(),
            )
        })
        .collect();
    let answers: Vec<(u64, &str)> = steps.iter().map(|(at, is, _)| (*at, *is)).collect();
    assert_eq!(
        answers,
        [(2, "holds"), (3, "fails"), (4, "fails"), (5, "holds")]
    );
    assert!(steps[2].2.contains("no address"), "{}", steps[2].2);
    for named in ["https://github.com/acme/site", "acme/shop"] {
        assert!(steps[1].2.contains(named), "{}", steps[1].2);
    }
    assert_eq!(answer["value"]["holds"], false);
}

/// Every case, written again from keys made in memory now.
fn write_every_case() {
    let keys = Keys::new();
    write_names(&keys);
    let trust = keys.trust("", "");

    // An export that holds: timber's store and Boom's, every check holding.
    let holds = document(
        "timber_d1",
        "TimberStore",
        keys.timber(),
        &[(2, &keys.stage), (4, &keys.stage)],
    );
    write_case(
        "holds",
        &[
            ("timber_d1.json", document_text(&holds)),
            ("boom_d1.json", document_text(&keys.boom())),
        ],
        &trust,
    );

    // A head that no key the trusted root gives signed.
    let another = document(
        "timber_d1",
        "TimberStore",
        keys.timber(),
        &[(2, &keys.stage), (4, &keys.stranger)],
    );
    write_case(
        "head-of-another-key",
        &[("timber_d1.json", document_text(&another))],
        &trust,
    );

    // An event changed after its head was signed.
    let mut changed = document(
        "timber_d1",
        "TimberStore",
        keys.timber(),
        &[(2, &keys.stage), (4, &keys.stage)],
    );
    changed.events[3].args["try"] = json!(2);
    write_case(
        "event-changed-after-its-head",
        &[("timber_d1.json", document_text(&changed))],
        &trust,
    );

    // A head beyond the events, with no proof that ties it to them.
    let unproved = document(
        "timber_d1",
        "TimberStore",
        keys.timber(),
        &[(4, &keys.stage), (6, &keys.stage)],
    );
    write_case(
        "unproved-head",
        &[("timber_d1.json", document_text(&unproved))],
        &trust,
    );

    // A document that does not read, beside one that does.
    write_case(
        "unreadable-document",
        &[
            ("timber_d1.json", "no JSON\n".to_string()),
            ("boom_d1.json", document_text(&keys.boom())),
        ],
        &trust,
    );

    // A document of a later format, beside one that reads.
    let newer = json!({ "format": "boomdrive-export/2", "store": "timber_d1", "anchors": [] });
    write_case(
        "newer-format",
        &[
            (
                "timber_d1.json",
                format!("{}\n", serde_json::to_string_pretty(&newer).unwrap()),
            ),
            ("boom_d1.json", document_text(&keys.boom())),
        ],
        &trust,
    );

    // A signer whose listing's valid-before is before the moment.
    write_case(
        "lapsed-signer",
        &[("timber_d1.json", document_text(&holds))],
        &keys.trust("valid-before=\\\"20260101Z\\\" ", ""),
    );

    // A promotion whose envelope is the public-good bundle, the trusted
    // root giving the workflow that signed it.
    let index = Digest::of(b"an index");
    let workflow = document(
        "timber_d1",
        "TimberStore",
        vec![
            apply_started(1, &index),
            promoted(2, &index, &public_good()),
            apply_started(3, &index),
        ],
        &[(3, &keys.stage)],
    );
    write_case(
        "workflow-identity",
        &[("timber_d1.json", document_text(&workflow))],
        &keys.trust(
            "",
            "\n[signers.ci]\nworkflow = \"https://github.com/prefix-dev/sigstore-example/.github/workflows/action.yaml@refs/heads/main\"\nkinds = [\"promotion\"]\n",
        ),
    );

    // A trusted root whose [sigstore] names the files of an instance.
    write_case(
        "sigstore-in-files",
        &[("timber_d1.json", document_text(&holds))],
        &keys.trust(
            "",
            "\n[sigstore]\nroot = \"/etc/timber/sigstore/trusted_root.json\"\nsigning = \"/etc/timber/sigstore/signing_config.json\"\n",
        ),
    );
}
