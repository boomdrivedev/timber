//! The signer seam over an SSH key file on the host, held as sluice's
//! signers hold theirs: an Ed25519 key in OpenSSH's format, with no
//! passphrase, that only its owner may read. A claim is signed as the
//! host's own identity with an SSH signature over the envelope's DSSE
//! pre-authentication encoding, in timber's own signing name alone, and
//! told apart by the public key the policy lists for each signer.
//!
//! The profile is a signer's name and a path, and whether the key is the
//! host's given one, and nothing else of the key: the key is read at the
//! moment it signs and dropped before sign answers, so no credential is
//! kept (timber-keeps-no-credential). Its `verify`, `listing_of` and
//! `reads` are timber-verify's half, which the page runs too; a listing's
//! `valid-before` is told against the system's clock, or a moment a test
//! sets. The given key, which a host whose
//! bindings file names no `[signing]` signs with, is made the first time
//! it signs, or by `timber init` before, with its public half beside it as a policy lists it
//! (the-host-binds-its-seams-in-one-file). A host that only verifies
//! binds it with neither, and signs nothing.
//!
//! The key signs a note too, a store's head, as the bound identity alone:
//! a C2SP signed note with one Ed25519 signature under the key name of
//! the note's first line, read at the moment of use and refused as sign
//! refuses a key, and its note key is the key file's public half. The
//! given key is never made for a note
//! (each-store-writes-its-signed-head-into-the-ledger).

use std::ffi::OsString;
use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use ssh_key::rand_core::{OsRng, RngCore};
use ssh_key::{Algorithm, HashAlg, LineEnding, PrivateKey};
use timber_seams::domain::KeyLine;
use timber_seams::{
    Claim, Envelope, Made, NamedSigner, SeamError, SeamResult, Signature, SignedAs, Signer,
    SignerId, Source, Why, IN_TOTO,
};
use timber_verify::profiles::signer::host_key as half;

#[cfg(test)]
mod conformance;
#[cfg(test)]
mod tests;

pub use half::{pae, NAMESPACE};

/// A signer bound to the key file at a path, signing as one identity, or
/// bound to no key on a host that only verifies; and the moment a
/// listing's `valid-before` is told against, the system clock's where
/// none is set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostKey {
    signing: Option<Signing>,
    now: Option<i64>,
}

/// The identity a host key signs as, the path of its key file, and
/// whether it is the host's given key, made where sign finds no file.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Signing {
    signer: SignerId,
    key: PathBuf,
    given: bool,
}

/// The file beside a key file that holds its public half, as ssh-keygen
/// names it: the key's path with `.pub` added, `signing.pub` beside
/// `signing`.
pub fn public_half(key: &Path) -> PathBuf {
    let mut name = key.as_os_str().to_os_string();
    name.push(".pub");
    PathBuf::from(name)
}

impl HostKey {
    /// The host's signer `signer`, signing with the private key at `key`.
    /// Nothing is read until a claim is signed.
    pub fn new(signer: SignerId, key: impl Into<PathBuf>) -> HostKey {
        HostKey {
            signing: Some(Signing {
                signer,
                key: key.into(),
                given: false,
            }),
            now: None,
        }
    }

    /// The host's given key at `key`, signing as `signer`
    /// (the-host-binds-its-seams-in-one-file): a named key but for one
    /// thing, that a sign which finds no file at `key` makes one, and its
    /// public half beside it, first. Nothing is read or made until a
    /// claim is signed.
    pub fn given(signer: SignerId, key: impl Into<PathBuf>) -> HostKey {
        HostKey {
            signing: Some(Signing {
                signer,
                key: key.into(),
                given: true,
            }),
            now: None,
        }
    }

    /// The profile on a host that binds no key: it verifies as a
    /// profile with a key does, by the keys the policy lists, and
    /// answers every sign absent, reading no file.
    pub fn verifying() -> HostKey {
        HostKey {
            signing: None,
            now: None,
        }
    }

    /// The profile telling a listing's `valid-before` against `now`, in
    /// seconds since the epoch, in place of the system's clock, so a test
    /// fixes the moment
    /// (a-lapsed-signers-signature-is-made-and-expired,
    /// logic-is-tested-as-units-and-few-tests-run-the-binary).
    pub fn at(mut self, now: i64) -> HostKey {
        self.now = Some(now);
        self
    }

    /// The identity this profile signs as, `None` where it only verifies.
    pub fn signer(&self) -> Option<&SignerId> {
        self.signing.as_ref().map(|s| &s.signer)
    }

