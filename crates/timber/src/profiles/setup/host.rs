//! The place of a deploy that a host runs: the host `timber init` runs on.
//! The vault's token is kept in weir's store, the macOS keychain or a
//! Linux user's `systemd-creds`, as a secret of the tool `timber` in
//! timber's state folder
//! (a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec),
//! and the vault's address is an entry of SecretSpec's own file, under
//! `[defaults.providers]`, named for the vault. The file holds no token.
//!
//! SecretSpec's own save writes its whole file again and drops comments,
//! so the entry is added to the file's text here, every other byte kept,
//! by a new file renamed over the old one. A link is never written through
//! or replaced: on a host that Nix configures, the file is a link into the
//! Nix store, and the line goes in that configuration.

use std::ffi::OsStr;
use std::fs;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use timber_seams::{Seam, SeamError, SeamResult, Source};
use toml_edit::{DocumentMut, Item, Table};
use weir_attach::{keep_secret_and_read_back, KeyError, Secret, SecretName, SecretStore};

use super::{refused, Hidden, Local, VaultName, TOOL};

/// SecretSpec's own file, under the user's configuration folder.
const FILE: &str = "secretspec/config.toml";

/// The tables of the file that hold each provider's entry.
const TABLES: [&str; 2] = ["defaults", "providers"];

/// The key of an entry that is a table which holds its address.
const URI: &str = "uri";

fn weirs_store() -> Source {
    Source::new(Seam::Host, "weir's store")
}

/// This host's own store of secrets, opened at each act, so a run that
/// keeps no token reaches none.
pub struct OwnStore;

impl SecretStore for OwnStore {
    fn keep_secret(&self, name: &SecretName, secret: &Secret) -> Result<(), KeyError> {
        weir_attach::secret_store()?.keep_secret(name, secret)
    }

    fn read_secret(&self, name: &SecretName) -> Result<Option<Secret>, KeyError> {
        weir_attach::secret_store()?.read_secret(name)
    }
}

/// Where SecretSpec's own file is: under `xdg_config_home` where it is set
/// and absolute, else under `.config` of `home`, on Linux and macOS alike.
pub fn file(xdg_config_home: Option<&OsStr>, home: Option<&Path>) -> Option<PathBuf> {
    let config = match xdg_config_home.map(Path::new) {
        Some(dir) if dir.is_absolute() => dir.to_path_buf(),
        _ => home?.join(".config"),
    };
    Some(config.join(FILE))
}

/// The host, by its store of secrets, timber's state folder and
/// SecretSpec's file.
pub struct ThisHost {
    store: Box<dyn SecretStore>,
    state: PathBuf,
    file: PathBuf,
}

/// The line that names `vault` in SecretSpec's file.
fn line(vault: &VaultName) -> String {
    format!("\"{vault}\" = \"{}\"", vault.deploy_address())
}

/// The address that `entry` names: its text, or a table's `uri`.
fn address(entry: &Item) -> Option<&str> {
    entry
        .as_str()
        .or_else(|| entry.as_table_like()?.get(URI)?.as_str())
}

