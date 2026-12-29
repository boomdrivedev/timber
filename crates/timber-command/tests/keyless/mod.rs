//! A Sigstore instance in the test's own process, on a loopback port: a
//! GitHub Actions job's token endpoint, whose tokens name the audience
//! they are asked for, a certificate authority that
//! issues for the token's claims with the run's extensions and an
//! embedded certificate timestamp, and a log that answers each entry with
//! its inclusion proof, a signed checkpoint and a signed entry timestamp,
//! as Rekor's first API does. Each key is made when the instance starts,
//! and the trusted root and the signing configuration naming them are
//! written to the test's own folder, so nothing of it is committed
//! (no-credential-in-the-repository). It speaks as much of each service as
//! sigstore-rust's clients ask, and checks nothing a real instance would
//! refuse but the job's bearer.
//!
//! Beside it, [`public_good`] reads an envelope that a GitHub Actions job
//! signed under Sigstore's public-good instance:
//! `public_good_attestation.sigstore.json`, sigstore-verify 0.18's own test
//! bundle `test_data/bundles/conda-attestation.sigstore.json`
//! (sigstore/sigstore-rust, Apache-2.0), kept as it is. It holds no
//! credential: its certificate lived ten minutes in 2025, and its entry is
//! in the public log for good.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use p256::ecdsa::signature::Signer as _;
use p256::ecdsa::{Signature, SigningKey};
use p256::pkcs8::EncodePublicKey;
use serde_json::{json, Value};
use sha2::{Digest as _, Sha256};
use sigstore_trust_root::TrustedRoot;
use tempfile::TempDir;
use timber_command::profiles::signer::workflow::{Instance, Job, ISSUER, TOKEN_BEARER, TOKEN_URL};
use timber_seams::{Envelope, SignerId};
use x509_cert::der::asn1::{
    BitString, GeneralizedTime, Ia5String, OctetString, UtcTime, Utf8StringRef,
};
use x509_cert::der::{Decode, Encode};
use x509_cert::ext::pkix::name::GeneralName;
use x509_cert::ext::pkix::{
    BasicConstraints, ExtendedKeyUsage, KeyUsage, KeyUsages, SubjectAltName,
};
use x509_cert::ext::Extension;
use x509_cert::name::Name;
use x509_cert::serial_number::SerialNumber;
use x509_cert::spki::{AlgorithmIdentifierOwned, ObjectIdentifier, SubjectPublicKeyInfoOwned};
use x509_cert::time::{Time, Validity};
use x509_cert::{Certificate, TbsCertificate, Version};

/// The repository every run of the stand-in's job is of.
pub const REPOSITORY: &str = "acme/shop";

/// The workflow file a run of the stand-in's job runs, until a test names
/// another ([`StandIn::runs`]).
pub const WORKFLOW: &str = "acme/shop/.github/workflows/ci.yml";

/// The bearer the job's token endpoint asks.
const BEARER: &str = "the job's own bearer";

/// When every key of the stand-in begins to be valid.
const SINCE: &str = "2020-01-01T00:00:00Z";

/// How long a certificate the stand-in issues lives, as Fulcio's do.
const LIFE: Duration = Duration::from_secs(600);

const ECDSA_WITH_SHA256: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.4.3.2");
const CODE_SIGNING: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.6.1.5.5.7.3.3");
const KEY_USAGE: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.5.29.15");
const EXTENDED_KEY_USAGE: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.5.29.37");
const SUBJECT_ALT_NAME: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.5.29.17");
const BASIC_CONSTRAINTS: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.5.29.19");
const SCT_LIST: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.6.1.4.1.11129.2.4.2");
const ISSUER_V2: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.6.1.4.1.57264.1.8");
const BUILD_SIGNER_URI: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.6.1.4.1.57264.1.9");
const SOURCE_DIGEST: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.6.1.4.1.57264.1.13");
const SOURCE_REF: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.6.1.4.1.57264.1.14");

/// The run the stand-in's job is: the workflow file it runs, the ref it
/// runs on and the revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub workflow: String,
    pub reference: String,
    pub sha: String,
}

impl Run {
    /// The identity a certificate names the run by.
    fn identity(&self) -> String {
        format!("https://github.com/{}@{}", self.workflow, self.reference)
    }
}

/// What the stand-in holds and has been asked.
struct State {
    run: Run,
    /// The token issuer the job's tokens and the certificates name.
    issuer: String,
    /// How far back the stand-in dates what it issues and logs.
    ago: Duration,
    /// Whether it answers at all; a stopped instance takes each
    /// connection and closes it unanswered.
    stopped: bool,
    /// Whether the job gives its token-asking settings.
    token_given: bool,
    /// Each connection taken, and each request answered, by its path.
    connections: usize,
    asked: Vec<String>,
    tokens: usize,
    leaves: Vec<[u8; 32]>,
    /// The statuses the log answers its next uploads with, in order,
    /// each with no entry, before it logs one again.
    log_answers: Vec<u16>,
    /// How long the log takes to answer each upload.
    log_takes: Duration,
}

