//! A CI job's sign-ins, taken out of timber's own variables before any
//! thread or program starts and held in wiped memory for the one read, so
//! no program but SecretSpec's read sees one (timber-keeps-no-credential).
//! Their prefix alone picks them, so taking them needs no policy.
//!
//! One way is open: on Linux a program of the same user can read the variables that
//! timber was started with in `/proc/<number>/environ`, which taking one out does not
//! wipe. To close it, timber would start itself once more without them, or its
//! action would hand them over the socket of [`super::mask`].

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStringExt;
use std::sync::OnceLock;

use timber_seams::{Secret, SIGN_IN_PREFIX};

use crate::profiles::setup::kept::in_a_job;

/// Each sign-in taken, with its variable.
static TAKEN: OnceLock<Vec<(OsString, Secret)>> = OnceLock::new();

/// In a job, every variable `TIMBER_SIGN_IN_*` taken out of this process's
/// variables; nothing outside a job. `main` calls it before any thread
/// starts, since a process's variables are read by them all.
pub fn take_sign_ins() {
    let taken = to_take(std::env::vars_os().collect());
    for (variable, _) in &taken {
        std::env::remove_var(variable);
    }
    let _ = TAKEN.set(taken);
}

/// The sign-in that this job's variable `variable` held.
pub fn sign_in(variable: &str) -> Option<Secret> {
    let taken = TAKEN.get()?;
    let (_, value) = taken.iter().find(|(name, _)| name == variable)?;
    Some(value.clone())
}

/// Each sign-in among `variables`, where they are a job's.
fn to_take(variables: Vec<(OsString, OsString)>) -> Vec<(OsString, Secret)> {
    let one = |asked: &str| {
        let found = variables.iter().find(|(name, _)| name == asked);
        found.map(|(_, value)| value.clone())
    };
    if !in_a_job(&one) {
        return Vec::new();
    }
    variables
        .into_iter()
        .filter(|(name, _)| is_a_sign_ins(name))
        .map(|(name, value)| (name, Secret::new(value.into_vec())))
        .collect()
}

fn is_a_sign_ins(variable: &OsStr) -> bool {
    variable
        .as_encoded_bytes()
        .starts_with(SIGN_IN_PREFIX.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn taken(variables: &[(&str, &str)]) -> Vec<(String, Vec<u8>)> {
        let variables = variables
            .iter()
            .map(|(name, value)| (name.into(), value.into()))
            .collect();
        to_take(variables)
            .into_iter()
            .map(|(name, value)| (name.into_string().unwrap(), value.as_bytes().to_vec()))
            .collect()
    }

    // Requirement: The sign-in reaches SecretSpec's read alone

    #[test]
    fn a_jobs_sign_ins_are_taken_and_every_other_variable_left() {
        assert_eq!(
            taken(&[
                ("GITHUB_ACTIONS", "true"),
                ("TIMBER_SIGN_IN_ROLE_ID", "r1"),
                ("PATH", "/bin"),
                ("TIMBER_SIGN_IN_SECRET_ID", ""),
                ("TIMBER_DRIVE", "local"),
                ("MY_TIMBER_SIGN_IN_ROLE_ID", "mine"),
            ]),
            [
                ("TIMBER_SIGN_IN_ROLE_ID".to_string(), b"r1".to_vec()),
                ("TIMBER_SIGN_IN_SECRET_ID".to_string(), Vec::new()),
            ]
        );
    }

    #[test]
    fn a_job_with_no_sign_in_has_none_taken() {
        assert_eq!(taken(&[("GITHUB_ACTIONS", "true"), ("PATH", "/bin")]), []);
    }

    #[test]
    fn nothing_is_taken_outside_a_job() {
        let sign_in = ("TIMBER_SIGN_IN_ROLE_ID", "r1");
        assert_eq!(taken(&[sign_in]), []);
        assert_eq!(taken(&[("GITHUB_ACTIONS", "false"), sign_in]), []);
    }
}
