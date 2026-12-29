//! The key that timber makes for this computer, the given host key, where
//! the bindings file names no `[signing]`. Its private half lies in weir's
//! store of keys alone, the macOS keychain or a Linux user's
//! `systemd-creds`, from its first day, and no file of timber's holds it
//! (a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec).
//! Its public half and its name lie in `signing.key.pub`, in timber's data
//! folder, since a policy lists that line.
//!
//! The store names the key by the folder of its public half, its links
//! resolved ([`name_in`]). So two data folders on one computer have a key each,
//! and one folder has one key, by whatever path a run reaches it.
//!
//! The key is made once. It is kept and read back first, and its public half
//! is written after it, both under one lock of their folder, so two setups at
//! once end with one key, and a run that stopped between the two leaves a key
//! that the next run uses. A key that stands is never replaced: a store that
//! cannot be read, or that keeps no key for a public half that is there, is
//! said, and no second key is made.
//!
//! An earlier timber kept this key in a file, `signing.key`. Such a file is
//! refused, naming what a person does with it, so no act changes its signer
//! unseen.

use std::fmt;
use std::fs::{self, DirBuilder, File};
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, LineEnding, PrivateKey, PublicKey};
use timber_seams::domain::KeyLine;
use timber_seams::{SeamError, SeamResult, SignerId, Why};
use weir_attach::{keep_secret_and_read_back, KeyError, Secret, SecretName, SecretStore};
use weir_bounded::Halt;

use super::{place, public_half, HostKey};
use crate::profiles::setup::{host::waited, TOOL};

/// The secret's name in weir's store, among the tool `timber`'s.
pub const NAME: &str = "signing-key";

/// The name under which weir's store keeps the key whose public half lies in
/// `folder`, an absolute path. weir names a secret by its tool's folder as it
/// is given, so the folder is given here with its links resolved.
pub(crate) fn name_in(folder: &Path) -> SeamResult<SecretName> {
    let real = if folder.is_absolute() {
        resolved(folder).map_err(|e| folder_unreadable(folder, e))?
    } else {
        folder.to_path_buf()
    };
    SecretName::of(&real, TOOL, NAME).map_err(not_kept)
}

/// `folder` with each link in it resolved; the part of it that is not there
/// yet as it is given, which is its path once it is made.
fn resolved(folder: &Path) -> io::Result<PathBuf> {
    match (
        fs::canonicalize(folder),
        folder.parent(),
        folder.file_name(),
    ) {
        (Err(e), Some(above), Some(name)) if e.kind() == io::ErrorKind::NotFound => {
            Ok(resolved(above)?.join(name))
        }
        (answer, ..) => answer,
    }
}

/// The store that keeps the key's private half. It is told by nothing, so two
/// profiles of one signer and one place are equal whatever store each holds.
#[derive(Clone)]
pub(super) struct Store(pub Arc<dyn SecretStore>);

impl fmt::Debug for Store {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Store(..)")
    }
}

impl PartialEq for Store {
    fn eq(&self, _: &Store) -> bool {
        true
    }
}

impl Eq for Store {}

/// This computer's own key: the name it signs as, the path where an earlier
/// timber kept it as a file, beside which its public half lies, and the store
/// that keeps its private half.
pub(super) struct Own<'a> {
    pub signer: &'a SignerId,
    pub file: &'a Path,
    pub store: &'a dyn SecretStore,
}

/// What stands of the key.
enum Standing {
    /// Both halves, which are of one key.
    Whole(PrivateKey),
    /// The private half alone, which a run that stopped left.
    Kept(PrivateKey),
    None,
}

