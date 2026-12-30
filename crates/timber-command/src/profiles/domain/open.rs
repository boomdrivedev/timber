//! The opening of the store `ledger_local`: its folder in timber's data,
//! its one table and each event's materializer, and the store as the cloud
//! speaks it, opened through weir-resident with no backend
//! (a-tool-opens-its-store-for-a-drive-through-weir-resident).

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use livestore_schema::query_builder::OnConflict;
use livestore_schema::{
    Column, MaterializeContext, MaterializeError, Schema, SchemaBuilder, SqlStatement, Table,
};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_resident::check::Spoken;
use weir_resident::store::{Folders, OpenError, OpenStore, Opening, STORES};

use super::events::{self, v1};
use super::fields::fields;
use super::moved::moved;
use super::MAKERS;
use crate::profiles::drive_store::drive::open::{build, folders, LOCAL};

/// The store's name: the ledger's store is `ledger_<drive>`.
pub const STORE: &str = "ledger";

/// The store's id, `ledger_local`: a local trust domain's ledger, whatever
/// drive a command names.
pub const STORE_ID: &str = "ledger_local";

/// The folder that holds each ledger, in timber's data folder the host's
/// own and in its state folder the copy of each account's
/// (a-history-that-only-its-host-holds-lives-in-the-data-folder).
pub const LEDGERS: &str = "ledger";

/// The host's own ledger's name in [`LEDGERS`].
const HOST: &str = "host";

/// The host's own ledger's folder in `folder`, `ledger/host/`: in timber's
/// data folder the folder that weir is given, in which it keeps the store as
/// it keeps every store, in `stores/ledger_local/`.
fn place(folder: &Path) -> PathBuf {
    folder.join(LEDGERS).join(HOST)
}

/// The folder of the store in timber's data folder `data`:
/// `ledger/host/stores/ledger_local/`.
pub fn folder(data: &Path) -> PathBuf {
    place(data).join(STORES).join(STORE_ID)
}

/// The file beside the store that keeps which key signs for the person on
/// this computer, in timber's data folder `data`:
/// `ledger/host/signing-key.json`.
pub fn signing_key(data: &Path) -> PathBuf {
    place(data).join("signing-key.json")
}

/// The folder in timber's data folder `data` that holds the host's own ledger
/// and what is kept beside it, which a backup puts back whole:
/// `ledger/host/`.
pub fn backed_up(data: &Path) -> PathBuf {
    place(data)
}

/// The file that keeps the ledger's last head, in timber's state folder
/// `state`, so that no restore of the ledger's folder puts it back too:
/// `ledger/host/last-head.json`.
pub fn last_head(state: &Path) -> PathBuf {
    place(state).join("last-head.json")
}

/// The folder in timber's state folder `state` that a store is moved from
/// ([`moved`]): `stores/ledger_local/`.
pub fn moved_from(state: &Path) -> PathBuf {
    state.join(STORES).join(STORE_ID)
}

/// The ledger's store as the cloud speaks it, given beside its schema at
/// each opening: each event name of the generated Rust, which is every event
/// of the pinned schema set, the generated builder of each event's checker,
/// and [`MAKERS`] (weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store).
pub fn spoken() -> Spoken {
    Spoken {
        names: events::NAMES,
        checker: events::checker,
        makers: MAKERS,
    }
}

/// Each entry, by its number: its event's name and arguments as the log
/// records them, its leaf, `sha256:` and the hex of the family's one leaf
/// of the event, and its time, where its event writes one.
pub static ENTRIES: LazyLock<Table> = LazyLock::new(|| {
    Table::new("entries")
        .column(Column::integer("seq").primary_key())
        .column(Column::text("name"))
        .column(Column::json("args"))
        .column(Column::text("leaf"))
        .column(Column::text("at").nullable())
});

/// `sha256:` and the hex of the family's one leaf of `event`.
pub fn leaf(event: &timber_verify::export::Event) -> String {
    format!("sha256:{}", timber_verify::export::leaf(event))
}

/// The statement that writes the entry of the event `context` is given,
/// under its number, replacing the row it finds there, so an event read
/// again leaves one row.
fn entry(context: &MaterializeContext<'_>) -> Result<SqlStatement, MaterializeError> {
    let event = context.event;
    let number = u64::try_from(event.seq_num.global)
        .map_err(|_| MaterializeError::Other("an event's number is below 0".into()))?;
    let parent = u64::try_from(event.parent_seq_num.global)
        .map_err(|_| MaterializeError::Other("an event's parent is below 0".into()))?;
    let leaf = leaf(&timber_verify::export::Event {
        number,
        parent,
        name: event.name.clone(),
        args: event.args.clone(),
        client: event.client_id.clone(),
        session: event.session_id.clone(),
    });
    let at = event.args.get("at").cloned().unwrap_or(Value::Null);
    ENTRIES
        .query()
        .insert([
            ("seq", json!(number)),
            ("name", json!(event.name)),
            ("args", event.args.clone()),
            ("leaf", json!(leaf)),
            ("at", at),
        ])
        .on_conflict(&["seq"], OnConflict::Replace)
        .as_sql()
        .map(SqlStatement::from)
        .map_err(|e| MaterializeError::Other(e.to_string()))
}

/// Each event of the generated set, materialized as an entry.
macro_rules! entries {
    ($builder:expr, $($event:ty),* $(,)?) => {
        $builder$(.materialize::<$event, _>(|_, context| entry(context)))*
    };
}

/// The store's LiveStore schema: its one table, `entries`, and the
/// materializer of each event of the pinned set, which writes the event's
/// entry by its number, so every event is an entry, one the profile maps
/// or one it answers by its name.
pub fn schema() -> SchemaBuilder {
    let builder: SchemaBuilder = Schema::builder().table(ENTRIES.clone());
    entries!(
        builder,
        v1::DriveAccessGranted,
        v1::DriveAccessRemoved,
        v1::DriveRetired,
        v1::DriveRetirementAsked,
        v1::DriveStarted,
        v1::FirstKeyRegistered,
        v1::HeadWritten,
        v1::HostKeyRegistered,
        v1::HostKeyRevoked,
        v1::LocalDomainJoined,
        v1::LocalDomainMade,
        v1::LocalOwnerKeyRegistered,
        v1::LocalOwnerKeyRevoked,
        v1::MachineKeyRegistered,
        v1::MachineKeyRevoked,
        v1::MemberKeyRegistered,
        v1::MemberKeyRevoked,
        v1::PlainKeyPolicyChanged,
        v1::RoleGranted,
        v1::RoleRemoved,
        v1::TeamMade,
        v1::TeamMemberAdded,
        v1::TeamMemberRemoved,
        v1::TeamRemoved,
        v1::TeamRenamed,
    )
}

/// Opens the store `ledger_local`, in `ledger/host/` of the data folder of
/// `at`, moved there first where the state folder of `at` holds it,
/// through weir-resident on the current runtime, with [`spoken`],
/// [`schema`], what [`fields`] says of its events and no backend. Its end
/// runs on `tasks`, when `stop` is cancelled or the store is shut. Another
/// opening holding it is [`OpenError::Held`].
pub async fn open(
    at: &Folders,
    tasks: &TaskTracker,
    stop: CancellationToken,
) -> Result<OpenStore, OpenError> {
    moved(&moved_from(&at.state), &folder(&at.data))?;
    let mut opening = Opening::new(
        &folders(&place(&at.data)),
        STORE,
        LOCAL,
        schema(),
        spoken(),
        build(),
    );
    opening.fields = fields();
    weir_resident::store::open(opening, tasks, stop).await
}
