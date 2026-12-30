//! The signer seam's verify halves: the host key's, the key service's and
//! the workflow identity's, each reading what the trusted root lists and
//! reaching no service; and a person's, where the ledger that holds their
//! keys is not at hand. The binary's profiles sign
//! and reach, and call these for `verify` and `reads`; the page runs these
//! alone.

pub mod host_key;
pub mod kms;
pub mod person;
pub mod public_key;
pub mod workflow;

use timber_seams::{NamedSigner, Signer};

use host_key::HostKey;
use kms::Kms;
use person::Persons;
use workflow::{Root, Workflow};

/// When the listing of `named` ends, in seconds since the epoch, as the policy
/// writes it: an SSH key's `valid-before` or the end of a key in a file. None
/// where it writes none.
pub(crate) fn ends(named: &NamedSigner) -> Option<i64> {
    public_key::ends(named).or_else(|| host_key::ends(named))
}

/// Whether `one` and `other` list one key, whatever stands around it; never
/// for a listing whose text holds no key.
pub(crate) fn same_key(one: &NamedSigner, other: &NamedSigner) -> bool {
    let key = |named: &NamedSigner| {
        let listing = &named.verified_by;
        public_key::bytes_of(listing).or_else(|| host_key::bytes_of(listing))
    };
    key(one).is_some_and(|held| key(other) == Some(held))
}

/// The signers a check binds that reaches no service, in the order the
/// binary binds them for status
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target): the host
/// key telling a listing's `valid-before` against `at`, in seconds since
/// the epoch; the key service, reaching none, so a claim only a key
/// service could tell is unreadable naming the key
/// (the-key-service-signer-takes-a-p-256-key-by-its-arn); and the workflow
/// identity under `root`, which asks no ID token (60). Nothing is read or
/// reached.
pub fn unreaching(root: &Root, at: i64) -> Vec<Box<dyn Signer>> {
    vec![
        Box::new(HostKey::at(at)),
        Box::new(Kms),
        Box::new(Workflow::under(root.clone())),
    ]
}

/// The signers a follower's check binds, each reaching no service: the
/// host key, the workflow identity under `root`, a person's listing, which
/// no record given here can tell a signature by, and last the key service. The key service
/// is unreadable for any P-256 signature where the policy lists a key of
/// its kind, so asked last it answers only for a claim that no other
/// signer made (the-key-service-signer-takes-a-p-256-key-by-its-arn).
pub fn following(root: &Root, at: i64) -> Vec<Box<dyn Signer>> {
    vec![
        Box::new(HostKey::at(at)),
        Box::new(Workflow::under(root.clone())),
        Box::new(Persons),
        Box::new(Kms),
    ]
}
