//! The drive a command takes on a computer, and which part of the rule gave
//! it: the drive it names, else `TIMBER_DRIVE`'s, else the drive that keeps
//! the repository of its checkout's remote, else the computer's default
//! drive, as weir's one reading of the `host.toml` files takes it
//! (every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml,
//! timber-takes-the-named-drive-else-its-repositorys-else-the-default). A
//! computer with no `host.toml` keeps the drive `local`, where weir's rule
//! has no default to give.
//!
//! A repository whose history is in `local` can be one that a drive keeps
//! now. No command that names no drive begins its history again in that
//! drive: it is refused, and says what a person can do.

use std::path::Path;

use timber_seams::{DriveStore as _, RepositoryName, SeamError, SeamResult, Source, Why};
use weir_attach::{
    read_host_drives, DriveAsk, DriveError, DriveFrom, KeptDrive, ACCOUNTS, HOST_TOML,
};
use weir_resident::store::DriveId;

use super::client::{Client, Starter};
use super::open::{self, drive_source, is_local, local, Accounts, LOCAL, TIMBER_DRIVE};

/// The drive a command takes, and what gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    /// The drive.
    pub id: DriveId,
    /// Which part of the rule gave it: none for the drive `local` of a
    /// computer with no `host.toml`, and of a CI job that names none.
    pub from: Option<DriveFrom>,
    /// The repository of the checkout's remote, where the rule read it.
    repository: Option<RepositoryName>,
    /// Each name that the drive gives that repository, its earlier ones
    /// among them.
    names: Vec<RepositoryName>,
    /// Whether an account holds the drive.
    of_account: bool,
}

impl Taken {
    /// The drive `id`, given by `from`, with nothing read of a repository.
    fn alone(id: DriveId, from: Option<DriveFrom>) -> Taken {
        Taken {
            id,
            from,
            repository: None,
            names: Vec::new(),
            of_account: false,
        }
    }

    /// Whether the command could begin a history beside one in `local`: its
    /// drive is another, was not named with `--drive`, and timber's state
    /// folder `state` holds a store of `local`.
    pub fn may_split(&self, state: &Path) -> bool {
        !matches!(self.from, None | Some(DriveFrom::Named))
            && !is_local(&self.id)
            && open::folder(state, &local()).is_dir()
    }

    /// The one line that says which drive the command takes and what gave it.
    pub fn line(&self) -> String {
        self.line_naming("--drive")
    }

    /// [`Taken::line`] for a command whose named drive `by` gave: `--drive`,
    /// or the file of `--params`, which stands in its place.
    pub fn line_naming(&self, by: &str) -> String {
        let drive = self.id.as_str();
        match (self.from, &self.repository) {
            (Some(DriveFrom::Named), _) => format!("drive {drive}, which {by} names"),
            (Some(DriveFrom::Variable), _) => format!("drive {drive}, which {TIMBER_DRIVE} names"),
            (Some(DriveFrom::Repository), Some(repository)) => {
                format!("drive {drive}, which keeps {repository}")
            }
            (Some(DriveFrom::Repository), None) => {
                format!("drive {drive}, which keeps this repository")
            }
            (Some(DriveFrom::Default), _) => {
                format!("drive {drive}, this computer's default drive")
            }
            (None, _) => format!("drive {drive}, since this computer has no {HOST_TOML}"),
        }
    }
}

/// The drive a CI job takes: `named`, else `variable`, else `local`
/// ([`open::drive`]). It reads no `host.toml`
/// (a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity).
pub fn in_job(named: Option<&str>, variable: Option<&str>) -> SeamResult<Taken> {
    let given = |value: Option<&str>| value.is_some_and(|value| !value.is_empty());
    let from = match (given(named), given(variable)) {
        (true, _) => Some(DriveFrom::Named),
        (_, true) => Some(DriveFrom::Variable),
        _ => None,
    };
    Ok(Taken::alone(open::drive(named, variable)?, from))
}