    /// The path of the key file it signs with, `None` where it only
    /// verifies.
    pub fn key(&self) -> Option<&Path> {
        self.signing.as_ref().map(|s| s.key.as_path())
    }

    /// The bound key's public half, the given key made first where no file is
    /// at its path, as its first sign makes it, for the setup that registers
    /// it
    /// (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign);
    /// absent where no key is bound, and otherwise refused as sign refuses
    /// the key.
    pub fn made(&self) -> SeamResult<KeyLine> {
        let source = HostKey::source();
        let Some(signing) = &self.signing else {
            return Err(SeamError::absent(&source, "a key: this host binds none"));
        };
        if signing.given {
            signing.make(&source)?;
        }
        let key = signing.read_key(&source)?;
        Ok(KeyLine::new(weir_sign::key_line(key.public_key())))
    }

    /// The signer seam and this profile, which every answer names.
    pub fn source() -> Source {
        half::HostKey::source()
    }

    /// The verify half at this profile's moment: the one a test set, or
    /// the system clock's now.
    fn half(&self) -> half::HostKey {
        half::HostKey::at(self.now.unwrap_or_else(now))
    }

    /// The key bound to sign as `identity`, for a note: absent naming
    /// `identity` where no key is bound or it is another identity's, no
    /// file touched. The given key is never made for a note.
    fn bound_as(&self, identity: &SignerId, source: &Source) -> SeamResult<&Signing> {
        let Some(signing) = &self.signing else {
            return Err(SeamError::absent(
                source,
                format!(
                    "identity {identity}: no identity is at hand, since this host binds no key"
                ),
            ));
        };
        if identity != &signing.signer {
            return Err(SeamError::absent(source, format!("identity {identity}")));
        }
        Ok(signing)
    }
}

/// The signer of one note: its key name, its key id, and the host key's
/// Ed25519 secret, held only while the note is signed.
struct NoteSigner {
    name: String,
    id: u32,
    key: ed25519_dalek::SigningKey,
}

impl signed_note::Signer for NoteSigner {
    fn name(&self) -> &str {
        &self.name
    }

    fn key_id(&self) -> u32 {
        self.id
    }

    fn sign(&self, message: &[u8]) -> Result<Vec<u8>, ed25519_dalek::SignatureError> {
        use ed25519_dalek::Signer as _;
        Ok(self.key.sign(message).to_vec())
    }
}

impl Signing {
    /// The given key made where no file is at its path: its directory
    /// made with its parents, mode 0700 where it is made; an Ed25519 key
    /// with no passphrase, named for the signer, written to a fresh file
    /// beside it, mode 0600, and linked into place, so of two first signs
    /// at once one key is kept and both read it; then its public half the
    /// same way, by the sign whose key was kept. A file that is there,
    /// whatever it holds, is never replaced.
    fn make(&self, source: &Source) -> SeamResult<()> {
        match fs::metadata(&self.key) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            _ => return Ok(()),
        }
        let dir = self
            .key
            .parent()
            .filter(|dir| !dir.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)
            .map_err(|e| self.unreadable(source, e.to_string()))?;
        let mut key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519)
            .map_err(|e| self.unreadable(source, e.to_string()))?;
        key.set_comment(self.signer.as_str());
        let text = key
            .to_openssh(LineEnding::LF)
            .map_err(|e| self.unreadable(source, e.to_string()))?;
        let kept = place(&self.key, text.as_bytes(), 0o600)
            .map_err(|e| self.unreadable(source, e.to_string()))?;
        if !kept {
            return Ok(());
        }
        let public = public_half(&self.key);
        key.public_key()
            .to_openssh()
            .map_err(|e| e.to_string())
            .and_then(|line| {
                place(&public, format!("{line}\n").as_bytes(), 0o644).map_err(|e| e.to_string())
            })
            .map_err(|said| {
                SeamError::unreadable(
                    source,
                    format!("the public key file {}", public.display()),
                    Some(said),
                )
            })?;
        Ok(())
    }

    /// The key from its file, read now and checked in sluice's order:
    /// there, a regular file, only its owner may read it, an OpenSSH
    /// private key, no passphrase, Ed25519.
    fn read_key(&self, source: &Source) -> SeamResult<PrivateKey> {
        let path = self.key.display();
        let meta = match fs::metadata(&self.key) {
            Ok(meta) => meta,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return Err(SeamError::absent(
                    source,
                    format!("identity {}: no key file at {path}", self.signer),
                ));
            }
            Err(e) => return Err(self.unreadable(source, e.to_string())),
        };
        if !meta.is_file() {
            // A directory's read fails at once, in the operating system's
            // words; a fifo's would wait for a writer, so no other kind
            // is read.
            let said = meta
                .is_dir()
                .then(|| fs::read(&self.key).err())
                .flatten()
                .map(|e| e.to_string());
            return Err(self.unreadable(
                source,
                said.unwrap_or_else(|| format!("{path} is not a regular file")),
            ));
        }
        let mode = meta.permissions().mode() & 0o777;
        if mode & 0o077 != 0 {
            return Err(SeamError::refused(
                source,
                Why::Said,
                Some(format!(
                    "the key file {path} has mode {mode:04o}, which lets others read it: \
                     give it mode 0600 (chmod 600 {path})"
                )),
            ));
        }
        let mut text = fs::read(&self.key).map_err(|e| self.unreadable(source, e.to_string()))?;
        let parsed = PrivateKey::from_openssh(&text);
        wipe(&mut text);
        let key = parsed.map_err(|e| self.unreadable(source, e.to_string()))?;
        if key.is_encrypted() {
            return Err(SeamError::refused(
                source,
                Why::Said,
                Some(format!(
                    "the key file {path} has a passphrase; timber signs with none to type"
                )),
            ));
        }
        if key.algorithm() != Algorithm::Ed25519 {
            return Err(SeamError::refused(
                source,
                Why::Said,
                Some(format!(
                    "the key file {path} holds an {} key; timber signs with {} keys",
                    key.algorithm(),
                    Algorithm::Ed25519
                )),
            ));
        }
        Ok(key)
    }

    /// The key file could not be read, or what it holds could not be
    /// parsed or used: `said` the operating system's or ssh-key's words.
    fn unreadable(&self, source: &Source, said: String) -> SeamError {
        SeamError::unreadable(
            source,
            format!("the key file {}", self.key.display()),
            Some(said),
        )
    }
}

