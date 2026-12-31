//! The profiles this binary binds a seam to. A profile implements one
//! seam's interface of `timber_seams` and nothing of the core, and
//! reaches no other profile (each-seam-is-reached-through-one-interface);
//! everything that names a registry, a task runner, a merge queue, a key
//! service, a package manager or a deploy target lives here and in no
//! module outside (the-core-names-no-outside-system).

pub mod build;
pub mod domain;
pub mod drive_store;
pub(crate) mod jira;
pub mod keys;
pub mod landing;
#[cfg(test)]
pub(crate) mod loopback;
pub mod policy;
pub mod projection;
pub mod repository_address;
pub(crate) mod run;
pub(crate) mod sent;
pub mod setup;
pub mod signer;
pub mod store;
pub mod target;
pub mod tools;
pub(crate) mod tree;
pub mod workflow;
pub(crate) mod worktree;
