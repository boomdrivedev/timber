//! The store a version's record names, opened where a reader reads the
//! version and a later claim about it is attached
//! (a-published-version-stays-where-it-was-published): the record keeps
//! the store as [`super::named`] wrote it, `registry <host>/<root>` or
//! `layout <path>`, and each is bound as `[store]` binds that key, for the
//! checkout's repository, or for the one that a bump's commit names,
//! opened and never made. The core names the
//! binding's own store [`BOUND`], for a version no record names, and the
//! opener opens it as the binding bound it.

use std::path::Path;

use timber_seams::{RepositoryName, Seam, SeamError, SeamResult, Source, Store, Stores, BOUND};

use super::layout::Layout;
use super::registry::Registry;
use super::End;
use crate::bindings::Table;

/// The opener of each store a record names, for the repository the
/// checkout is of as the binding answered it, its absent or unreadable
/// answer kept as a registry bound for it keeps it
/// (one-serving-process-answers-a-host).
#[derive(Clone)]
pub struct Recorded {
    repository: SeamResult<RepositoryName>,
    own: Option<Result<Table, SeamError>>,
    end: End,
}

impl Recorded {
    /// The opener for `repository`, the checkout's as its binding
    /// answered it, binding no store of its own.
    pub fn new(repository: SeamResult<RepositoryName>) -> Recorded {
        Recorded {
            repository,
            own: None,
            end: End::default(),
        }
    }

    /// The opener of stores whose every read is over by `end`.
    pub fn ending(self, end: End) -> Recorded {
        Recorded { end, ..self }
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

impl Recorded {
    /// `registry <host>/<root>`, the registry and root it names, bound
    /// for `repository`, which no binding makes; `layout <path>`, the
    /// layout at the path, opened and never made, so one that is not
    /// there is unreadable naming it; [`BOUND`], the binding's own store,
    /// opened and never made, where the opener binds one; and any other
    /// text unreadable naming it, no other store asked.
    fn bound_for(
        &self,
        store: &Source,
        repository: SeamResult<RepositoryName>,
    ) -> SeamResult<Box<dyn Store>> {
        let text = store.profile.as_str();
        if let (Seam::Store, BOUND, Some(own)) = (store.seam, text, &self.own) {
            let table = own.as_ref().map_err(Clone::clone)?;
            return super::opened(table, repository, self.end);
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
                Ok(Box::new(
                    registry.for_repository(repository).ending(self.end),
                ))
            }
            Some(("layout", at)) if Path::new(at).is_absolute() => {
                Ok(Box::new(Layout::open(at)?.ending(self.end)))
            }
            Some(("layout", at)) => Err(other(format!(
                "{at} is no absolute path, as a record names a layout"
            ))),
            _ => Err(other(
                "a record names its store as registry <host>/<root> or layout <path>".into(),
            )),
        }
    }
}

impl Stores for Recorded {
    fn open(&self, store: &Source) -> SeamResult<Box<dyn Store>> {
        self.bound_for(store, self.repository.clone())
    }

    fn open_for(&self, store: &Source, repository: &RepositoryName) -> SeamResult<Box<dyn Store>> {
        self.bound_for(store, Ok(repository.clone()))
    }
}

#[cfg(test)]
mod tests {
    use timber_seams::{ComponentName, Held, IndexMeta, Manifest, Name, Version};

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
    fn a_store_opened_for_another_repository_reads_that_repositorys_version() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let root = stub.repository("acme");
        let tools = RepositoryName {
            owner: "acme".into(),
            name: "tools".into(),
        };
        let theirs = Registry::new(&root)
            .unwrap()
            .for_repository(Ok(tools.clone()));
        let lint = IndexMeta::new(ComponentName::new("lint"), Version::new("0.2.0"), vec![]);
        let manifest = Manifest::Index(lint.unwrap());
        let index = theirs.put_artifact(&manifest).unwrap().digest;
        let name = Name::new("lint:lint-v0.2.0");
        theirs.name(&name, &index, None).unwrap();

        let before = stub.asked().len();
        let store = Recorded::new(acme_site())
            .open_for(&named(&format!("registry {root}")), &tools)
            .unwrap();
        assert_eq!(store.resolve(&name), Ok(index.clone()));
        assert_eq!(store.read(&index), Ok(Held::Manifest(manifest)));
        // The store asks once whether the repository moved, in its own.
        let mut asked = stub.asked().split_off(before);
        asked.retain(|asked| asked.path != "/v2/acme/acme/tools/manifests/moved");
        assert!(!asked.is_empty(), "the store asked the registry nothing");
        for asked in asked {
            assert_eq!(
                asked.repository(),
                Some("acme/acme/tools/lint"),
                "{asked:?}"
            );
            assert!(
                ["GET", "HEAD"].contains(&asked.method.as_str()),
                "{asked:?}"
            );
        }
    }

    /// A store of each kind, the binding's own among them, opened with an
    /// end that is over reads nothing, and a registry is asked nothing.
    #[test]
    fn a_store_whose_end_is_over_reads_nothing() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let dir = tempfile::tempdir().unwrap();
        let at = dir.path().join("layout");
        let digest = Layout::create(&at)
            .unwrap()
            .put_bytes(b"the site")
            .unwrap()
            .digest;
        let own = Table::given(
            Path::new("bindings.toml"),
            "store",
            "layout",
            at.to_str().unwrap().into(),
        );
        let stores = Recorded::new(acme_site()).binding(Ok(own));
        let over = stores.clone().ending(End::after(Default::default()));
        let layout = format!("layout {}", at.display());
        let registry = format!("registry {}", stub.repository("r1"));
        for name in [layout.as_str(), BOUND, registry.as_str()] {
            let read = over.open(&named(name)).unwrap().read(&digest);
            let Err(SeamError::Unreadable(not)) = read else {
                panic!("{name} answered {read:?}")
            };
            let words = not.said.unwrap();
            assert!(words.contains("its time was over"), "{words}");
        }
        assert!(stub.asked().is_empty());
        let within = stores.ending(End::after(std::time::Duration::from_secs(60)));
        let held = Ok(Held::Bytes(b"the site".to_vec()));
        assert_eq!(within.open(&named(&layout)).unwrap().read(&digest), held);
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
