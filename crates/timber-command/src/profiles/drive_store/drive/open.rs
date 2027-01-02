//! The opening of timber's store for a drive: the drive a command names,
//! the store's folder in timber's state, the account whose `host.toml`
//! names the drive, and the store's tables, opened through weir-resident
//! as every tool of the family opens its store
//! (a-tool-opens-its-store-for-a-drive-through-weir-resident,
//! a-store-of-a-drive-is-named-by-its-store-and-its-drive,
//! a-store-syncs-with-its-object-while-host-toml-names-its-drive).

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, LazyLock};

use livestore_schema::query_builder::{OnConflict, QueryBuilderError, SqlQuery};
use livestore_schema::{
    Column, MaterializeContext, MaterializeError, Schema, SchemaBuilder, SqlStatement, Table,
};
use serde_json::{json, Value};
use timber_seams::{Seam, SeamError, SeamResult, Source, Why};
use tokio::sync::OnceCell;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{CallLabels, HostKey, KeyError, KeyName, KeyStore};
use weir_bounded::Halt;
use weir_resident::check::{Fields, Spoken};
use weir_resident::children::Children;
use weir_resident::registry_statement::RegistryStatements;
use weir_resident::store::{Build, DriveId, Folders, OpenError, OpenStore, Opening, STORES};
use weir_resident::sync::{Attached, AttachedTokens, Tokens};
use weir_resident::tasks::Tasks;

use super::events::{self, v1};
use super::job::JobSync;
use super::{MAKERS, SPOKEN};

/// The store's name: a drive's store is `timber_<drive>`.
pub const STORE: &str = "timber";

/// The drive whose store never syncs, and the one a command takes where it
/// names none on a computer with no `host.toml`, or in a CI job
/// (timber-takes-the-named-drive-else-its-repositorys-else-the-default).
/// weir names no such drive (a-drive-is-the-same-with-or-without-the-cloud),
/// so timber names it, and keeps it from every sync itself.
pub const LOCAL: &str = "local";

/// Whether `drive` is the drive [`LOCAL`].
pub fn is_local(drive: &DriveId) -> bool {
    drive.as_str() == LOCAL
}

/// The variable that names a command's drive where `--drive` does not.
pub const TIMBER_DRIVE: &str = "TIMBER_DRIVE";

/// The file of each account's folder that attaches the host to it, as
/// flume writes it.
pub const HOST_TOML: &str = "host.toml";

/// The first word of each call the host signs to the cloud, as flume's
/// attach names it.
const HOST_CALLS_WORD: &str = "boomdrive";

/// The scheme of the header of each call the host signs to the cloud.
const HOST_CALLS_SCHEME: &str = "BoomdriveHost";

/// The labels of each call that the host signs to the cloud.
pub fn call_labels() -> CallLabels {
    CallLabels::new(HOST_CALLS_WORD, HOST_CALLS_SCHEME)
        .expect("the host's calls' labels are labels")
}

/// The source a drive that is no drive's id is refused as.
pub(super) fn drive_source() -> Source {
    Source::new(Seam::Host, "drive")
}

/// The drive that `named`, else `variable`, names, else `local`, each empty
/// one passed over: the drive a CI job takes, which reads no `host.toml`, and
/// the one of an id. A command on a computer takes its drive by
/// [`on_computer`](super::taken::on_computer). A drive
/// that is no drive's id, letters, digits, `-` and `_`, is refused naming
/// it before anything is read.
pub fn drive(named: Option<&str>, variable: Option<&str>) -> SeamResult<DriveId> {
    let drive = named
        .filter(|drive| !drive.is_empty())
        .or(variable.filter(|drive| !drive.is_empty()))
        .unwrap_or(LOCAL);
    DriveId::new(drive)
        .map_err(|error| SeamError::refused(&drive_source(), Why::Said, Some(error.to_string())))
}

/// The drive `local`.
pub fn local() -> DriveId {
    DriveId::new(LOCAL).expect("local is a drive")
}

/// The folder of the drive's store in timber's state folder `state`:
/// `stores/timber_<drive>/`.
pub fn folder(state: &Path, drive: &DriveId) -> PathBuf {
    state.join(STORES).join(store_id(drive))
}

/// The store's id, `timber_<drive>`.
pub fn store_id(drive: &DriveId) -> String {
    format!("{STORE}_{}", drive.as_str())
}

/// timber's store as the cloud speaks it, given beside its schema at each
/// opening, so weir checks each event of a commit as the cloud would check
/// its push: the events [`SPOKEN`] names, the generated builder of
/// each event's checker, and [`MAKERS`] (weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store).
pub fn spoken() -> Spoken {
    Spoken {
        names: SPOKEN,
        checker: events::checker,
        makers: MAKERS,
    }
}

