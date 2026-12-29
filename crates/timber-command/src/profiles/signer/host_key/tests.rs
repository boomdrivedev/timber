//! The host key signer's sign and verify over keys made fresh in a
//! temporary directory, and the fixed texts of keys this profile refuses.

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde_json::json;
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, LineEnding, PrivateKey, SshSig};
use tempfile::TempDir;
use timber_seams::{
    catalogue, Check, Claim, ClaimKind, Digest, Envelope, Made, NamedSigner, Revision, SeamError,
    SeamResult, SignedAs, Signer, SignerId, Why, IN_TOTO,
};

use sigstore_types::DsseEnvelope;
use timber_seams::Store as _;

use super::*;
use crate::profiles::setup::host::in_memory::{InMemory, Locked, NoStore};
use crate::profiles::setup::host::Asked;
use crate::profiles::store::layout::Layout;
use weir_attach::{Secret, SecretName};
use weir_bounded::Halt;

/// An Ed25519 key under the passphrase `a passphrase`, as ssh-keygen
/// wrote it.
const ENCRYPTED: &str = "-----BEGIN OPENSSH PRIVATE KEY-----
b3BlbnNzaC1rZXktdjEAAAAACmFlczI1Ni1jdHIAAAAGYmNyeXB0AAAAGAAAABBt0ZJMNb
MxEEUt5o1jM1tOAAAAGAAAAAEAAAAzAAAAC3NzaC1lZDI1NTE5AAAAINO3uylRL1FAKOU+
UAtGuMyYx2wlTWgapZ8fhBW5wCmZAAAAkKMuRupyQsLLAwkzmQV0QS9lOw9a9QwBuMguh4
oWoGv+2nhQPJDltI1rREOPDfuRw9mqWrIwGyUMruMBXDUrS+irTUixwk4FwUx3Zq4OnT6Z
2nzvif9Y8Ag56/2VWWWXB6gRz70mfKs445qm4yCFLkanC7Tqn72NoyldEJw6YSjhdjiU/I
4O0PsWfNxduD2dbA==
-----END OPENSSH PRIVATE KEY-----
";

/// A 1024-bit RSA key with no passphrase, as ssh-keygen wrote it.
const RSA: &str = "-----BEGIN OPENSSH PRIVATE KEY-----
b3BlbnNzaC1rZXktdjEAAAAABG5vbmUAAAAEbm9uZQAAAAAAAAABAAAAlwAAAAdzc2gtcn
NhAAAAAwEAAQAAAIEAxOyEGUl380cc6CtekKPaYsIJKfb3xTPtB30BwXcS840sMhwaQB+s
F/cC605G/VoGGrLEkvqzUyoGFsnaVnpRVXJkboevwflvomBNEgYivvu6SwZC2eJ0WMT7Kg
sYwC2heT+I+YVi1bKOlr3VNLevQ686AMBl2cO/dLaFr+55lYMAAAH4ymNer8pjXq8AAAAH
c3NoLXJzYQAAAIEAxOyEGUl380cc6CtekKPaYsIJKfb3xTPtB30BwXcS840sMhwaQB+sF/
cC605G/VoGGrLEkvqzUyoGFsnaVnpRVXJkboevwflvomBNEgYivvu6SwZC2eJ0WMT7KgsY
wC2heT+I+YVi1bKOlr3VNLevQ686AMBl2cO/dLaFr+55lYMAAAADAQABAAAAgAsvC4mMHJ
3aag/ddq9sPtjhADg76HJwsoN8W/8qzg6688mcwvjlU5bA1o+akHmPBU263WMjjc+pUVM1
/4ptw/SmzrHD4ehV7Ic2HU7B+NcBI5BJ+h0dkmnUnpKYJIsT7HWL0bVH83zHmS21300CGZ
8FkJjCu9+wVArz3w0lZaexAAAAQGzi9VbB3kVYMZ5WBkgTwraeZtSzFO5aHgtiBiyzyFti
Etw34OzG9Xa3fk142o3kc6qWumqNtDqwnIhlrOEnSv8AAABBAO8jLJhIFvg5hsAvuK0XGP
4Gn5VVWEx1swz4rcEDXot8mndu4lUHrVlMInGklQ9bH8zvBZWfSrxl0F4862GtTxcAAABB
ANLPUXCYwxbi8XzdDF0P+7FRFATHDTs8umtcXdbd/4VJxd0zMD+Si1FIsSokmGh1E9hqL1
k6N80uOOqCv5ElEHUAAAADcnNh
-----END OPENSSH PRIVATE KEY-----
";

fn new_key() -> PrivateKey {
    PrivateKey::random(&mut OsRng, Algorithm::Ed25519).expect("an Ed25519 key")
}

fn mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("the key file's mode set");
}

/// `key` written to `name` in `dir` with mode 0600.
fn written(dir: &Path, name: &str, key: &PrivateKey) -> PathBuf {
    let path = dir.join(name);
    key.write_openssh_file(&path, LineEnding::LF)
        .expect("the key file written");
    mode(&path, 0o600);
    path
}