/// Whether this process may make a file in `folder`, as the operating
/// system answers it, making none.
fn takes_a_file(folder: &Path) -> io::Result<()> {
    let path = std::ffi::CString::new(folder.as_os_str().as_bytes())?;
    // SAFETY: the pointer is to a string that ends in NUL and outlives the
    // call, which only reads it.
    match unsafe { libc::access(path.as_ptr(), libc::W_OK | libc::X_OK) } {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

/// Whether `document` names `vault` at its address.
fn names(document: &DocumentMut, vault: &VaultName) -> bool {
    let mut item = document.as_item();
    for name in TABLES.into_iter().chain([vault.as_str()]) {
        match item.as_table_like().and_then(|table| table.get(name)) {
            Some(held) => item = held,
            None => return false,
        }
    }
    address(item) == Some(vault.deploy_address().as_str())
}

impl ThisHost {
    /// The host whose secrets `store` keeps, timber's state folder `state`
    /// and SecretSpec's file at `file`.
    pub fn of(store: Box<dyn SecretStore>, state: PathBuf, file: PathBuf) -> ThisHost {
        ThisHost { store, state, file }
    }

    fn secret_name(&self, vault: &VaultName) -> SeamResult<SecretName> {
        SecretName::of(&self.state, TOOL, &vault.weir_name()).map_err(unkept(vault))
    }

    fn unreadable(&self, said: impl ToString) -> SeamError {
        SeamError::unreadable(
            &Source::host(&self.file),
            "SecretSpec's file",
            Some(said.to_string()),
        )
    }

    /// Refused naming the file, why it cannot be written, and the line
    /// that a person adds.
    fn unwritable(&self, vault: &VaultName, why: impl std::fmt::Display) -> SeamError {
        refused(
            &Source::host(&self.file),
            format!(
                "{} {why}: add this line to it under [{}], and run timber init again\n{}",
                self.file.display(),
                TABLES.join("."),
                line(vault)
            ),
        )
    }

    /// The file's text; empty where there is no file.
    fn text(&self) -> SeamResult<String> {
        match fs::read_to_string(&self.file) {
            Ok(text) => Ok(text),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
            Err(e) => Err(self.unreadable(e)),
        }
    }

    fn document(&self) -> SeamResult<DocumentMut> {
        self.text()?.parse().map_err(|e| self.unreadable(e))
    }

    /// The nearest folder above the file that is there.
    fn nearest_folder(&self) -> &Path {
        self.file
            .ancestors()
            .skip(1)
            .find(|folder| folder.exists())
            .unwrap_or(Path::new("/"))
    }

    /// The file's text with `vault`'s entry in it.
    fn with_entry(&self, vault: &VaultName) -> SeamResult<String> {
        let mut document = self.document()?;
        let mut table = document.as_table_mut() as &mut dyn toml_edit::TableLike;
        for name in TABLES {
            let implicit = || {
                let mut made = Table::new();
                made.set_implicit(true);
                Item::Table(made)
            };
            table = table
                .entry(name)
                .or_insert_with(implicit)
                .as_table_like_mut()
                .ok_or_else(|| self.unreadable(format!("its {name} is no table")))?;
        }
        let entry = toml_edit::value(vault.deploy_address());
        match table.get_mut(vault.as_str()) {
            Some(held) => {
                let decor = held.as_value().map(|value| value.decor().clone());
                *held = entry;
                if let (Some(decor), Some(value)) = (decor, held.as_value_mut()) {
                    *value.decor_mut() = decor;
                }
            }
            None => {
                table.insert(vault.as_str(), entry);
            }
        }
        // A file whose tables are written in a form that takes no entry
        // here is left to its person.
        let text = document.to_string();
        match text.parse() {
            Ok(read) if names(&read, vault) => Ok(text),
            _ => Err(self.unwritable(vault, "has a form that timber does not write")),
        }
    }
}

/// Unreadable naming `vault`'s token, in weir's words, which hold nothing
/// of a secret.
fn unkept(vault: &VaultName) -> impl Fn(KeyError) -> SeamError + '_ {
    move |e| {
        SeamError::unreadable(
            &weirs_store(),
            format!("the token of {vault}"),
            Some(e.to_string()),
        )
    }
}

impl Local for ThisHost {
    fn name(&self) -> SeamResult<String> {
        crate::profiles::run::host_name().map_err(|said| {
            SeamError::unreadable(
                &Source::new(Seam::Host, "this host"),
                "the host's name",
                Some(said),
            )
        })
    }

    fn holds_token(&self, vault: &VaultName) -> SeamResult<bool> {
        let name = self.secret_name(vault)?;
        let kept = self.store.read_secret(&name).map_err(unkept(vault))?;
        Ok(kept.is_some())
    }

    fn keep_token(&self, vault: &VaultName, token: &Hidden) -> SeamResult<()> {
        let name = self.secret_name(vault)?;
        fs::create_dir_all(&self.state).map_err(|e| {
            SeamError::unreadable(
                &Source::host(&self.state),
                "timber's state folder",
                Some(e.to_string()),
            )
        })?;
        let secret = Secret::new(token.secret().to_vec()).map_err(unkept(vault))?;
        keep_secret_and_read_back(&name, &secret, self.store.as_ref()).map_err(unkept(vault))
    }

    fn names_vault(&self, vault: &VaultName) -> SeamResult<bool> {
        Ok(names(&self.document()?, vault))
    }

    fn can_name_vault(&self, vault: &VaultName) -> SeamResult<()> {
        match fs::symlink_metadata(&self.file) {
            Ok(held) if held.is_symlink() => {
                return Err(self.unwritable(vault, "is a link, which timber does not write"))
            }
            Ok(held) if held.permissions().readonly() => {
                return Err(self.unwritable(vault, "cannot be written"))
            }
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(self.unreadable(e)),
        }
        self.with_entry(vault)?;
        // A file is made beside it and renamed over it, so its folder is
        // what must take one.
        takes_a_file(self.nearest_folder())
            .map_err(|e| self.unwritable(vault, format!("cannot be written ({e})")))
    }

    fn name_vault(&self, vault: &VaultName) -> SeamResult<()> {
        self.can_name_vault(vault)?;
        let text = self.with_entry(vault)?;
        let folder = self.file.parent().unwrap_or(Path::new("/"));
        let write = || -> io::Result<()> {
            fs::create_dir_all(folder)?;
            let mut made = tempfile::NamedTempFile::new_in(folder)?;
            made.write_all(text.as_bytes())?;
            let mode = match fs::metadata(&self.file) {
                Ok(held) => held.permissions(),
                Err(_) => fs::Permissions::from_mode(0o600),
            };
            made.as_file().set_permissions(mode)?;
            made.persist(&self.file).map_err(|e| e.error)?;
            Ok(())
        };
        write().map_err(|e| self.unwritable(vault, format!("cannot be written ({e})")))
    }
}

#[cfg(test)]
fn live() -> VaultName {
    use timber_seams::{ComponentName, InstallationName, RepositoryName};
    VaultName::of(
        &RepositoryName {
            owner: "acme".into(),
            name: "shop".into(),
        },
        Some(&ComponentName::new("docs")),
        &InstallationName::new("live"),
    )
    .unwrap()
}

#[cfg(test)]
mod token {
    use std::sync::{Arc, Mutex};

    use tempfile::TempDir;

    use super::*;

    /// A store of secrets in memory, which gives back each secret as
    /// `gives` makes it.
    #[derive(Clone)]
    struct InMemory {
        kept: Arc<Mutex<Vec<(SecretName, Secret)>>>,
        gives: fn(&Secret) -> Secret,
    }

    impl InMemory {
        fn giving(gives: fn(&Secret) -> Secret) -> InMemory {
            InMemory {
                kept: Arc::default(),
                gives,
            }
        }
    }

    impl SecretStore for InMemory {
        fn keep_secret(&self, name: &SecretName, secret: &Secret) -> Result<(), KeyError> {
            let mut kept = self.kept.lock().unwrap();
            kept.retain(|(held, _)| held != name);
            kept.push((name.clone(), secret.clone()));
            Ok(())
        }

        fn read_secret(&self, name: &SecretName) -> Result<Option<Secret>, KeyError> {
            let kept = self.kept.lock().unwrap();
            let found = kept.iter().find(|(held, _)| held == name);
            Ok(found.map(|(_, secret)| (self.gives)(secret)))
        }
    }

    fn host(store: &InMemory, root: &TempDir) -> ThisHost {
        ThisHost::of(
            Box::new(store.clone()),
            root.path().join("state/timber"),
            root.path().join("config/secretspec/config.toml"),
        )
    }

    #[test]
    fn a_token_is_kept_as_timbers_and_read_back() {
        let (store, root) = (InMemory::giving(Secret::clone), TempDir::new().unwrap());
        let host = host(&store, &root);
        host.keep_token(&live(), &Hidden::new(b"ops_eyJ".to_vec()))
            .unwrap();
        assert_eq!(host.holds_token(&live()), Ok(true));
        assert!(root.path().join("state/timber").is_dir());
        let kept = store.kept.lock().unwrap();
        let (name, secret) = &kept[0];
        assert_eq!(
            (name.tool(), name.name()),
            (TOOL, live().weir_name().as_str())
        );
        assert_eq!(name.folder(), root.path().join("state/timber"));
        assert_eq!(secret.as_bytes(), b"ops_eyJ");
    }

    #[test]
    fn a_host_that_holds_none_answers_so() {
        let (store, root) = (InMemory::giving(Secret::clone), TempDir::new().unwrap());
        assert_eq!(host(&store, &root).holds_token(&live()), Ok(false));
        assert!(!root.path().join("state").exists());
    }

    #[test]
    fn a_store_that_gives_back_another_is_unreadable_and_names_no_token() {
        let another = |_: &Secret| Secret::new(b"another".to_vec()).unwrap();
        let (store, root) = (InMemory::giving(another), TempDir::new().unwrap());
        let answer = host(&store, &root).keep_token(&live(), &Hidden::new(b"ops_eyJ".to_vec()));
        let Err(SeamError::Unreadable(u)) = answer else {
            panic!("answered {answer:?}, not unreadable")
        };
        assert!(u.what.contains("acme.shop.docs.live"), "{}", u.what);
        assert!(!u.said.expect("weir's words").contains("ops_eyJ"));
    }
}

#[cfg(test)]
mod file {
    use tempfile::TempDir;

    use super::*;

    const LINE: &str = "\"acme.shop.docs.live\" = \"onepassword+token://acme.shop.docs.live\"";

    /// A host whose file is in `root`, holding `text` where one is given.
    fn host(root: &TempDir, text: Option<&str>) -> (ThisHost, PathBuf) {
        let at = root.path().join("config").join(FILE);
        if let Some(text) = text {
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(&at, text).unwrap();
        }
        let host = ThisHost::of(Box::new(OwnStore), root.path().join("state"), at.clone());
        (host, at)
    }

    fn refused_said(answer: SeamResult<()>) -> String {
        match answer {
            Err(SeamError::Refused(r)) => r.said.expect("the words"),
            other => panic!("answered {other:?}, not refused"),
        }
    }

    #[test]
    fn an_entry_is_added_and_every_other_byte_kept() {
        let root = TempDir::new().unwrap();
        let before = "# mine\n[defaults]\nprovider = 'employee'  # the given one\n\n[defaults.providers]\n# work\nemployee = \"onepassword://Employee\"\n\n[audit]\nenabled = true\n";
        let (host, at) = host(&root, Some(before));
        fs::set_permissions(&at, fs::Permissions::from_mode(0o640)).unwrap();
        assert_eq!(host.names_vault(&live()), Ok(false));
        host.name_vault(&live()).unwrap();
        let after = fs::read_to_string(&at).unwrap();
        assert_eq!(
            after,
            before.replace("Employee\"\n", &format!("Employee\"\n{LINE}\n"))
        );
        assert_eq!(host.names_vault(&live()), Ok(true));
        let mode = fs::metadata(&at).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o640);
        let beside = fs::read_dir(at.parent().unwrap()).unwrap().count();
        assert_eq!(beside, 1, "a file of the write's was left");
    }

    #[test]
    fn a_host_with_no_file_gets_one_of_that_entry() {
        let root = TempDir::new().unwrap();
        let (host, at) = host(&root, None);
        assert_eq!(host.names_vault(&live()), Ok(false));
        host.can_name_vault(&live()).unwrap();
        assert!(!root.path().join("config").exists(), "the check wrote");
        host.name_vault(&live()).unwrap();
        assert_eq!(
            fs::read_to_string(&at).unwrap(),
            format!("[defaults.providers]\n{LINE}\n")
        );
    }

    #[test]
    fn an_entry_of_another_address_is_set_to_the_vaults() {
        let root = TempDir::new().unwrap();
        let (host, at) = host(
            &root,
            Some("[defaults.providers]\n\"acme.shop.docs.live\" = \"keyring://\" # old\nb = \"env://\"\n"),
        );
        assert_eq!(host.names_vault(&live()), Ok(false));
        host.name_vault(&live()).unwrap();
        assert_eq!(
            fs::read_to_string(&at).unwrap(),
            format!("[defaults.providers]\n{LINE} # old\nb = \"env://\"\n")
        );
        let table = "[defaults.providers.\"acme.shop.docs.live\"]\nuri = \"onepassword+token://acme.shop.docs.live\"\n";
        fs::write(&at, table).unwrap();
        assert_eq!(host.names_vault(&live()), Ok(true));
    }

    #[test]
    fn a_link_is_refused_with_the_line_and_left() {
        let root = TempDir::new().unwrap();
        let (host, at) = host(&root, Some("# made by Nix\n"));
        let made = root.path().join("nix.toml");
        fs::rename(&at, &made).unwrap();
        std::os::unix::fs::symlink(&made, &at).unwrap();
        for answer in [host.can_name_vault(&live()), host.name_vault(&live())] {
            let said = refused_said(answer);
            assert!(said.contains(at.to_str().unwrap()), "{said}");
            assert!(said.lines().any(|l| l == LINE), "{said}");
        }
        assert!(fs::symlink_metadata(&at).unwrap().is_symlink());
        assert_eq!(fs::read_to_string(&made).unwrap(), "# made by Nix\n");
        fs::write(&made, format!("[defaults.providers]\n{LINE}\n")).unwrap();
        assert_eq!(host.names_vault(&live()), Ok(true));
    }

    #[test]
    fn a_file_that_cannot_be_written_is_refused_with_the_line() {
        let root = TempDir::new().unwrap();
        let (host, at) = host(&root, Some("# mine\n"));
        fs::set_permissions(&at, fs::Permissions::from_mode(0o444)).unwrap();
        let said = refused_said(host.name_vault(&live()));
        assert!(said.lines().any(|l| l == LINE), "{said}");
        assert_eq!(fs::read_to_string(&at).unwrap(), "# mine\n");
    }

    #[test]
    fn a_file_that_is_not_toml_is_unreadable_and_left() {
        let root = TempDir::new().unwrap();
        let (host, at) = host(&root, Some("[defaults\n"));
        for answer in [
            host.names_vault(&live()).map(drop),
            host.can_name_vault(&live()),
            host.name_vault(&live()),
        ] {
            let Err(SeamError::Unreadable(u)) = answer else {
                panic!("answered {answer:?}, not unreadable")
            };
            assert_eq!(u.source, Source::host(&at));
        }
        assert_eq!(fs::read_to_string(&at).unwrap(), "[defaults\n");
    }

    #[test]
    fn it_lies_in_the_xdg_folder_or_the_homes() {
        let home = Some(Path::new("/home/a"));
        let at = |xdg: Option<&str>| super::file(xdg.map(OsStr::new), home).unwrap();
        assert_eq!(at(Some("/x")), Path::new("/x/secretspec/config.toml"));
        for unset in [None, Some(""), Some("relative")] {
            assert_eq!(
                at(unset),
                Path::new("/home/a/.config/secretspec/config.toml")
            );
        }
    }
}
