//! The store a version's record names, opened where a reader reads the
//! version and a later claim about it is attached
//! (a-published-version-stays-where-it-was-published): the record keeps
//! the store as [`super::named`] wrote it, `registry <host>/<root>` or
//! `layout <path>`, and each is bound as `[store]` binds that key, for the
//! checkout's repository, or for the one that a bump's commit names,
//! opened and never made. The core names the
//! binding's own store [`BOUND`], for a version no record names, and the
//! opener opens it as the binding bound it. Opened for its cache, as the
//! carry after a move opens the store a record names, a registry is bound
//! for the build profile's cache repository as well, and nothing is put
//! there (a-published-version-stays-where-it-was-published,
//! each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).
//! Each registry it opens, for its cache or not, the binding's own among
//! them, signs in as the binding does: as the job or the attached host at
//! the cloud's own registry's host, and through the host's Docker configuration at every
//! other (docker-credential-timber-signs-in-to-the-clouds-registry).

use std::path::Path;

use timber_seams::{RepositoryName, Seam, SeamError, SeamResult, Source, Store, Stores, BOUND};

use super::layout::Layout;
use super::registry::Registry;
use super::{End, SignIn};
use crate::bindings::Table;
use crate::profiles;

/// The opener of each store a record names, for the repository the
/// checkout is of as the binding answered it, its absent or unreadable
/// answer kept as a registry bound for it keeps it
/// (one-serving-process-answers-a-host), and the sign-in each registry
/// it opens signs in with.
#[derive(Clone)]
pub struct Recorded {
    repository: SeamResult<RepositoryName>,
    own: Option<Result<Table, SeamError>>,
    sign_in: SignIn,
    end: End,
}

impl Recorded {
    /// The opener for `repository`, the checkout's as its binding
    /// answered it, binding no store of its own.
    pub fn new(repository: SeamResult<RepositoryName>) -> Recorded {
        Recorded {
            repository,
            own: None,
            sign_in: SignIn::default(),
            end: End::default(),
        }
    }