/// `text` written to `name` in `dir` with mode 0600.
fn text(dir: &Path, name: &str, text: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, text).expect("the file written");
    mode(&path, 0o600);
    path
}

fn host(key: &Path) -> HostKey {
    HostKey::new(SignerId::new("host"), key)
}

fn claim() -> Claim {
    Claim {
        subject: Digest::of(b"an index"),
        kind: ClaimKind::Provenance,
        revision: Revision::new("4f2a9c1"),
        build: Some(timber_seams::BuildId::new("b7e1")),
        body: json!({
            "buildDefinition": {
                "buildType": "https://example.com/build/v1",
                "resolvedDependencies": [catalogue::source(&Revision::new("4f2a9c1"))],
            },
            "runDetails": { "metadata": { "invocationId": "b7e1" } },
        }),
    }
}

fn sign(host: &HostKey) -> SeamResult<Envelope> {
    host.sign(&claim(), &SignerId::new("host"))
}

/// The envelope's signature, parsed as the armored SSH signature it is.
fn ssh_sig(envelope: &Envelope) -> SshSig {
    let held = envelope.sole().expect("the envelope holds one signature");
    let pem = std::str::from_utf8(&held.sig).expect("the signature is text");
    SshSig::from_pem(pem).expect("the signature is an SSH signature")
}

fn absent(answer: SeamResult<Envelope>) -> String {
    match answer {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source, HostKey::source());
            a.what
        }
        other => panic!("answered {other:?}, not absent"),
    }
}

/// The words of a refusal that names nothing beyond them.
fn refused(answer: SeamResult<Envelope>) -> String {
    match answer {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.source, HostKey::source());
            assert_eq!(r.why, Why::Said);
            r.said.expect("the refusal says why")
        }
        other => panic!("answered {other:?}, not refused"),
    }
}

/// What could not be read, and the words it was said in.
fn unreadable(answer: SeamResult<Envelope>) -> (String, String) {
    match answer {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, HostKey::source());
            (u.what, u.said.expect("the source's words"))
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

#[test]
fn signed_as_the_host() {
    let dir = TempDir::new().unwrap();
    let key = new_key();
    let envelope = sign(&host(&written(dir.path(), "host", &key))).unwrap();
    assert_eq!(Claim::from_envelope(&envelope), Some(claim()));
    assert_eq!(envelope.payload_type, IN_TOTO);
    assert_eq!(envelope.payload, claim().payload());
    let held = envelope.sole().expect("the envelope holds one signature");
    assert_eq!(held.signer, SignerId::new("host"));
    let pem = std::str::from_utf8(&held.sig).unwrap();
    assert!(pem.starts_with("-----BEGIN SSH SIGNATURE-----\n"), "{pem}");
    let sig = ssh_sig(&envelope);
    let signed = pae(&envelope.payload_type, &envelope.payload);
    let public = key.public_key();
    assert_eq!(public.verify(NAMESPACE, &signed, &sig), Ok(()));
    assert_eq!(
        public.verify("git", &signed, &sig),
        Err(ssh_key::Error::Namespace)
    );
    assert!(public
        .verify(NAMESPACE, &pae(&envelope.payload_type, b"another"), &sig)
        .is_err());
}

#[test]
fn asked_to_sign_as_another_reads_no_key() {
    let dir = TempDir::new().unwrap();
    let path = written(dir.path(), "host", &new_key());
    // A read of the file would fail, so an answer that read it would say so.
    mode(&path, 0o000);
    let what = absent(host(&path).sign(&claim(), &SignerId::new("gate")));
    assert_eq!(what, "identity gate");
}

/// Each key file a host key signs with none of, one case for each kind of
/// refusal, made at `host` in a directory of its own and signed as
/// `host`, the answer compared with its snapshot, the directory written
/// `<dir>` (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_wrong_key_file_answers_as_its_snapshot() {
    let cases: [(&str, fn(&Path)); 5] = [
        ("a-key-others-may-read", |path| {
            written(path.parent().unwrap(), "host", &new_key());
            mode(path, 0o644);
        }),
        ("a-key-with-a-passphrase", |path| {
            text(path.parent().unwrap(), "host", ENCRYPTED);
        }),
        ("a-key-of-another-algorithm", |path| {
            text(path.parent().unwrap(), "host", RSA);
        }),
        ("a-key-file-that-is-a-directory", |path| {
            fs::create_dir(path).unwrap();
        }),
        ("a-key-file-that-is-not-a-key", |path| {
            text(path.parent().unwrap(), "host", "no key here\n");
        }),
    ];
    insta::with_settings!({ prepend_module_to_snapshot => false }, {
        for (case, make) in cases {
            let dir = TempDir::new().unwrap();
            let path = dir.path().join("host");
            make(&path);
            let answer = timber_fakes::wrong::answers([("sign".to_string(), sign(&host(&path)))]);
            insta::assert_snapshot!(
                case,
                answer.replace(&dir.path().display().to_string(), "<dir>")
            );
        }
    });
}

