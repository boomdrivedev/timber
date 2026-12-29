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
    Check, Claim, ClaimKind, Digest, Envelope, Made, NamedSigner, Revision, SeamError, SeamResult,
    SignedAs, Signer, SignerId, Why, IN_TOTO,
};

use sigstore_types::DsseEnvelope;
use timber_seams::Store as _;

use super::*;
use crate::profiles::store::layout::Layout;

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
        body: json!({ "outputs": ["site"] }),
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

#[test]
fn the_given_key_file_removed_after_a_signature_is_made_again() {
    let dir = TempDir::new().unwrap();
    let host = HostKey::given(SignerId::new("laptop"), dir.path().join("signing"));
    let first = host.sign(&claim(), &SignerId::new("laptop")).unwrap();
    let path = dir.path().join("signing");
    let old = PrivateKey::read_openssh_file(&path).unwrap();
    fs::remove_file(&path).unwrap();
    fs::remove_file(public_half(&path)).unwrap();
    let second = host.sign(&claim(), &SignerId::new("laptop")).unwrap();
    let new = PrivateKey::read_openssh_file(&path).unwrap();
    assert_ne!(new.public_key().key_data(), old.public_key().key_data());
    for (key, envelope) in [(&old, &first), (&new, &second)] {
        let signed = pae(&envelope.payload_type, &envelope.payload);
        assert_eq!(
            key.public_key()
                .verify(NAMESPACE, &signed, &ssh_sig(envelope)),
            Ok(())
        );
    }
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

/// The given key at `timber/signing` under `dir`, signing as `laptop`.
fn given(dir: &Path) -> HostKey {
    HostKey::given(SignerId::new("laptop"), dir.join("timber/signing"))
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

/// Each file's modification time set to a moment long past, so a write
/// after shows in the time it leaves, with no wait for the clock to move.
fn set_back(paths: &[&Path]) {
    let past = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    for path in paths {
        fs::File::open(path).unwrap().set_modified(past).unwrap();
    }
}

/// Each file's mode, modification time and bytes.
fn state(paths: &[&Path]) -> Vec<(u32, std::time::SystemTime, Vec<u8>)> {
    paths
        .iter()
        .map(|path| {
            let meta = fs::metadata(path).unwrap();
            (
                meta.permissions().mode() & 0o777,
                meta.modified().unwrap(),
                fs::read(path).unwrap(),
            )
        })
        .collect()
}

#[test]
fn the_first_sign_makes_the_key_and_its_public_half_which_a_policy_lists_as_it_stands() {
    let dir = TempDir::new().unwrap();
    let host = given(dir.path());
    let envelope = sign_given(&host).unwrap();
    let key = dir.path().join("timber/signing");
    let public = dir.path().join("timber/signing.pub");
    assert_eq!(public_half(&key), public);
    assert_eq!(
        fs::metadata(&key).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(
        fs::metadata(&public).unwrap().permissions().mode() & 0o777,
        0o644
    );
    assert_eq!(
        fs::metadata(dir.path().join("timber"))
            .unwrap()
            .permissions()
            .mode()
            & 0o077,
        0,
        "the key's directory lets others in"
    );
    let made = PrivateKey::read_openssh_file(&key).unwrap();
    assert!(!made.is_encrypted());
    assert_eq!(made.algorithm(), Algorithm::Ed25519);
    let line = fs::read_to_string(&public).unwrap();
    assert!(line.starts_with("ssh-ed25519 "), "{line}");
    assert!(line.ends_with(" laptop\n"), "{line}");
    let listing = listed_as("laptop", &public);
    let read = ssh_key::PublicKey::from_openssh(&listing.verified_by).unwrap();
    assert_eq!(read.key_data(), made.public_key().key_data());
    assert_eq!(
        HostKey::verifying().verify(&envelope, &[listing], SignedAs::Claim),
        made_by("laptop")
    );
    let names: BTreeSet<_> = fs::read_dir(dir.path().join("timber"))
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(
        names,
        BTreeSet::from(["signing".into(), "signing.pub".into()]),
        "the first sign left a file of its own"
    );
}

#[test]
fn the_second_sign_signs_with_the_key_the_first_made_and_writes_neither_file() {
    let dir = TempDir::new().unwrap();
    let host = given(dir.path());
    let first = sign_given(&host).unwrap();
    let key = dir.path().join("timber/signing");
    let public = public_half(&key);
    set_back(&[&key, &public]);
    let before = state(&[&key, &public]);
    let second = sign_given(&host).unwrap();
    assert_eq!(state(&[&key, &public]), before);
    let listing = listed_as("laptop", &public);
    for envelope in [&first, &second] {
        assert_eq!(
            HostKey::verifying().verify(envelope, std::slice::from_ref(&listing), SignedAs::Claim),
            made_by("laptop")
        );
    }
}

#[test]
fn a_key_others_may_read_at_the_given_path_is_refused_and_kept() {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join("timber")).unwrap();
    let path = written(&dir.path().join("timber"), "signing", &new_key());
    mode(&path, 0o644);
    let bytes = fs::read(&path).unwrap();
    let said = refused(sign_given(&given(dir.path())));
    let shown = path.display().to_string();
    assert_eq!(
        said,
        format!(
            "the key file {shown} has mode 0644, which lets others read it: \
             give it mode 0600 (chmod 600 {shown})"
        )
    );
    assert_eq!(fs::read(&path).unwrap(), bytes, "the key file was replaced");
    assert!(!public_half(&path).exists(), "a public half was written");
}

#[test]
fn two_first_signs_at_once_make_one_key_and_both_sign_with_it() {
    let dir = TempDir::new().unwrap();
    let host = given(dir.path());
    let ready = std::sync::Barrier::new(2);
    let [first, second] = std::thread::scope(|scope| {
        let signs = [(); 2].map(|()| {
            scope.spawn(|| {
                ready.wait();
                sign_given(&host)
            })
        });
        signs.map(|sign| sign.join().unwrap().unwrap())
    });
    let timber = dir.path().join("timber");
    let names: BTreeSet<_> = fs::read_dir(&timber)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(
        names,
        BTreeSet::from(["signing".into(), "signing.pub".into()])
    );
    let made = PrivateKey::read_openssh_file(&timber.join("signing")).unwrap();
    let listing = listed_as("laptop", &timber.join("signing.pub"));
    assert_eq!(
        ssh_key::PublicKey::from_openssh(&listing.verified_by)
            .unwrap()
            .key_data(),
        made.public_key().key_data()
    );
    for envelope in [&first, &second] {
        assert_eq!(
            HostKey::verifying().verify(envelope, std::slice::from_ref(&listing), SignedAs::Claim),
            made_by("laptop")
        );
    }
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
fn a_key_directory_that_cannot_be_made_is_unreadable_naming_the_path() {
    let dir = TempDir::new().unwrap();
    let locked = dir.path().join("locked");
    fs::create_dir(&locked).unwrap();
    mode(&locked, 0o555);
    let host = given(&locked);
    let answer = sign_given(&host);
    let words = fs::create_dir(locked.join("timber"))
        .unwrap_err()
        .to_string();
    mode(&locked, 0o755);
    let (what, said) = unreadable(answer);
    assert_eq!(
        what,
        format!("the key file {}", locked.join("timber/signing").display())
    );
    assert_eq!(said, words);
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

/// A key that signs for timber signs no result of the merge queue's: a
/// verdict it signs is a claim of timber's and never told as a result.
#[test]
fn a_verdict_that_timber_signs_is_no_result() {
    let dir = TempDir::new().unwrap();
    let key = new_key();
    let host = host(&written(dir.path(), "host", &key));
    let verdict = Claim {
        kind: ClaimKind::Verdict,
        body: json!({ "check": "cli:dist", "outcome": "pass" }),
        ..claim()
    };
    let envelope = host.sign(&verdict, &SignerId::new("host")).unwrap();
    let listing = host.listing_of(&envelope, SignedAs::Claim).unwrap();
    let own = [NamedSigner {
        id: SignerId::new("host"),
        verified_by: listing,
        kinds: vec![ClaimKind::Verdict],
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
