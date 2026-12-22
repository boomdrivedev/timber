//! The address that `timber init` kept for an installation, read where its
//! deploy runs (a-repository-names-once-where-its-deploys-keys-are). In a
//! GitHub Actions job it is the variable that the job takes from the
//! installation's place on GitHub; on any other host, what weir's store
//! there keeps. A job reads no store of weir's, and a host never the
//! variable, which any program that starts timber could set.

use std::ffi::OsString;

use timber_seams::{Installation, KeptAddresses, Seam, SeamError, SeamResult, Source};

use super::host::ThisHost;
use super::{mark, Local, ADDRESS_VARIABLE};

/// The variable GitHub sets to `true` in each job of its Actions.
const IN_A_JOB: &str = "GITHUB_ACTIONS";

/// The kept addresses, over a process's variables and this host's store,
/// neither read until an address is asked for.
pub struct Kept {
    variable: Box<dyn Fn(&str) -> Option<OsString>>,
    host: Box<dyn Fn() -> SeamResult<ThisHost>>,
}

impl Kept {
    /// The kept addresses by `variable`, which answers a variable of the
    /// process, and `host`, which opens this host's store.
    pub fn of(
        variable: impl Fn(&str) -> Option<OsString> + 'static,
        host: impl Fn() -> SeamResult<ThisHost> + 'static,
    ) -> Kept {
        Kept {
            variable: Box::new(variable),
            host: Box::new(host),
        }
    }
}

impl KeptAddresses for Kept {
    fn address(&self, installation: &Installation) -> SeamResult<Option<String>> {
        if (self.variable)(IN_A_JOB).is_some_and(|set| set == "true") {
            return (self.variable)(ADDRESS_VARIABLE)
                .filter(|address| !address.is_empty())
                .map(OsString::into_string)
                .transpose()
                .map_err(|_| {
                    SeamError::unreadable(
                        &Source::new(Seam::Host, "this job"),
                        format!("the variable {ADDRESS_VARIABLE}"),
                        Some("it is not text".into()),
                    )
                });
        }
        let of = mark(&installation.channel.component_name(), &installation.name);
        (self.host)()?.address(&of)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use tempfile::TempDir;
    use timber_seams::{ChannelId, ChannelName, ComponentName, InstallationName};
    use weir_attach::{KeyError, Secret, SecretName, SecretStore};

    use super::super::host::in_memory::InMemory;
    use super::*;

    const ADDRESS: &str = "vault://kv/docs-live";

    fn live() -> Installation {
        Installation {
            name: InstallationName::new("live"),
            channel: ChannelId::new(Some(ComponentName::new("docs")), ChannelName::new("beta")),
            waits: false,
            settings: serde_json::json!({}),
        }
    }

    /// The process's variables, `set` alone.
    fn variables(
        set: &'static [(&'static str, &'static str)],
    ) -> impl Fn(&str) -> Option<OsString> {
        move |asked| {
            set.iter()
                .find(|(name, _)| *name == asked)
                .map(|(_, value)| OsString::from(value))
        }
    }

    /// A host that no job may ask for.
    fn no_host() -> SeamResult<ThisHost> {
        panic!("a job asked for weir's store")
    }

    /// A host over `store` in `root`.
    fn host(store: &InMemory, root: &Path) -> impl Fn() -> SeamResult<ThisHost> {
        let (store, root) = (store.clone(), root.to_path_buf());
        move || Ok(store.host(&root, "shop"))
    }

    #[test]
    fn a_job_answers_its_variable() {
        let set = &[(IN_A_JOB, "true"), (ADDRESS_VARIABLE, ADDRESS)];
        let kept = Kept::of(variables(set), no_host);
        assert_eq!(kept.address(&live()), Ok(Some(ADDRESS.into())));
    }

    #[test]
    fn a_job_with_an_empty_one_or_none_keeps_none_and_asks_no_store() {
        let empty = &[(IN_A_JOB, "true"), (ADDRESS_VARIABLE, "")];
        let unset = &[(IN_A_JOB, "true")];
        assert_eq!(
            Kept::of(variables(empty), no_host).address(&live()),
            Ok(None)
        );
        assert_eq!(
            Kept::of(variables(unset), no_host).address(&live()),
            Ok(None)
        );
    }

    #[test]
    fn a_host_never_reads_the_variable() {
        let (store, root) = (InMemory::new(), TempDir::new().unwrap());
        for set in [
            &[(ADDRESS_VARIABLE, ADDRESS)][..],
            &[(IN_A_JOB, "false"), (ADDRESS_VARIABLE, ADDRESS)],
        ] {
            let kept = Kept::of(variables(set), host(&store, root.path()));
            assert_eq!(kept.address(&live()), Ok(None));
        }
    }

    #[test]
    fn a_host_answers_what_the_setup_kept() {
        let (store, root) = (InMemory::new(), TempDir::new().unwrap());
        store
            .host(root.path(), "shop")
            .keep_address("docs/live", ADDRESS)
            .unwrap();
        let kept = Kept::of(variables(&[]), host(&store, root.path()));
        assert_eq!(kept.address(&live()), Ok(Some(ADDRESS.into())));
    }

    #[test]
    fn a_store_that_cannot_be_read_is_unreadable_in_its_words() {
        struct Locked;
        impl SecretStore for Locked {
            fn keep_secret(&self, _: &SecretName, _: &Secret) -> Result<(), KeyError> {
                unreachable!("an apply keeps nothing")
            }
            fn read_secret(&self, _: &SecretName) -> Result<Option<Secret>, KeyError> {
                Err(KeyError::SecretLength(0))
            }
        }
        let words = KeyError::SecretLength(0).to_string();
        let kept = Kept::of(variables(&[]), || {
            Ok(ThisHost::of(
                Box::new(Locked),
                "/state/timber".into(),
                timber_seams::RepositoryName {
                    owner: "acme".into(),
                    name: "shop".into(),
                },
            ))
        });
        let answer = kept.address(&live());
        let Err(SeamError::Unreadable(u)) = answer else {
            panic!("answered {answer:?}, not unreadable")
        };
        assert_eq!(u.source.seam, Seam::Host);
        assert!(u.what.contains("docs/live"), "{}", u.what);
        assert_eq!(u.said, Some(words));
    }
}