#[test]
fn the_key_replaced_between_two_signatures_signs_the_second() {
    let dir = TempDir::new().unwrap();
    let (old, new) = (new_key(), new_key());
    let path = written(dir.path(), "host", &old);
    let host = host(&path);
    let first = sign(&host).unwrap();
    written(dir.path(), "host", &new);
    let second = sign(&host).unwrap();
    let signed = pae(&second.payload_type, &second.payload);
    assert_eq!(
        new.public_key()
            .verify(NAMESPACE, &signed, &ssh_sig(&second)),
        Ok(())
    );
    assert!(old
        .public_key()
        .verify(NAMESPACE, &signed, &ssh_sig(&second))
        .is_err());
    assert_eq!(
        old.public_key()
            .verify(NAMESPACE, &signed, &ssh_sig(&first)),
        Ok(())
    );
}

/// Whether `bytes` holds `part` anywhere.
fn holds(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|w| w == part)
}

/// sigstore-types, the public library of Sigstore's own types, opens a claim
/// that this profile signed and a store holds, from the bytes of its file: the
/// payload is the claim's, the key id is the key's fingerprint, and the key
/// made the signature over the encoding that the library gives.
#[test]
fn envelope_as_a_store_holds_it_opens_in_a_public_library() {
    let dir = TempDir::new().unwrap();
    let key = new_key();
    let envelope = sign(&host(&written(dir.path(), "host", &key))).unwrap();
    let layout = Layout::create(dir.path().join("layout")).unwrap();
    let subject = layout.put_bytes(b"an index").unwrap().digest;
    let held = layout.attach(&subject, &envelope).unwrap().digest;
    let file = layout.root().join("blobs/sha256").join(held.hex());

    let opened: DsseEnvelope = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
    assert_eq!(opened.payload_type, IN_TOTO);
    assert_eq!(opened.payload.as_bytes(), claim().payload());
    let public = key.public_key();
    assert_eq!(
        opened.signature.keyid.as_str(),
        public.fingerprint(HashAlg::Sha256).to_string()
    );
    let signature = SshSig::from_pem(opened.signature.sig.as_bytes()).unwrap();
    public
        .verify(NAMESPACE, &opened.pae(), &signature)
        .expect("the key signed what the library encodes");
}

#[test]
fn nothing_of_the_key_leaves_it() {
    let dir = TempDir::new().unwrap();
    let key = new_key();
    let path = written(dir.path(), "host", &key);
    let file = fs::read_to_string(&path).unwrap();
    let secret = key.key_data().ed25519().unwrap().private.to_bytes();
    let envelope = sign(&host(&path)).unwrap();
    for bytes in [
        envelope.written(),
        &envelope.payload,
        &envelope.sole().unwrap().sig,
    ] {
        assert!(!holds(bytes, file.as_bytes()));
        assert!(!holds(bytes, &secret));
        for line in file.lines().filter(|l| !l.starts_with("-----")) {
            assert!(!holds(bytes, line.as_bytes()), "the envelope holds {line}");
        }
    }
    let listed: Vec<PathBuf> = fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(listed, [path]);
}

// Requirement: The given host key is made on first use

/// The given key whose public half is `timber/signing.pub` under `dir`,
/// signing as `laptop` and kept in the tests' own store.
fn given(dir: &Path) -> HostKey {
    HostKey::given(SignerId::new("laptop"), dir.join("timber/signing"))
}

/// [`given`] kept in `store`.
fn given_in(store: impl SecretStore + 'static, dir: &Path) -> HostKey {
    let path = dir.join("timber/signing");
    HostKey::given_in(Arc::new(store), SignerId::new("laptop"), path)
}

fn sign_given(host: &HostKey) -> SeamResult<Envelope> {
    host.sign(&claim(), &SignerId::new("laptop"))
}

/// `signing.pub`'s one line as a policy lists it, under `id`.
fn listed_as(id: &str, public: &Path) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: fs::read_to_string(public).unwrap().trim().to_string(),
        kinds: vec![ClaimKind::Provenance],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

/// The names in `timber/` under `dir`, none where it is not there.
fn in_timber(dir: &Path) -> BTreeSet<std::ffi::OsString> {
    fs::read_dir(dir.join("timber")).map_or_else(
        |_| BTreeSet::new(),
        |entries| entries.map(|e| e.unwrap().file_name()).collect(),
    )
}

/// The key that `store` keeps, its one secret.
fn kept_in(store: &InMemory) -> PrivateKey {
    let kept = store.kept.lock().unwrap();
    let [(name, secret)] = kept.as_slice() else {
        panic!("the store keeps {} secrets", kept.len());
    };
    assert_eq!((name.tool(), name.name()), ("timber", own::NAME));
    PrivateKey::from_openssh(secret.as_bytes()).unwrap()
}

/// That `envelope` was made by the key whose public half `dir` holds.
fn assert_by_the_listed_key(envelope: &Envelope, dir: &Path) {
    let listing = listed_as("laptop", &dir.join("timber/signing.pub"));
    assert_eq!(
        HostKey::verifying().verify(envelope, &[listing], SignedAs::Claim),
        made_by("laptop")
    );
}