/// The fields that hold a name out of a repository, or words with one, in
/// each event of the store: a long name with a digit there is no
/// secret, and only a path under a home, a temporary folder or a volume is
/// one. Each envelope, statement and signature is among them, since its base64 is
/// a long run too. A line that waits holds a value of the policy file whole,
/// which is named down to four parts within it, as deep as a new channel's
/// `require/0/signers/0`; a text deeper than that is held to each form of
/// secret.
const REPOSITORY_NAMES: &[(&str, &str)] = &[
    ("v1.ApplyFinished", "/component"),
    ("v1.ApplyFinished", "/installation"),
    ("v1.ApplyFinished", "/answer/source/profile"),
    ("v1.ApplyFinished", "/answer/words"),
    ("v1.ApplyJobStarted", "/component"),
    ("v1.ApplyJobStarted", "/installation"),
    ("v1.ApplyRetryRequested", "/component"),
    ("v1.ApplyRetryRequested", "/installation"),
    ("v1.ApplyStarted", "/component"),
    ("v1.ApplyStarted", "/installation"),
    ("v1.ApplyStarted", "/channel"),
    ("v1.ApplyTimedOut", "/component"),
    ("v1.ApplyTimedOut", "/installation"),
    ("v1.ChannelClosed", "/component"),
    ("v1.ChannelClosed", "/channel"),
    ("v1.ChannelClosed", "/branch"),
    ("v1.Declared", "/branch"),
    ("v1.Declared", "/installations/*/component"),
    ("v1.Declared", "/installations/*/installation"),
    ("v1.Declared", "/installations/*/channel"),
    ("v1.Declared", "/installations/*/runs/ci"),
    ("v1.Declared", "/installations/*/runs/kind"),
    ("v1.Declared", "/installations/*/runs/schedule"),
    ("v1.Declared", "/installations/*/runs/preview"),
    ("v1.Declared", "/installations/*/runs/machine"),
    ("v1.Declared", "/installations/*/address"),
    ("v1.Declared", "/installations/*/agents/approvers/*"),
    ("v1.Declared", "/channels/*/component"),
    ("v1.Declared", "/channels/*/channel"),
    ("v1.Declared", "/channels/*/promotes_from"),
    ("v1.Declared", "/channels/*/after/*"),
    ("v1.Declared", "/channels/*/followers_see/*"),
    ("v1.Declared", "/channels/*/approvers/*"),
    ("v1.Declared", "/channels/*/require/*/check"),
    ("v1.Declared", "/channels/*/require/*/suite"),
    ("v1.Declared", "/channels/*/require/*/installation"),
    ("v1.Declared", "/channels/*/require/*/signers/*"),
    ("v1.Declared", "/waits/*/component"),
    ("v1.Declared", "/waits/*/channel"),
    ("v1.Declared", "/waits/*/installation"),
    ("v1.Declared", "/waits/*/changes/*/key/*"),
    ("v1.Declared", "/waits/*/changes/*/from"),
    ("v1.Declared", "/waits/*/changes/*/from/*"),
    ("v1.Declared", "/waits/*/changes/*/from/*/*"),
    ("v1.Declared", "/waits/*/changes/*/from/*/*/*"),
    ("v1.Declared", "/waits/*/changes/*/from/*/*/*/*"),
    ("v1.Declared", "/waits/*/changes/*/to"),
    ("v1.Declared", "/waits/*/changes/*/to/*"),
    ("v1.Declared", "/waits/*/changes/*/to/*/*"),
    ("v1.Declared", "/waits/*/changes/*/to/*/*/*"),
    ("v1.Declared", "/waits/*/changes/*/to/*/*/*/*"),
    ("v1.Declared", "/waits/*/may_sign/*"),
    ("v1.Declared", "/withdrawn/*/component"),
    ("v1.Declared", "/withdrawn/*/version"),
    ("v1.Declared", "/withdrawn/*/reason"),
    ("v1.Declared", "/statement"),
    ("v1.PolicyLanded", "/branch"),
    ("v1.PolicyLanded", "/envelope"),
    ("v1.PolicySigned", "/branch"),
    ("v1.PolicySigned", "/envelope"),
    ("v1.PolicySigned", "/channels/*/component"),
    ("v1.PolicySigned", "/channels/*/channel"),
    ("v1.PolicySigned", "/installations/*/component"),
    ("v1.PolicySigned", "/installations/*/installation"),
    ("v1.Promoted", "/component"),
    ("v1.Promoted", "/channel"),
    ("v1.Promoted", "/envelope"),
    ("v1.Published", "/component"),
    ("v1.Published", "/version"),
    ("v1.Published", "/tag"),
    ("v1.Published", "/branch"),
    ("v1.Published", "/store"),
    ("v1.Published", "/notes/last"),
    ("v1.Published", "/notes/text"),
    ("v1.Published", "/outputs/*/name"),
    ("v1.Published", "/outputs/*/projection"),
    ("v1.Published", "/outputs/*/address"),
    ("v1.Published", "/link/envelope"),
    ("v1.Refused", "/branch"),
    ("v1.Refused", "/component"),
    ("v1.Refused", "/version"),
    ("v1.Refused", "/channel"),
    ("v1.Refused", "/installation"),
    ("v1.Refused", "/source/profile"),
    ("v1.Refused", "/words"),
    ("v1.Reported", "/component"),
    ("v1.Reported", "/installation"),
    ("v1.Reported", "/channel"),
    ("v1.Reported", "/envelope"),
    ("v1.RunCarried", "/envelope"),
    ("v1.SignedPolicyOffered", "/branch"),
    ("v1.SignedPolicyOffered", "/statement"),
    ("v1.SignedPolicyOffered", "/signature"),
];

/// The field that may hold a path of the computer in a store with no sync:
/// a publish's store, which names a layout by its folder and is never
/// cleaned, since every reader of the version opens the store it names. A
/// refusal's source and words are recorded with no path.
const PATHS: &[(&str, &str)] = &[("v1.Published", "/store")];

/// What timber says of its events' fields at an opening that `syncs` or
/// has no sync: [`REPOSITORY_NAMES`], and [`PATHS`] only with no sync, since
/// weir refuses an opening that names a path's field and can sync.
fn fields(syncs: bool) -> Fields {
    Fields {
        paths: if syncs { &[] } else { PATHS },
        repository_names: REPOSITORY_NAMES,
        ..Fields::default()
    }
}

/// The most children of a process that reads the host's key: weir-resident
/// runs a read of the key beside this limit, and timber starts no other
/// child through it.
const CHILDREN: usize = 1;

/// The host's credential store, reached at each ask for a sync token and
/// at no other time, so no opening, and no store with no backend, reads
/// it. Its program runs as a child of this process, through weir-resident's
/// child call, whose records lie in `children/` of timber's state folder
/// (each-process-a-tool-starts-goes-through-weir-residents-child-call). One
/// process makes one of it, so one sweep of that folder comes before its
/// first child.
pub struct HostCredentials {
    state: PathBuf,
    tasks: Tasks,
    children: OnceCell<Children>,
}

impl HostCredentials {
    /// The host's credential store, read by children of this process under
    /// `tasks`, with timber's state folder `state`.
    pub fn new(state: &Path, tasks: &Tasks) -> HostCredentials {
        HostCredentials {
            state: state.to_path_buf(),
            tasks: tasks.clone(),
            children: OnceCell::new(),
        }
    }

    /// This process's children, owned from the first read of the key.
    async fn children(&self) -> Result<Children, KeyError> {
        self.children
            .get_or_try_init(|| Children::own(&self.state, &self.tasks, CHILDREN))
            .await
            .cloned()
            .map_err(|error| KeyError::Store {
                run: "the read of the host's key".into(),
                why: format!(
                    "could not be started from {}: {error}",
                    self.state.display()
                ),
            })
    }
}

impl KeyStore for HostCredentials {
    fn keep(&self, _: &KeyName, _: &HostKey) -> Result<(), KeyError> {
        Err(KeyError::Store {
            run: "the keep of a host's key".into(),
            why: "is not timber's: flume keeps the host's key as it attaches the host".into(),
        })
    }

    fn read<'a>(
        &'a self,
        name: &'a KeyName,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
        Box::pin(async move {
            let children = self.children().await?;
            weir_attach::credential_store(Arc::new(children), halt)
                .await?
                .read(name, halt)
                .await
        })
    }
}

/// Where the host's attachments lie, as sluice, flume and boom find them:
/// flume's accounts folder, each account's `host.toml` in a folder of its
/// own (a-hosts-attachment-lies-in-flumes-configuration-folder), with the
/// store of the host's key that a test gives, where one does.
#[derive(Clone)]
pub struct Accounts {
    folder: PathBuf,
    given: Option<Given>,
}

/// What a test gives in place of the host's own: the store of the host's
/// key, or the source of the sync tokens that the key would ask for.
#[derive(Clone)]
enum Given {
    Keys(Arc<dyn KeyStore + Send + Sync>),
    Tokens(Arc<dyn Tokens>),
}

/// The accounts that attach the host, in the order a ledger is looked for
/// in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attaching {
    /// Each account's id and its `host.toml`, the one that names the
    /// command's drive first and the others in the order of their
    /// folders' ids.
    pub accounts: Vec<(String, PathBuf)>,
    /// Each `host.toml` that does not read, with why.
    pub unread: Vec<String>,
}