/// The drive a command takes on a computer whose `host.toml` files lie in
/// `folder`: weir's answer for `named`, its `--drive`, `variable`, its
/// `TIMBER_DRIVE`, and `repository`, asked only where neither of them names a
/// drive and a `host.toml` is there; and `local` where nothing names a drive
/// and none is. What weir refuses is refused in its words, with how a command
/// names its drive, and a `host.toml` that does not read and may hold the
/// answer is unreadable naming it.
pub fn on_computer(
    named: Option<&str>,
    variable: Option<&str>,
    folder: &Path,
    repository: impl FnOnce() -> SeamResult<Option<RepositoryName>>,
) -> SeamResult<Taken> {
    let unread = |said: String| {
        SeamError::unreadable(
            &Source::host(folder),
            format!(
                "the drives that this computer keeps, by {}",
                folder.display()
            ),
            Some(said),
        )
    };
    let unnamed = [named, variable]
        .into_iter()
        .flatten()
        .all(|value| value.is_empty());
    let drives = read_host_drives(folder).map_err(|error| unread(error.to_string()))?;
    let no_host_toml = !drives.own_read
        && drives.unread.is_empty()
        && !Accounts::at(&folder.join(ACCOUNTS)).attach_this_computer();
    if unnamed && no_host_toml {
        return Ok(Taken::alone(local(), None));
    }
    let repository = if unnamed { repository()? } else { None };
    let address = repository.as_ref().map(ToString::to_string);
    let taken = drives
        .take_drive(&DriveAsk {
            named,
            variable,
            repository: address.as_deref(),
        })
        .map_err(|error| {
            let said = format!(
                "{error}\nA command names its drive with --drive, where it takes that flag, or \
                 with {TIMBER_DRIVE}."
            );
            match error {
                DriveError::Unread { .. } => unread(said),
                _ => SeamError::refused(&drive_source(), Why::Said, Some(said)),
            }
        })?;
    let id = DriveId::new(&taken.id)
        .map_err(|error| SeamError::refused(&drive_source(), Why::Said, Some(error.to_string())))?;
    Ok(Taken {
        id,
        from: Some(taken.from),
        names: address
            .as_deref()
            .zip(taken.kept.as_ref())
            .map(|(address, kept)| names_of(kept, address))
            .unwrap_or_default(),
        repository,
        of_account: taken.kept.is_some_and(|kept| kept.account.is_some()),
    })
}

/// Each name, earlier ones first, of the repository of `kept` that `address`
/// is a name of.
fn names_of(kept: &KeptDrive, address: &str) -> Vec<RepositoryName> {
    kept.repositories
        .iter()
        .map(|repository| repository.was.iter().chain([&repository.address]))
        .find(|names| names.clone().any(|name| name.eq_ignore_ascii_case(address)))
        .into_iter()
        .flatten()
        .filter_map(|name| name.split_once('/'))
        .map(|(owner, name)| RepositoryName {
            owner: owner.into(),
            name: name.into(),
        })
        .collect()
}

/// Refuses a command that records, where it could begin a second history
/// ([`Taken::may_split`]), its drive holds no publish of `repository`, and the
/// drive `local` of timber's state folder `state` holds one: going on would begin
/// the repository's history again beside the one it has. A store that does not
/// read answers why, since it may hold a publish. It writes no record, and
/// reads `local` only where its folder is there.
pub fn begins_no_second_history(
    taken: &Taken,
    repository: &RepositoryName,
    state: &Path,
    accounts: Option<&Path>,
    start: &Starter,
) -> SeamResult<()> {
    if !taken.may_split(state) {
        return Ok(());
    }
    let of = |drive: &DriveId, accounts: Option<&Path>| {
        Client::of(
            state,
            drive,
            Ok(repository.clone()),
            &taken.names,
            accounts,
            None,
            start.clone(),
        )
    };
    if !holds_a_publish(&of(&local(), None))? {
        return Ok(());
    }
    let synced = accounts.is_some_and(|folder| Accounts::at(folder).naming(&taken.id).is_some());
    if synced || open::folder(state, &taken.id).is_dir() {
        let own = of(&taken.id, accounts);
        if synced {
            // A synced store is read from its source by the serving process
            // alone, which a read does not start.
            own.reach_to_write()?;
        }
        if holds_a_publish(&own)? {
            return Ok(());
        }
    }
    Err(SeamError::refused(
        &drive_source(),
        Why::Said,
        Some(split(taken, repository)),
    ))
}