#[test]
fn the_first_sign_keeps_the_key_in_the_store_and_its_public_half_alone_in_a_file() {
    let (dir, store) = (TempDir::new().unwrap(), InMemory::new());
    let envelope = sign_given(&given_in(store.clone(), dir.path())).unwrap();
    assert_by_the_listed_key(&envelope, dir.path());
    let made = kept_in(&store);
    assert!(!made.is_encrypted());
    assert_eq!(made.algorithm(), Algorithm::Ed25519);
    assert_eq!(
        store.kept.lock().unwrap()[0].0.folder(),
        dir.path().canonicalize().unwrap().join("timber")
    );
    let public = dir.path().join("timber/signing.pub");
    assert_eq!(
        in_timber(dir.path()),
        BTreeSet::from(["signing.pub".into()])
    );
    let line = fs::read_to_string(&public).unwrap();
    assert!(line.starts_with("ssh-ed25519 "), "{line}");
    assert!(line.ends_with(" laptop\n"), "{line}");
    assert_eq!(
        ssh_key::PublicKey::from_openssh(line.trim())
            .unwrap()
            .key_data(),
        made.public_key().key_data()
    );
    let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&public), 0o644);
    assert_eq!(mode(public.parent().unwrap()) & 0o077, 0);
}

#[test]
fn the_second_sign_signs_with_the_key_the_first_made() {
    let (dir, store) = (TempDir::new().unwrap(), InMemory::new());
    let host = given_in(store.clone(), dir.path());
    let first = sign_given(&host).unwrap();
    let public = dir.path().join("timber/signing.pub");
    let (key, line) = (kept_in(&store), fs::read(&public).unwrap());
    let second = sign_given(&host).unwrap();
    assert_eq!(kept_in(&store), key);
    assert_eq!(fs::read(&public).unwrap(), line);
    for envelope in [&first, &second] {
        assert_by_the_listed_key(envelope, dir.path());
    }
}

/// A run that stopped once the key was kept, before its public half was
/// written, leaves a key that the next run uses.
#[test]
fn a_key_kept_with_no_public_half_is_the_next_runs_key() {
    let (dir, store) = (TempDir::new().unwrap(), InMemory::new());
    let host = given_in(store.clone(), dir.path());
    let line = host.made().unwrap();
    let key = kept_in(&store);
    let public = dir.path().join("timber/signing.pub");
    fs::remove_file(&public).unwrap();
    assert_eq!(host.made().unwrap(), line);
    assert_eq!(kept_in(&store), key);
    assert_eq!(
        fs::read_to_string(&public).unwrap(),
        format!("{line} laptop\n")
    );
}

// Requirement: Each data folder has a given host key of its own

/// Two data folders keep a key each in one store, and a link is the folder
/// that it leads to: each run through it signs with that folder's key.
#[test]
fn each_data_folder_has_its_own_key_by_whatever_path_a_run_reaches_it() {
    let (dir, store) = (TempDir::new().unwrap(), InMemory::new());
    let (one, other) = (dir.path().join("one"), dir.path().join("other"));
    let link = dir.path().join("link");
    let made = |at: &Path| given_in(store.clone(), at).made().unwrap();
    fs::create_dir(&one).unwrap();
    fs::create_dir(&other).unwrap();

    std::os::unix::fs::symlink(&one, &link).unwrap();
    let first = made(&link);
    assert_eq!(made(&one), first);

    fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&other, &link).unwrap();
    let second = made(&link);
    assert_ne!(second, first);
    assert_eq!(made(&other), second);
    assert_eq!(made(&one), first);
    assert_eq!(store.kept.lock().unwrap().len(), 2);
}

// Requirement: The given host key is never replaced

#[test]
fn two_first_signs_at_once_make_one_key_and_both_sign_with_it() {
    let (dir, store) = (TempDir::new().unwrap(), InMemory::new());
    let ready = std::sync::Barrier::new(2);
    let signed = std::thread::scope(|scope| {
        let signs = [(); 2].map(|()| {
            scope.spawn(|| {
                let host = given_in(store.clone(), dir.path());
                ready.wait();
                sign_given(&host)
            })
        });
        signs.map(|sign| sign.join().unwrap().unwrap())
    });
    kept_in(&store);
    assert_eq!(
        in_timber(dir.path()),
        BTreeSet::from(["signing.pub".into()])
    );
    for envelope in &signed {
        assert_by_the_listed_key(envelope, dir.path());
    }
}

/// The words of the store's answer, which is unreadable.
fn store_said(answer: SeamResult<Envelope>) -> String {
    let (what, said) = unreadable(answer);
    assert_eq!(what, "this computer's own key in the system's key store");
    said
}

#[test]
fn a_store_that_is_locked_makes_no_key_and_is_said() {
    let dir = TempDir::new().unwrap();
    let locked = given_in(Locked, dir.path());
    // `Locked` panics where it is asked to keep a key.
    let said = store_said(sign_given(&locked));
    assert!(said.contains(&Locked::words()), "{said}");
    assert!(said.contains("no other key"), "{said}");
    assert_eq!(in_timber(dir.path()), BTreeSet::new());

    let store = InMemory::new();
    let line = given_in(store, dir.path()).made().unwrap();
    store_said(sign_given(&locked));
    let public = dir.path().join("timber/signing.pub");
    assert_eq!(
        fs::read_to_string(public).unwrap(),
        format!("{line} laptop\n")
    );
}

