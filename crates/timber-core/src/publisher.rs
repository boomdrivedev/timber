//! The repository and the component that published a version, as a consumer's
//! layout reads the version's claims for them
//! (each-claim-that-timber-signs-names-its-repository-and-its-component): the
//! owner and name that the version's index gives, which name no host, and the
//! index's component. The address of the first claim counted gives the host,
//! and every claim counted after it names the same one, which is all that an
//! index that names no repository holds them to. The consumer's own
//! repository is asked nothing. A public package has no publisher among the
//! repositories that sign with timber, and its claims are held to none.

use std::cell::{OnceCell, RefCell};

use timber_seams::{
    Address, ComponentName, Digest, Envelope, Held, Manifest, RepositoryName, Seam, SeamError,
    SeamResult, Seams, SignedAs, Source, BOUND,
};

use crate::names::{self, ReadFor, Repository};

/// Who published the version whose index is `index`, read from the store the
/// first time that a claim needs it, and once.
pub struct Publisher<'a> {
    seams: &'a Seams,
    index: Digest,
    of: OnceCell<Of>,
    address: RefCell<OneAddress>,
}

/// What a version's index says of its publisher.
enum Of {
    Index {
        repository: Option<RepositoryName>,
        component: ComponentName,
    },
    /// A public package's, which has none to be held to.
    NoOne,
}

/// The one address that the claims counted name.
#[derive(Default)]
struct OneAddress {
    /// That of the claims counted so far.
    counted: Option<Address>,
    /// That of the claim being judged, and of what is asked beside it.
    asked: Option<Address>,
}

impl<'a> Publisher<'a> {
    /// The publisher of the version whose index is `index`.
    pub fn of(seams: &'a Seams, index: &Digest) -> Publisher<'a> {
        Publisher {
            seams,
            index: index.clone(),
            of: OnceCell::new(),
            address: RefCell::default(),
        }
    }

    /// That of the public package whose artifact is `package`: its claims are
    /// held to no repository.
    pub fn of_no_one(seams: &'a Seams, package: &Digest) -> Publisher<'a> {
        Publisher {
            of: OnceCell::from(Of::NoOne),
            ..Publisher::of(seams, package)
        }
    }

    /// What a claim of the version is read for.
    pub(crate) fn read_for(&self) -> SeamResult<ReadFor<'_>> {
        Ok(ReadFor {
            repository: self,
            component: match self.said()? {
                Of::Index { component, .. } => Some(component),
                Of::NoOne => None,
            },
        })
    }

    /// The next claim is judged: the address of one that did not count is
    /// dropped.
    pub(crate) fn next(&self) {
        self.address.borrow_mut().asked = None;
    }

    /// The claim being judged counts, so each later one names its address.
    pub(crate) fn counted(&self) {
        let mut address = self.address.borrow_mut();
        if let Some(asked) = address.asked.take() {
            address.counted = Some(asked);
        }
    }

    fn said(&self) -> SeamResult<&Of> {
        if let Some(of) = self.of.get() {
            return Ok(of);
        }
        let Held::Manifest(Manifest::Index(meta)) = self.seams.store.read(&self.index)? else {
            return Err(SeamError::unreadable(
                &Source::new(Seam::Store, BOUND),
                format!("{} as an index", self.index),
                Some(format!("{} holds no index", self.index)),
            ));
        };
        let of = Of::Index {
            repository: meta.repository().cloned(),
            component: meta.component().clone(),
        };
        Ok(self.of.get_or_init(|| of))
    }
}

impl Repository for Publisher<'_> {
    fn called(&self) -> SeamResult<String> {
        let address = self.address.borrow();
        if let Some(counted) = address.counted.as_ref().or(address.asked.as_ref()) {
            return Ok(counted.to_string());
        }
        Ok(match self.said()? {
            Of::Index {
                repository: Some(of),
                ..
            } => of.to_string(),
            _ => "a repository that the version's index does not name".into(),
        })
    }

    fn has(&self, named: &Address) -> SeamResult<bool> {
        let of = match self.said()? {
            Of::NoOne => return Ok(true),
            Of::Index { repository, .. } => repository,
        };
        if of.as_ref().is_some_and(|of| !named.ends_in(of)) {
            return Ok(false);
        }
        let mut address = self.address.borrow_mut();
        let one = address.counted.as_ref().or(address.asked.as_ref());
        let is_it = one.is_none_or(|one| one == named);
        if address.counted.is_none() && address.asked.is_none() {
            address.asked = Some(named.clone());
        }
        Ok(is_it)
    }

    /// One address in all that is read of a version, so a result names the
    /// same as the version's own claims.
    fn has_result(&self, named: &Address) -> SeamResult<bool> {
        self.has(named)
    }

    fn has_none(&self) -> SeamResult<bool> {
        Ok(match self.said()? {
            Of::Index { repository, .. } => repository.is_none(),
            Of::NoOne => true,
        })
    }

    fn signed_here(&self, result: &Envelope, signed_as: SignedAs) -> SeamResult<bool> {
        names::signed_here(self.seams, result, signed_as)
    }
}
