//! The place of a deploy that a host runs: the host `timber init` runs on.
//! Each sign-in, and the address that it opens, are kept in weir's store,
//! the macOS keychain or a Linux user's `systemd-creds`, as secrets of the
//! tool `timber` in timber's state folder
//! (a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec).
//! The address is no secret: it is kept there so that what an apply trusts
//! is no file that a checkout's script can write.

use std::future::Future;
use std::io;
use std::path::PathBuf;
use std::pin::Pin;
use std::thread;

use timber_seams::{RepositoryName, Seam, SeamError, SeamResult, Source};
use weir_attach::{keep_secret_and_read_back, KeyError, Secret, SecretName, SecretStore};
use weir_bounded::Halt;

use super::{weir_address, weir_sign_in, Hidden, Local, TOOL};

/// What a store of secrets answers an act with, once it is awaited.
pub(crate) type Asked<'a, T> = Pin<Box<dyn Future<Output = Result<T, KeyError>> + Send + 'a>>;

/// The failure of an act on a store of secrets that could not be begun.
fn unbegun(error: io::Error) -> KeyError {
    KeyError::Store {
        run: "the act on the key store".into(),
        why: format!("could not be begun: {error}"),
    }
}

/// What `asked` of a store of secrets answers, awaited on this thread, which
/// is no runtime's.
pub(crate) fn awaited<T>(asked: impl Future<Output = Result<T, KeyError>>) -> Result<T, KeyError> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(unbegun)?
        .block_on(asked)
}

/// What `asked` of a store of secrets answers, waited for here. What asks is
/// synchronous and can stand on a runtime's own thread, which may not wait on
/// a runtime, so it is awaited on a thread of its own.
pub(crate) fn waited<T: Send>(
    asked: impl Future<Output = Result<T, KeyError>> + Send,
) -> Result<T, KeyError> {
    thread::scope(|scope| {
        thread::Builder::new()
            .name("key-store".into())
            .spawn_scoped(scope, || awaited(asked))
            .map_err(unbegun)?
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

/// This host's own store of secrets, opened at each act, so a run that
/// keeps nothing there reaches none. A unit test's is in memory, whatever
/// binds it, so no unit test reaches the store of the computer it runs on.
pub struct OwnStore;

/// This host's store for one act, and the children through which it runs the
/// system's program (each-process-a-tool-starts-goes-through-weir-residents-child-call).
/// Their records lie in a folder of the act's own, which goes with it: another
/// act of this process, at the same moment, owns its children alone.
#[cfg(not(test))]
struct Opened {
    store: Box<dyn SecretStore>,
    tasks: weir_resident::tasks::Tasks,
    _records: tempfile::TempDir,
}

#[cfg(not(test))]
impl Opened {
    async fn open() -> Result<Opened, KeyError> {
        let records = tempfile::tempdir().map_err(unbegun)?;
        let tasks = weir_resident::tasks::Tasks::new();
        let children = weir_resident::children::Children::own(records.path(), &tasks, 1)
            .await
            .map_err(unbegun)?;
        Ok(Opened {
            store: weir_attach::secret_store(std::sync::Arc::new(children))?,
            tasks,
            _records: records,
        })
    }

    /// Waits for the end of each child's group, and lets the records go.
    async fn shut(self) {
        self.tasks.tracker().close();
        self.tasks.tracker().wait().await;
    }
}

#[cfg(not(test))]
impl SecretStore for OwnStore {
    fn keep_secret<'a>(
        &'a self,
        name: &'a SecretName,
        secret: &'a Secret,
        halt: &'a Halt,
    ) -> Asked<'a, ()> {
        Box::pin(async move {
            let opened = Opened::open().await?;
            let kept = opened.store.keep_secret(name, secret, halt).await;
            opened.shut().await;
            kept
        })
    }

    fn read_secret<'a>(
        &'a self,
        name: &'a SecretName,
        halt: &'a Halt,
    ) -> Asked<'a, Option<Secret>> {
        Box::pin(async move {
            let opened = Opened::open().await?;
            let read = opened.store.read_secret(name, halt).await;
            opened.shut().await;
            read
        })
    }
}