impl Accounts {
    /// The accounts of the folder `folder`, whose host's key the host's
    /// credential store keeps.
    pub fn at(folder: &Path) -> Accounts {
        Accounts {
            folder: folder.to_path_buf(),
            given: None,
        }
    }

    /// The accounts of the folder `folder`, whose host's key `keys` keeps:
    /// a test's own, which reaches no credential store of the host.
    pub fn with_keys(folder: &Path, keys: Arc<dyn KeyStore + Send + Sync>) -> Accounts {
        Accounts {
            folder: folder.to_path_buf(),
            given: Some(Given::Keys(keys)),
        }
    }

    /// The accounts of the folder `folder`, whose stores sync with the
    /// tokens of `tokens`: a test's own, which asks no cloud for one.
    pub fn with_tokens(folder: &Path, tokens: Arc<dyn Tokens>) -> Accounts {
        Accounts {
            folder: folder.to_path_buf(),
            given: Some(Given::Tokens(tokens)),
        }
    }

    /// The accounts folder.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The `host.toml` that names `drive` and lists timber's store among
    /// its stores, as weir reads it: the first of the accounts, in the
    /// order of their folders' ids, that reads and does; none for the drive
    /// `local`, or where none does
    /// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    pub fn naming(&self, drive: &DriveId) -> Option<PathBuf> {
        self.named(drive).ok().flatten()
    }

    /// [`Accounts::naming`], but unreadable naming the file where none that
    /// reads names `drive` and one does not read, or the accounts folder
    /// where that does not: the file may name the drive, so it is no answer
    /// that none does (absent-refused-and-unreadable-are-three-answers).
    pub fn named(&self, drive: &DriveId) -> SeamResult<Option<PathBuf>> {
        if is_local(drive) {
            return Ok(None);
        }
        let mut unread = None;
        for path in self.host_tomls()? {
            match weir_attach::read_attachment(&path) {
                Ok(Some(attachment)) if attachment.syncs(STORE, drive.as_str()) => {
                    return Ok(Some(path))
                }
                Ok(_) => {}
                Err(error) => {
                    unread.get_or_insert_with(|| unattached(&path, &error));
                }
            }
        }
        unread.map_or(Ok(None), Err)
    }

    /// Whether this computer is attached to an account: a `host.toml` of
    /// these accounts is there, whether or not it reads, or their folder is
    /// there and does not.
    pub fn attach_this_computer(&self) -> bool {
        self.host_tomls().map_or(true, |paths| {
            paths
                .iter()
                .any(|path| !matches!(weir_attach::read_attachment(path), Ok(None)))
        })
    }

    /// Where each account's `host.toml` is or would be, in the order of the
    /// accounts' ids; none where there is no accounts folder.
    fn host_tomls(&self) -> SeamResult<Vec<PathBuf>> {
        let unread = |error: std::io::Error| unattached(&self.folder, &error);
        let entries = match std::fs::read_dir(&self.folder) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            entries => entries.map_err(unread)?,
        };
        let mut paths = Vec::new();
        for entry in entries {
            let folder = entry.map_err(unread)?.path();
            if folder.metadata().map_or(true, |found| found.is_dir()) {
                paths.push(folder.join(HOST_TOML));
            }
        }
        paths.sort();
        Ok(paths)
    }

    /// The accounts whose `host.toml` attaches the host, that of `drive`
    /// first, whatever stores each lists: each has a ledger.
    pub fn attaching(&self, drive: &DriveId) -> Attaching {
        let mut attaching = Attaching::default();
        let first = self.naming(drive);
        let paths = self.host_tomls().unwrap_or_else(|not| {
            attaching.unread.push(not.to_string());
            Vec::new()
        });
        for path in paths {
            match weir_attach::read_attachment(&path) {
                Ok(Some(attachment)) if first.as_ref() == Some(&path) => {
                    attaching.accounts.insert(0, (attachment.account_id, path));
                }
                Ok(Some(attachment)) => {
                    attaching.accounts.push((attachment.account_id, path));
                }
                Ok(None) => {}
                Err(error) => attaching.unread.push(error.to_string()),
            }
        }
        attaching
    }

    /// The id that the account whose `host.toml` names `drive` gives this
    /// host: none where none names it.
    pub fn host_of(&self, drive: &DriveId) -> Option<String> {
        weir_attach::read_attachment(&self.naming(drive)?)
            .ok()?
            .map(|attachment| attachment.host_id)
    }

    /// The first `host.toml` of the accounts, in the order of their
    /// folders' ids, that reads as an attachment, whatever drives it
    /// names: the host's attach; none where none does.
    pub fn first_attachment(&self) -> Option<PathBuf> {
        self.host_tomls()
            .ok()?
            .into_iter()
            .find(|path| matches!(weir_attach::read_attachment(path), Ok(Some(_))))
    }

    /// What attaches `drive`'s store to its object, where a `host.toml`
    /// names it and lists the store: none otherwise, and the store has no
    /// backend. The host's key is read from `host`, this process's reader of
    /// the host's credential store, but where a test gave a store of its
    /// own.
    pub fn attached(&self, drive: &DriveId, host: &Arc<HostCredentials>) -> Option<Attached> {
        Some(self.through(self.naming(drive)?, host))
    }

    /// What attaches a store through the `host.toml` at `host_toml`, the
    /// host's key read as [`Accounts::attached`] reads it.
    pub fn through(&self, host_toml: PathBuf, host: &Arc<HostCredentials>) -> Attached {
        let keys: Arc<dyn KeyStore + Send + Sync> = match &self.given {
            Some(Given::Tokens(tokens)) => {
                return Attached {
                    host_toml,
                    tokens: tokens.clone(),
                }
            }
            Some(Given::Keys(keys)) => keys.clone(),
            None => host.clone(),
        };
        let tokens = AttachedTokens::new(&host_toml, keys, call_labels());
        Attached {
            host_toml,
            tokens: Arc::new(tokens),
        }
    }

    /// The registry statements of the hosts these accounts attach, each
    /// signed by weir with the host's key, read at its ask
    /// (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
    pub fn statements(&self, host: &Arc<HostCredentials>) -> RegistryStatements {
        let keys: Arc<dyn KeyStore + Send + Sync> = match &self.given {
            Some(Given::Keys(keys)) => keys.clone(),
            _ => host.clone(),
        };
        RegistryStatements::new(keys, call_labels())
    }
}

/// A host's attachment at `path` that does not read, in the words `said`.
fn unattached(path: &Path, said: &dyn std::fmt::Display) -> SeamError {
    SeamError::unreadable(
        &Source::host(path),
        format!("the host's attachment at {}", path.display()),
        Some(said.to_string()),
    )
}

