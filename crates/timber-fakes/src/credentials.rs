//! The fake reader of an installation's credentials: it gives each value
//! a test sets, by its name, with a fingerprint the test can name, and
//! answers unreadable for a name it lacks, naming it, as a store that
//! holds none does (an-apply-that-cannot-read-its-credential-changes-nothing).
//! Its record counts its reads and holds no value
//! (timber-keeps-no-credential).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use timber_seams::{
    CredentialName, Credentials, Fingerprint, Given, Installation, InstallationName, Seam,
    SeamError, SeamResult, Secret, Source,
};

use crate::PROFILE;

/// One read asked of the fake: the installation and the names it was
/// handed, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CredentialsRead {
    pub installation: InstallationName,
    pub names: Vec<CredentialName>,
}

#[derive(Default)]
struct CredentialsState {
    held: BTreeMap<CredentialName, (Secret, Fingerprint)>,
    reads: Vec<CredentialsRead>,
}

/// A reader of credentials in memory, every clone a view of the one
/// state.
#[derive(Clone, Default)]
pub struct FakeCredentials(Rc<RefCell<CredentialsState>>);

impl FakeCredentials {
    /// A reader whose store holds no credential.
    pub fn new() -> Self {
        Self::default()
    }

    /// The store holds `value` as `name`, whose fingerprint is
    /// `fingerprint`.
    pub fn holds(&self, name: &CredentialName, value: &str, fingerprint: &str) {
        self.0.borrow_mut().held.insert(
            name.clone(),
            (
                Secret::new(value.as_bytes().to_vec()),
                Fingerprint::new(fingerprint),
            ),
        );
    }

    /// Every read asked, in order.
    pub fn reads(&self) -> Vec<CredentialsRead> {
        self.0.borrow().reads.clone()
    }
}

impl Credentials for FakeCredentials {
    fn read(&self, installation: &Installation, names: &[CredentialName]) -> SeamResult<Given> {
        let mut state = self.0.borrow_mut();
        state.reads.push(CredentialsRead {
            installation: installation.name.clone(),
            names: names.to_vec(),
        });
        let mut given = Given::none();
        for name in names {
            let (secret, fingerprint) = state.held.get(name).cloned().ok_or_else(|| {
                SeamError::unreadable(
                    &Source::new(Seam::Host, PROFILE),
                    format!("credential {name} of {}", installation.name),
                    Some(format!("the fake store holds no {name}")),
                )
            })?;
            given = given.with(name.clone(), secret, fingerprint);
        }
        Ok(given)
    }
}