#[cfg(test)]
impl SecretStore for OwnStore {
    fn keep_secret<'a>(
        &'a self,
        name: &'a SecretName,
        secret: &'a Secret,
        halt: &'a Halt,
    ) -> Asked<'a, ()> {
        in_memory::OWN.keep_secret(name, secret, halt)
    }

    fn read_secret<'a>(
        &'a self,
        name: &'a SecretName,
        halt: &'a Halt,
    ) -> Asked<'a, Option<Secret>> {
        in_memory::OWN.read_secret(name, halt)
    }
}

/// What a host keeps for one repository's installations, by its store of
/// secrets and timber's state folder.
pub struct ThisHost {
    store: Box<dyn SecretStore>,
    state: PathBuf,
    repository: RepositoryName,
}

/// Unreadable naming `what`, in weir's words, which hold nothing of a
/// secret.
fn unkept(what: &str) -> impl Fn(KeyError) -> SeamError + '_ {
    move |e| {
        SeamError::unreadable(
            &Source::new(Seam::Host, "weir's store"),
            what,
            Some(e.to_string()),
        )
    }
}

fn the_address(installation: &str) -> String {
    format!("the address kept for {installation}")
}

fn the_sign_in(installation: &str, name: &str) -> String {
    format!("the sign-in {name} of {installation}")
}

impl ThisHost {
    /// The host whose secrets `store` keeps, with timber's state folder
    /// `state`, for the installations of `repository`.
    pub fn of(store: Box<dyn SecretStore>, state: PathBuf, repository: RepositoryName) -> ThisHost {
        ThisHost {
            store,
            state,
            repository,
        }
    }

    /// What the store keeps under `name`, `what` as a person reads it.
    fn read(&self, name: &str, what: &str) -> SeamResult<Option<Secret>> {
        SecretName::of(&self.state, TOOL, name)
            .and_then(|name| waited(self.store.read_secret(&name, &Halt::default())))
            .map_err(unkept(what))
    }

    /// `value` kept under `name` and read back, `what` as a person reads
    /// it.
    fn keep(&self, name: &str, what: &str, value: &[u8]) -> SeamResult<()> {
        let name = SecretName::of(&self.state, TOOL, name).map_err(unkept(what))?;
        let secret = Secret::new(value.to_vec()).map_err(unkept(what))?;
        crate::commands::serve::host::private(&self.state)?;
        let halt = Halt::default();
        waited(keep_secret_and_read_back(
            &name,
            &secret,
            self.store.as_ref(),
            &halt,
        ))
        .map_err(unkept(what))
    }
}

impl Local for ThisHost {
    fn address(&self, installation: &str) -> SeamResult<Option<String>> {
        let what = the_address(installation);
        let Some(kept) = self.read(&weir_address(&self.repository, installation), &what)? else {
            return Ok(None);
        };
        String::from_utf8(kept.as_bytes().to_vec())
            .map(Some)
            .map_err(|_| {
                SeamError::unreadable(
                    &Source::new(Seam::Host, "weir's store"),
                    what,
                    Some("it is not text".into()),
                )
            })
    }

    fn keep_address(&self, installation: &str, address: &str) -> SeamResult<()> {
        self.keep(
            &weir_address(&self.repository, installation),
            &the_address(installation),
            address.as_bytes(),
        )
    }

    fn holds_sign_in(&self, installation: &str, name: &str) -> SeamResult<bool> {
        Ok(self.sign_in(installation, name)?.is_some())
    }

    fn sign_in(&self, installation: &str, name: &str) -> SeamResult<Option<Hidden>> {
        let kept = self.read(
            &weir_sign_in(&self.repository, installation, name),
            &the_sign_in(installation, name),
        )?;
        Ok(kept.map(|kept| Hidden::new(kept.as_bytes().to_vec())))
    }

    fn keep_sign_in(&self, installation: &str, name: &str, value: &Hidden) -> SeamResult<()> {
        self.keep(
            &weir_sign_in(&self.repository, installation, name),
            &the_sign_in(installation, name),
            value.secret(),
        )
    }
}

/// A store of secrets in memory, for the tests of what reads one.
#[cfg(test)]
pub(crate) mod in_memory {
    use std::future::ready;
    use std::path::Path;
    use std::sync::{Arc, LazyLock, Mutex};

    use super::*;

