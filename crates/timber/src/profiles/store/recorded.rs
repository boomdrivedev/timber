//! The store a version's record names, opened where a reader reads the
//! version and a later claim about it is attached
//! (a-published-version-stays-where-it-was-published): the record keeps
//! the store as [`super::named`] wrote it, `registry <host>/<root>` or
//! `layout <path>`, and each is bound as `[store]` binds that key, for the
//! checkout's repository, opened and never made. The core names the
//! binding's own store [`BOUND`], for a version no record names, and the
//! opener opens it as the binding bound it.

use std::path::Path;

use timber_seams::{RepositoryName, Seam, SeamError, SeamResult, Source, Store, Stores, BOUND};

use super::layout::Layout;
use super::registry::Registry;
use crate::bindings::Table;

/// The opener of each store a record names, for the repository the
/// checkout is of as the binding answered it, its absent or unreadable
/// answer kept as a registry bound for it keeps it
/// (one-serving-process-answers-a-host).
#[derive(Clone)]
pub struct Recorded {
    repository: SeamResult<RepositoryName>,
    own: Option<Result<Table, SeamError>>,
}

impl Recorded {
    /// The opener for `repository`, the checkout's as its binding
    /// answered it, binding no store of its own.
    pub fn new(repository: SeamResult<RepositoryName>) -> Recorded {
        Recorded {
            repository,
            own: None,
        }
    }

    /// The opener opening [`BOUND`] as the binding's own store, `own`:
    /// the `[store]` table it binds, opened and never made, or the answer
    /// every act of a binding that binds none answers.
    pub fn binding(self, own: Result<Table, SeamError>) -> Recorded {
        Recorded {
            own: Some(own),
            ..self
        }
    }
}

impl Stores for Recorded {
    /// `registry <host>/<root>`, the registry and root it names, bound
    /// for the repository, which no binding makes; `layout <path>`, the
    /// layout at the path, opened and never made, so one that is not
    /// there is unreadable naming it; [`BOUND`], the binding's own store,
    /// opened and never made, where the opener binds one; and any other
    /// text unreadable naming it, no other store asked.
    fn open(&self, store: &Source) -> SeamResult<Box<dyn Store>> {
        let text = store.profile.as_str();
        if let (Seam::Store, BOUND, Some(own)) = (store.seam, text, &self.own) {
            let table = own.as_ref().map_err(Clone::clone)?;
            return super::bind(table, false, self.repository.clone());
        }
        let other = |said: String| {
            SeamError::unreadable(
                &Source::new(Seam::Store, "recorded"),
                format!("the store {text}, as a version's record names it"),
                Some(said),
            )
        };
        if store.seam != Seam::Store {
            return Err(other(format!(
                "the record names the {}, which is no store",
                store.seam
            )));
        }
        match text.split_once(' ') {
            Some(("registry", at)) => {
                let registry = Registry::new(at).map_err(|not| match not {
                    SeamError::Refused(r) => other(r.said.unwrap_or_else(|| r.why.to_string())),
                    not => not,
                })?;
                Ok(Box::new(registry.for_repository(self.repository.clone())))
            }
            Some(("layout", at)) if Path::new(at).is_absolute() => Ok(Box::new(Layout::open(at)?)),
            Some(("layout", at)) => Err(other(format!(
                "{at} is no absolute path, as a record names a layout"
            ))),
            _ => Err(other(
                "a record names its store as registry <host>/<root> or layout <path>".into(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use timber_seams::Name;

    use super::super::registry::stub::{Behaviour, Stub};
    use super::*;

    fn acme_site() -> SeamResult<RepositoryName> {
        Ok(RepositoryName {
            owner: "Acme".into(),
            name: "Site".into(),
        })
    }

    fn named(text: &str) -> Source {
        Source::new(Seam::Store, text)
    }

    fn said(not: SeamError) -> String {
        format!("{not}")
    }

    #[test]
    fn a_recorded_registry_is_read_under_its_root_for_the_checkouts_repository() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let store = Recorded::new(acme_site())
            .open(&named(&format!("registry {}", stub.repository("r1"))))
            .unwrap();
        assert!(matches!(
            store.resolve(&Name::new("v0.1.0")),
            Err(SeamError::Absent(_))
        ));
        let asked = stub.asked();
        assert!(!asked.is_empty(), "the store asked the registry nothing");
        for asked in asked {
            assert_eq!(asked.repository(), Some("r1/acme/site"), "{asked:?}");
        }
        assert!(stub.repositories().is_empty(), "a repository was made");
    }

    #[test]
    fn a_recorded_layout_that_is_not_there_is_unreadable_naming_it_and_made_nowhere() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("srv/timber");
        let text = format!("layout {}", path.display());
        let not = Recorded::new(acme_site())
            .open(&named(&text))
            .err()
            .expect("no layout is there");
        assert!(matches!(not, SeamError::Unreadable(_)), "{not:?}");
        assert!(
            said(not).contains(&path.display().to_string()),
            "the answer names no {}",
            path.display()
        );
        assert!(!path.exists(), "the open made {}", path.display());
    }

    #[test]
    fn a_store_of_no_form_is_unreadable_naming_it() {
        for text in [
            "tape /dev/st0",
            "registry, ghcr.io/acme/app",
            "layout srv/timber",
        ] {
            let not = Recorded::new(acme_site())
                .open(&named(text))
                .err()
                .unwrap_or_else(|| panic!("{text} opened"));
            assert!(matches!(not, SeamError::Unreadable(_)), "{text}: {not:?}");
            assert!(said(not).contains(text), "the answer names no {text}");
        }
    }
}
