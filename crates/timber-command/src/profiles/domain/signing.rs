//! Which key signs for the person on this computer: the path of its file, the
//! name that they gave it and its public half's fingerprint, by which another
//! key found in the file later is told, kept beside the host's own ledger, in
//! `ledger/host/signing-key.json` of timber's data folder
//! (a-person-names-their-key-once-and-timber-asks-for-it). `timber init
//! --key` writes it, and each run that names another standing key writes it
//! again. No entry of the ledger and no file of a repository holds the path or
//! the name. It holds no key, and nothing here opens the file that it names,
//! only the public half beside it.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use timber_seams::{moves_text, SeamError, SeamResult, Why};

use super::LocalLedger;

/// The version of the file's form.
const VERSION: u32 = 1;

/// The longest name of a key, in characters.
const LONGEST: usize = 64;

/// The key that signs on this computer: its name, its file, absolute, as
/// `ssh-keygen -Y sign -f` takes it, and the fingerprint of the key that the
/// file held when the person named it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kept {
    version: u32,
    pub name: String,
    pub file: PathBuf,
    pub fingerprint: String,
}

impl Kept {
    /// The key of `fingerprint` in `file`, named `name`.
    pub fn new(name: &str, file: &Path, fingerprint: &str) -> Kept {
        Kept {
            version: VERSION,
            name: name.to_string(),
            file: file.to_path_buf(),
            fingerprint: fingerprint.to_string(),
        }
    }
}

/// Why `name` is no name of a key, which is one line of up to 64 characters
/// that a person can read; none where it is one.
fn no_name(name: &str) -> Option<String> {
    if name.trim().is_empty() {
        Some("a key's name is what you read it by, and this one is empty".into())
    } else if name.chars().any(moves_text) || name.chars().count() > LONGEST {
        Some(format!(
            "a key's name is one line of up to {LONGEST} characters, none of them a mark that turns the text's direction"
        ))
    } else {
        None
    }
}

/// Refused, naming `--name`, where `name` is no name of a key.
pub fn check_name(name: &str) -> SeamResult<()> {
    no_name(name).map_or(Ok(()), |why| {
        Err(SeamError::refused(
            &LocalLedger::source(),
            Why::Said,
            Some(format!("{why}; give one with --name")),
        ))
    })
}

fn unreadable(path: &Path, said: impl ToString) -> SeamError {
    SeamError::unreadable(
        &LocalLedger::source(),
        format!("which key signs on this computer, {}", path.display()),
        Some(said.to_string()),
    )
}

/// The key kept beside `ledger`, none where none was named yet.
pub fn kept(ledger: &LocalLedger) -> SeamResult<Option<Kept>> {
    let path = ledger.signing_key()?;
    let text = match fs::read(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(unreadable(&path, error)),
    };
    let kept: Kept = serde_json::from_slice(&text).map_err(|error| unreadable(&path, error))?;
    if kept.version != VERSION {
        return Err(unreadable(
            &path,
            format!(
                "it is of version {}, and this timber reads {VERSION}",
                kept.version
            ),
        ));
    }
    if let Some(why) = no_name(&kept.name) {
        return Err(unreadable(&path, why));
    }
    Ok(Some(kept))
}

/// The key in `file`, by its public half, kept beside `ledger` as the one that
/// signs on this computer, named `name`; with none, by the name that this key
/// was kept by in this file, or else by its file's. Refused, with nothing
/// kept, where that is no name of a key.
pub fn keep(ledger: &LocalLedger, file: &Path, name: Option<&str>) -> SeamResult<()> {
    let path = ledger.signing_key()?;
    let file = std::path::absolute(file).map_err(|error| unreadable(&path, error))?;
    let public = weir_sign::read_public_key(&weir_sign::public_key_path(&file))
        .map_err(|error| unreadable(&path, error))?;
    let fingerprint = weir_sign::fingerprint(&public);
    let name = match name {
        Some(name) => name.to_string(),
        // One that does not read is written over: the person names the key now.
        None => match kept(ledger) {
            Ok(Some(before)) if before.file == file && before.fingerprint == fingerprint => {
                before.name
            }
            _ => file.file_name().map_or_else(
                || file.display().to_string(),
                |name| name.to_string_lossy().into_owned(),
            ),
        },
    };
    check_name(&name)?;
    let text = serde_json::to_vec_pretty(&Kept::new(&name, &file, &fingerprint))
        .map_err(|error| unreadable(&path, error))?;
    written(&path, &text).map_err(|error| unreadable(&path, error))
}

/// `text` written to `path`, beside it first and renamed, so a reader never
/// sees half of it.
fn written(path: &Path, text: &[u8]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let beside = path.with_extension(format!("json.{}", std::process::id()));
    fs::write(&beside, text)?;
    fs::rename(&beside, path)
}

#[cfg(test)]
mod tests {
    use timber_fakes::{SoftKey, SoftType};

    use super::*;
    use crate::profiles::drive_store::drive::open::folders;