/// A store whose first read waits, as at a window, until its `opened` is
/// dropped, and that counts its reads.
struct Waiting {
    opened: std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
    reads: Arc<std::sync::atomic::AtomicUsize>,
    store: InMemory,
}

impl SecretStore for Waiting {
    fn keep_secret<'a>(
        &'a self,
        name: &'a SecretName,
        secret: &'a Secret,
        halt: &'a Halt,
    ) -> Asked<'a, ()> {
        self.store.keep_secret(name, secret, halt)
    }

    fn read_secret<'a>(
        &'a self,
        name: &'a SecretName,
        halt: &'a Halt,
    ) -> Asked<'a, Option<Secret>> {
        self.reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let _ = self.opened.lock().unwrap().recv();
        self.store.read_secret(name, halt)
    }
}

/// A head's sign ends at the limit where the store waits on a person, the next
/// one asks the store nothing while the first read goes on, and once the store
/// is unlocked the key signs.
#[test]
fn a_store_that_waits_on_a_person_holds_no_sign_and_is_asked_once() {
    let (dir, store) = (TempDir::new().unwrap(), InMemory::new());
    given_in(store.clone(), dir.path()).made().unwrap();
    let (window, opened) = std::sync::mpsc::channel();
    let reads = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let waiting = Waiting {
        opened: std::sync::Mutex::new(opened),
        reads: Arc::clone(&reads),
        store,
    };
    let limit = std::time::Duration::from_millis(100);
    let host = given_in(soon::Soon::of(Arc::new(waiting), limit), dir.path());
    let laptop = SignerId::new("laptop");
    let sign = || host.sign_note(&laptop, &checkpoint("boomdrive.dev/timber/d1"));
    let said = || match sign() {
        Err(SeamError::Unreadable(not)) => not.said.unwrap(),
        other => panic!("a store that waits answered {other:?}"),
    };

    let first = said();
    assert!(first.contains("gave no answer within"), "{first}");
    assert!(first.contains("unlock-keychain"), "{first}");
    let second = said();
    assert!(second.contains("an earlier one"), "{second}");
    assert!(reads.load(std::sync::atomic::Ordering::SeqCst) <= 1);

    drop(window);
    while sign().is_err() {
        std::thread::yield_now();
    }
}

#[test]
fn a_public_half_whose_key_the_store_lost_or_changed_makes_no_second_key() {
    let (dir, store) = (TempDir::new().unwrap(), InMemory::new());
    let host = given_in(store.clone(), dir.path());
    sign_given(&host).unwrap();
    let public = dir.path().join("timber/signing.pub");
    let line = fs::read(&public).unwrap();
    let shown = public.display().to_string();

    let other = new_key().to_openssh(LineEnding::LF).unwrap();
    store.kept.lock().unwrap()[0].1 = Secret::new(other.as_bytes().to_vec()).unwrap();
    let said = store_said(sign_given(&host));
    assert!(
        said.contains("another key") && said.contains(&shown),
        "{said}"
    );

    store.kept.lock().unwrap().clear();
    let said = store_said(sign_given(&host));
    assert!(
        said.contains("keeps no key") && said.contains(&shown),
        "{said}"
    );
    assert!(store.kept.lock().unwrap().is_empty(), "a key was made");
    assert_eq!(fs::read(&public).unwrap(), line);
}

#[test]
fn a_store_that_gives_back_another_secret_leaves_no_public_half_and_signs_nothing() {
    let dir = TempDir::new().unwrap();
    let another = InMemory::giving(|_| Secret::new(b"another".to_vec()).unwrap());
    let host = given_in(another.clone(), dir.path());
    let said = store_said(sign_given(&host));
    assert!(said.contains("did not give the same"), "{said}");
    let kept = another.kept.lock().unwrap()[0].1.clone();
    let text = String::from_utf8(kept.as_bytes().to_vec()).unwrap();
    for line in text.lines().filter(|line| !line.starts_with("-----")) {
        assert!(!said.contains(line), "the refusal holds the key");
    }
    assert_eq!(in_timber(dir.path()), BTreeSet::new());
    // The next run finds what the store gives, and makes no second key.
    let said = store_said(sign_given(&host));
    assert!(said.contains("is no key"), "{said}");
    assert_eq!(another.kept.lock().unwrap()[0].1, kept);
}

// Requirement: A computer with no key store makes no key

#[test]
fn a_computer_with_no_store_makes_no_key_and_names_signing_and_a_key_file() {
    let dir = TempDir::new().unwrap();
    let said = refused(sign_given(&given_in(NoStore, dir.path())));
    for words in ["systemd 255", "none is made", "ssh-keygen", "[signing]"] {
        assert!(said.contains(words), "{words}: {said}");
    }
    assert_eq!(in_timber(dir.path()), BTreeSet::new());
}

// Requirement: A key file of an earlier timber is refused

