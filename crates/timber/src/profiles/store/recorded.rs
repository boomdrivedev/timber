//! The store a version's record names, opened where a reader reads the
//! version and a later claim about it is attached
//! (a-published-version-stays-where-it-was-published): the record keeps
//! the store as [`super::named`] wrote it, `registry <host>/<root>` or
//! `layout <path>`, and each is bound as `[store]` binds that key, for the
//! checkout's repository, opened and never made. The core names the
//! binding's own store [`BOUND`], for a version no record names, and the
//! opener opens it as the binding bound it. Opened for its cache, as the
//! carry after a move opens the store a record names, a registry is bound
//! for the build profile's cache repository as well, and nothing is put
//! there (a-published-version-stays-where-it-was-published,
//! each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).

use std::path::Path;

use timber_seams::{RepositoryName, Seam, SeamError, SeamResult, Source, Store, Stores, BOUND};

use super::layout::Layout;
use super::registry::Registry;
use crate::bindings::Table;
use crate::profiles;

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
        self.opened(store, None)
    }

    /// The store `store` names as [`Recorded::open`] opens it, a registry
    /// and the binding's own bound for the build profile's cache
    /// repository, putting nothing there; a layout holds every name as
    /// written.
    fn cache_of(&self, store: &Source) -> SeamResult<Box<dyn Store>> {
        self.opened(store, Some(profiles::build::name()))
    }
}

impl Recorded {
    /// The store `store` names, bound for the build profile `build` where
    /// one is given.
    fn opened(&self, store: &Source, build: Option<&str>) -> SeamResult<Box<dyn Store>> {
        let text = store.profile.as_str();
        if let (Seam::Store, BOUND, Some(own)) = (store.seam, text, &self.own) {
            let table = own.as_ref().map_err(Clone::clone)?;
            return super::bind_for(table, false, build, false, self.repository.clone());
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
                let registry = registry.for_repository(self.repository.clone());
                Ok(Box::new(match build {
                    Some(build) => registry.bound_for(build, false),
                    None => registry,
                }))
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

    /// A record names `registry localhost:<port>/r1`, the checkout is
    /// `Acme/Site` and the build profile `moon`: opened for its cache, a
    /// cache entry's name is resolved in `r1/acme/site/cache/moon`, and
    /// no repository is made there.
    #[test]
    fn a_recorded_registry_opened_for_its_cache_resolves_in_its_cache_repository() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let store = Recorded::new(acme_site())
            .cache_of(&named(&format!("registry {}", stub.repository("r1"))))
            .unwrap();
        assert!(matches!(
            store.resolve(&Name::new("cache/b7e1")),
            Err(SeamError::Absent(_))
        ));
        let asked = stub.asked();
        assert!(
            asked
                .iter()
                .any(|a| a.path == "/v2/r1/acme/site/cache/moon/manifests/b7e1"),
            "the entry's name was not resolved in the cache repository: {asked:?}"
        );
        for asked in &asked {
            assert!(
                asked.method == "GET" || asked.method == "HEAD",
                "the open for the cache wrote: {asked:?}"
            );
            assert!(
                asked
                    .repository()
                    .is_some_and(|r| r.starts_with("r1/acme/site")),
                "{asked:?}"
            );
        }
        assert!(stub.repositories().is_empty(), "a repository was made");
    }

    /// A record names the store `tape /dev/st0`: opened for its cache, it
    /// is unreadable naming it, and no other store is asked.
    #[test]
    fn a_record_of_no_form_opened_for_its_cache_is_unreadable() {
        let not = Recorded::new(acme_site())
            .cache_of(&named("tape /dev/st0"))
            .err()
            .expect("tape /dev/st0 opened");
        assert!(matches!(not, SeamError::Unreadable(_)), "{not:?}");
        assert!(said(not).contains("tape /dev/st0"));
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
