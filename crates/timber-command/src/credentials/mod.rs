//! How an apply gets each credential that an installation's target names:
//! through SecretSpec, from the installation's own place, for the one run
//! (timber-gets-each-credential-through-secretspec).
//!
//! The place is the address that the policy's `[secrets]` gives, which the
//! core hands over once it is held to the one `timber init` kept, and the
//! names of what opens it. [`sign_in`] finds each one's value: a job's in
//! its variables, which [`job`] takes out of timber's own before any
//! program runs, and a host's in weir's store. [`secretspec`] is the
//! binding's reader, which runs timber's own binary again as [`reader`],
//! the one process in which SecretSpec reads and the one that is given the
//! sign-ins; there each is handed to SecretSpec by SecretSpec's own name
//! for it, so no code here names a provider of a repository's keys or a
//! variable that one reads
//! (a-repository-names-once-where-its-deploys-keys-are). A GitHub release's
//! credential in a job is the job's own token, which needs no place.
//! [`mask`] has timber's action hide each key that a job read in its log.
//! [`file`] holds a credential in a file in memory, for a target whose tool
//! takes it by a path. No credential is written to a disk
//! (timber-keeps-no-credential).

pub mod file;
pub mod job;
pub mod mask;
pub mod reader;
pub mod secretspec;
pub mod sign_in;