/// A key, text that is none, and a link to nothing at the old path are each
/// refused with the two ways on, whether or not the store keeps a key.
#[test]
fn a_file_at_the_old_path_is_refused_and_kept_and_the_store_is_not_asked() {
    let laptop = SignerId::new("laptop");
    let puts: [fn(&Path); 3] = [
        |path| {
            written(path.parent().unwrap(), "signing", &new_key());
        },
        |path| fs::write(path, "no key here\n").unwrap(),
        |path| std::os::unix::fs::symlink("/nowhere/key", path).unwrap(),
    ];
    for put in puts {
        let (dir, store) = (TempDir::new().unwrap(), InMemory::new());
        let host = given_in(store.clone(), dir.path());
        for stands in [false, true] {
            let path = dir.path().join("timber/signing");
            if stands {
                fs::remove_file(&path).unwrap();
                sign_given(&host).unwrap();
            } else {
                fs::create_dir(dir.path().join("timber")).unwrap();
            }
            put(&path);
            let before = store.kept.lock().unwrap().clone();
            let shown = path.display().to_string();
            for said in [
                refused(sign_given(&host)),
                refused(host.made().map(|_| unreachable!())),
                refused(host.note_key(&laptop).map(|_| unreachable!())),
                refused(
                    host.sign_note(&laptop, &checkpoint("boomdrive.dev/timber/d1"))
                        .map(|_| unreachable!()),
                ),
            ] {
                for words in [
                    format!("[signing] with signer = \"laptop\" and key = \"{shown}\""),
                    format!("move {shown} and {shown}.pub away"),
                ] {
                    assert!(said.contains(&words), "{words}: {said}");
                }
            }
            assert_eq!(store.kept.lock().unwrap().clone(), before);
            assert!(fs::symlink_metadata(&path).is_ok(), "the file was moved");
        }
    }
}

/// The two ways on: the file that `[signing]` names is read where it lies,
/// and with both files away a new key is made in the store.
#[test]
fn an_earlier_timbers_file_signs_once_named_and_a_new_key_is_made_once_it_is_away() {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join("timber")).unwrap();
    let old = new_key();
    let path = written(&dir.path().join("timber"), "signing", &old);
    let named = HostKey::new(SignerId::new("laptop"), &path);
    let envelope = sign_given(&named).unwrap();
    assert_eq!(
        HostKey::verifying().verify(&envelope, &[listing("laptop", &old, None)], SignedAs::Claim),
        made_by("laptop")
    );
    fs::remove_file(&path).unwrap();
    let store = InMemory::new();
    let line = given_in(store.clone(), dir.path()).made().unwrap();
    assert_ne!(line.as_str(), weir_sign::key_line(old.public_key()));
    kept_in(&store);
}

#[test]
fn verifying_makes_no_key() {
    let dir = TempDir::new().unwrap();
    let key = new_key();
    let envelope = signed_by(&key);
    let listing = [listing("laptop", &key, None)];
    assert_eq!(
        HostKey::verifying().verify(&envelope, &listing, SignedAs::Claim),
        made_by("laptop")
    );
    assert_eq!(
        given(dir.path()).verify(&envelope, &listing, SignedAs::Claim),
        made_by("laptop")
    );
    assert_eq!(
        absent(given(dir.path()).sign(&claim(), &SignerId::new("gate"))),
        "identity gate"
    );
    assert_eq!(
        fs::read_dir(dir.path()).unwrap().count(),
        0,
        "a file was made"
    );
}

#[test]
fn a_folder_that_cannot_be_made_is_unreadable_naming_it_and_keeps_no_key() {
    let (dir, store) = (TempDir::new().unwrap(), InMemory::new());
    let locked = dir.path().join("locked");
    fs::create_dir(&locked).unwrap();
    mode(&locked, 0o555);
    let answer = sign_given(&given_in(store.clone(), &locked));
    let words = fs::create_dir(locked.join("timber"))
        .unwrap_err()
        .to_string();
    mode(&locked, 0o755);
    let (what, said) = unreadable(answer);
    assert!(
        what.contains(&locked.join("timber").display().to_string()),
        "{what}"
    );
    assert_eq!(said, words);
    assert!(store.kept.lock().unwrap().is_empty());
    assert_eq!(fs::read_dir(&locked).unwrap().count(), 0);
}