/// The keys the stand-in made when it started.
struct Keys {
    ca: SigningKey,
    ca_der: Vec<u8>,
    ct: SigningKey,
    log: SigningKey,
}

/// A Sigstore instance in this process, its folder holding its trusted
/// root and signing configuration.
pub struct StandIn {
    pub folder: TempDir,
    pub root: PathBuf,
    pub signing: PathBuf,
    pub address: String,
    state: Arc<Mutex<State>>,
    done: Arc<AtomicBool>,
    serving: Option<JoinHandle<()>>,
}

impl Drop for StandIn {
    fn drop(&mut self) {
        self.done.store(true, Ordering::SeqCst);
        if let Some(serving) = self.serving.take() {
            let _ = serving.join();
        }
    }
}

fn now() -> Duration {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap()
}

fn key() -> SigningKey {
    SigningKey::random(&mut p256::elliptic_curve::rand_core::OsRng)
}

fn spki_der(key: &SigningKey) -> Vec<u8> {
    key.verifying_key()
        .to_public_key_der()
        .unwrap()
        .as_bytes()
        .to_vec()
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn signed(key: &SigningKey, message: &[u8]) -> Vec<u8> {
    let signature: Signature = key.sign(message);
    signature.to_der().as_bytes().to_vec()
}

fn pem(label: &str, der: &[u8]) -> String {
    let body = STANDARD.encode(der);
    let lines: Vec<&str> = body
        .as_bytes()
        .chunks(64)
        .map(|c| std::str::from_utf8(c).unwrap())
        .collect();
    format!(
        "-----BEGIN {label}-----\n{}\n-----END {label}-----\n",
        lines.join("\n")
    )
}

fn unpem(text: &str) -> Vec<u8> {
    let body: String = text.lines().filter(|l| !l.starts_with("-----")).collect();
    STANDARD.decode(body).unwrap()
}

fn time(at: Duration) -> Time {
    Time::UtcTime(UtcTime::from_unix_duration(at).unwrap())
}

fn extension(id: ObjectIdentifier, critical: bool, value: Vec<u8>) -> Extension {
    Extension {
        extn_id: id,
        critical,
        extn_value: OctetString::new(value).unwrap(),
    }
}

fn utf8(text: &str) -> Vec<u8> {
    Utf8StringRef::new(text).unwrap().to_der().unwrap()
}

fn algorithm() -> AlgorithmIdentifierOwned {
    AlgorithmIdentifierOwned {
        oid: ECDSA_WITH_SHA256,
        parameters: None,
    }
}

fn certificate(tbs: TbsCertificate, key: &SigningKey) -> Vec<u8> {
    let signature = signed(key, &tbs.to_der().unwrap());
    Certificate {
        tbs_certificate: tbs,
        signature_algorithm: algorithm(),
        signature: BitString::from_bytes(&signature).unwrap(),
    }
    .to_der()
    .unwrap()
}

fn serial() -> SerialNumber {
    let mut bytes = sha256(&now().as_nanos().to_be_bytes())[..16].to_vec();
    bytes[0] &= 0x7f;
    bytes[0] |= 0x01;
    SerialNumber::new(&bytes).unwrap()
}

fn ca_name() -> Name {
    "CN=stand-in,O=timber's tests".parse().unwrap()
}

/// The certificate authority's own certificate, valid from 2020 to 2049.
fn ca_certificate(ca: &SigningKey) -> Vec<u8> {
    let tbs = TbsCertificate {
        version: Version::V3,
        serial_number: serial(),
        signature: algorithm(),
        issuer: ca_name(),
        validity: Validity {
            not_before: time(Duration::from_secs(1_577_836_800)),
            not_after: time(Duration::from_secs(2_524_607_999)),
        },
        subject: ca_name(),
        subject_public_key_info: SubjectPublicKeyInfoOwned::from_der(&spki_der(ca)).unwrap(),
        issuer_unique_id: None,
        subject_unique_id: None,
        extensions: Some(vec![
            extension(
                BASIC_CONSTRAINTS,
                true,
                BasicConstraints {
                    ca: true,
                    path_len_constraint: None,
                }
                .to_der()
                .unwrap(),
            ),
            extension(
                KEY_USAGE,
                true,
                KeyUsage(KeyUsages::KeyCertSign | KeyUsages::CRLSign)
                    .to_der()
                    .unwrap(),
            ),
        ]),
    };
    certificate(tbs, ca)
}

/// The leaf a signature's key is certified by: the token's workflow as
/// its subject, the token's issuer, GitHub Actions' unless a test names
/// another, the run's ref and revision, and the certificate log's
/// timestamp of it embedded.
fn leaf(keys: &Keys, public: &[u8], run: &Run, issuer: &str, at: Duration) -> Vec<u8> {
    let identity = run.identity();
    let mut tbs = TbsCertificate {
        version: Version::V3,
        serial_number: serial(),
        signature: algorithm(),
        issuer: ca_name(),
        validity: Validity {
            not_before: time(at),
            not_after: time(at + LIFE),
        },
        subject: Name::default(),
        subject_public_key_info: SubjectPublicKeyInfoOwned::from_der(public).unwrap(),
        issuer_unique_id: None,
        subject_unique_id: None,
        extensions: Some(vec![
            extension(
                KEY_USAGE,
                true,
                KeyUsage(KeyUsages::DigitalSignature.into())
                    .to_der()
                    .unwrap(),
            ),
            extension(
                EXTENDED_KEY_USAGE,
                false,
                ExtendedKeyUsage(vec![CODE_SIGNING]).to_der().unwrap(),
            ),
            extension(
                SUBJECT_ALT_NAME,
                true,
                SubjectAltName(vec![GeneralName::UniformResourceIdentifier(
                    Ia5String::new(&identity).unwrap(),
                )])
                .to_der()
                .unwrap(),
            ),
            extension(ISSUER_V2, false, utf8(issuer)),
            extension(BUILD_SIGNER_URI, false, utf8(&identity)),
            extension(SOURCE_DIGEST, false, utf8(&run.sha)),
            extension(SOURCE_REF, false, utf8(&run.reference)),
        ]),
    };
    let precert = tbs.to_der().unwrap();
    let issuer_key_hash = sha256(&spki_der(&keys.ca));
    let timestamp = at.as_millis() as u64;
    let mut entry = vec![0u8, 0u8];
    entry.extend(timestamp.to_be_bytes());
    entry.extend([0u8, 1u8]);
    entry.extend(issuer_key_hash);
    entry.extend(&(precert.len() as u32).to_be_bytes()[1..]);
    entry.extend(&precert);
    entry.extend([0u8, 0u8]);
    let signature = signed(&keys.ct, &entry);
    let mut sct = vec![0u8];
    sct.extend(sha256(&spki_der(&keys.ct)));
    sct.extend(timestamp.to_be_bytes());
    sct.extend([0u8, 0u8, 4u8, 3u8]);
    sct.extend((signature.len() as u16).to_be_bytes());
    sct.extend(&signature);
    let mut list = ((sct.len() + 2) as u16).to_be_bytes().to_vec();
    list.extend((sct.len() as u16).to_be_bytes());
    list.extend(&sct);
    let value = OctetString::new(list).unwrap().to_der().unwrap();
    tbs.extensions
        .as_mut()
        .unwrap()
        .push(extension(SCT_LIST, false, value));
    certificate(tbs, &keys.ca)
}

/// RFC 6962's tree hash of `leaves`.
fn tree(leaves: &[[u8; 32]]) -> [u8; 32] {
    match leaves.len() {
        0 => sha256(b""),
        1 => leaves[0],
        n => {
            let k = split(n);
            node(&tree(&leaves[..k]), &tree(&leaves[k..]))
        }
    }
}

/// RFC 6962's audit path of leaf `m` in `leaves`.
fn path(m: usize, leaves: &[[u8; 32]]) -> Vec<[u8; 32]> {
    if leaves.len() <= 1 {
        return Vec::new();
    }
    let k = split(leaves.len());
    if m < k {
        let mut p = path(m, &leaves[..k]);
        p.push(tree(&leaves[k..]));
        p
    } else {
        let mut p = path(m - k, &leaves[k..]);
        p.push(tree(&leaves[..k]));
        p
    }
}

fn split(n: usize) -> usize {
    let mut k = 1;
    while k * 2 < n {
        k *= 2;
    }
    k
}

fn node(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut bytes = vec![1u8];
    bytes.extend(left);
    bytes.extend(right);
    sha256(&bytes)
}

impl StandIn {
    /// A stand-in instance with keys of its own, answering on a loopback
    /// port, its job running on `refs/heads/main` at revision `4f2a9c1`.
    pub fn start() -> StandIn {
        let keys = Keys {
            ca: key(),
            ca_der: Vec::new(),
            ct: key(),
            log: key(),
        };
        let keys = Arc::new(Keys {
            ca_der: ca_certificate(&keys.ca),
            ..keys
        });
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let folder = TempDir::new().unwrap();
        let root = folder.path().join("trusted_root.json");
        let signing = folder.path().join("signing_config.json");
        std::fs::write(&root, trusted_root(&keys, &address).to_string()).unwrap();
        std::fs::write(&signing, signing_config(&address, &address).to_string()).unwrap();
        let state = Arc::new(Mutex::new(State {
            run: Run {
                workflow: WORKFLOW.into(),
                reference: "refs/heads/main".into(),
                sha: "4f2a9c1".into(),
            },
            issuer: ISSUER.into(),
            ago: Duration::ZERO,
            stopped: false,
            token_given: true,
            connections: 0,
            asked: Vec::new(),
            tokens: 0,
            leaves: Vec::new(),
            log_answers: Vec::new(),
            log_takes: Duration::ZERO,
        }));
        let done = Arc::new(AtomicBool::new(false));
        let serving = {
            let (keys, state, done, address) =
                (keys.clone(), state.clone(), done.clone(), address.clone());
            std::thread::spawn(move || serve(listener, &keys, &state, &done, &address))
        };
        StandIn {
            folder,
            root,
            signing,
            address,
            state,
            done,
            serving: Some(serving),
        }
    }

    /// The bytes of the instance's trusted root.
    pub fn root_bytes(&self) -> Vec<u8> {
        std::fs::read(&self.root).unwrap()
    }

    /// The trusted root of this instance.
    pub fn trusted(&self) -> TrustedRoot {
        TrustedRoot::from_json(&std::fs::read_to_string(&self.root).unwrap()).unwrap()
    }

    /// The trusted root of an instance that keeps no log, as GitHub's own: the
    /// stand-in's certificate authority, and `stamps` for the time.
    pub fn trusted_with_no_log(&self, stamps: &Stamps) -> TrustedRoot {
        let mut root: Value = serde_json::from_slice(&self.root_bytes()).unwrap();
        root["tlogs"] = json!([]);
        root["ctlogs"] = json!([]);
        let chain = [&stamps.certificate, &stamps.root].map(|c| STANDARD.encode(c));
        root["timestampAuthorities"] = json!([{
            "subject": { "organization": "timber's tests", "commonName": "the time" },
            "uri": self.address,
            "certChain": { "certificates": chain.map(|c| json!({ "rawBytes": c })) },
            "validFor": { "start": SINCE },
        }]);
        TrustedRoot::from_json(&root.to_string()).unwrap()
    }

    /// The instance as the profile is bound to it.
    pub fn instance(&self) -> Instance {
        Instance::read(&self.root, &self.signing).unwrap()
    }

    /// The instance with its log at `log`, an address of the test's
    /// choosing, its signing configuration written beside the first.
    pub fn instance_with_log_at(&self, log: &str) -> Instance {
        let signing = self.folder.path().join("signing_config_elsewhere.json");
        std::fs::write(&signing, signing_config(&self.address, log).to_string()).unwrap();
        Instance::read(&self.root, &signing).unwrap()
    }

    /// The instance under a trusted root that keeps the stand-in's log and
    /// certificate log and names another certificate authority, one with
    /// a key of its own made now, in the stand-in's place: a signature the
    /// stand-in's log holds, certified by an authority this root does not
    /// name. Written beside the stand-in's own root.
    pub fn instance_under_another_authority(&self) -> Instance {
        let mut root: Value =
            serde_json::from_str(&std::fs::read_to_string(&self.root).unwrap()).unwrap();
        let another = ca_certificate(&key());
        root["certificateAuthorities"][0]["certChain"]["certificates"][0]["rawBytes"] =
            json!(STANDARD.encode(&another));
        root["certificateAuthorities"][0]["subject"]["commonName"] = json!("another authority");
        let path = self
            .folder
            .path()
            .join("trusted_root_another_authority.json");
        std::fs::write(&path, root.to_string()).unwrap();
        Instance::read(&path, &self.signing).unwrap()
    }

    /// The job's tokens and the certificates the stand-in issues name
    /// `issuer` as their issuer from now.
    pub fn issuing_for(&self, issuer: &str) {
        self.state.lock().unwrap().issuer = issuer.into();
    }

    /// The job's settings for asking its ID token, given while the
    /// stand-in gives them.
    pub fn job(&self) -> Job {
        let state = self.state.clone();
        let url = format!("{}/token?api-version=2.0", self.address);
        Job::reading(move |name| {
            if !state.lock().unwrap().token_given {
                return None;
            }
            match name {
                TOKEN_URL => Some(url.clone()),
                TOKEN_BEARER => Some(BEARER.into()),
                _ => None,
            }
        })
    }

    /// The settings a GitHub Actions job gives a process to ask its ID
    /// token with, for a binary run as the job runs it.
    pub fn settings(&self) -> [(&'static str, String); 2] {
        [
            (TOKEN_URL, format!("{}/token?api-version=2.0", self.address)),
            (TOKEN_BEARER, BEARER.to_string()),
        ]
    }

    /// `statement` signed by the job's run as `signer`, as sluice signs a
    /// pool's run: the envelope's bytes, its signature's material the
    /// certificate and the log's entry.
    pub fn signs(&self, statement: &[u8], signer: &str) -> Vec<u8> {
        let token = self.job().identity_token("sigstore").unwrap();
        let token = sigstore_sign::oidc::IdentityToken::from_jwt(&token).unwrap();
        let services = sigstore_sign::SigningServices::new(&*self.address, &*self.address);
        let context = sigstore_sign::SigningContext::new(services);
        let bundle = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(context.signer(token).sign_raw_statement(statement))
            .unwrap();
        let bundle: Value = serde_json::from_str(&bundle.to_json().unwrap()).unwrap();
        let envelope = &bundle["dsseEnvelope"];
        serde_json::to_vec(&json!({
            "payload": envelope["payload"],
            "payloadType": envelope["payloadType"],
            "signatures": [{
                "material": material(&bundle),
                "sig": envelope["signatures"][0]["sig"],
                "signer": signer,
            }],
        }))
        .unwrap()
    }

    /// The identity a run of the job on `reference` signs as.
    pub fn identity_on(reference: &str) -> String {
        format!("https://github.com/{WORKFLOW}@{reference}")
    }

    /// The identity the job's run signs as now.
    pub fn identity(&self) -> String {
        self.run().identity()
    }

    /// The job's run from now.
    pub fn run_on(&self, reference: &str, sha: &str) {
        let mut state = self.state.lock().unwrap();
        state.run.reference = reference.into();
        state.run.sha = sha.into();
    }

    /// The job runs `file` of the repository's `.github/workflows/` from
    /// now, as `timber.yml`.
    pub fn runs(&self, file: &str) {
        let workflow = format!("{REPOSITORY}/.github/workflows/{file}");
        self.state.lock().unwrap().run.workflow = workflow;
    }

    pub fn run(&self) -> Run {
        self.state.lock().unwrap().run.clone()
    }

    /// What the stand-in issues and logs from now dated `ago` back.
    pub fn back(&self, ago: Duration) {
        self.state.lock().unwrap().ago = ago;
    }

    /// The job's token-asking settings taken away from now.
    pub fn take_the_token_away(&self) {
        self.state.lock().unwrap().token_given = false;
    }

    /// The instance stopped: each connection taken is closed unanswered,
    /// and counted.
    pub fn stop(&self) {
        self.state.lock().unwrap().stopped = true;
    }

    /// How many connections the stand-in was opened.
    pub fn connections(&self) -> usize {
        self.state.lock().unwrap().connections
    }

    /// Each request answered, by its path, in order.
    pub fn asked(&self) -> Vec<String> {
        self.state.lock().unwrap().asked.clone()
    }

    /// How many ID tokens the job handed.
    pub fn tokens(&self) -> usize {
        self.state.lock().unwrap().tokens
    }

    /// The log answers its next uploads with `statuses`, in order, each
    /// with no entry, and logs the one after them.
    pub fn log_answering(&self, statuses: &[u16]) {
        self.state.lock().unwrap().log_answers = statuses.to_vec();
    }

    /// The log answers each upload from now only once `takes` has passed.
    pub fn log_taking(&self, takes: Duration) {
        self.state.lock().unwrap().log_takes = takes;
    }
}

/// The trusted root naming the stand-in's certificate authority, its
/// certificate log and its log, in Sigstore's JSON.
fn trusted_root(keys: &Keys, address: &str) -> Value {
    let log = |key: &SigningKey| {
        let der = spki_der(key);
        json!({
            "baseUrl": address,
            "hashAlgorithm": "SHA2_256",
            "publicKey": {
                "rawBytes": STANDARD.encode(&der),
                "keyDetails": "PKIX_ECDSA_P256_SHA_256",
                "validFor": { "start": SINCE },
            },
            "logId": { "keyId": STANDARD.encode(sha256(&der)) },
        })
    };
    json!({
        "mediaType": "application/vnd.dev.sigstore.trustedroot+json;version=0.1",
        "tlogs": [log(&keys.log)],
        "certificateAuthorities": [{
            "subject": { "organization": "timber's tests", "commonName": "stand-in" },
            "uri": address,
            "certChain": { "certificates": [{ "rawBytes": STANDARD.encode(&keys.ca_der) }] },
            "validFor": { "start": SINCE },
        }],
        "ctlogs": [log(&keys.ct)],
        "timestampAuthorities": [],
    })
}

/// The signing configuration naming the certificate authority at `ca`
/// and the log at `log`, in Sigstore's JSON.
fn signing_config(ca: &str, log: &str) -> Value {
    let service = |url: &str| {
        json!([{
            "url": url,
            "majorApiVersion": 1,
            "validFor": { "start": SINCE },
            "operator": "timber's tests",
        }])
    };
    json!({
        "mediaType": "application/vnd.dev.sigstore.signingconfig.v0.2+json",
        "caUrls": service(ca),
        "oidcUrls": [],
        "rekorTlogUrls": service(log),
        "tsaUrls": [],
        "rekorTlogConfig": { "selector": "ANY" },
        "tsaConfig": { "selector": "ANY" },
    })
}

fn serve(
    listener: TcpListener,
    keys: &Keys,
    state: &Mutex<State>,
    done: &AtomicBool,
    address: &str,
) {
    while !done.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, _)) => {
                let stopped = {
                    let mut s = state.lock().unwrap();
                    s.connections += 1;
                    s.stopped
                };
                if !stopped {
                    let _ = answer(stream, keys, state, address);
                }
            }
            Err(_) => std::thread::sleep(Duration::from_millis(5)),
        }
    }
}

