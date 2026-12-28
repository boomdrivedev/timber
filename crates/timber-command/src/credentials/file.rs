//! A credential as a file in memory, for a target whose tool takes its
//! credential by a path: a file that `file-lease` holds on no disk,
//! readable by this person's own processes, made as an operation begins
//! and gone when it ends (timber-keeps-no-credential). A helper of its
//! own, timber's own binary run again, holds the file, so it is gone too
//! where timber is killed. A host that cannot hold one answers so, and
//! the credential is written to no disk in its place.
//!
//! In a unit test a file is a path and its bytes kept on the test's own
//! thread, since a unit test starts no program.

use std::fmt;
use std::path::{Path, PathBuf};

use timber_seams::{CredentialName, Given, SeamError, SeamResult, Secret, Source};

/// A credential's file, gone when it is dropped.
pub struct File {
    path: PathBuf,
    #[cfg(not(test))]
    _lease: file_lease::FileLease,
}

impl File {
    /// The path the tool opens.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// The value of the credential `name` of `of`, an installation as an
/// answer names it, among those `given`, or unreadable naming both, as
/// `source`.
pub fn secret<'a>(
    given: &'a Given,
    name: &CredentialName,
    of: &dyn fmt::Display,
    source: &Source,
) -> SeamResult<&'a Secret> {
    given.secret(name).ok_or_else(|| {
        SeamError::unreadable(
            source,
            format!("credential {name} of {of}"),
            Some("the target was handed no value of it".into()),
        )
    })
}

/// The credential `name` of `of` among those `given`, byte for byte in a
/// file in memory of its own, or unreadable naming both, as `source`,
/// with the system's words where the host cannot hold it.
pub fn holding(
    given: &Given,
    name: &CredentialName,
    of: &dyn fmt::Display,
    source: &Source,
) -> SeamResult<File> {
    made(secret(given, name, of, source)?.as_bytes()).map_err(|said| {
        SeamError::unreadable(
            source,
            format!("credential {name} of {of}"),
            Some(format!(
                "this host cannot hold it in a file in memory: {said}"
            )),
        )
    })
}

/// The binary that holds the files in place of this process's own, where
/// a test program that is not timber's binary names one.
#[cfg(not(test))]
static HELPER: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Names `timber`, timber's own binary, as the holder of every file this
/// process makes, for a test program that reaches a target in its own
/// process and holds no file itself.
#[cfg(not(test))]
pub fn held_by(timber: impl Into<PathBuf>) {
    let _ = HELPER.set(timber.into());
}

#[cfg(not(test))]
fn made(bytes: &[u8]) -> Result<File, String> {
    let helper = match HELPER.get() {
        Some(helper) => helper.clone(),
        None => std::env::current_exe().map_err(|e| e.to_string())?,
    };
    let lease = file_lease::FileLease::new(std::process::id()).with_helper_executable(helper);
    let file = lease.materialize(bytes).map_err(|e| e.to_string())?;
    Ok(File {
        path: file.into_path(),
        _lease: lease,
    })
}

#[cfg(test)]
use stand_in::made;

#[cfg(test)]
pub(crate) mod stand_in {
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;

    use super::*;

    thread_local! {
        static HELD: RefCell<BTreeMap<PathBuf, Vec<u8>>> = const { RefCell::new(BTreeMap::new()) };
        static MADE: Cell<usize> = const { Cell::new(0) };
        static REFUSED: Cell<Option<&'static str>> = const { Cell::new(None) };
    }

    pub(super) fn made(bytes: &[u8]) -> Result<File, String> {
        if let Some(said) = REFUSED.get() {
            return Err(said.into());
        }
        MADE.set(MADE.get() + 1);
        let path = PathBuf::from(format!("/memory/{}", MADE.get()));
        HELD.with_borrow_mut(|held| held.insert(path.clone(), bytes.to_vec()));
        Ok(File { path })
    }

    impl Drop for File {
        fn drop(&mut self) {
            HELD.with_borrow_mut(|held| held.remove(&self.path));
        }
    }

    /// The bytes of the file at `path` on this thread, where one is there.
    pub(crate) fn held(path: impl AsRef<Path>) -> Option<Vec<u8>> {
        HELD.with_borrow(|held| held.get(path.as_ref()).cloned())
    }

    /// What `f` answers on a host that holds no file in memory, for `said`.
    pub(crate) fn refusing<T>(said: &'static str, f: impl FnOnce() -> T) -> T {
        REFUSED.set(Some(said));
        let answered = f();
        REFUSED.set(None);
        answered
    }

    /// Each of `named`, a credential's name and its value, as an apply
    /// hands it, its fingerprint a stand-in's.
    pub(crate) fn given(named: &[(&str, &str)]) -> Given {
        named.iter().fold(Given::none(), |given, (name, value)| {
            given.with(
                CredentialName::of(*name).unwrap(),
                Secret::new(value.as_bytes().to_vec()),
                timber_seams::Fingerprint::new(format!("fingerprint of {name}")),
            )
        })
    }
}