/// `id` as a policy lists it, verified by `key`'s public half and, where
/// given, valid before `before`, for every kind of claim.
fn listing(id: &str, key: &PrivateKey, before: Option<&str>) -> NamedSigner {
    let public = key.public_key().to_openssh().unwrap();
    NamedSigner {
        id: SignerId::new(id),
        verified_by: match before {
            Some(time) => format!("valid-before=\"{time}\" {public} {id}@a-host"),
            None => format!("{public} {id}@a-host"),
        },
        kinds: vec![ClaimKind::Provenance, ClaimKind::Verdict],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

/// A host's envelope, signed with a key in a directory of its own.
fn signed_by(key: &PrivateKey) -> Envelope {
    let dir = TempDir::new().unwrap();
    sign(&host(&written(dir.path(), "host", key))).unwrap()
}

fn made_by(id: &str) -> SeamResult<Made> {
    made(id, false)
}

fn made(id: &str, expired: bool) -> SeamResult<Made> {
    Ok(Made {
        signer: SignerId::new(id),
        expired,
        ran: None,
        member: None,
    })
}

// Requirement: The profile can be bound to verify only

#[test]
fn a_host_with_no_key_tells_the_laptops_envelope_by_the_listed_key() {
    let dir = TempDir::new().unwrap();
    let key = new_key();
    let laptop = HostKey::new(SignerId::new("laptop"), written(dir.path(), "laptop", &key));
    let envelope = laptop.sign(&claim(), &SignerId::new("laptop")).unwrap();
    let signers = [
        listing("gate", &new_key(), None),
        listing("laptop", &key, None),
    ];
    assert_eq!(
        HostKey::verifying().verify(&envelope, &signers, SignedAs::Claim),
        made("laptop", false)
    );
}

#[test]
fn a_host_with_no_key_signs_nothing_and_reads_no_file() {
    // HOME an empty directory for this test alone, so a profile that
    // looked for a key under it would read nothing there and say so.
    let home = TempDir::new().unwrap();
    let before = std::env::var_os("HOME");
    std::env::set_var("HOME", home.path());
    let answers = [
        HostKey::verifying().sign(&claim(), &SignerId::new("laptop")),
        HostKey::verifying().sign(&claim(), &SignerId::new("host")),
    ];
    match before {
        Some(home) => std::env::set_var("HOME", home),
        None => std::env::remove_var("HOME"),
    }
    for (answer, identity) in answers.into_iter().zip(["laptop", "host"]) {
        assert_eq!(
            absent(answer),
            format!("identity {identity}: no identity is at hand, since this host binds no key")
        );
    }
    assert_eq!(fs::read_dir(home.path()).unwrap().count(), 0);
}

// Requirement: The profile reads a listing that names an SSH key type

/// `verified_by` listed as the signer `x`.
fn listed_x(verified_by: &str) -> NamedSigner {
    NamedSigner {
        id: SignerId::new("x"),
        verified_by: verified_by.into(),
        kinds: vec![ClaimKind::Provenance],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

/// The signing, the verify-only and the given profile, each over a key
/// path in `dir` where no file is.
fn every_kind(dir: &Path) -> [HostKey; 3] {
    [host(&dir.join("signing")), HostKey::verifying(), given(dir)]
}

#[test]
fn a_listed_key_with_a_broken_body_is_read_and_verify_names_it() {
    let dir = TempDir::new().unwrap();
    let broken = listed_x("ssh-ed25519 notakey");
    for profile in every_kind(dir.path()) {
        assert!(profile.reads(&broken));
    }
    let key = written(dir.path(), "signing", &new_key());
    let envelope = sign(&host(&key)).unwrap();
    match HostKey::verifying().verify(&envelope, &[broken], SignedAs::Claim) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, HostKey::source());
            assert_eq!(u.what, "the key the policy lists for the signer x");
        }
        other => panic!("verify answered {other:?}, not unreadable"),
    }
}

/// A key that signs for timber signs no result of the merge queue's: a test
/// it signs is a claim of timber's and never told as a result, though both are
/// in-toto's Test Result.
#[test]
fn a_test_that_timber_signs_is_no_result() {
    let dir = TempDir::new().unwrap();
    let key = new_key();
    let host = host(&written(dir.path(), "host", &key));
    let test = timber_fakes::form::tested(Digest::of(b"an index"), Revision::new("4f2a9c1"));
    let envelope = host.sign(&test, &SignerId::new("host")).unwrap();
    let listing = host.listing_of(&envelope, SignedAs::Claim).unwrap();
    let own = [NamedSigner {
        id: SignerId::new("host"),
        verified_by: listing,
        kinds: vec![ClaimKind::Test, ClaimKind::Verdict],
        checks: vec![Check::new("cli:dist")],
        root: None,
        installations: None,
        machines: None,
    }];
    let made = host.verify(&envelope, &own, SignedAs::Claim).unwrap();
    assert_eq!(made.signer, SignerId::new("host"));
    match host.verify(&envelope, &own, SignedAs::Result) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.said.as_deref(),
            Some("the signature was made in the signing name timber-claim, not sluice-run")
        ),
        other => panic!("answered {other:?}, not refused"),
    }
    assert_eq!(host.listing_of(&envelope, SignedAs::Result), None);
}

// Requirement: The host key signs a note as the host's own identity alone

/// The text of a checkpoint of `origin` at size 3.
fn checkpoint(origin: &str) -> String {
    format!("{origin}\n3\nbQwYhLVQM2np+Hnphq8LrWkFlWAEJFblSyfJk0GNEw8=\n")
}

/// The answer's error, where it is one.
fn error_of<T: std::fmt::Debug>(answer: SeamResult<T>) -> SeamError {
    answer.expect_err("the answer is no error")
}