/// `bytes` at `path` with `mode`, written to a fresh file in its
/// directory and linked into place, the fresh file removed either way:
/// `false` where a file was already there, which is kept as it is.
fn place(path: &Path, bytes: &[u8], mode: u32) -> io::Result<bool> {
    let fresh = fresh_beside(path);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(&fresh)?;
    let written = file
        .set_permissions(fs::Permissions::from_mode(mode))
        .and_then(|()| file.write_all(bytes))
        .and_then(|()| file.sync_all())
        .and_then(|()| fs::hard_link(&fresh, path));
    drop(file);
    let _ = fs::remove_file(&fresh);
    match written {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }
}

/// A fresh name beside `path`, for a file written before it is linked
/// into place: `.signing.<random>` beside `signing`.
fn fresh_beside(path: &Path) -> PathBuf {
    let mut name = OsString::from(".");
    name.push(path.file_name().unwrap_or_default());
    name.push(format!(".{:016x}", OsRng.next_u64()));
    path.with_file_name(name)
}

/// The key file's text overwritten before it is dropped, as ssh-key's own
/// read of a key file does, so nothing of the key outlives the signature
/// (timber-keeps-no-credential).
fn wipe(text: &mut [u8]) {
    text.fill(0);
    std::hint::black_box(text);
}

impl Signer for HostKey {
    /// `claim` signed as the bound signer, with the key read now and
    /// dropped before the envelope is answered
    /// (timber-keeps-no-credential), the given key made first where no
    /// file is at its path (the-host-binds-its-seams-in-one-file);
    /// absent for any other identity, and for every identity where no
    /// key is bound, with no file touched
    /// (timber-signs-only-what-its-own-party-observed).
    fn sign(&self, claim: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
        let source = HostKey::source();
        let Some(signing) = &self.signing else {
            return Err(SeamError::absent(
                &source,
                format!(
                    "identity {identity}: no identity is at hand, since this host binds no key"
                ),
            ));
        };
        if identity != &signing.signer {
            return Err(SeamError::absent(&source, format!("identity {identity}")));
        }
        claim.signable(&source)?;
        if signing.given {
            signing.make(&source)?;
        }
        let key = signing.read_key(&source)?;
        let payload = claim.payload();
        let sig = key
            .sign(NAMESPACE, HashAlg::Sha512, &pae(IN_TOTO, &payload))
            .and_then(|sig| sig.to_pem(LineEnding::LF))
            .map_err(|e| signing.unreadable(&source, e.to_string()))?;
        Ok(Envelope::signed(
            IN_TOTO,
            payload,
            Signature {
                signer: signing.signer.clone(),
                keyid: String::new(),
                sig: sig.into_bytes(),
                material: None,
            },
        ))
    }

