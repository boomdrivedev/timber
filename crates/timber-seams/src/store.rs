//! The store: bytes held by their digest, attestations beside them,
//! names moved only from where they are expected, the versions a name of
//! an ecosystem is held at, and the cache entries it holds, listed with
//! when each was pushed and removed one by one
//! (an-artifacts-name-points-at-its-versions-index,
//! prune-removes-each-cache-entry-once-its-keeping-time-has-passed).

use serde::{Deserialize, Serialize};

use crate::{
    BuildId, Digest, Ecosystem, EcosystemName, Envelope, Held, Manifest, Name, RepositoryName,
    SeamResult, Source, Version,
};

/// What a put answers: the digest the store holds what it was given
/// under, and whether it held it already.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Put {
    pub digest: Digest,
    pub held_already: bool,
}

/// A cache entry the store holds: the digest its name is at, and when
/// it was pushed, in seconds since the Unix epoch; `None` where the
/// store holds no moment for it
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pushed {
    pub digest: Digest,
    pub at: Option<u64>,
}

/// A store holds bytes by digest, never alters them, and answers the
/// same bytes for the same digest for as long as it holds them.
pub trait Store {
    /// `bytes` held under their digest. The same bytes put twice are
    /// held once, and the second put answers that they were held
    /// already.
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put>;

    /// An artifact's manifest, or an index's, held under the digest the
    /// store names it by thereafter.
    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put>;

    /// `manifest`, read from a store that holds it under `digest`, held
    /// here under that digest: in a form the store writes or reads whose
    /// bytes have it, answered as [`Store::put_artifact`] answers. Where
    /// no such form has it, refused naming both digests, with nothing
    /// written (bytes-are-written-only-under-their-own-digest). It has no
    /// default, so a store that passes its operations on to another passes
    /// this one on too.
    fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put>;

    /// `attestation` held beside `subject`, readable by
    /// [`Store::claims_of`], answering the attestation's own digest;
    /// absent when the subject is not held, since an attestation is
    /// never kept where its digest is not
    /// (an-attestation-is-kept-only-beside-its-digest).
    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put>;

    /// Every attestation attached to `digest`, as attached; absent when
    /// the digest is not held.
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>>;

    /// `name` moved to `to` from `expected`, the digest it is expected
    /// to be at, or from nothing, which makes it; refused
    /// [`Why::NameAt`](crate::Why::NameAt) naming where it is otherwise,
    /// and the name does not move. A name under `cache/` made again at the
    /// digest it is at, with that digest expected, stays there and takes the
    /// moment of this make as its push moment, so its keeping time starts
    /// again; no other name of the store changes.
    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()>;

    /// Whether the store can hold `name`, asked of the name alone, with no
    /// request and nothing written: refused in the words of the refusal that
    /// [`Store::name`] gives it, such as one longer than a tag. A store that
    /// holds every name keeps this default.
    fn takes_name(&self, name: &Name) -> SeamResult<()> {
        let _ = name;
        Ok(())
    }

    /// The digest `name` names; absent when it names nothing.
    fn resolve(&self, name: &Name) -> SeamResult<Digest>;

    /// What `digest` holds, its bytes or its manifest; absent when the
    /// digest is not held.
    fn read(&self, digest: &Digest) -> SeamResult<Held>;

    /// The exact bytes held under `digest`, of a manifest as of a blob, so
    /// whoever is given them can compute it: an annotation that this timber
    /// does not know is among them. Absent when the digest is not held, and
    /// refused naming both digests where the bytes held have another
    /// (bytes-are-written-only-under-their-own-digest). It has no default,
    /// as [`Store::put_copy`] has none.
    fn bytes_of(&self, digest: &Digest) -> SeamResult<Vec<u8>>;

    /// The versions the store names `name` of `ecosystem` at, every
    /// [`artifact_name`](crate::artifact_name) of the two it holds, in no
    /// order the core relies on; the empty list where it holds none, and
    /// unreadable only where the listing cannot be read, never an empty
    /// list for a read that failed
    /// (absent-refused-and-unreadable-are-three-answers,
    /// an-artifacts-name-points-at-its-versions-index).
    fn versions(&self, ecosystem: &Ecosystem, name: &EcosystemName) -> SeamResult<Vec<Version>>;

    /// Every cache entry the store holds for the repository and the build
    /// profile it is bound for, each by its build identity, in no order
    /// the core relies on; and beside them each signed result of the
    /// repository, whatever build profile made it, as `runs/sha256-<hex>`,
    /// what its [`result_name`](crate::result_name) holds after `cache/`.
    /// An entry the store cannot read is answered on its own; the empty list where it holds none, and unreadable only where
    /// the listing cannot be read
    /// (absent-refused-and-unreadable-are-three-answers,
    /// prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    fn cache_entries(&self) -> SeamResult<Vec<(BuildId, SeamResult<Pushed>)>>;

    /// The cache entry of `build`, or the signed result listed as
    /// `runs/sha256-<hex>`, removed as it was `listed`: only where its name,
    /// read right before the removal, is at the digest listed and has the
    /// push moment listed. Refused [`Why::NameAt`](crate::Why::NameAt) naming
    /// where it is otherwise, or
    /// [`Why::PushedAgain`](crate::Why::PushedAgain) naming the other moment
    /// that it has at that digest, and nothing removed; absent where the
    /// store names no entry for it
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    /// No other name, and no bytes another name reaches, are removed.
    fn remove_cache_entry(&self, build: &BuildId, listed: &Pushed) -> SeamResult<()>;
}

/// The opener of the store a version's record names, which every reader
/// of a version reads it in and every later claim about it is attached
/// in, whatever the command binds for writing
/// (a-published-version-stays-where-it-was-published).
pub trait Stores {
    /// The store `store` names, as the record keeps it, bound as the
    /// host binds a store of that kind, for the checkout's repository and
    /// making nothing; unreadable naming it where it names no store this
    /// opener binds.
    fn open(&self, store: &Source) -> SeamResult<Box<dyn Store>>;

    /// The store `store` names, as [`Stores::open`] opens it, bound for
    /// the build profile's cache repository, so a cache entry's name is
    /// read there; the carry after a move reads it and writes nothing in
    /// it (52, 135, a-published-version-stays-where-it-was-published,
    /// each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).
    fn cache_of(&self, store: &Source) -> SeamResult<Box<dyn Store>>;

    /// The store `store` names, opened as [`Stores::open`] opens it but
    /// for `repository` in place of the checkout's own, so a version of
    /// another repository is read where that one put it
    /// (each-version-carries-the-path-of-what-caused-it).
    fn open_for(&self, store: &Source, repository: &RepositoryName) -> SeamResult<Box<dyn Store>>;
}

#[cfg(test)]
mod tests {
    use crate::{result_name, Digest, Name};

    #[test]
    fn a_signed_results_name_holds_its_whole_digest() {
        let hex = "a".repeat(64);
        let digest = Digest::parse(&format!("sha256:{hex}")).unwrap();
        assert_eq!(
            result_name(&digest),
            Name::new(format!("cache/runs/sha256-{hex}"))
        );
    }
}