#[test]
fn a_note_signed_as_the_host_verifies_by_a_c2sp_verifier_of_its_first_line() {
    let dir = TempDir::new().unwrap();
    let key = new_key();
    let profile = host(&written(dir.path(), "host", &key));
    let origin = "boomdrive.dev/timber/d1";
    let text = checkpoint(origin);
    let note = profile
        .sign_note(&SignerId::new("host"), &text)
        .expect("the note signed");
    assert!(
        note.starts_with(&format!("{text}\n\u{2014} {origin} ")),
        "{note}"
    );
    let public = key.public_key().key_data().ed25519().unwrap().0;
    let verifying = ed25519_dalek::VerifyingKey::from_bytes(&public).unwrap();
    let verifier = signed_note::StandardVerifier::new(&signed_note::new_ed25519_verifier_key(
        origin, &verifying,
    ))
    .unwrap();
    let read = signed_note::Note::from_bytes(note.as_bytes()).unwrap();
    let verified = read
        .verify(&signed_note::VerifierList::new(vec![Box::new(verifier)]))
        .expect("the note verifies under the key's public half");
    assert_eq!(verified.0.len(), 1, "{verified:?}");
    assert_eq!(read.text(), text.as_bytes());
    let other = signed_note::StandardVerifier::new(&signed_note::new_ed25519_verifier_key(
        "boomdrive.dev/timber/local",
        &verifying,
    ))
    .unwrap();
    assert!(read
        .verify(&signed_note::VerifierList::new(vec![Box::new(other)]))
        .is_err());
}

#[test]
fn a_note_asked_as_another_reads_no_key() {
    let dir = TempDir::new().unwrap();
    let path = written(dir.path(), "host", &new_key());
    // A read of the file would fail, so an answer that read it would say so.
    mode(&path, 0o000);
    let profile = host(&path);
    let gate = SignerId::new("gate");
    for answer in [
        error_of(profile.note_key(&gate)),
        error_of(profile.sign_note(&gate, &checkpoint("boomdrive.dev/timber/d1"))),
    ] {
        match answer {
            SeamError::Absent(a) => assert_eq!(a.what, "identity gate"),
            other => panic!("a note asked as gate answered {other:?}"),
        }
    }
}

/// The given key signs a note with the key in the store, and its note key is
/// its public half's file's, for which the store is not asked.
#[test]
fn the_given_key_signs_a_note_from_the_store_and_answers_its_key_from_the_file() {
    let (dir, store) = (TempDir::new().unwrap(), InMemory::new());
    let line = given_in(store.clone(), dir.path()).made().unwrap();
    let laptop = SignerId::new("laptop");
    let locked = given_in(Locked, dir.path());
    assert_eq!(locked.note_key(&laptop), Ok(line.clone()));
    let origin = "boomdrive.dev/timber/d1";
    let text = checkpoint(origin);
    assert!(locked.sign_note(&laptop, &text).is_err());
    let note = given_in(store, dir.path())
        .sign_note(&laptop, &text)
        .unwrap();
    let key = timber_verify::export::head_key(line.as_str()).unwrap();
    let read = timber_verify::export::read_head(&note, origin, &[key]);
    assert_eq!(read.signed, Ok(()), "{note}");
}

// Requirement: The host key answers its note key from the key file

#[test]
fn the_note_key_is_the_key_files_public_half_with_no_comment() {
    let dir = TempDir::new().unwrap();
    let mut key = new_key();
    key.set_comment("delta");
    let profile = host(&written(dir.path(), "host", &key));
    let line = profile.note_key(&SignerId::new("host")).unwrap();
    let public = ssh_key::PublicKey::new(key.public_key().key_data().clone(), "");
    assert_eq!(line.as_str(), public.to_openssh().unwrap());
    assert!(line.as_str().starts_with("ssh-ed25519 "), "{line}");
    assert!(!line.as_str().contains("delta"), "{line}");
}

#[test]
fn a_note_key_of_a_key_others_may_read_is_refused_naming_its_mode() {
    let dir = TempDir::new().unwrap();
    let path = written(dir.path(), "host", &new_key());
    mode(&path, 0o644);
    let profile = host(&path);
    let host_id = SignerId::new("host");
    for answer in [
        error_of(profile.note_key(&host_id)),
        error_of(profile.sign_note(&host_id, &checkpoint("boomdrive.dev/timber/d1"))),
    ] {
        match answer {
            SeamError::Refused(r) => {
                let said = r.said.unwrap();
                assert!(said.contains(&path.display().to_string()), "{said}");
                assert!(said.contains("0644"), "{said}");
                assert!(said.contains("chmod 600"), "{said}");
            }
            other => panic!("a note of a key others may read answered {other:?}"),
        }
    }
}

// Requirement: A note's sign makes no host key

#[test]
fn the_given_key_never_made_signs_no_note_and_makes_no_key() {
    let dir = TempDir::new().unwrap();
    let profile = given(dir.path());
    let laptop = SignerId::new("laptop");
    let path = dir.path().join("timber/signing");
    for answer in [
        error_of(profile.note_key(&laptop)),
        error_of(profile.sign_note(&laptop, &checkpoint("boomdrive.dev/timber/d1"))),
    ] {
        match answer {
            SeamError::Absent(a) => {
                assert!(a.what.contains(&path.display().to_string()), "{}", a.what)
            }
            other => panic!("a note of a given key never made answered {other:?}"),
        }
    }
    assert!(
        !dir.path().join("timber").exists(),
        "a note's sign made timber/"
    );
}