    /// The first of `signers`, in order, whose listed key made a valid
    /// signature over exactly this envelope, in the signing name of what it
    /// is told as and no other, told
    /// by timber-verify's half at this profile's moment
    /// (a-lapsed-signers-signature-is-made-and-expired). No key file is
    /// read and nothing is reached.
    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        signed_as: SignedAs,
    ) -> SeamResult<Made> {
        self.half().verify(attestation, signers, signed_as)
    }

    /// The `ssh` line that would list the maker of the envelope's first good
    /// signature in the signing name of what it is told as, as
    /// timber-verify's half answers it, reading no key file.
    fn listing_of(&self, attestation: &Envelope, signed_as: SignedAs) -> Option<String> {
        self.half().listing_of(attestation, signed_as)
    }

    /// The key's fingerprint, by timber-verify's half.
    fn fingerprint_of(&self, listing: &str) -> Option<String> {
        self.half().fingerprint_of(listing)
    }

    /// Whether `listing` is a host key's, as timber-verify's half reads
    /// it. The signing, the verify-only and the given profile answer it
    /// alike, reading no key file
    /// (`a-listed-signer-that-cannot-be-read-is-unreadable`).
    fn reads(&self, listing: &NamedSigner) -> bool {
        half::HostKey::at(0).reads(listing)
    }

    /// As timber-verify's half answers it.
    fn lists_a_key(&self, listing: &NamedSigner) -> bool {
        half::HostKey::at(0).lists_a_key(listing)
    }

    fn key_kind(&self) -> String {
        Algorithm::Ed25519.to_string()
    }

    /// The bound key file's public half, read now as sign reads the key
    /// and refused as sign refuses it, with no comment and nothing of the
    /// secret kept; absent for another identity, with no file read, and
    /// naming the path where no key file is there, the given key never
    /// made.
    fn note_key(&self, identity: &SignerId) -> SeamResult<KeyLine> {
        let source = HostKey::source();
        let signing = self.bound_as(identity, &source)?;
        let key = signing.read_key(&source)?;
        Ok(KeyLine::new(weir_sign::key_line(key.public_key())))
    }

    /// `text` as a C2SP signed note, its one signature Ed25519 by the
    /// bound key under the key name of its first line, its key id the
    /// first four bytes of the SHA-256 of that name, a newline, the byte 1
    /// and the key's 32 bytes; the key read now and dropped before the
    /// note is answered, refused as sign refuses it, and absent for
    /// another identity, the given key never made. A first line that is no
    /// key name, or a text that is no note's, is refused naming why.
    fn sign_note(&self, identity: &SignerId, text: &str) -> SeamResult<String> {
        let source = HostKey::source();
        let signing = self.bound_as(identity, &source)?;
        let name = text.lines().next().unwrap_or_default();
        if !signed_note::is_key_name_valid(name) {
            return Err(SeamError::refused(
                &source,
                Why::Said,
                Some(format!(
                    "the note's first line {name:?} is no key name a signed note takes"
                )),
            ));
        }
        let key = signing.read_key(&source)?;
        let Some(pair) = key.key_data().ed25519() else {
            return Err(SeamError::refused(
                &source,
                Why::Said,
                Some(format!(
                    "the key {} holds no Ed25519 key",
                    signing.key.display()
                )),
            ));
        };
        let secret = ed25519_dalek::SigningKey::from_bytes(&pair.private.to_bytes());
        let public = [&[1u8][..], secret.verifying_key().as_bytes()].concat();
        let signer = NoteSigner {
            name: name.to_string(),
            id: signed_note::key_id(name, &public),
            key: secret,
        };
        let refused = |e: signed_note::NoteError| {
            SeamError::refused(
                &source,
                Why::Said,
                Some(format!("the note cannot be signed: {e}")),
            )
        };
        let mut note = signed_note::Note::new(text.as_bytes(), &[]).map_err(refused)?;
        note.add_sigs(&[&signer]).map_err(refused)?;
        drop(signer);
        String::from_utf8(note.to_bytes()).map_err(|e| signing.unreadable(&source, e.to_string()))
    }
}

/// Seconds since the epoch, now, by the system's clock.
pub(crate) fn now() -> i64 {
    match crate::clock::now().duration_since(UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_secs()).unwrap_or(i64::MAX),
        Err(before) => -i64::try_from(before.duration().as_secs()).unwrap_or(i64::MAX),
    }
}