    /// The opener signing in each registry it opens, the binding's own
    /// and each a record names, as `sign_in` says.
    pub fn signing_in(self, sign_in: SignIn) -> Recorded {
        Recorded { sign_in, ..self }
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
    /// for `repository`, and for the build profile `build` where one is
    /// given, which no binding makes; `layout <path>`, the
    /// layout at the path, opened and never made, so one that is not
    /// there is unreadable naming it; [`BOUND`], the binding's own store,
    /// opened and never made, where the opener binds one; and any other
    /// text unreadable naming it, no other store asked.
    fn bound_for(
        &self,
        store: &Source,
        repository: SeamResult<RepositoryName>,
        build: Option<&str>,
    ) -> SeamResult<Box<dyn Store>> {
        let text = store.profile.as_str();
        if let (Seam::Store, BOUND, Some(own)) = (store.seam, text, &self.own) {
            let table = own.as_ref().map_err(Clone::clone)?;
            return super::opened(table, build, repository, &self.sign_in, self.end);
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
                let registry = registry
                    .for_repository(repository)
                    .signing_in(&self.sign_in)
                    .ending(self.end);
                Ok(Box::new(registry.bound_for_any(build, false)?))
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
        self.bound_for(store, self.repository.clone(), None)
    }

    fn open_for(&self, store: &Source, repository: &RepositoryName) -> SeamResult<Box<dyn Store>> {
        self.bound_for(store, Ok(repository.clone()), None)
    }

    /// The store `store` names as [`Recorded::open`] opens it, a registry
    /// and the binding's own bound for the build profile's cache
    /// repository, putting nothing there; a layout holds every name as
    /// written.
    fn cache_of(&self, store: &Source) -> SeamResult<Box<dyn Store>> {
        self.bound_for(
            store,
            self.repository.clone(),
            Some(profiles::build::name()),
        )
    }
}

#[cfg(test)]
mod tests {
    use timber_seams::{ComponentName, Held, IndexMeta, Manifest, Name, Version};

    use super::super::registry::stand_ins::{audiences, basic, passwords, realm, signed_in};
    use super::super::registry::stub::{Asks, Behaviour, Stub};
    use super::super::registry::under_docker_config;
    use super::*;
    use crate::profiles::drive_store::drive::job::stand_ins::token_endpoint;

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

    /// A stub that asks a `Bearer` token of the realm served at `realm`.
    fn asking(realm: u16) -> Stub {
        Stub::start(
            Behaviour {
                asks: Some(Asks::TokenOf(realm)),
                ..Behaviour::default()
            },
            &[],
        )
    }

    /// A registry a record names at the hosted host and the binding's own
    /// store there, each opened by `open`, read `name` with the job's
    /// identity token, asked once for each of `repositories`, and send no
    /// password the Docker configuration holds for that host.
    fn signs_in_as_the_job(
        open: impl Fn(&Recorded, &Source) -> SeamResult<Box<dyn Store>>,
        name: &str,
        repositories: &[&str],
    ) {
        let (cloud, asked) = realm();
        let stub = asking(cloud);
        let endpoint = token_endpoint();
        let sign_in = signed_in(&endpoint, cloud, &stub);
        let login = passwords(&[&stub]);
        let own = Table::given(
            Path::new("/config/timber/config.toml"),
            "store",
            "registry",
            stub.repository("r1").into(),
        );
        let opener = Recorded::new(acme_site())
            .binding(Ok(own))
            .signing_in(sign_in);
        for store in [
            named(&format!("registry {}", stub.repository("r1"))),
            named(BOUND),
        ] {
            let store = open(&opener, &store).unwrap();
            let read = under_docker_config(login.path(), || store.resolve(&Name::new(name)));
            assert!(matches!(read, Err(SeamError::Absent(_))), "{read:?}");
        }

        let realmed = asked.lock().unwrap().clone();
        let scopes: Vec<_> = realmed.iter().map(|ask| ask.field("scope")).collect();
        let each: Vec<_> = repositories
            .iter()
            .map(|r| Some(format!("repository:{r}:pull")))
            .collect();
        assert_eq!(scopes, [each.clone(), each].concat(), "{realmed:#?}");
        for (n, ask) in realmed.iter().enumerate() {
            assert_eq!(ask.method, "POST", "{ask:?}");
            assert_eq!(ask.field("grant_type").as_deref(), Some("refresh_token"));
            assert_eq!(ask.field("refresh_token"), Some(format!("id-{}", n + 1)));
        }
        assert_eq!(
            audiences(&endpoint),
            vec![format!("http://127.0.0.1:{cloud}"); realmed.len()]
        );
        let sent = stub.asked();
        assert!(
            sent.iter().all(|a| !a
                .authorization
                .as_deref()
                .is_some_and(|g| g.starts_with("Basic "))),
            "a password was sent: {sent:#?}"
        );
    }

    #[test]
    fn a_recorded_registry_at_the_hosted_host_signs_in_as_the_job() {
        signs_in_as_the_job(
            |opener, store| opener.open(store),
            "v0.1.0",
            &["r1/acme/site"],
        );
    }

    #[test]
    fn a_recorded_registry_opened_for_its_cache_at_the_hosted_host_signs_in_as_the_job() {
        signs_in_as_the_job(
            |opener, store| opener.cache_of(store),
            "cache/b7e1",
            &["r1/acme/site", "r1/acme/site/cache/moon"],
        );
    }

    // Requirement: A record's store keeps its sign-in and its end together

    #[test]
    fn a_store_opened_with_a_sign_in_and_an_end_keeps_both() {
        for over in [false, true] {
            let (cloud, asked) = realm();
            let stub = asking(cloud);
            let endpoint = token_endpoint();
            let own = Table::given(
                Path::new("/config/timber/config.toml"),
                "store",
                "registry",
                stub.repository("r1").into(),
            );
            let limit = std::time::Duration::from_secs(if over { 0 } else { 60 });
            let opener = Recorded::new(acme_site())
                .binding(Ok(own))
                .signing_in(signed_in(&endpoint, cloud, &stub))
                .ending(End::after(limit));
            let recorded = format!("registry {}", stub.repository("r1"));
            for (n, store) in [BOUND, recorded.as_str()].into_iter().enumerate() {
                // A read of a Docker configuration fails this test by
                // itself, since it names none.
                let read = opener
                    .open(&named(store))
                    .unwrap()
                    .resolve(&Name::new("v0.1.0"));
                if over {
                    let Err(SeamError::Unreadable(not)) = read else {
                        panic!("{store} answered {read:?} past its end")
                    };
                    let words = not.said.unwrap();
                    assert!(words.contains("its time was over"), "{words}");
                } else {
                    assert!(matches!(read, Err(SeamError::Absent(_))), "{read:?}");
                    let token = asked.lock().unwrap()[n].field("refresh_token");
                    assert_eq!(token, Some(format!("id-{}", n + 1)));
                }
            }
            let count = if over { 0 } else { 2 };
            assert_eq!(audiences(&endpoint).len(), count);
            assert_eq!(asked.lock().unwrap().len(), count);
            assert_eq!(stub.asked().is_empty(), over);
        }
    }

    #[test]
    fn a_recorded_registry_at_another_host_signs_in_as_before() {
        let (cloud, at_cloud) = realm();
        let hosted = asking(cloud);
        let (other_realm, asked) = realm();
        let other = asking(other_realm);
        let endpoint = token_endpoint();
        let sign_in = signed_in(&endpoint, cloud, &hosted);
        let login = passwords(&[&hosted, &other]);
        let store = Recorded::new(acme_site())
            .signing_in(sign_in)
            .open(&named(&format!("registry {}", other.repository("r1"))))
            .unwrap();
        let read = under_docker_config(login.path(), || store.resolve(&Name::new("v0.1.0")));
        assert!(matches!(read, Err(SeamError::Absent(_))), "{read:?}");

        let realmed = asked.lock().unwrap().clone();
        assert_eq!(realmed.len(), 1, "{realmed:#?}");
        assert_eq!(realmed[0].method, "GET");
        assert_eq!(
            realmed[0].authorization.as_deref(),
            Some(format!("Basic {}", basic()).as_str())
        );
        assert!(
            audiences(&endpoint).is_empty(),
            "an identity token was asked"
        );
        assert!(at_cloud.lock().unwrap().is_empty());
    }
}