/// Whether the store that `client` reads holds a publish of its repository.
fn holds_a_publish(client: &Client) -> SeamResult<bool> {
    match client.published(None) {
        Ok(_) => Ok(true),
        Err(SeamError::Absent(_)) => Ok(false),
        Err(not) => Err(not),
    }
}

/// What a person reads where the history of `repository` would split, with
/// each way on.
fn split(taken: &Taken, repository: &RepositoryName) -> String {
    let drive = taken.id.as_str();
    let rebuilt = if taken.of_account {
        String::new()
    } else {
        format!(
            "\nTo bring its versions and reports into {drive} first, run `timber rebuild --drive \
             {drive}`, which reads them from the store and git."
        )
    };
    format!(
        "this command takes the {}, and that drive holds no version of {repository}. The \
         repository's versions so far are in the drive {LOCAL} of this computer, so going on \
         would begin its history again beside them. Nothing was recorded.\n\
         To go on in {LOCAL}, name it: --drive {LOCAL}.{rebuilt}\n\
         To begin in {drive} and leave the history in {LOCAL} where it is, name that drive: \
         --drive {drive}. Once it holds a version, no command needs the name.",
        taken.line()
    )
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::Arc;

    use tempfile::TempDir;
    use timber_seams::{Branch, ComponentName, Digest, Publish, Record, Revision, Seam, Version};

    use super::*;

    fn named(owner: &str, name: &str) -> RepositoryName {
        RepositoryName {
            owner: owner.into(),
            name: name.into(),
        }
    }

    fn app() -> RepositoryName {
        named("Acme", "App")
    }

    /// A folder of `host.toml` files, and timber's state folder beside it.
    struct Computer {
        dir: TempDir,
    }

    impl Computer {
        fn new() -> Computer {
            let dir = TempDir::new().unwrap();
            fs::create_dir_all(dir.path().join("config")).unwrap();
            Computer { dir }
        }

        fn folder(&self) -> PathBuf {
            self.dir.path().join("config")
        }

        fn state(&self) -> PathBuf {
            self.dir.path().join("state")
        }

        /// The computer's own `host.toml`: its default drive, where it names
        /// one, and each drive with the repositories it keeps.
        fn own(self, default: Option<&str>, drives: &[(&str, &[&str])]) -> Computer {
            let mut text = "format = \"weir-host-drives/1\"\n".to_string();
            if let Some(default) = default {
                text += &format!("default_drive = \"{default}\"\n");
            }
            for (id, repositories) in drives {
                text += &format!(
                    "\n[[drives]]\nid = \"{id}\"\nname = \"the-{id}\"\nrepositories = {repositories:?}\n"
                );
            }
            fs::write(self.folder().join(HOST_TOML), text).unwrap();
            self
        }

        /// The `host.toml` of an account, which holds the drive `d1` and
        /// registers `repositories`, a TOML value, to it.
        fn account(self, repositories: &str) -> Computer {
            let folder = self.folder().join(ACCOUNTS).join("acc-a");
            fs::create_dir_all(&folder).unwrap();
            let tools = format!("[registered_repositories]\nd1 = {repositories}\n");
            weir_attach::write_attachment(
                &folder.join(HOST_TOML),
                &weir_attach::Attachment {
                    host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
                    account_id: "acc-a".into(),
                    cloud_origin: weir_attach::Origin::of_address("http://127.0.0.1:9").unwrap(),
                    drives: vec![weir_attach::Drive {
                        id: "d1".into(),
                        name: None,
                        stores: vec!["timber".into()],
                    }],
                    tools: toml::from_str(&tools).unwrap(),
                },
            )
            .unwrap();
            self
        }

        /// The drive a command takes in a checkout of `repository`.
        fn takes(
            &self,
            named: Option<&str>,
            variable: Option<&str>,
            repository: Option<RepositoryName>,
        ) -> SeamResult<Taken> {
            on_computer(named, variable, &self.folder(), || Ok(repository))
        }

        /// The records of `repository` in `drive`'s store, which syncs
        /// nowhere.
        fn records(&self, drive: &DriveId, repository: &RepositoryName) -> Client {
            Client::new(
                &self.state(),
                drive,
                repository,
                &[],
                None,
                None,
                starts_nothing(),
            )
        }

        /// A version of `repository` recorded in `drive`.
        fn publish(&self, drive: &DriveId, repository: &RepositoryName) {
            let publish = Publish {
                component: ComponentName::new("lib"),
                version: Version::new("0.1.0"),
                tag: "lib-v0.1.0".into(),
                revision: Revision::new("4f2a9c1"),
                branch: Branch::new("main"),
                index: Digest::of(b"0.1.0"),
                store: Source::new(Seam::Store, "registry ghcr.io/acme/app"),
                notes: None,
                link: None,
                outputs: vec![],
            };
            self.records(drive, repository)
                .record(&Record::Publish(publish))
                .unwrap();
        }

        fn begins_no_second_history(&self, taken: &Taken) -> SeamResult<()> {
            begins_no_second_history(taken, &app(), &self.state(), None, &starts_nothing())
        }
    }

    fn starts_nothing() -> Starter {
        Arc::new(|| panic!("a test started a serving process"))
    }

    fn refused<T: std::fmt::Debug>(answer: SeamResult<T>) -> String {
        match answer {
            Err(SeamError::Refused(refusal)) => refusal.said.unwrap_or_default(),
            other => panic!("it answered {other:?}"),
        }
    }

    // Requirement: A command's drive is the named one, else its repository's,
    // else the default

    #[test]
    fn a_drive_is_the_named_one_else_the_repositorys_else_the_default() {
        let computer = Computer::new().own(
            Some("d4"),
            &[("d1", &[]), ("d2", &[]), ("d3", &["acme/app"]), ("d4", &[])],
        );
        let asks = [
            (Some("d1"), Some("d2"), Some(app()), "d1", "--drive names"),
            (Some("the-d1"), None, Some(app()), "d1", "--drive names"),
            (
                Some(""),
                Some("d2"),
                Some(app()),
                "d2",
                "TIMBER_DRIVE names",
            ),
            (None, Some(""), Some(app()), "d3", "which keeps Acme/App"),
            (
                None,
                None,
                Some(named("acme", "site")),
                "d4",
                "default drive",
            ),
            (None, None, None, "d4", "default drive"),
        ];
        for (name, variable, repository, id, said) in asks {
            let taken = computer.takes(name, variable, repository).unwrap();
            assert_eq!(taken.id.as_str(), id);
            let line = taken.line();
            assert!(line.starts_with(&format!("drive {id}")), "{line}");
            assert!(line.contains(said), "{line}");
            assert_eq!(line.lines().count(), 1, "{line}");
        }
    }

    #[test]
    fn an_accounts_drive_is_taken_by_a_repositorys_name_now_or_earlier() {
        for repositories in [
            r#"["acme/app"]"#,
            r#"{ "acme/shop" = { id = 1, was = ["acme/app"] } }"#,
        ] {
            let computer = Computer::new().account(repositories);
            let taken = computer.takes(None, None, Some(app())).unwrap();
            assert_eq!(taken.id.as_str(), "d1", "{repositories}");
            assert_eq!(taken.from, Some(DriveFrom::Repository));
            assert!(taken.of_account);
        }
    }

    #[test]
    fn two_drives_that_keep_the_repository_are_refused_and_both_named() {
        let computer =
            Computer::new().own(Some("d1"), &[("d1", &["acme/app"]), ("d2", &["acme/app"])]);
        let said = refused(computer.takes(None, None, Some(app())));
        assert!(said.contains("`d1` and `d2`"), "{said}");
        assert!(said.contains("--drive"), "{said}");
        let taken = computer.takes(Some("d2"), None, Some(app())).unwrap();
        assert_eq!(taken.id.as_str(), "d2");
    }

    #[test]
    fn a_computer_with_no_host_toml_keeps_local_and_reads_no_repository() {
        let computer = Computer::new();
        let taken = on_computer(None, None, &computer.folder(), || {
            panic!("the repository was read")
        })
        .unwrap();
        assert_eq!(taken, Taken::alone(local(), None));
        assert!(taken.line().contains("no host.toml"), "{}", taken.line());
        let taken = computer.takes(None, Some("d2"), None).unwrap();
        assert_eq!(taken.id.as_str(), "d2");
    }

    #[test]
    fn a_repository_that_no_drive_keeps_is_refused_where_there_is_no_default() {
        let computer = Computer::new().account(r#"["acme/site"]"#);
        let said = refused(computer.takes(None, None, Some(app())));
        assert!(said.contains("Acme/App"), "{said}");
        assert!(said.contains("default_drive"), "{said}");
    }

    #[test]
    fn a_host_toml_that_does_not_read_is_unreadable_and_named() {
        let computer = Computer::new();
        let own = computer.folder().join(HOST_TOML);
        fs::write(&own, "drives = 5").unwrap();
        match computer.takes(None, None, Some(app())) {
            Err(SeamError::Unreadable(not)) => {
                let said = not.said.unwrap_or_default();
                assert!(said.contains(&own.display().to_string()), "{said}");
            }
            other => panic!("it answered {other:?}"),
        }
    }

    #[test]
    fn text_that_is_no_drives_id_and_no_drives_name_is_refused_naming_it() {
        let said = refused(Computer::new().takes(Some("a b"), None, None));
        assert!(said.contains("a b"), "{said}");
    }

    #[test]
    fn a_job_takes_its_drive_from_its_settings_alone() {
        let take = |named, variable| {
            let taken = in_job(named, variable).unwrap();
            (taken.id.as_str().to_string(), taken.from)
        };
        assert_eq!(take(None, None), (LOCAL.into(), None));
        assert_eq!(
            take(None, Some("d2")),
            ("d2".into(), Some(DriveFrom::Variable))
        );
        assert_eq!(
            take(Some("d1"), Some("d2")),
            ("d1".into(), Some(DriveFrom::Named))
        );
    }

    // Requirement: A command never begins a history again beside local's

    #[test]
    fn a_drive_with_no_history_is_refused_while_local_holds_one() {
        let computer = Computer::new().own(None, &[("d1", &["acme/app"])]);
        computer.publish(&local(), &app());
        let taken = computer.takes(None, None, Some(app())).unwrap();
        let said = refused(computer.begins_no_second_history(&taken));
        for words in [
            "Acme/App",
            "--drive local",
            "timber rebuild --drive d1",
            "--drive d1.",
        ] {
            assert!(said.contains(words), "{words}: {said}");
        }
        assert!(
            !open::folder(&computer.state(), &taken.id).exists(),
            "the refusal made a store"
        );

        // By the variable too, and never where a person names the drive.
        let variable = computer.takes(None, Some("d1"), None).unwrap();
        refused(computer.begins_no_second_history(&variable));
        for name in ["d1", LOCAL] {
            let taken = computer.takes(Some(name), None, None).unwrap();
            computer.begins_no_second_history(&taken).unwrap();
        }

        // Once the drive holds a version, the command goes on.
        computer.publish(&taken.id, &app());
        computer.begins_no_second_history(&taken).unwrap();
    }

    #[test]
    fn a_history_under_an_earlier_name_is_the_repositorys_too() {
        let computer =
            Computer::new().account(r#"{ "acme/app" = { id = 1, was = ["acme/old"] } }"#);
        computer.publish(&local(), &named("acme", "old"));
        let taken = computer.takes(None, None, Some(app())).unwrap();
        // The account's own folder is not given, so its store syncs nowhere.
        let said = refused(computer.begins_no_second_history(&taken));
        assert!(!said.contains("timber rebuild"), "{said}");
    }

    #[test]
    fn another_repositorys_history_in_local_holds_nothing_back() {
        let computer = Computer::new().own(None, &[("d1", &["acme/app"])]);
        let taken = computer.takes(None, None, Some(app())).unwrap();
        computer.begins_no_second_history(&taken).unwrap();
        assert!(!open::folder(&computer.state(), &local()).exists());
        computer.publish(&local(), &named("acme", "site"));
        computer.begins_no_second_history(&taken).unwrap();
    }
}