/// The accounts folder of flume's configuration: `flume/accounts/` under
/// `xdg_config_home`, else under `home`'s `.config`.
pub fn accounts_folder(xdg_config_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    let config = xdg_config_home
        .filter(|path| !path.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .or_else(|| home.map(|home| home.join(".config")))?;
    Some(config.join("flume").join("accounts"))
}

/// Each publish, by the sequence of its event, with its link's digest
/// and envelope as the event holds them, or neither where it holds no
/// link (timbers-records-are-events-of-its-store-for-each-drive).
pub static PUBLISHES: LazyLock<Table> = LazyLock::new(|| {
    Table::new("publishes")
        .column(Column::integer("seq").primary_key())
        .column(Column::text("repository"))
        .column(Column::text("component"))
        .column(Column::text("version"))
        .column(Column::text("tag"))
        .column(Column::text("revision"))
        .column(Column::text("branch"))
        .column(Column::text("index"))
        .column(Column::text("store"))
        .column(Column::json("notes").nullable())
        .column(Column::json("outputs"))
        .column(Column::text("link_digest").nullable())
        .column(Column::text("link").nullable())
        .column(Column::text("at"))
});

/// Each promotion, by the sequence of its event: a row for every
/// `Promoted` event, never a head alone, so a chain reads every entry
/// appended to it (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved).
pub static PROMOTIONS: LazyLock<Table> = LazyLock::new(|| {
    Table::new("promotions")
        .column(Column::integer("seq").primary_key())
        .column(Column::text("repository"))
        .column(Column::text("component"))
        .column(Column::text("channel"))
        .column(Column::text("index"))
        .column(Column::text("digest"))
        .column(Column::text("predecessor").nullable())
        .column(Column::text("envelope"))
});

/// Each report, by the sequence of its event.
pub static REPORTS: LazyLock<Table> = LazyLock::new(|| {
    Table::new("reports")
        .column(Column::integer("seq").primary_key())
        .column(Column::text("repository"))
        .column(Column::text("component"))
        .column(Column::text("installation"))
        .column(Column::text("channel"))
        .column(Column::text("index"))
        .column(Column::text("digest"))
        .column(Column::text("envelope"))
});

/// Each refusal, by the sequence of its event.
pub static REFUSALS: LazyLock<Table> = LazyLock::new(|| {
    Table::new("refusals")
        .column(Column::integer("seq").primary_key())
        .column(Column::text("repository"))
        .column(Column::text("act"))
        .column(Column::text("branch").nullable())
        .column(Column::text("revision").nullable())
        .column(Column::text("component").nullable())
        .column(Column::text("version").nullable())
        .column(Column::text("channel").nullable())
        .column(Column::text("installation").nullable())
        .column(Column::text("index").nullable())
        .column(Column::json("source"))
        .column(Column::text("words"))
        .column(Column::text("at"))
});

/// Each policy a landing declares, by the sequence of its event, so a
/// branch's newest is its row of the greatest sequence
/// (timbers-records-are-events-of-its-store-for-each-drive).
pub static POLICIES: LazyLock<Table> = LazyLock::new(|| {
    Table::new("policies")
        .column(Column::integer("seq").primary_key())
        .column(Column::text("repository"))
        .column(Column::text("branch"))
        .column(Column::text("revision"))
        .column(Column::json("installations"))
        .column(Column::json("channels"))
        .column(Column::json("publish").nullable())
        .column(Column::json("waits"))
        .column(Column::text("at"))
});

/// Each signed policy, by the sequence of its event, with the envelope as
/// the event holds it
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
pub static SIGNED_POLICIES: LazyLock<Table> = LazyLock::new(|| {
    Table::new("signed_policies")
        .column(Column::integer("seq").primary_key())
        .column(Column::text("repository"))
        .column(Column::text("branch"))
        .column(Column::text("revision"))
        .column(Column::text("policy"))
        .column(Column::text("digest"))
        .column(Column::text("envelope"))
        .column(Column::json("channels"))
        .column(Column::json("installations"))
});

/// Each event of when an apply starts and how its run went, a start, a
/// run's begin and end, a lapse and an ask, by the sequence of its event and
/// as the store holds it, whoever wrote it. No row says that it counts, since
/// timber's rule of when alone says so
/// (timber-records-each-apply-start-in-its-own-store,
/// a-start-counts-only-where-timbers-rule-makes-it).
pub static STARTS: LazyLock<Table> = LazyLock::new(|| {
    Table::new("starts")
        .column(Column::integer("seq").primary_key())
        .column(Column::text("repository"))
        .column(Column::text("component"))
        .column(Column::text("installation"))
        .column(Column::text("start"))
        .column(Column::text("name"))
        .column(Column::json("event"))
});

/// The row of `STARTS` of the event `e`, which names `start`.
macro_rules! start_row {
    ($e:expr, $start:expr, $context:expr) => {
        row(
            &STARTS,
            [
                ("seq", seq($context)),
                ("repository", json!($e.repository.0)),
                ("component", json!($e.component.0)),
                ("installation", json!($e.installation.0)),
                ("start", json!($start.0)),
                ("name", json!($context.event.name)),
                ("event", json!($e)),
            ],
        )
    };
}

/// The sequence of the event a materializer is given, its place in the
/// store's log.
fn seq(context: &MaterializeContext<'_>) -> Value {
    json!(context.event.seq_num.global)
}

/// The store's LiveStore schema, which weir builds at the opening: its seven
/// tables, and the materializer of
/// each event, which writes the event's row by its sequence, so an event
/// read again leaves one row
/// (timbers-records-are-events-of-its-store-for-each-drive). An event that
/// no question of timber's reads from a table is no row: its materializer
/// writes nothing.
pub fn schema() -> SchemaBuilder {
    let (publishes, promotions, reports, refusals, policies, signed) = (
        &*PUBLISHES,
        &*PROMOTIONS,
        &*REPORTS,
        &*REFUSALS,
        &*POLICIES,
        &*SIGNED_POLICIES,
    );
    Schema::builder()
        .table(publishes.clone())
        .table(promotions.clone())
        .table(reports.clone())
        .table(refusals.clone())
        .table(policies.clone())
        .table(signed.clone())
        .table(STARTS.clone())
        .materialize::<v1::ApplyStarted, _>(|e, context| start_row!(e, e.id, context))
        .materialize::<v1::ApplyJobStarted, _>(|e, context| start_row!(e, e.start, context))
        .materialize::<v1::ApplyFinished, _>(|e, context| start_row!(e, e.start, context))
        .materialize::<v1::ApplyTimedOut, _>(|e, context| start_row!(e, e.start, context))
        .materialize::<v1::ApplyRetryRequested, _>(|e, context| start_row!(e, e.start, context))
        .materialize::<v1::ChannelClosed, _>(|_, _| Ok(()))
        .materialize::<v1::PolicyLanded, _>(|_, _| Ok(()))
        .materialize::<v1::RunCarried, _>(|_, _| Ok(()))
        .materialize::<v1::SignedPolicyOffered, _>(|_, _| Ok(()))
        .materialize::<v1::Declared, _>(move |e, context| {
            row(
                policies,
                [
                    ("seq", seq(context)),
                    ("repository", json!(e.repository.0)),
                    ("branch", json!(e.branch)),
                    ("revision", json!(e.revision.0)),
                    ("installations", json!(e.installations)),
                    ("channels", json!(e.channels)),
                    ("publish", json!(e.publish)),
                    ("waits", json!(e.waits)),
                    ("at", json!(e.at)),
                ],
            )
        })
        .materialize::<v1::PolicySigned, _>(move |e, context| {
            row(
                signed,
                [
                    ("seq", seq(context)),
                    ("repository", json!(e.repository.0)),
                    ("branch", json!(e.branch)),
                    ("revision", json!(e.revision.0)),
                    ("policy", json!(e.policy.0)),
                    ("digest", json!(e.digest.0)),
                    ("envelope", json!(e.envelope.0)),
                    ("channels", json!(e.channels)),
                    ("installations", json!(e.installations)),
                ],
            )
        })
        .materialize::<v1::Published, _>(move |e, context| {
            row(
                publishes,
                [
                    ("seq", seq(context)),
                    ("repository", json!(e.repository.0)),
                    ("component", json!(e.component.0)),
                    ("version", json!(e.version.0)),
                    ("tag", json!(e.tag)),
                    ("revision", json!(e.revision.0)),
                    ("branch", json!(e.branch)),
                    ("index", json!(e.index.0)),
                    ("store", json!(e.store)),
                    ("notes", json!(e.notes)),
                    ("outputs", json!(e.outputs)),
                    (
                        "link_digest",
                        json!(e.link.as_ref().map(|link| &link.digest.0)),
                    ),
                    ("link", json!(e.link.as_ref().map(|link| &link.envelope.0))),
                    ("at", json!(e.at)),
                ],
            )
        })
        .materialize::<v1::Promoted, _>(move |e, context| {
            row(
                promotions,
                [
                    ("seq", seq(context)),
                    ("repository", json!(e.repository.0)),
                    ("component", json!(e.component.0)),
                    ("channel", json!(e.channel.0)),
                    ("index", json!(e.index.0)),
                    ("digest", json!(e.digest.0)),
                    ("predecessor", json!(e.predecessor)),
                    ("envelope", json!(e.envelope.0)),
                ],
            )
        })
        .materialize::<v1::Reported, _>(move |e, context| {
            row(
                reports,
                [
                    ("seq", seq(context)),
                    ("repository", json!(e.repository.0)),
                    ("component", json!(e.component.0)),
                    ("installation", json!(e.installation.0)),
                    ("channel", json!(e.channel.0)),
                    ("index", json!(e.index.0)),
                    ("digest", json!(e.digest.0)),
                    ("envelope", json!(e.envelope.0)),
                ],
            )
        })
        .materialize::<v1::Refused, _>(move |e, context| {
            row(
                refusals,
                [
                    ("seq", seq(context)),
                    ("repository", json!(e.repository.0)),
                    ("act", json!(e.act)),
                    ("branch", json!(e.branch)),
                    ("revision", json!(e.revision)),
                    ("component", json!(e.component)),
                    ("version", json!(e.version)),
                    ("channel", json!(e.channel)),
                    ("installation", json!(e.installation)),
                    ("index", json!(e.index)),
                    ("source", json!(e.source)),
                    ("words", json!(e.words)),
                    ("at", json!(e.at)),
                ],
            )
        })
}

/// The statement that writes `values` as `table`'s row under its
/// sequence, replacing the row it finds there.
fn row<const N: usize>(
    table: &Table,
    values: [(&str, Value); N],
) -> Result<SqlStatement, MaterializeError> {
    sql(table
        .query()
        .insert(values)
        .on_conflict(&["seq"], OnConflict::Replace)
        .as_sql())
}

fn sql(query: Result<SqlQuery, QueryBuilderError>) -> Result<SqlStatement, MaterializeError> {
    query
        .map(SqlStatement::from)
        .map_err(|e| MaterializeError::Other(e.to_string()))
}

/// How a drive's store syncs, one way or none: through the `host.toml`
/// that names the drive on an attached host, or by a GitHub Actions job's
/// identity, with no `host.toml`
/// (a-store-syncs-with-its-object-while-host-toml-names-its-drive,
/// a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity).
#[derive(Clone, Debug)]
pub enum SyncBy {
    Host(Attached),
    Job(JobSync),
}

/// The folders timber gives weir at each opening: its state folder `state`
/// as both its data folder and its state folder, so the store of every
/// drive, synced or not, lies in `stores/timber_<drive>/` of `state`, where
/// timber has always kept it. timber keeps no drive's store in its data
/// folder yet, as a-history-that-only-its-host-holds-lives-in-the-data-folder
/// asks of a store with no backend.
pub fn folders(state: &Path) -> Folders {
    Folders {
        data: state.to_path_buf(),
        state: state.to_path_buf(),
    }
}

/// This binary's build, which weir names the store's tables by, so a
/// store that another build of timber filled is built again from its log
/// at the opening (every-copy-of-a-stores-tables-names-the-build-that-filled-them):
/// the tree of its files and the build that made it, as `timber --version`
/// prints them (a-stores-build-is-a-digest-of-the-code-that-fills-its-tables).
pub fn build() -> Build {
    let ours = crate::version::ours();
    Build::new(&ours.tree, &ours.built_by)
}

/// Opens the drive's store, `stores/timber_<drive>/` of `state`, through
/// weir-resident on the current runtime, with [`spoken`], [`schema`],
/// [`build`] and what timber says of its events' fields,
/// synced as `sync` says: attached through the `host.toml` that names the
/// drive, or with the job's sync, its origin, its principal and its
/// source of tokens, for a drive other than `local`, whose source is
/// never asked, and for a job a test stands in with no cloud
/// ([`JobSync::syncs`]); with no backend otherwise. A job whose sync does not read
/// opens nothing, and its words name the store's folder. Its end runs on
/// `tasks`, when `stop` is cancelled or the store is shut.
pub async fn open(
    state: &Path,
    drive: &DriveId,
    sync: Option<SyncBy>,
    tasks: &TaskTracker,
    stop: CancellationToken,
) -> Result<OpenStore, OpenError> {
    let mut opening = Opening::new(
        &folders(state),
        STORE,
        drive.as_str(),
        schema(),
        spoken(),
        build(),
    );
    match sync {
        Some(SyncBy::Host(attached)) => opening.attached = Some(attached),
        Some(SyncBy::Job(job)) if is_local(drive) || !job.syncs() => {}
        Some(SyncBy::Job(job)) => {
            opening.given = Some(job.given().map_err(|why| OpenError::Folder {
                folder: folder(state, drive),
                why,
            })?);
        }
        None => {}
    }
    opening.fields = fields(opening.attached.is_some() || opening.given.is_some());
    weir_resident::store::open(opening, tasks, stop).await
}

#[cfg(test)]
pub(super) mod tests {
    use livestore_schema::EventInput;
    use weir_resident::health::SyncHealth;
    use weir_resident::kit::{self, Kit, Setup};
    use weir_resident::sync::Backend;

    use super::*;
    use crate::profiles::drive_store::drive::events::Event;
    use crate::profiles::drive_store::drive::job;
    use crate::profiles::loopback::Loopback;
    use crate::profiles::signer::workflow::{TOKEN_BEARER, TOKEN_URL};

    fn local() -> DriveId {
        DriveId::new(LOCAL).unwrap()
    }

    async fn opened(kit: &Kit, drive: &DriveId, attached: Option<Attached>) -> OpenStore {
        opened_by(kit, drive, attached.map(SyncBy::Host)).await
    }

    async fn opened_by(kit: &Kit, drive: &DriveId, sync: Option<SyncBy>) -> OpenStore {
        open(
            kit.state(),
            drive,
            sync,
            kit.tasks().tracker(),
            kit.tasks().token().child_token(),
        )
        .await
        .unwrap_or_else(|error| panic!("the store did not open: {error}"))
    }

    /// The host's credential store, read by children of the kit's tasks.
    fn credentials(kit: &Kit) -> Arc<HostCredentials> {
        Arc::new(HostCredentials::new(kit.state(), kit.tasks()))
    }

    /// Example `n` of `event` in the schema that the generated events hold, the
    /// one the store writes by.
    pub(crate) fn example_of(event: &str, n: usize) -> Value {
        let (_, text) = v1::SCHEMA
            .files
            .iter()
            .find(|(name, _)| *name == event)
            .unwrap_or_else(|| panic!("the schema holds no {event}"));
        let file: Value = serde_json::from_str(text).unwrap();
        file["examples"][n].clone()
    }

    fn published() -> v1::Published {
        serde_json::from_value(example_of("Published", 0)).unwrap()
    }

    fn rows(store: &OpenStore, table: &str) -> Vec<Value> {
        store
            .tables()
            .expect("the store is open")
            .rows(&format!("select * from \"{table}\""), &[])
            .unwrap()
            .into_iter()
            .map(Value::Object)
            .collect()
    }

    /// Writes the account `account`'s `host.toml` in `accounts`, attaching
    /// the host to the cloud at an origin that refuses every connection for
    /// `drives`, each listing timber's store.
    fn attach(accounts: &Path, account: &str, drives: &[&str]) {
        attach_listing(accounts, account, drives, &[STORE]);
    }

    /// [`attach`], each drive listing the stores `stores`.
    fn attach_listing(accounts: &Path, account: &str, drives: &[&str], stores: &[&str]) {
        let folder = accounts.join(account);
        std::fs::create_dir_all(&folder).unwrap();
        let attachment = weir_attach::Attachment {
            host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
            account_id: account.into(),
            cloud_origin: weir_attach::Origin::of_address("http://127.0.0.1:9").unwrap(),
            drives: drives
                .iter()
                .map(|id| weir_attach::Drive {
                    id: (*id).to_string(),
                    name: None,
                    stores: stores.iter().map(ToString::to_string).collect(),
                })
                .collect(),
            tools: Default::default(),
        };
        weir_attach::write_attachment(&folder.join(HOST_TOML), &attachment).unwrap();
    }

    #[test]
    fn the_store_of_a_drive_is_its_folder_of_timbers_state() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            assert_eq!(store.id(), "timber_local");
            assert_eq!(store.folder(), kit.state().join("stores/timber_local"));
            assert_eq!(store.folder(), folder(kit.state(), &local()));
            let d1 = DriveId::new("d1").unwrap();
            assert_eq!(
                folder(kit.state(), &d1),
                kit.state().join("stores/timber_d1")
            );
        });
    }

    #[test]
    fn the_drive_local_has_no_backend_whatever_an_account_names() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = Accounts::at(&kit.state().join("accounts"));
            attach(accounts.folder(), "acc-a", &[LOCAL, "d1"]);
            assert_eq!(accounts.naming(&local()), None);
            let store = opened(
                &kit,
                &local(),
                accounts.attached(&local(), &credentials(&kit)),
            )
            .await;
            assert!(matches!(store.backend(), Backend::None));
            assert_eq!(store.health(), SyncHealth::NoBackend);
        });
    }

    #[test]
    fn a_drive_syncs_through_the_first_account_that_names_it() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = Accounts::at(&kit.state().join("accounts"));
            let (d1, d2) = (DriveId::new("d1").unwrap(), DriveId::new("d2").unwrap());
            assert_eq!(accounts.naming(&d1), None, "no account is attached yet");
            attach(accounts.folder(), "acc-c", &["d1", "d2"]);
            attach(accounts.folder(), "acc-b", &["d2"]);
            attach(accounts.folder(), "acc-a", &["d3"]);
            std::fs::create_dir_all(accounts.folder().join("acc-0")).unwrap();
            std::fs::write(
                accounts.folder().join("acc-0").join(HOST_TOML),
                "not toml [",
            )
            .unwrap();
            assert_eq!(
                accounts.naming(&d1),
                Some(accounts.folder().join("acc-c").join(HOST_TOML))
            );
            assert_eq!(
                accounts.naming(&d2),
                Some(accounts.folder().join("acc-b").join(HOST_TOML))
            );
            assert_eq!(accounts.naming(&DriveId::new("d4").unwrap()), None);
            let attached = accounts
                .attached(&d2, &credentials(&kit))
                .expect("acc-b attaches d2");
            assert_eq!(
                attached.host_toml,
                accounts.folder().join("acc-b").join(HOST_TOML)
            );
            let none = opened(
                &kit,
                &DriveId::new("d4").unwrap(),
                accounts.attached(&DriveId::new("d4").unwrap(), &credentials(&kit)),
            )
            .await;
            assert_eq!(none.health(), SyncHealth::NoBackend);
        });
    }

    // Requirement: A drive's store syncs while an account's host.toml names it
    // Scenario: A host.toml that names the drive and not the store

    #[test]
    fn a_drive_whose_host_toml_lists_no_store_timber_has_no_backend() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = Accounts::at(&kit.state().join("accounts"));
            let d1 = DriveId::new("d1").unwrap();
            attach_listing(accounts.folder(), "acc-a", &["d1"], &["boom"]);
            assert_eq!(accounts.naming(&d1), None);
            assert!(accounts.attached(&d1, &credentials(&kit)).is_none());
            let host_toml = accounts.folder().join("acc-a").join(HOST_TOML);
            let attached = accounts.through(host_toml, &credentials(&kit));
            let store = opened(&kit, &d1, Some(attached)).await;
            assert!(matches!(store.backend(), Backend::None));
            assert_eq!(store.health(), SyncHealth::NoBackend);
        });
    }

    // Requirement: The store opens as the cloud speaks it
    // Scenario: The spoken versions

    #[test]
    fn the_events_spoken_are_the_generated_ones_and_none_names_its_maker() {
        let spoken = spoken();
        assert_eq!(spoken.names, events::NAMES);
        assert!(!spoken.names.is_empty());
        assert!(spoken.makers.is_empty(), "{:?}", spoken.makers);
        let schema = schema().build();
        let defined: std::collections::BTreeSet<&str> = schema
            .events()
            .iter()
            .map(|event| event.name.as_str())
            .collect();
        assert_eq!(defined, events::NAMES.iter().copied().collect());
    }

    /// The host's key is read by a child of this process, through
    /// weir-resident's child call, so a halt set before the read starts no
    /// program and the read says so
    /// (each-process-a-tool-starts-goes-through-weir-residents-child-call).
    #[test]
    fn the_hosts_key_is_read_through_a_child_that_a_halt_never_starts() {
        kit::run(Setup::default(), |kit| async move {
            let credentials = credentials(&kit);
            assert!(!kit.state().join("children").exists(), "a child was made");
            let name = KeyName::of(&kit.state().join("accounts/acc-a").join(HOST_TOML)).unwrap();
            let halt = Halt::default();
            halt.halt();
            match credentials.read(&name, &halt).await {
                Err(KeyError::Halted { .. }) => {}
                Err(other) => panic!("the read ended with {other}"),
                Ok(_) => panic!("a key was read past its halt"),
            }
            assert!(kit.state().join("children").is_dir());
        });
    }

    // Requirement: A job syncs its drive's store by its identity

    /// A stand-in of the job's token endpoint that gives no token, so a
    /// sync's ask sends nothing to its cloud.
    fn no_token() -> Loopback {
        Loopback::start(|_| (500, json!({ "message": "no token here" }).to_string()))
    }

    #[test]
    fn a_jobs_store_syncs_with_its_object_at_the_jobs_cloud_as_the_job() {
        let (endpoint, cloud) = (no_token(), job::stand_ins::cloud(404, json!({})));
        let job = job::stand_ins::standing_in(&endpoint, &cloud);
        kit::run(Setup::default(), |kit| async move {
            let d1 = DriveId::new("d1").unwrap();
            let store = opened_by(&kit, &d1, Some(SyncBy::Job(job))).await;
            assert_eq!(
                store.backend(),
                &Backend::Given {
                    origin: weir_attach::Origin::of_address(cloud.address()).unwrap(),
                    principal: "job:gh-repo-7".into(),
                }
            );
        });
    }

    #[test]
    fn a_job_that_sets_no_timber_cloud_syncs_with_timbers_cloud() {
        let endpoint = no_token();
        let url = format!("{}/token?api-version=2.0", endpoint.address());
        let job = job::stand_ins::job(&[
            (job::GITHUB_ACTIONS, "true"),
            (job::GITHUB_REPOSITORY_ID, "7"),
            (TOKEN_URL, &url),
            (TOKEN_BEARER, "the job's bearer"),
        ])
        .unwrap();
        kit::run(Setup::default(), |kit| async move {
            let d1 = DriveId::new("d1").unwrap();
            let store = opened_by(&kit, &d1, Some(SyncBy::Job(job))).await;
            assert_eq!(
                store.backend(),
                &Backend::Given {
                    origin: weir_attach::Origin::of_address("https://app.timber.dev").unwrap(),
                    principal: "job:gh-repo-7".into(),
                }
            );
        });
    }

    #[test]
    fn a_jobs_local_store_has_no_backend_and_asks_its_source_nothing() {
        let (endpoint, cloud) = (
            job::stand_ins::token_endpoint(),
            job::stand_ins::cloud(404, json!({})),
        );
        let job = job::stand_ins::standing_in(&endpoint, &cloud);
        kit::run(Setup::default(), |kit| async move {
            let store = opened_by(&kit, &local(), Some(SyncBy::Job(job))).await;
            assert_eq!(store.backend(), &Backend::None);
            assert_eq!(store.health(), SyncHealth::NoBackend);
            let input = Event::Published(published()).input().unwrap();
            store.commit(vec![input]).await.unwrap();
            assert_eq!(rows(&store, "publishes").len(), 1);
            store.shut().await.unwrap();
        });
        assert!(endpoint.asked().is_empty(), "{:?}", endpoint.asked());
        assert!(cloud.asked().is_empty(), "{:?}", cloud.asked());
    }

    #[test]
    fn a_drive_of_no_drives_form_is_refused_naming_it() {
        for named in ["a b", "d/1", "über"] {
            match drive(Some(named), None) {
                Err(SeamError::Refused(refusal)) => {
                    assert_eq!(refusal.source, drive_source());
                    let said = refusal.said.unwrap_or_default();
                    assert!(said.contains(named), "{said}");
                }
                other => panic!("the drive {named:?} answered {other:?}"),
            }
        }
        assert_eq!(drive(None, None).unwrap().as_str(), LOCAL);
        assert_eq!(drive(Some(""), Some("")).unwrap().as_str(), LOCAL);
        assert_eq!(drive(None, Some("d2")).unwrap().as_str(), "d2");
        assert_eq!(drive(Some("d1"), Some("d2")).unwrap().as_str(), "d1");
    }

    #[test]
    fn the_tables_write_a_row_for_each_event_by_its_sequence() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            let events = [
                ("v1.Published", example_of("Published", 0)),
                ("v1.Promoted", example_of("Promoted", 0)),
                ("v1.Promoted", example_of("Promoted", 1)),
                ("v1.Reported", example_of("Reported", 0)),
                ("v1.Refused", example_of("Refused", 0)),
                ("v1.Refused", example_of("Refused", 1)),
                ("v1.Declared", example_of("Declared", 0)),
                ("v1.PolicySigned", example_of("PolicySigned", 0)),
                ("v1.Declared", example_of("Declared", 1)),
                ("v1.ApplyStarted", example_of("ApplyStarted", 0)),
                ("v1.ChannelClosed", example_of("ChannelClosed", 0)),
                ("v1.PolicyLanded", example_of("PolicyLanded", 0)),
                ("v1.RunCarried", example_of("RunCarried", 0)),
                (
                    "v1.SignedPolicyOffered",
                    example_of("SignedPolicyOffered", 0),
                ),
                ("v1.Declared", example_of("Declared", 4)),
                ("v1.ApplyJobStarted", example_of("ApplyJobStarted", 0)),
                ("v1.ApplyFinished", example_of("ApplyFinished", 0)),
                ("v1.ApplyTimedOut", example_of("ApplyTimedOut", 0)),
                (
                    "v1.ApplyRetryRequested",
                    example_of("ApplyRetryRequested", 0),
                ),
            ];
            let inputs = events
                .iter()
                .map(|(name, args)| Event::read(name, args.clone()).unwrap().input().unwrap())
                .collect();
            store.commit(inputs).await.unwrap();
            for (table, count) in [
                ("publishes", 1),
                ("promotions", 2),
                ("reports", 1),
                ("refusals", 2),
                ("policies", 3),
                ("signed_policies", 1),
                ("starts", 5),
            ] {
                assert_eq!(rows(&store, table).len(), count, "{table}");
            }
            let signed = rows(&store, "signed_policies");
            let first = example_of("PolicySigned", 0);
            assert_eq!(signed[0]["seq"], 8);
            assert_eq!(json_of(&signed[0]["channels"]), first["channels"]);
            assert_eq!(json_of(&signed[0]["installations"]), first["installations"]);
            for column in [
                "repository",
                "branch",
                "revision",
                "policy",
                "digest",
                "envelope",
            ] {
                assert_eq!(signed[0][column], first[column], "{column}");
            }
            let starts = rows(&store, "starts");
            assert_eq!(starts[0]["seq"], 10);
            assert_eq!(starts[0]["start"], example_of("ApplyStarted", 0)["id"]);
            let publishes = rows(&store, "publishes");
            let published = example_of("Published", 0);
            assert_eq!(json_of(&publishes[0]["outputs"]), published["outputs"]);
            assert_eq!(json_of(&publishes[0]["notes"]), published["notes"]);
            assert_eq!(publishes[0]["link_digest"], published["link"]["digest"]);
            assert_eq!(publishes[0]["link"], published["link"]["envelope"]);
            let promotions = rows(&store, "promotions");
            assert_eq!(promotions[0]["seq"], 2);
            assert_eq!(promotions[1]["seq"], 3);
            assert_eq!(promotions[1]["predecessor"], Value::Null);
            let policies = rows(&store, "policies");
            assert_eq!(policies[0]["seq"], 7);
            assert_eq!(policies[0]["repository"], "acme/app");
            assert_eq!(policies[0]["branch"], "main");
            // A list that an example writes empty and the event may leave out is
            // left out of the row, as the store writes the event.
            let written = |n| {
                let event: v1::Declared =
                    serde_json::from_value(example_of("Declared", n)).unwrap();
                serde_json::to_value(event).unwrap()
            };
            let declared = written(0);
            assert_eq!(
                json_of(&policies[0]["installations"]),
                declared["installations"]
            );
            assert_eq!(json_of(&policies[0]["channels"]), declared["channels"]);
            assert!(declared.get("publish").is_none(), "{declared}");
            assert_eq!(policies[0]["publish"], Value::Null);
            let gated = written(1);
            assert_eq!(policies[1]["seq"], 9);
            assert_eq!(json_of(&policies[1]["channels"]), gated["channels"]);
            let started = written(4);
            assert_eq!(policies[2]["seq"], 15);
            assert!(started["publish"]["runs"].is_object(), "{started}");
            assert_eq!(json_of(&policies[2]["publish"]), started["publish"]);
            let refusals = rows(&store, "refusals");
            for (n, seq) in [(0, 5), (1, 6)] {
                assert_eq!(refusals[n]["seq"], seq);
                assert_eq!(refusals[n]["act"], example_of("Refused", n)["act"]);
            }
        });
    }

    /// No digest and no envelope of an event is taken for a secret: the store
    /// takes each published example of each event.
    #[test]
    fn every_example_of_every_event_is_committed() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            for name in events::NAMES {
                let (_, event) = name.split_once('.').unwrap();
                let examples = (0..).map(|n| example_of(event, n));
                let mut taken = 0;
                for args in examples.take_while(|args| !args.is_null()) {
                    let input = Event::write(name, args).unwrap().input().unwrap();
                    store
                        .commit(vec![input])
                        .await
                        .unwrap_or_else(|why| panic!("example {taken} of {name}: {why}"));
                    taken += 1;
                }
                assert!(taken > 0, "{name} has no example");
            }
            store.shut().await.unwrap();
        });
    }

    /// A json column's value, as the store answers it: its text read back,
    /// or the value itself.
    fn json_of(column: &Value) -> Value {
        match column {
            Value::String(text) => serde_json::from_str(text).unwrap(),
            other => other.clone(),
        }
    }

    #[test]
    fn an_event_its_check_refuses_is_refused_whole() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            let good = Event::Published(published()).input().unwrap();
            let mut refused: v1::Refused =
                serde_json::from_value(example_of("Refused", 0)).unwrap();
            refused.words = String::new();
            let bad = EventInput::from(refused);
            let answer = store.commit(vec![good, bad]).await;
            let words = answer.expect_err("the commit was taken").to_string();
            assert!(words.contains("v1.Refused"), "{words}");
            assert_eq!(rows(&store, "publishes").len(), 0);
        });
    }

    // Requirement: A read of an event leaves out what its schema lacks

    #[test]
    fn a_property_the_schema_lacks_is_never_written_and_is_left_out_of_a_read() {
        let reported = example_of("Reported", 0);
        let mut more = reported.clone();
        more["machine"] = json!("macos-15");
        let refused = Event::write("v1.Reported", more.clone())
            .expect_err("the store wrote a property that its schema lacks")
            .to_string();
        assert!(refused.contains("machine"), "{refused}");
        assert_eq!(Event::read("v1.Reported", more).unwrap().args(), reported);
    }

    // Requirement: A Declared installation's address may be left out

    #[test]
    fn address_over_http_is_refused() {
        let declared = example_of("Declared", 0);
        assert!(Event::read("v1.Declared", declared.clone()).is_ok());
        let mut over_http = declared;
        over_http["installations"][0]["address"] = json!("http://site.acme.example");
        let refused = Event::read("v1.Declared", over_http.clone()).expect_err("the store read it");
        assert!(refused.to_string().contains("v1.Declared"), "{refused}");

        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            let good = Event::Published(published()).input().unwrap();
            let bad = EventInput::from(serde_json::from_value::<v1::Declared>(over_http).unwrap());
            let answer = store.commit(vec![good, bad]).await;
            let words = answer.expect_err("the commit was taken").to_string();
            assert!(words.contains("v1.Declared"), "{words}");
            assert!(words.contains("address"), "{words}");
            assert_eq!(rows(&store, "publishes").len(), 0);
            assert_eq!(rows(&store, "policies").len(), 0);
        });
    }

    // Requirement: A Declared channel's gate holds to limits both ends check

    /// The store refuses a gate outside its limits, and an approver that is
    /// no team
    /// (a-stores-gate-records-use-the-gates-words).
    #[test]
    fn gate_outside_its_limits_is_refused() {
        let declared = example_of("Declared", 0);
        assert!(Event::read("v1.Declared", declared.clone()).is_ok());
        let stable = |mut declared: Value, key: &str, value: Value| {
            declared["channels"][1][key] = value;
            declared
        };
        for outside in [
            stable(declared.clone(), "policy", json!("sometimes")),
            stable(
                declared.clone(),
                "require",
                json!([{ "kind": "vibe", "signers": ["qa"] }]),
            ),
            stable(declared.clone(), "approvers", json!([""])),
            stable(declared.clone(), "approvers", json!(["mbr_7Q2"])),
            stable(declared.clone(), "approvers", json!(["@"])),
        ] {
            match Event::read("v1.Declared", outside.clone()) {
                Err(weir_instance::Refused::Failed { name, .. }) => {
                    assert_eq!(name, "v1.Declared", "{outside}");
                }
                other => panic!("the store answered {other:?} for {outside}"),
            }
        }
        let no_team = stable(declared, "approvers", json!(["mbr_7Q2"]));
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            let good = Event::Published(published()).input().unwrap();
            let bad = EventInput::from(serde_json::from_value::<v1::Declared>(no_team).unwrap());
            let answer = store.commit(vec![good, bad]).await;
            let words = answer.expect_err("the commit was taken").to_string();
            assert!(words.contains("v1.Declared"), "{words}");
            assert!(words.contains("approvers"), "{words}");
            assert_eq!(rows(&store, "publishes").len(), 0);
            assert_eq!(rows(&store, "policies").len(), 0);
        });
    }
}