/// One request off `stream`, answered, and the connection closed.
fn answer(
    stream: TcpStream,
    keys: &Keys,
    state: &Mutex<State>,
    address: &str,
) -> std::io::Result<()> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut headers = BTreeMap::new();
    loop {
        let mut header = String::new();
        reader.read_line(&mut header)?;
        let header = header.trim_end();
        if header.is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            headers.insert(name.trim().to_lowercase(), value.trim().to_string());
        }
    }
    let length: usize = headers
        .get("content-length")
        .and_then(|l| l.parse().ok())
        .unwrap_or(0);
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body)?;
    let target = line.split(' ').nth(1).unwrap_or_default().to_string();
    let path = target.split('?').next().unwrap_or_default().to_string();
    state.lock().unwrap().asked.push(path.clone());
    let (status, answer) = match path.as_str() {
        "/token" => token(&target, &headers, state),
        "/api/v2/signingCert" => certify(&body, keys, state),
        "/api/v1/log/entries" => {
            let (takes, answered) = {
                let mut s = state.lock().unwrap();
                let answered = (!s.log_answers.is_empty()).then(|| s.log_answers.remove(0));
                (s.log_takes, answered)
            };
            std::thread::sleep(takes);
            match answered {
                Some(status) => (
                    status,
                    json!({ "message": format!("the log answers {status}") }),
                ),
                None => log(&body, keys, state, address),
            }
        }
        _ => (404, json!({ "message": format!("no {path} here") })),
    };
    let text = answer.to_string();
    let mut stream = stream;
    write!(
        stream,
        "HTTP/1.1 {status} Answered\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
        text.len()
    )?;
    stream.flush()
}

