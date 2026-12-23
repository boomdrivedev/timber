//! A CI job's store token, taken out of timber's own variables before any
//! thread or program starts and held in memory for the one read, so no
//! program but SecretSpec's read sees it (timber-keeps-no-credential).

use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::sync::OnceLock;

use timber_seams::Secret;

use super::{token_variable, SECRETSPEC_PROVIDER};
use crate::profiles::drive_store::drive::job::GITHUB_ACTIONS;

/// The token taken, with its variable.
static TAKEN: OnceLock<(&'static str, Secret)> = OnceLock::new();

/// In a job, the token of the store that `SECRETSPEC_PROVIDER` names,
/// taken out of this process's variables; nothing outside a job. `main`
/// calls it before any thread starts, since a process's variables are
/// read by them all.
pub fn take_token() {
    if std::env::var(GITHUB_ACTIONS).as_deref() != Ok("true") {
        return;
    }
    let Some(variable) = std::env::var(SECRETSPEC_PROVIDER)
        .ok()
        .and_then(|address| token_variable(&address))
    else {
        return;
    };
    if let Some(token) = std::env::var_os(variable) {
        std::env::remove_var(variable);
        let _ = TAKEN.set((variable, Secret::new(token.into_vec())));
    }
}

/// The job's variable `name`, the token taken among them.
pub fn variable(name: &str) -> Option<OsString> {
    match TAKEN.get() {
        Some((taken, token)) if *taken == name => {
            Some(std::ffi::OsStr::from_bytes(token.as_bytes()).to_os_string())
        }
        _ => std::env::var_os(name),
    }
}
