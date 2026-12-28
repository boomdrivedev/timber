//! A credential handed to a target as an apply hands it, for a test that
//! reaches the target in its own process: its value the bytes of a file
//! the operator or the test made.

use std::path::Path;

use timber_seams::{CredentialName, Fingerprint, Given, Secret};

/// The credential `name` alone, `value` its bytes; the binary the tests
/// build holds each file in memory a target makes of it.
pub fn given(name: &str, value: impl Into<Vec<u8>>) -> Given {
    timber_command::credentials::file::held_by(crate::program::timber());
    Given::none().with(
        CredentialName::of(name).expect("a SecretSpec name"),
        Secret::new(value.into()),
        Fingerprint::new("hmac-sha256:of-a-test"),
    )
}

/// [`given`], the value read from `file`.
pub fn given_from(name: &str, file: &Path) -> Given {
    let value = std::fs::read(file)
        .unwrap_or_else(|e| panic!("the credential {name}, {}: {e}", file.display()));
    given(name, value)
}