fn token(target: &str, headers: &BTreeMap<String, String>, state: &Mutex<State>) -> (u16, Value) {
    if headers.get("authorization").map(String::as_str) != Some(&format!("bearer {BEARER}")) {
        return (401, json!({ "message": "not the job's bearer" }));
    }
    // The audience the job asks for: Sigstore's for a signature, the
    // cloud's origin for the trade of a store's sync token.
    let query = target.split_once('?').map_or("", |(_, query)| query);
    let Some(audience) = url::form_urlencoded::parse(query.as_bytes())
        .find(|(name, _)| name == "audience")
        .map(|(_, value)| value.into_owned())
    else {
        return (400, json!({ "message": "no audience asked" }));
    };
    let mut s = state.lock().unwrap();
    s.tokens += 1;
    let at = now().saturating_sub(s.ago).as_secs();
    let run = &s.run;
    let claims = json!({
        "iss": s.issuer,
        "sub": format!("repo:{REPOSITORY}:ref:{}", run.reference),
        "aud": audience,
        "exp": now().as_secs() + 300,
        "iat": at,
        "job_workflow_ref": format!("{}@{}", run.workflow, run.reference),
        "ref": run.reference,
        "sha": run.sha,
        "repository": REPOSITORY,
    });
    let jwt = format!(
        "{}.{}.{}",
        URL_SAFE_NO_PAD.encode(br#"{"alg":"ES256","typ":"JWT"}"#),
        URL_SAFE_NO_PAD.encode(claims.to_string()),
        URL_SAFE_NO_PAD.encode(b"the stand-in's own"),
    );
    (200, json!({ "count": 1, "value": jwt }))
}

fn certify(body: &[u8], keys: &Keys, state: &Mutex<State>) -> (u16, Value) {
    let request: Value = serde_json::from_slice(body).unwrap_or_default();
    let Some(public) = request["publicKeyRequest"]["publicKey"]["content"].as_str() else {
        return (400, json!({ "message": "no public key" }));
    };
    let (run, issuer, at) = {
        let s = state.lock().unwrap();
        (s.run.clone(), s.issuer.clone(), now().saturating_sub(s.ago))
    };
    let leaf = leaf(keys, &unpem(public), &run, &issuer, at);
    (
        201,
        json!({
            "signedCertificateEmbeddedSct": {
                "chain": {
                    "certificates": [
                        pem("CERTIFICATE", &leaf),
                        pem("CERTIFICATE", &keys.ca_der),
                    ]
                }
            }
        }),
    )
}

fn log(body: &[u8], keys: &Keys, state: &Mutex<State>, address: &str) -> (u16, Value) {
    let request: Value = serde_json::from_slice(body).unwrap_or_default();
    let proposed = &request["spec"]["proposedContent"];
    let (Some(envelope), Some(verifier)) = (
        proposed["envelope"].as_str(),
        proposed["verifiers"][0].as_str(),
    ) else {
        return (400, json!({ "message": "no proposed DSSE content" }));
    };
    let parsed: Value = serde_json::from_str(envelope).unwrap_or_default();
    let payload = STANDARD
        .decode(parsed["payload"].as_str().unwrap_or_default())
        .unwrap_or_default();
    let signature = parsed["signatures"][0]["sig"].as_str().unwrap_or_default();
    // The body as Rekor stores a dsse entry, its keys in canonical order.
    let entry = json!({
        "apiVersion": "0.0.1",
        "kind": "dsse",
        "spec": {
            "envelopeHash": { "algorithm": "sha256", "value": hex(&sha256(envelope.as_bytes())) },
            "payloadHash": { "algorithm": "sha256", "value": hex(&sha256(&payload)) },
            "signatures": [{ "signature": signature, "verifier": verifier }],
        },
    })
    .to_string();
    let mut s = state.lock().unwrap();
    let mut leaf_input = vec![0u8];
    leaf_input.extend(entry.as_bytes());
    s.leaves.push(sha256(&leaf_input));
    let index = s.leaves.len() - 1;
    let size = s.leaves.len();
    let root = tree(&s.leaves);
    let hashes: Vec<String> = path(index, &s.leaves).iter().map(|h| hex(h)).collect();
    let integrated = now().saturating_sub(s.ago).as_secs();
    let log_der = spki_der(&keys.log);
    let log_id = sha256(&log_der);
    let note = format!("{address} - stand-in\n{size}\n{}\n", STANDARD.encode(root));
    let mut hinted = log_id[..4].to_vec();
    hinted.extend(signed(&keys.log, note.as_bytes()));
    let checkpoint = format!("{note}\n\u{2014} stand-in {}\n", STANDARD.encode(hinted));
    let body = STANDARD.encode(&entry);
    let promise = json!({
        "body": body,
        "integratedTime": integrated,
        "logID": hex(&log_id),
        "logIndex": index,
    })
    .to_string();
    let set = STANDARD.encode(signed(&keys.log, promise.as_bytes()));
    let uuid = hex(&sha256(entry.as_bytes()));
    (
        201,
        json!({
            uuid: {
                "body": body,
                "integratedTime": integrated,
                "logID": hex(&log_id),
                "logIndex": index,
                "verification": {
                    "inclusionProof": {
                        "checkpoint": checkpoint,
                        "hashes": hashes,
                        "logIndex": index,
                        "rootHash": hex(&root),
                        "treeSize": size,
                    },
                    "signedEntryTimestamp": set,
                },
            }
        }),
    )
}

/// A timestamp authority: the key that it signs each time with, that key's
/// certificate, and the root that certified it.
pub struct Stamps {
    key: SigningKey,
    certificate: Vec<u8>,
    root: Vec<u8>,
}

const TIME_STAMPING: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.6.1.5.5.7.3.8");
const SIGNED_DATA: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.7.2");
const TIME_INFO: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.9.16.1.4");
const CONTENT_TYPE: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.9.3");
const MESSAGE_DIGEST: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.9.4");
const SHA_256: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.16.840.1.101.3.4.2.1");
/// The policy of a stand-in's times, of no one's.
const STAMPED_UNDER: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.3.4.1");

/// `parts` as the content of one DER value under `tag`.
fn der(tag: u8, parts: &[&[u8]]) -> Vec<u8> {
    let content = parts.concat();
    let mut value = vec![tag];
    match content.len() {
        short @ 0..=127 => value.push(short as u8),
        middle @ 128..=255 => value.extend([0x81, middle as u8]),
        long => {
            value.push(0x82);
            value.extend((long as u16).to_be_bytes());
        }
    }
    value.extend(content);
    value
}

const SEQUENCE: u8 = 0x30;
const SET: u8 = 0x31;
const OCTETS: u8 = 0x04;
/// The first member of a value that names its members by number.
const FIRST: u8 = 0xa0;

impl Stamps {
    pub fn new() -> Stamps {
        let (root, key) = (key(), key());
        let tbs = TbsCertificate {
            version: Version::V3,
            serial_number: serial(),
            signature: algorithm(),
            issuer: ca_name(),
            validity: Validity {
                not_before: time(Duration::from_secs(1_577_836_800)),
                not_after: time(Duration::from_secs(2_524_607_999)),
            },
            subject: "CN=the time,O=timber's tests".parse().unwrap(),
            subject_public_key_info: SubjectPublicKeyInfoOwned::from_der(&spki_der(&key)).unwrap(),
            issuer_unique_id: None,
            subject_unique_id: None,
            extensions: Some(vec![extension(
                EXTENDED_KEY_USAGE,
                true,
                ExtendedKeyUsage(vec![TIME_STAMPING]).to_der().unwrap(),
            )]),
        };
        Stamps {
            certificate: certificate(tbs, &root),
            root: ca_certificate(&root),
            key,
        }
    }

    /// The RFC 3161 token that says that `signature` was there at `at`, a time
    /// since 1970: the time and the signature's hash in CMS's signed data.
    fn token(&self, signature: &[u8], at: Duration) -> Vec<u8> {
        let id = |id: ObjectIdentifier| id.to_der().unwrap();
        let sha_256 = der(SEQUENCE, &[&id(SHA_256)]);
        let one = [2, 1, 1];
        let hash = der(OCTETS, &[&sha256(signature)]);
        let at = GeneralizedTime::from_unix_duration(at).unwrap();
        let info = der(
            SEQUENCE,
            &[
                &one,
                &id(STAMPED_UNDER),
                &der(SEQUENCE, &[&sha_256, &hash]),
                &one,
                &at.to_der().unwrap(),
            ],
        );
        let attribute = |name, value: Vec<u8>| der(SEQUENCE, &[&id(name), &der(SET, &[&value])]);
        let digest = der(OCTETS, &[&sha256(&info)]);
        let mut attributes = [
            attribute(CONTENT_TYPE, id(TIME_INFO)),
            attribute(MESSAGE_DIGEST, digest),
        ];
        attributes.sort();
        let attributes = attributes.concat();
        let own = Certificate::from_der(&self.certificate).unwrap();
        let signer = der(
            SEQUENCE,
            &[
                &one,
                &der(
                    SEQUENCE,
                    &[
                        &own.tbs_certificate.issuer.to_der().unwrap(),
                        &own.tbs_certificate.serial_number.to_der().unwrap(),
                    ],
                ),
                &sha_256,
                &der(FIRST, &[&attributes]),
                &algorithm().to_der().unwrap(),
                &der(OCTETS, &[&signed(&self.key, &der(SET, &[&attributes]))]),
            ],
        );
        let content = der(FIRST, &[&der(OCTETS, &[&info])]);
        let data = der(
            SEQUENCE,
            &[
                &[2, 1, 3],
                &der(SET, &[&sha_256]),
                &der(SEQUENCE, &[&id(TIME_INFO), &content]),
                &der(SET, &[&signer]),
            ],
        );
        der(SEQUENCE, &[&id(SIGNED_DATA), &der(FIRST, &[&data])])
    }

    /// `envelope` as GitHub's own instance has a private repository's workflow
    /// sign it: with no entry of a log, and this authority's word that its
    /// signature was there `after` now in the entry's place.
    pub fn in_place_of_the_log(&self, envelope: &Envelope, after: Duration) -> Envelope {
        let token = self.token(&envelope.sole().unwrap().sig, now() + after);
        without_the_log(envelope).changed(|held| {
            let material = held.signatures[0].material.as_mut().unwrap();
            material["verificationMaterial"]["timestampVerificationData"] = json!({
                "rfc3161Timestamps": [{ "signedTimestamp": STANDARD.encode(&token) }],
            });
        })
    }
}

/// `envelope` with no log entry beside its signature's certificate.
pub fn without_the_log(envelope: &Envelope) -> Envelope {
    envelope.changed(|held| {
        let material = held.signatures[0].material.as_mut().unwrap();
        let held = material["verificationMaterial"].as_object_mut().unwrap();
        held.remove("tlogEntries").expect("a log entry");
    })
}

/// What timber's envelope carries of `bundle`, a Sigstore bundle, beside the
/// envelope in it.
fn material(bundle: &Value) -> Value {
    json!({
        "mediaType": bundle["mediaType"],
        "verificationMaterial": bundle["verificationMaterial"],
    })
}

/// The envelope a GitHub Actions job signed under Sigstore's public-good
/// instance, as timber carries it, from the bundle the module names: the
/// bundle's DSSE payload and type under its one signature, carrying the
/// bundle's verification material, its signer named `signer`; and the
/// identity of the workflow that signed it, and the run's revision.
pub fn public_good(signer: &str) -> (Envelope, &'static str, &'static str) {
    let bundle: Value =
        serde_json::from_str(include_str!("public_good_attestation.sigstore.json")).unwrap();
    let dsse = &bundle["dsseEnvelope"];
    let decode = |field: &Value| STANDARD.decode(field.as_str().unwrap()).unwrap();
    let envelope = Envelope::signed(
        dsse["payloadType"].as_str().unwrap(),
        decode(&dsse["payload"]),
        timber_seams::Signature {
            signer: SignerId::new(signer),
            keyid: String::new(),
            sig: decode(&dsse["signatures"][0]["sig"]),
            material: Some(material(&bundle)),
        },
    );
    (
        envelope,
        "https://github.com/prefix-dev/sigstore-example/.github/workflows/action.yaml@refs/heads/main",
        "193b5bd7d3985809503963ae400594ea16df31cf",
    )
}