impl Own<'_> {
    /// The key, read from the store now; made first where neither half is
    /// there, and its public half written where that alone is missing.
    pub fn key_or_make(&self) -> SeamResult<PrivateKey> {
        self.no_file()?;
        if let Standing::Whole(key) = self.standing()? {
            return Ok(key);
        }
        let _held = self.lock()?;
        let key = match self.standing()? {
            Standing::Whole(key) => return Ok(key),
            Standing::Kept(key) => key,
            Standing::None => self.make()?,
        };
        self.write_public(&key)?;
        Ok(key)
    }

    /// The key, read from the store now; absent naming its public half's
    /// file where that is not there, and never made.
    pub fn key(&self) -> SeamResult<PrivateKey> {
        self.no_file()?;
        match self.standing()? {
            Standing::Whole(key) => Ok(key),
            Standing::Kept(_) | Standing::None => Err(self.no_key()),
        }
    }

    /// The key's public half with no comment, from its file, the store not
    /// asked; absent naming the file where it is not there.
    pub fn line(&self) -> SeamResult<KeyLine> {
        self.no_file()?;
        let public = self.public()?.ok_or_else(|| self.no_key())?;
        Ok(KeyLine::new(weir_sign::key_line(&public)))
    }

    fn no_key(&self) -> SeamError {
        SeamError::absent(
            &HostKey::source(),
            format!(
                "identity {}: no key of this computer's own, whose public half would be {}",
                self.signer,
                public_half(self.file).display()
            ),
        )
    }

    /// Refused where anything lies at the path at which an earlier timber
    /// kept the key, a link to nothing among it, with the two ways on.
    fn no_file(&self) -> SeamResult<()> {
        let file = self.file.display();
        match fs::symlink_metadata(self.file) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(SeamError::unreadable(
                &HostKey::source(),
                format!("the key file {file}"),
                Some(e.to_string()),
            )),
            Ok(_) => Err(refused(format!(
                "{file} is a key file of an earlier timber, and this one keeps the computer's own \
                 key in the system's key store: to go on signing with the file, name it in \
                 timber's config.toml, [signing] with signer = \"{}\" and key = \"{file}\"; to \
                 have a new key made in the key store, move {file} and {} away",
                self.signer,
                public_half(self.file).display(),
            ))),
        }
    }

    /// What stands of the key. The public half is read first: it is written
    /// last, so where it is there, the store keeps its key.
    fn standing(&self) -> SeamResult<Standing> {
        let public = self.public()?;
        let shown = public_half(self.file);
        let shown = shown.display();
        match (self.kept()?, public) {
            (None, None) => Ok(Standing::None),
            (Some(key), None) => Ok(Standing::Kept(key)),
            (Some(key), Some(public)) if key.public_key().key_data() == public.key_data() => {
                Ok(Standing::Whole(key))
            }
            (Some(_), Some(_)) => Err(unreadable(format!(
                "the key store keeps another key than the one whose public half is {shown}; \
                 timber replaces neither"
            ))),
            (None, Some(_)) => Err(unreadable(format!(
                "the key store keeps no key for the public half {shown}, and timber makes no \
                 second one: the store keeps it for the user, the HOME and the folder that it was \
                 made with; go back to those, or, to begin with a new key, move {shown} away"
            ))),
        }
    }

    fn folder(&self) -> &Path {
        self.file
            .parent()
            .filter(|folder| !folder.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
    }

    fn name(&self) -> SeamResult<SecretName> {
        name_in(self.folder())
    }

    /// The private half that the store keeps, none where it keeps none.
    fn kept(&self) -> SeamResult<Option<PrivateKey>> {
        let Some(secret) =
            waited(self.store.read_secret(&self.name()?, &Halt::default())).map_err(not_kept)?
        else {
            return Ok(None);
        };
        let key = PrivateKey::from_openssh(secret.as_bytes())
            .map_err(|e| unreadable(format!("what the key store keeps is no key: {e}")))?;
        if key.is_encrypted() || key.algorithm() != Algorithm::Ed25519 {
            return Err(unreadable(
                "what the key store keeps is no Ed25519 key with no passphrase",
            ));
        }
        Ok(Some(key))
    }

    /// The public half in its file, none where no file is there.
    fn public(&self) -> SeamResult<Option<PublicKey>> {
        let path = public_half(self.file);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(public_unreadable(&path, e)),
        };
        PublicKey::from_openssh(text.trim())
            .map(Some)
            .map_err(|e| public_unreadable(&path, e))
    }

    /// The folder's own lock, held until the file it answers drops, the
    /// folder made with its parents, mode 0700, where it is not there.
    fn lock(&self) -> SeamResult<File> {
        let folder = self.folder();
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(folder)
            .and_then(|()| File::open(folder))
            .and_then(|held| held.lock().map(|()| held))
            .map_err(|e| folder_unreadable(folder, e))
    }

    /// A new Ed25519 key with no passphrase, kept in the store and read back.
    fn make(&self) -> SeamResult<PrivateKey> {
        let unmade = |e: ssh_key::Error| unreadable(format!("no key could be made: {e}"));
        let mut key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).map_err(unmade)?;
        key.set_comment(self.signer.as_str());
        let text = key.to_openssh(LineEnding::LF).map_err(unmade)?;
        let secret = Secret::new(text.as_bytes().to_vec()).map_err(not_kept)?;
        let (name, halt) = (self.name()?, Halt::default());
        waited(keep_secret_and_read_back(&name, &secret, self.store, &halt)).map_err(not_kept)?;
        Ok(key)
    }

    /// `key`'s public half written as a policy lists it, one line that names
    /// the signer.
    fn write_public(&self, key: &PrivateKey) -> SeamResult<()> {
        let path = public_half(self.file);
        let line = format!(
            "{} {}\n",
            weir_sign::key_line(key.public_key()),
            self.signer
        );
        place(&path, line.as_bytes(), 0o644)
            .map(|_| ())
            .map_err(|e| public_unreadable(&path, e))
    }
}

fn folder_unreadable(folder: &Path, said: io::Error) -> SeamError {
    SeamError::unreadable(
        &HostKey::source(),
        format!("the folder of this computer's own key {}", folder.display()),
        Some(said.to_string()),
    )
}

fn public_unreadable(path: &Path, said: impl ToString) -> SeamError {
    SeamError::unreadable(
        &HostKey::source(),
        format!("the public key file {}", path.display()),
        Some(said.to_string()),
    )
}

fn refused(said: String) -> SeamError {
    SeamError::refused(&HostKey::source(), Why::Said, Some(said))
}

fn unreadable(said: impl Into<String>) -> SeamError {
    SeamError::unreadable(
        &HostKey::source(),
        "this computer's own key in the system's key store",
        Some(said.into()),
    )
}

/// What weir's store said, in its words, which hold nothing of a secret:
/// refused naming `[signing]` where this computer has no store, and
/// unreadable where the store it has did not answer.
fn not_kept(error: KeyError) -> SeamError {
    match error {
        KeyError::NoStore(_)
        | KeyError::NoSystemdCreds(_)
        | KeyError::OldSystemd(_)
        | KeyError::NoSystemdVersion => refused(format!(
            "this computer has no key store that timber can keep its own key in, so none is \
             made: {error}; make a key file with ssh-keygen -t ed25519 and name it in timber's \
             config.toml, [signing] with signer and key"
        )),
        error => unreadable(format!(
            "{error}; timber makes no other key in its place: where the key store is locked, unlock \
             it, on macOS with security unlock-keychain, and run the command again"
        )),
    }
}