    /// The public half of the plain key made from `seed` written beside
    /// `file`; the key's fingerprint.
    fn holds(file: &Path, seed: u8) -> String {
        let key = SoftKey::new(SoftType::Plain, seed);
        fs::write(weir_sign::public_key_path(file), key.line().as_str()).unwrap();
        weir_sign::fingerprint(&key.public_key())
    }

    fn ledger(at: &Path) -> LocalLedger {
        LocalLedger::at(&folders(at))
    }

    fn named(ledger: &LocalLedger) -> (String, PathBuf) {
        let kept = kept(ledger).unwrap().expect("a key is kept");
        (kept.name, kept.file)
    }

    #[test]
    fn a_key_is_kept_by_its_absolute_file_and_the_name_given() {
        let at = tempfile::TempDir::new().unwrap();
        let ledger = ledger(at.path());
        assert_eq!(kept(&ledger), Ok(None));
        let blue = &at.path().join("id_ed25519_sk");
        let fingerprint = holds(blue, 1);
        keep(&ledger, blue, None).unwrap();
        assert_eq!(kept(&ledger).unwrap().unwrap().fingerprint, fingerprint);
        assert_eq!(named(&ledger), ("id_ed25519_sk".into(), blue.into()));
        keep(&ledger, blue, Some("the blue key")).unwrap();
        // Named again with no name, it keeps the one that it has.
        keep(&ledger, blue, None).unwrap();
        assert_eq!(named(&ledger), ("the blue key".into(), blue.into()));
        // Another key in the same file takes none of the first one's name.
        let other = holds(blue, 2);
        keep(&ledger, blue, None).unwrap();
        assert_eq!(named(&ledger), ("id_ed25519_sk".into(), blue.into()));
        assert_eq!(kept(&ledger).unwrap().unwrap().fingerprint, other);
        let beside = at.path().join("ledger/host/signing-key.json");
        assert_eq!(ledger.signing_key(), Ok(beside));
        assert!(!at.path().join("ledger/host/stores").exists());
    }

    /// A key whose public half cannot be read is not kept, and the one kept
    /// before stays.
    #[test]
    fn a_key_with_no_public_half_is_not_kept() {
        let at = tempfile::TempDir::new().unwrap();
        let ledger = ledger(at.path());
        let one = at.path().join("one");
        holds(&one, 1);
        keep(&ledger, &one, None).unwrap();
        let gone = keep(&ledger, &at.path().join("gone"), None);
        assert!(matches!(gone, Err(SeamError::Unreadable(_))), "{gone:?}");
        assert_eq!(named(&ledger), ("one".into(), one));
    }

    /// A file whose own name is no name of a key is kept only by a name that
    /// the person gives.
    #[test]
    fn a_files_name_is_taken_only_where_it_is_a_keys_name() {
        let at = tempfile::TempDir::new().unwrap();
        let ledger = ledger(at.path());
        for name in ["two\nlines".to_string(), "x".repeat(65)] {
            let file = at.path().join(name);
            holds(&file, 1);
            match keep(&ledger, &file, None) {
                Err(SeamError::Refused(not)) => {
                    let said = not.said.unwrap_or_default();
                    assert!(said.contains("--name"), "{said}");
                }
                other => panic!("the file's name was taken: {other:?}"),
            }
            assert_eq!(kept(&ledger), Ok(None));
        }
        let file = at.path().join("x".repeat(65));
        keep(&ledger, &file, Some("the blue key")).unwrap();
        assert_eq!(named(&ledger).0, "the blue key");
    }

    #[test]
    fn a_file_of_another_form_is_unreadable_naming_it() {
        let at = tempfile::TempDir::new().unwrap();
        let ledger = ledger(at.path());
        let path = ledger.signing_key().unwrap();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        for text in [
            "{",
            r#"{"version":1,"name":"a","file":"/a"}"#,
            r#"{"version":2,"name":"a","file":"/a","fingerprint":"SHA256:a"}"#,
            r#"{"version":1,"name":"","file":"/a","fingerprint":"SHA256:a"}"#,
            r#"{"version":1,"name":"a\nb","file":"/a","fingerprint":"SHA256:a"}"#,
            r#"{"version":1,"name":"a\u202eb","file":"/a","fingerprint":"SHA256:a"}"#,
        ] {
            fs::write(&path, text).unwrap();
            match kept(&ledger) {
                Err(SeamError::Unreadable(not)) => {
                    assert!(not.what.contains("signing-key.json"), "{not:?}");
                }
                other => panic!("{text} read as {other:?}"),
            }
        }
    }

    #[test]
    fn a_name_is_one_line_that_a_person_can_read() {
        assert_eq!(check_name("the blue key"), Ok(()));
        for name in [
            "",
            "  ",
            "two\nlines",
            "two\u{2028}lines",
            "the \u{202e}blue key",
            &"x".repeat(65),
        ] {
            assert!(
                matches!(check_name(name), Err(SeamError::Refused(_))),
                "{name:?}"
            );
        }
    }
}