    /// The store that [`OwnStore`] is in a unit test. A secret's name holds
    /// its tool's folder, so tests in folders of their own share nothing.
    pub(crate) static OWN: LazyLock<InMemory> = LazyLock::new(InMemory::new);

    /// A store that gives back each secret as `gives` makes it.
    #[derive(Clone)]
    pub(crate) struct InMemory {
        pub kept: Arc<Mutex<Vec<(SecretName, Secret)>>>,
        gives: fn(&Secret) -> Secret,
    }

    impl InMemory {
        pub fn new() -> InMemory {
            InMemory::giving(Secret::clone)
        }

        pub fn giving(gives: fn(&Secret) -> Secret) -> InMemory {
            InMemory {
                kept: Arc::default(),
                gives,
            }
        }

        /// The host over this store in the scratch folder `root`, for the
        /// repository `acme/<name>`.
        pub fn host(&self, root: &Path, name: &str) -> ThisHost {
            ThisHost::of(
                Box::new(self.clone()),
                root.join("state/timber"),
                RepositoryName {
                    owner: "acme".into(),
                    name: name.into(),
                },
            )
        }
    }

    impl SecretStore for InMemory {
        fn keep_secret<'a>(
            &'a self,
            name: &'a SecretName,
            secret: &'a Secret,
            _: &'a Halt,
        ) -> Asked<'a, ()> {
            let mut kept = self.kept.lock().unwrap();
            kept.retain(|(held, _)| held != name);
            kept.push((name.clone(), secret.clone()));
            Box::pin(ready(Ok(())))
        }

        fn read_secret<'a>(
            &'a self,
            name: &'a SecretName,
            _: &'a Halt,
        ) -> Asked<'a, Option<Secret>> {
            let kept = self.kept.lock().unwrap();
            let found = kept.iter().find(|(held, _)| held == name);
            Box::pin(ready(Ok(found.map(|(_, secret)| (self.gives)(secret)))))
        }
    }

    /// A store on a computer that has none.
    pub(crate) struct NoStore;

    impl SecretStore for NoStore {
        fn keep_secret<'a>(
            &'a self,
            _: &'a SecretName,
            _: &'a Secret,
            _: &'a Halt,
        ) -> Asked<'a, ()> {
            unreachable!("a computer with no store is asked to keep nothing")
        }

        fn read_secret<'a>(&'a self, _: &'a SecretName, _: &'a Halt) -> Asked<'a, Option<Secret>> {
            Box::pin(ready(Err(KeyError::OldSystemd(255))))
        }
    }

    /// A store that cannot be read, in the words [`Locked::words`].
    pub(crate) struct Locked;

    impl Locked {
        pub fn words() -> String {
            KeyError::SecretLength(0).to_string()
        }

        /// The host over this store, for the repository `acme/shop`.
        pub fn host() -> ThisHost {
            ThisHost::of(
                Box::new(Locked),
                "/state/timber".into(),
                RepositoryName {
                    owner: "acme".into(),
                    name: "shop".into(),
                },
            )
        }
    }

    impl SecretStore for Locked {
        fn keep_secret<'a>(
            &'a self,
            _: &'a SecretName,
            _: &'a Secret,
            _: &'a Halt,
        ) -> Asked<'a, ()> {
            unreachable!("an apply keeps nothing")
        }

        fn read_secret<'a>(&'a self, _: &'a SecretName, _: &'a Halt) -> Asked<'a, Option<Secret>> {
            Box::pin(ready(Err(KeyError::SecretLength(0))))
        }
    }
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::in_memory::{InMemory, Locked};
    use super::*;

    const LIVE: &str = "docs/live";
    const ADDRESS: &str = "vault://kv/docs-live";

    #[test]
    fn a_sign_in_and_an_address_are_kept_as_timbers_and_read() {
        let (store, root) = (InMemory::new(), TempDir::new().unwrap());
        let host = store.host(root.path(), "shop");
        let sign_in = Hidden::new(b"s.token".to_vec());
        host.keep_sign_in(LIVE, "access_token", &sign_in).unwrap();
        host.keep_address(LIVE, ADDRESS).unwrap();
        assert_eq!(host.holds_sign_in(LIVE, "access_token"), Ok(true));
        assert_eq!(host.holds_sign_in(LIVE, "client_id"), Ok(false));
        assert_eq!(host.address(LIVE), Ok(Some(ADDRESS.into())));
        let state = root.path().join("state/timber");
        assert!(state.is_dir());
        let kept = store.kept.lock().unwrap();
        assert_eq!(kept.len(), 2);
        for (name, _) in kept.iter() {
            assert_eq!((name.tool(), name.folder()), (TOOL, state.as_path()));
        }
        assert_eq!(kept[0].1.as_bytes(), b"s.token");
    }

    #[test]
    fn a_host_that_keeps_none_answers_so() {
        let (store, root) = (InMemory::new(), TempDir::new().unwrap());
        let host = store.host(root.path(), "shop");
        assert_eq!(host.holds_sign_in(LIVE, "access_token"), Ok(false));
        assert_eq!(host.address(LIVE), Ok(None));
        assert!(!root.path().join("state").exists());
    }

    #[test]
    fn a_store_that_gives_back_another_is_unreadable_and_names_no_value() {
        let another = |_: &Secret| Secret::new(b"another".to_vec()).unwrap();
        let (store, root) = (InMemory::giving(another), TempDir::new().unwrap());
        let host = store.host(root.path(), "shop");
        let sign_in = Hidden::new(b"s.token".to_vec());
        for answer in [
            host.keep_sign_in(LIVE, "access_token", &sign_in),
            host.keep_address(LIVE, ADDRESS),
        ] {
            let Err(SeamError::Unreadable(u)) = answer else {
                panic!("answered {answer:?}, not unreadable")
            };
            assert!(u.what.contains(LIVE), "{}", u.what);
            assert!(!u.said.expect("weir's words").contains("s.token"));
        }
    }

    #[test]
    fn two_repositories_are_apart() {
        let (store, root) = (InMemory::new(), TempDir::new().unwrap());
        let (shop, blog) = (
            store.host(root.path(), "shop"),
            store.host(root.path(), "blog"),
        );
        shop.keep_address(LIVE, ADDRESS).unwrap();
        shop.keep_sign_in(LIVE, "access_token", &Hidden::new(b"s".to_vec()))
            .unwrap();
        assert_eq!(blog.address(LIVE), Ok(None));
        assert_eq!(blog.holds_sign_in(LIVE, "access_token"), Ok(false));
        blog.keep_address(LIVE, "vault://kv/blog").unwrap();
        assert_eq!(shop.address(LIVE), Ok(Some(ADDRESS.into())));
    }

    #[test]
    fn a_sign_in_that_weirs_store_does_not_take_is_unreadable_in_its_words() {
        let (store, root) = (InMemory::new(), TempDir::new().unwrap());
        let long = Hidden::new(vec![b'a'; 2049]);
        let answer = store
            .host(root.path(), "shop")
            .keep_sign_in(LIVE, "access_token", &long);
        let Err(SeamError::Unreadable(u)) = answer else {
            panic!("answered {answer:?}, not unreadable")
        };
        assert!(u.said.expect("weir's words").contains("2048"));
        assert!(store.kept.lock().unwrap().is_empty());
    }

    #[test]
    fn a_sign_in_that_was_kept_is_read_back_and_another_is_none() {
        let (store, root) = (InMemory::new(), TempDir::new().unwrap());
        let (shop, blog) = (
            store.host(root.path(), "shop"),
            store.host(root.path(), "blog"),
        );
        let kept = Hidden::new(b"s.token\n".to_vec());
        shop.keep_sign_in(LIVE, "access_token", &kept).unwrap();
        assert_eq!(shop.sign_in(LIVE, "access_token"), Ok(Some(kept)));
        assert_eq!(shop.sign_in(LIVE, "client_id"), Ok(None));
        assert_eq!(shop.sign_in("docs/preview", "access_token"), Ok(None));
        assert_eq!(blog.sign_in(LIVE, "access_token"), Ok(None));
    }

    #[test]
    fn a_sign_in_in_a_store_that_cannot_be_read_is_unreadable_in_its_words() {
        let answer = Locked::host().sign_in(LIVE, "access_token");
        let Err(SeamError::Unreadable(u)) = answer else {
            panic!("answered {answer:?}, not unreadable")
        };
        assert_eq!(u.what, "the sign-in access_token of docs/live");
        assert_eq!(u.said, Some(Locked::words()));
    }
}
