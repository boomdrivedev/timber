//! The drive store's operations over timber's open store for a drive: a
//! promotion appended as one commit at the head the store's leader reads,
//! each channel's chain read in commit order across the repository's
//! roots, each publish, with its link whole, report and refusal recorded
//! and answered back,
//! each policy a landing declares recorded once where the repository's
//! newest declares other installations or channels and answered back,
//! each signed policy recorded once by its envelope's digest and answered
//! back as a chain is read
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it), and
//! the store's sync (timbers-records-are-events-of-its-store-for-each-drive,
//! the-ledger-is-a-signed-chain-held-behind-a-seam,
//! timbers-drive-store-appends-a-promotion-in-one-commit-of-its-leader);
//! and the store's tree, its size and root as weir reads them
//! (a-capability-is-built-once-in-the-context-responsible-for-it,
//! a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments,
//! each-stores-log-is-proved-by-a-hash-tree).
//!
//! Each operation runs in the store's leader, whoever leads it: the
//! serving process, or a command that opened the store alone. Its caller
//! holds the store's one lock across it, so an append's read of the head
//! and its commit are one step. No event is removed or rewritten, and each
//! table keeps a row for each event
//! (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved).
//!
//! A read says where it was read
//! (timbers-store-is-read-from-its-source-only-while-its-sync-is-connected-with-nothing-waiting,
//! a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up):
//! a store with no backend is its own source; a synced store is its
//! source while its sync is connected with nothing waiting and its copy
//! has caught up with its object, as weir's health says, and then the
//! moment is written to `<state>/read/timber_<drive>`; otherwise it is
//! answered as last read at that moment, with the sync's words, and
//! unreadable with them where it was never read so. An append takes only
//! a read from the source (nothing-acts-on-a-chain-read-as-last-read). A
//! record is held whatever the read, and waits on the host's copy
//! (a-refused-push-waits-on-its-copy-and-is-shown); a policy is compared
//! with the newest only while the store is read from its source, and
//! written whatever it holds otherwise, since a copy behind may lack a
//! newer one another host recorded.

use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use base64::Engine;
use livestore_schema::EventInput;
use livestore_sqlite::EventQuery;
use serde_json::{Map, Value};
use timber_seams::domain::{Root, Tree};
use timber_seams::keys::Place;
use timber_seams::{
    utc, utc_seconds, AccessTime, Act, ActRefused, AgentRules, AppliedBy, AppliedTo, ApplyAnswer,
    ApplyEvents, ApplyRecord, Branch, Chain, ChangeOf, ChannelId, ChannelName, Check, Claim,
    ClaimKind, CloudSync, ComponentName, DeclaredPolicy, Digest, Ecosystem, EcosystemName,
    EndsWith, Envelope, HeldReport, HeldReports, HeldSignedPolicies, InstallationAddress,
    InstallationId, InstallationName, InstallationReport, LineValues, NotesFrom, Placed,
    PolicyChannel, PolicyClaim, PolicyInstallation, Promotion, PromotionPolicy, Publish,
    PushRefusal, Read, Record, RepositoryName, Revision, Seam, SeamError, SeamResult, SignedPolicy,
    SignerId, SoakTime, Source, StartedBy, Stood, StoreEvent, StoreSync, Suite, SyncFailure, Team,
    Version, VersionNotes, VersionOutput, WaitingChange, WaitingLine, Why,
};
use timber_seams::{Taken, Took, REPOSITORY_COMPONENT};
use timber_verify::export::{self, chain_of, Document, TreeHash};
use weir_resident::health::SyncHealth;
use weir_resident::store::{DriveId, OpenStore};
use weir_words::Known;

use super::events::{v1, Event};
use super::job::SignedIn;
use super::open::{store_id, LOCAL, STORE};

/// The folder of timber's state that holds when each store was last read
/// from its source, beside weir's `stores/` and not in it.
pub const READ: &str = "read";

/// What the drive store keeps for one repository: the root it is bound for,
/// under which it appends and records, and the repository's roots, oldest
/// first, as the record of claimed versions names them, across which it
/// reads each chain (a-root-left-refuses-every-write-of-history).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keeping {
    bound: String,
    roots: Vec<String>,
}

impl Keeping {
    /// The records of `repository`, read across `roots`, oldest first:
    /// each lowercased, as the serving process names a repository, the
    /// bound root last where `roots` does not name it.
    pub fn new(repository: &RepositoryName, roots: &[RepositoryName]) -> Keeping {
        let spelled = |r: &RepositoryName| r.lowercased().to_string();
        let bound = spelled(repository);
        let mut kept: Vec<String> = Vec::new();
        for root in roots.iter().map(spelled) {
            if !kept.contains(&root) {
                kept.push(root);
            }
        }
        if !kept.contains(&bound) {
            kept.push(bound.clone());
        }
        Keeping { bound, roots: kept }
    }

    /// No repository's records: for a read of the store itself, such as the
    /// repositories it names.
    pub fn none() -> Keeping {
        Keeping {
            bound: String::new(),
            roots: Vec::new(),
        }
    }

    /// The records of the repository the binding names, `repository`, read
    /// across `roots`: unreadable naming the landing's remote where the
    /// binding names no owner and name of it, since every event names its
    /// repository so.
    pub fn of(
        repository: &SeamResult<RepositoryName>,
        roots: &[RepositoryName],
    ) -> SeamResult<Keeping> {
        match repository {
            Ok(repository) => Ok(Keeping::new(repository, roots)),
            Err(not) => Err(SeamError::unreadable(
                &Source::new(Seam::DriveStore, "drive"),
                "the repository whose records the drive store keeps, by its landing's remote",
                Some(said_of(not)),
            )),
        }
    }

    /// The records of the same repository read across `roots`, oldest
    /// first, as [`Keeping::new`] reads them.
    pub fn across(&self, roots: &[RepositoryName]) -> Keeping {
        let mut kept: Vec<String> = Vec::new();
        for root in roots.iter().map(|r| r.lowercased().to_string()) {
            if !kept.contains(&root) {
                kept.push(root);
            }
        }
        if !kept.contains(&self.bound) {
            kept.push(self.bound.clone());
        }
        Keeping {
            bound: self.bound.clone(),
            roots: kept,
        }
    }

    /// The root the drive store appends and records under.
    pub fn bound(&self) -> &str {
        &self.bound
    }

    /// The roots each read is made across, oldest first.
    pub fn roots(&self) -> &[String] {
        &self.roots
    }
}

/// How the store at hand is read: the file its last read from its source
/// is kept in, and whether a command holds a synced drive's store alone,
/// with no backend, where no serving process syncs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    moment: PathBuf,
    alone: bool,
    drive: String,
    host: String,
}

impl Reading {
    /// The reading of `drive`'s store in timber's state folder `state`,
    /// held alone with no backend while a `host.toml` names the drive
    /// where `alone` says so.
    pub fn new(state: &Path, drive: &DriveId, alone: bool) -> Reading {
        Reading {
            moment: state.join(READ).join(store_id(drive)),
            alone,
            drive: drive.as_str().to_string(),
            host: LOCAL.to_string(),
        }
    }

    /// The reading on the host whose id is `host`, as the `host.toml` that
    /// names the drive gives it: a store no `host.toml` names is on the
    /// host `local`.
    pub fn on(self, host: String) -> Reading {
        Reading { host, ..self }
    }

    /// The file the moment of the last read from the source is kept in.
    pub fn moment(&self) -> &Path {
        &self.moment
    }

    /// Writes that the store was read from its source now. A moment that cannot
    /// be kept leaves the read from the source as it is; a later read answers
    /// unreadable where none is kept.
    pub(super) fn keep(&self) {
        let _ = keep_moment(&self.moment, now());
    }
}

/// The moment now, in seconds since the Unix epoch, by the library's
/// clock.
fn now() -> u64 {
    crate::clock::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// How a store whose sync's health is `health` is read now: from the
/// source, or as last read at the moment `kept` with the sync's words; the
/// words alone where it was never read from the source. `alone` is a
/// synced drive's store a command holds with no backend, which no serving
/// process syncs. A synced store connected with nothing waiting whose copy
/// has not caught up with its object is not its source, in weir's words,
/// so a fresh copy that holds nothing yet is never read as an object that
/// holds nothing
/// (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
pub fn read_of(
    health: &SyncHealth,
    alone: bool,
    id: &str,
    kept: Option<u64>,
) -> Result<Read, String> {
    let said = match health {
        SyncHealth::NoBackend if !alone => return Ok(Read::Source),
        SyncHealth::NoBackend => {
            format!("no serving process syncs the store {id}, which this command holds alone")
        }
        SyncHealth::Cloud(cloud) if cloud.connected && cloud.waiting == 0 => {
            match cloud.behind(id) {
                None => return Ok(Read::Source),
                Some(behind) => behind,
            }
        }
        SyncHealth::Cloud(cloud) => match &cloud.last_error {
            Some(failure) => failure.words.clone(),
            None if cloud.connected => format!(
                "the store {id} holds {} events that its object has not taken",
                cloud.waiting
            ),
            None => format!("the store {id} is not connected to its object"),
        },
    };
    match kept {
        Some(at) => Ok(Read::Kept { at, said }),
        None => Err(said),
    }
}

/// The sync's health as the drive store answers it, each moment in seconds
/// since the Unix epoch.
pub fn sync_of(health: &SyncHealth) -> StoreSync {
    match health {
        SyncHealth::NoBackend => StoreSync::NoBackend,
        SyncHealth::Cloud(cloud) => StoreSync::Cloud(CloudSync {
            connected: cloud.connected,
            waiting: cloud.waiting as u64,
            last_error: cloud.last_error.as_ref().map(|failure| SyncFailure {
                words: failure.words.clone(),
                at: u64::try_from(failure.at.unix_timestamp()).unwrap_or(0),
            }),
            token_refusal: cloud.token_refusal.clone(),
            push_refusal: cloud.push_refusal.as_ref().map(|refusal| PushRefusal {
                event: refusal.event.clone(),
                reason: refusal.reason.clone(),
                since: u64::try_from(refusal.since.unix_timestamp()).unwrap_or(0),
            }),
        }),
    }
}

/// What an answer that is not what was asked says: what was absent or
/// unreadable, with the source's own words beside it.
fn said_of(not: &SeamError) -> String {
    match not {
        SeamError::Absent(a) => format!("{} answered {} absent", a.source.profile, a.what),
        SeamError::Unreadable(u) => match &u.said {
            Some(said) => format!("{}: {}: {said}", u.source.profile, u.what),
            None => format!("{}: {}", u.source.profile, u.what),
        },
        SeamError::Refused(r) => match &r.said {
            Some(said) => format!("{} refused: {said}", r.source.profile),
            None => format!("{} refused: {:?}", r.source.profile, r.why),
        },
    }
}

/// A text as an SQL literal.
fn literal(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

/// How long an ask for the drive's registry waits for the cloud, while the
/// serving process answers no other ask of the store.
const REGISTRY_WITHIN: Duration = Duration::from_secs(20);

/// The drive store over one open store, for one repository.
pub struct LiveDriveStore<'a> {
    store: &'a OpenStore,
    keeping: &'a Keeping,
    reading: &'a Reading,
}

impl<'a> LiveDriveStore<'a> {
    /// The drive store of `keeping`'s records in `store`, read as `reading`
    /// says.
    pub fn new(
        store: &'a OpenStore,
        keeping: &'a Keeping,
        reading: &'a Reading,
    ) -> LiveDriveStore<'a> {
        LiveDriveStore {
            store,
            keeping,
            reading,
        }
    }

    /// The drive store's source: the drive store's seam, timber's store for the drive.
    pub fn source(&self) -> Source {
        Source::new(Seam::DriveStore, format!("drive, {}", self.store.id()))
    }

    fn unreadable(&self, what: impl Into<String>, said: impl Into<String>) -> SeamError {
        SeamError::unreadable(&self.source(), what, Some(said.into()))
    }

    /// The rows the store's tables answer `sql` with, in order.
    fn rows(&self, sql: &str, what: &str) -> SeamResult<Vec<Map<String, Value>>> {
        let tables = self.store.tables().ok_or_else(|| {
            self.unreadable(what, format!("the store {} is shut", self.store.id()))
        })?;
        tables
            .rows(sql, &[])
            .map_err(|error| self.unreadable(what, error))
    }

    /// The rows of `table` that `filter` keeps, of each root oldest first,
    /// each root's in commit order.
    fn across(&self, table: &str, filter: &str, what: &str) -> SeamResult<Vec<Map<String, Value>>> {
        let mut rows = Vec::new();
        for root in self.keeping.roots() {
            rows.extend(self.rows(
                &format!(
                    "select * from \"{table}\" where repository = {} and {filter} order by seq",
                    literal(root)
                ),
                what,
            )?);
        }
        Ok(rows)
    }

    /// How the store is read now, the moment of a read from the source
    /// written beside weir's folder; the sync's words where it is not read
    /// from the source and never was.
    fn read(&self) -> Result<Read, String> {
        let kept = std::fs::read_to_string(self.reading.moment())
            .ok()
            .and_then(|text| text.trim().parse::<u64>().ok());
        let read = read_of(
            &self.store.health(),
            self.reading.alone,
            self.store.id(),
            kept,
        )?;
        if read == Read::Source {
            self.reading.keep();
        }
        Ok(read)
    }

    /// Commits `events` as one, all or none, held by the store's leader:
    /// unreadable with the store's words where it cannot take them.
    async fn commit(&self, events: Vec<Event>, what: &str) -> SeamResult<()> {
        let inputs = events
            .into_iter()
            .map(|event| event.input())
            .collect::<Result<Vec<EventInput>, _>>()
            .map_err(|refused| self.unreadable(what, refused.to_string()))?;
        self.store
            .commit(inputs)
            .await
            .map_err(|error| self.unreadable(what, error.to_string()))
    }

    /// The claims of `channel` in order, from the rows the store holds,
    /// each envelope read back byte for byte and held to its digest.
    fn claims(
        &self,
        channel: &ChannelId,
        what: &str,
    ) -> SeamResult<Vec<(Envelope, Option<Digest>)>> {
        let filter = format!(
            "component = {} and channel = {}",
            literal(channel.component_name().as_str()),
            literal(channel.name.as_str())
        );
        self.across("promotions", &filter, what)?
            .iter()
            .map(|row| {
                let envelope =
                    envelope_of(row, what).map_err(|said| self.unreadable(what, said))?;
                let predecessor = row
                    .get("predecessor")
                    .and_then(Value::as_str)
                    .map(Digest::parse)
                    .transpose()
                    .map_err(|bad| self.unreadable(what, bad.to_string()))?;
                Ok((envelope, predecessor))
            })
            .collect()
    }

    /// `promotion` held at the head of `channel`'s chain, after
    /// `predecessor`, as one commit of the store's leader: refused naming
    /// the head where `predecessor` is not it, naming the claims of a
    /// fork, and where the claim names another predecessor than the one
    /// given; unreadable where the chain is not read from the source.
    pub async fn append(
        &self,
        channel: &ChannelId,
        promotion: &Envelope,
        predecessor: Option<&Digest>,
    ) -> SeamResult<Digest> {
        let what = format!("the chain of {channel}");
        self.read()
            .map_err(|said| self.unreadable(&what, said))
            .and_then(|read| match read {
                Read::Source => Ok(()),
                Read::Kept { said, .. } | Read::Merged { said, .. } => {
                    Err(self.unreadable(&what, said))
                }
            })?;
        let chain = self.claims(channel, &what)?;
        if let Some(why) = fork(&chain) {
            return Err(SeamError::refused(&self.source(), why, None));
        }
        let head = chain.last().map(|(envelope, _)| envelope.digest());
        if head.as_ref() != predecessor {
            return Err(SeamError::refused(
                &self.source(),
                Why::NotHead {
                    head,
                    promotion: promotion.digest(),
                },
                None,
            ));
        }
        let claim = Claim::from_envelope(promotion);
        let named = claim.as_ref().and_then(Promotion::of);
        let Some((claim, named)) = claim.zip(named) else {
            return Err(SeamError::refused(
                &self.source(),
                Why::Said,
                Some(format!(
                    "the envelope {} holds no promotion claim",
                    promotion.digest()
                )),
            ));
        };
        if named.predecessor.as_ref() != predecessor {
            let spelled = |d: Option<&Digest>| d.map_or("none".to_string(), Digest::to_string);
            return Err(SeamError::refused(
                &self.source(),
                Why::Said,
                Some(format!(
                    "the claim names {} as the promotion it follows, not {}",
                    spelled(named.predecessor.as_ref()),
                    spelled(predecessor)
                )),
            ));
        }
        let digest = promotion.digest();
        let event = v1::Promoted {
            repository: v1::Repository(self.keeping.bound().to_string()),
            component: v1::Component(channel.component_name().to_string()),
            channel: v1::Channel(channel.name.to_string()),
            index: v1::Digest(claim.subject.to_string()),
            digest: v1::Digest(digest.to_string()),
            predecessor: predecessor.map(Digest::to_string),
            envelope: v1::Envelope(encoded(promotion)),
        };
        self.commit(vec![Event::Promoted(event)], &what).await?;
        Ok(digest)
    }

    /// Every promotion claim of `channel` in commit order across the
    /// roots: absent where the store, read from its source, holds none;
    /// refused naming the claims of a fork; as last read where the store
    /// is not its source now.
    pub fn chain(&self, channel: &ChannelId) -> SeamResult<Chain> {
        let what = format!("the chain of {channel}");
        let read = self.read().map_err(|said| self.unreadable(&what, said))?;
        let chain = self.claims(channel, &what)?;
        if let Some(why) = fork(&chain) {
            return Err(SeamError::refused(&self.source(), why, None));
        }
        if chain.is_empty() && read == Read::Source {
            return Err(SeamError::absent(
                &self.source(),
                format!("chain of {channel}"),
            ));
        }
        Ok(Chain {
            claims: chain.into_iter().map(|(envelope, _)| envelope).collect(),
            read,
        })
    }

    /// `record` held, whatever the read: a publish once by its component
    /// and version, a report and a signed policy once by its envelope's
    /// digest, each refusal
    /// as it comes, and a policy written only where the repository's
    /// newest, read from the source, declares other installations or
    /// channels, none counting as a policy that declares neither; where
    /// the store is not read from its source, the policy is written
    /// whatever it holds.
    pub async fn record(&self, record: &Record) -> SeamResult<()> {
        let bound = v1::Repository(self.keeping.bound().to_string());
        let event = match record {
            Record::Publish(publish) => {
                let what = format!("the publish of {} {}", publish.component, publish.version);
                let held = self.rows(
                    &format!(
                        "select seq from publishes where repository = {} and component = {} and version = {}",
                        literal(self.keeping.bound()),
                        literal(publish.component.as_str()),
                        literal(publish.version.as_str())
                    ),
                    &what,
                )?;
                if !held.is_empty() {
                    return Ok(());
                }
                Event::Published(v1::Published {
                    repository: bound,
                    component: v1::Component(publish.component.to_string()),
                    version: v1::Version(publish.version.to_string()),
                    tag: publish.tag.clone(),
                    revision: v1::Revision(publish.revision.to_string()),
                    branch: publish.branch.to_string(),
                    index: v1::Digest(publish.index.to_string()),
                    store: publish.store.profile.clone(),
                    notes: publish.notes.as_ref().map(notes_written),
                    outputs: publish
                        .outputs
                        .iter()
                        .map(|output| v1::PublishedOutputsItem {
                            name: output.name.to_string(),
                            digest: v1::Digest(output.digest.to_string()),
                            projection: output.projection.to_string(),
                            address: None,
                        })
                        .collect(),
                    link: publish.link.as_ref().map(|link| v1::PublishedLink {
                        digest: v1::Digest(link.digest().to_string()),
                        envelope: v1::Envelope(encoded(link)),
                    }),
                    at: utc(now()),
                })
            }
            Record::Report(report) => match self.report_event(report)? {
                Some(event) => event,
                None => return Ok(()),
            },
            Record::SignedPolicy(signed) => {
                let digest = signed.envelope.digest();
                let what = format!("the signed policy {digest}");
                let held = self.rows(
                    &format!(
                        "select seq from signed_policies where repository = {} and digest = {}",
                        literal(self.keeping.bound()),
                        literal(digest.as_str())
                    ),
                    &what,
                )?;
                if !held.is_empty() {
                    return Ok(());
                }
                Event::PolicySigned(v1::PolicySigned {
                    repository: v1::Repository(self.keeping.bound().to_string()),
                    branch: signed.branch.to_string(),
                    revision: v1::Revision(signed.revision.to_string()),
                    policy: v1::Digest(signed.policy.to_string()),
                    digest: v1::Digest(digest.to_string()),
                    envelope: v1::Envelope(encoded(&signed.envelope)),
                    offer: None,
                    channels: signed
                        .channels
                        .iter()
                        .map(|moved| v1::PolicySignedChannelsItem {
                            component: v1::Component(moved.component_name().to_string()),
                            channel: v1::Channel(moved.name.to_string()),
                        })
                        .collect(),
                    installations: signed
                        .installations
                        .iter()
                        .map(|moved| v1::PolicySignedInstallationsItem {
                            component: v1::Component(moved.component.as_ref().map_or_else(
                                || REPOSITORY_COMPONENT.to_string(),
                                ToString::to_string,
                            )),
                            installation: v1::Installation(moved.name.to_string()),
                        })
                        .collect(),
                })
            }
            Record::Policy(policy) => {
                let what = format!("the policy of {}", policy.revision);
                if self.read() == Ok(Read::Source) {
                    let newest = self.rows(
                        &format!(
                            "select * from policies where repository = {} and branch = {} order by \
                             seq desc limit 1",
                            literal(self.keeping.bound()),
                            literal(policy.branch.as_str())
                        ),
                        &what,
                    )?;
                    let held = match newest.first() {
                        Some(row) => self.policy_in(row, &what)?.declares_the_same(policy),
                        None => policy.declares_nothing(),
                    };
                    if held {
                        return Ok(());
                    }
                }
                Event::Declared(
                    declared(v1::Repository(self.keeping.bound().to_string()), policy)
                        .map_err(|said| self.unreadable(&what, said))?,
                )
            }
            Record::Refusal(refused) => self.refusal_event(refused),
        };
        let what = match &event {
            Event::Published(_) => "the record of a publish",
            Event::Reported(_) => "the record of a report",
            Event::Declared(_) => "the record of a policy",
            Event::Promoted(_) => "the record of a promotion",
            Event::Refused(_) => "the record of a refusal",
            Event::PolicySigned(_) => "the record of a signed policy",
            Event::ApplyStarted(_)
            | Event::ApplyJobStarted(_)
            | Event::ApplyFinished(_)
            | Event::ApplyTimedOut(_)
            | Event::ApplyRetryRequested(_) => "the record of an apply's run",
            Event::ChannelClosed(_)
            | Event::PolicyLanded(_)
            | Event::RunCarried(_)
            | Event::SignedPolicyOffered(_) => "an event that the cloud writes",
        };
        self.commit(vec![event], what).await
    }

    /// The event of `report`, or none where the store holds it already, by
    /// its envelope's digest.
    fn report_event(&self, report: &InstallationReport) -> SeamResult<Option<Event>> {
        let digest = report.envelope.digest();
        let what = format!("the report {digest}");
        let held = self.rows(
            &format!(
                "select seq from reports where repository = {} and digest = {}",
                literal(self.keeping.bound()),
                literal(digest.as_str())
            ),
            &what,
        )?;
        if !held.is_empty() {
            return Ok(None);
        }
        Ok(Some(Event::Reported(v1::Reported {
            repository: v1::Repository(self.keeping.bound().to_string()),
            component: v1::Component(report.component.to_string()),
            installation: v1::Installation(report.installation.to_string()),
            channel: v1::Channel(report.channel.to_string()),
            index: v1::Digest(report.index.to_string()),
            digest: v1::Digest(digest.to_string()),
            envelope: v1::Envelope(encoded(&report.envelope)),
        })))
    }

    /// The event of `refused`.
    fn refusal_event(&self, refused: &ActRefused) -> Event {
        Event::Refused(v1::Refused {
            repository: v1::Repository(self.keeping.bound().to_string()),
            act: match refused.act {
                Act::Publish => v1::RefusedAct::Publish,
                Act::Promote => v1::RefusedAct::Promote,
                Act::Apply => v1::RefusedAct::Apply,
                Act::Policy => v1::RefusedAct::Policy,
            },
            branch: refused.branch.as_ref().map(ToString::to_string),
            revision: refused.revision.as_ref().map(ToString::to_string),
            component: refused.component.as_ref().map(ToString::to_string),
            version: refused.version.as_ref().map(ToString::to_string),
            channel: refused.channel.as_ref().map(ToString::to_string),
            installation: refused.installation.as_ref().map(ToString::to_string),
            index: refused.index.as_ref().map(ToString::to_string),
            source: source_written(&refused.source),
            words: recorded_words(&refused.words),
            offer: None,
            at: utc(refused.at),
        })
    }

    /// `record` of an apply held as one commit, whatever the read, an end
    /// after the report or the refusal of its run, and where it stands then:
    /// held once the store is read from its source with nothing waiting, and
    /// else waiting, with the sync's words
    /// (each-run-of-an-apply-records-its-begin-and-its-end-under-its-start).
    pub async fn record_apply(&self, record: &ApplyRecord) -> SeamResult<Stood> {
        let mut events = Vec::new();
        if let ApplyRecord::End {
            with: Some(with), ..
        } = record
        {
            match with.as_ref() {
                EndsWith::Report(report) => events.extend(self.report_event(report)?),
                EndsWith::Refusal(refused) => events.push(self.refusal_event(refused)),
            }
        }
        let what = record.what();
        events.push(
            self.apply_event(record)
                .map_err(|said| self.unreadable(&what, said))?,
        );
        self.commit(events, &what).await?;
        Ok(match self.read() {
            Ok(read) => match read.away() {
                None => Stood::Held,
                Some((_, said)) => Stood::Waits(said.to_string()),
            },
            Err(said) => Stood::Waits(said),
        })
    }

    /// The event of `record`, each field of its published form given.
    fn apply_event(&self, record: &ApplyRecord) -> Result<Event, String> {
        let of = record.of();
        let repository = v1::Repository(self.keeping.bound().to_string());
        let component = v1::Component(of.component.to_string());
        let installation = v1::Installation(of.installation.to_string());
        Ok(match record {
            ApplyRecord::Start(start) => Event::ApplyStarted(v1::ApplyStarted {
                asked: start.asked.as_ref().map(ToString::to_string),
                at: utc(start.at),
                by: v1::ApplyStartedBy::CommandLine,
                channel: v1::Channel(start.channel.to_string()),
                component,
                id: v1::Start(start.id.to_string()),
                index: v1::Digest(start.index.to_string()),
                installation,
                replaces: start.replaces.as_ref().map(ToString::to_string),
                repository,
                try_: i64::try_from(start.try_).map_err(|e| e.to_string())?,
                wait_until: utc(start.wait_until),
            }),
            ApplyRecord::Begin(begin) => Event::ApplyJobStarted(v1::ApplyJobStarted {
                at: utc(begin.at),
                component,
                installation,
                repository,
                run: v1::Run(begin.run.to_string()),
                start: v1::Start(begin.start.to_string()),
            }),
            ApplyRecord::End { end, .. } => Event::ApplyFinished(v1::ApplyFinished {
                answer: answer_written(&end.answer),
                at: utc(end.at),
                component,
                installation,
                repository,
                run: v1::Run(end.run.to_string()),
                start: v1::Start(end.start.to_string()),
            }),
            ApplyRecord::Lapse(lapse) => Event::ApplyTimedOut(v1::ApplyTimedOut {
                at: utc(lapse.at),
                component,
                installation,
                repository,
                run: lapse.run.as_ref().map(ToString::to_string),
                start: v1::Start(lapse.start.to_string()),
            }),
            ApplyRecord::Again(ask) => Event::ApplyRetryRequested(v1::ApplyRetryRequested {
                at: utc(ask.at),
                component,
                id: ask.id.to_string(),
                installation,
                member: None,
                repository,
                start: v1::Start(ask.start.to_string()),
            }),
        })
    }

    /// Each event of the store's log that timber's rule of when reads of the
    /// repository under each name that it had, in the log's order: of the installation `of`, or of each
    /// where none is given, with each move and close of a channel of its
    /// component and each policy; and each event whose name the pinned set
    /// lacks, wherever it is of, since a reader stops at it
    /// (each-event-is-critical-unless-its-schema-marks-it-skippable). They are
    /// read from the log, since no table holds a close or an unknown event;
    /// unreadable with the sync's words where the store was never read from
    /// its source.
    pub fn apply_events(&self, of: Option<&AppliedTo>) -> SeamResult<ApplyEvents> {
        let what = match of {
            Some(of) => format!("the events of {of}"),
            None => "the events of each installation".into(),
        };
        let read = self.read().map_err(|said| self.unreadable(&what, said))?;
        let events = logged(self.store, i64::MAX.unsigned_abs())
            .map_err(|said| self.unreadable(&what, said))?
            .into_iter()
            .filter(|event| self.is_read_by_the_rule(event, of))
            .map(|event| StoreEvent {
                skippable: super::events::SKIPPABLE.contains(&event.name.as_str()),
                name: event.name,
                args: event.args,
            })
            .collect();
        Ok(ApplyEvents {
            repository: self.keeping.bound().to_string(),
            before: self.names_before().map(str::to_string).collect(),
            events,
            read,
        })
    }

    /// The names that the repository had before the one that it is bound by.
    fn names_before(&self) -> impl Iterator<Item = &str> {
        let bound = self.keeping.bound();
        let roots = self.keeping.roots().iter().map(String::as_str);
        roots.filter(move |root| *root != bound)
    }

    /// Whether the rule of when reads `event` for `of`
    /// ([`LiveDriveStore::apply_events`]).
    fn is_read_by_the_rule(&self, event: &export::Event, of: Option<&AppliedTo>) -> bool {
        if !super::SPOKEN.contains(&event.name.as_str()) {
            return true;
        }
        let is =
            |key: &str, named: &str| event.args.get(key).and_then(Value::as_str) == Some(named);
        let mut names = self.keeping.roots().iter();
        if !names.any(|name| is("repository", name)) {
            return false;
        }
        let of_component = of.is_none_or(|of| is("component", of.component.as_str()));
        match event.name.as_str() {
            "v1.Declared" => true,
            "v1.Promoted" | "v1.ChannelClosed" => of_component,
            "v1.Reported"
            | "v1.ApplyStarted"
            | "v1.ApplyJobStarted"
            | "v1.ApplyFinished"
            | "v1.ApplyTimedOut"
            | "v1.ApplyRetryRequested" => {
                of_component && of.is_none_or(|of| is("installation", of.installation.as_str()))
            }
            _ => false,
        }
    }

    /// How the store is read now, by design 5's rule: from the source, or
    /// as last read with its moment and the sync's words; unreadable with
    /// those words, naming the store, where it was never read from its
    /// source.
    pub fn read_now(&self) -> SeamResult<Read> {
        self.read()
            .map_err(|said| self.unreadable("the store, never read from its source", said))
    }

    /// Every repository that a publish or a promotion of the store names,
    /// ordered by owner and then by name, whatever repository's records the
    /// drive store keeps: none where the store names none, and unreadable
    /// with the sync's words where the store was never read from its
    /// source, never none.
    pub fn repositories(&self) -> SeamResult<Vec<RepositoryName>> {
        let what = "the repositories the store names";
        self.read().map_err(|said| self.unreadable(what, said))?;
        let mut named = self
            .rows(
                "select repository from publishes union select repository from promotions",
                what,
            )?
            .iter()
            .map(|row| {
                let spelled = row
                    .get("repository")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                spelled
                    .split_once('/')
                    .map(|(owner, name)| RepositoryName {
                        owner: owner.to_string(),
                        name: name.to_string(),
                    })
                    .ok_or_else(|| {
                        self.unreadable(what, format!("{spelled:?} names no owner and name"))
                    })
            })
            .collect::<SeamResult<Vec<RepositoryName>>>()?;
        named.sort();
        Ok(named)
    }

    /// Every channel that a promotion of the repository names, across its
    /// roots, ordered by component and then by name: none where none has
    /// moved, and unreadable with the sync's words where the store was
    /// never read from its source, never none.
    pub fn channels(&self) -> SeamResult<Vec<ChannelId>> {
        let what = "the channels the store names";
        self.read().map_err(|said| self.unreadable(what, said))?;
        let roots: Vec<String> = self.keeping.roots().iter().map(|r| literal(r)).collect();
        self.rows(
            &format!(
                "select distinct component, channel from promotions where repository in ({}) \
                 order by component, channel",
                roots.join(", ")
            ),
            what,
        )?
        .iter()
        .map(|row| {
            let text = |column: &str| {
                row.get(column)
                    .and_then(Value::as_str)
                    .ok_or_else(|| self.unreadable(what, format!("a promotion names no {column}")))
            };
            Ok(ChannelId::new(
                Some(ComponentName::new(text("component")?)),
                ChannelName::new(text("channel")?),
            ))
        })
        .collect()
    }

    /// The publishes held of `component`, or of every component, in the
    /// order recorded across the roots, each once by its component and
    /// version as first recorded, with its link byte for byte or none:
    /// absent where none is held, unreadable naming the publish where its
    /// link reads under another digest than the one held, and unreadable
    /// with the sync's words where the store was never read from its
    /// source.
    pub fn published(&self, component: Option<&ComponentName>) -> SeamResult<Vec<Publish>> {
        let of = component.map_or("any component".to_string(), |c| c.to_string());
        let what = format!("the publishes of {of}");
        self.read().map_err(|said| self.unreadable(&what, said))?;
        let filter = component.map_or("1 = 1".to_string(), |c| {
            format!("component = {}", literal(c.as_str()))
        });
        let mut held: Vec<Publish> = Vec::new();
        for row in self.across("publishes", &filter, &what)? {
            let publish = publish_of(&row).map_err(|said| self.unreadable(&what, said))?;
            if !held
                .iter()
                .any(|p| p.component == publish.component && p.version == publish.version)
            {
                held.push(publish);
            }
        }
        if held.is_empty() {
            return Err(SeamError::absent(
                &self.source(),
                format!("publishes of {of}"),
            ));
        }
        Ok(held)
    }

    /// Every report held of `installation` of `component`, in the order
    /// recorded across the roots, each once by its digest, read as a chain
    /// is: absent where the store, read from its source, holds none.
    pub fn reports(
        &self,
        installation: &InstallationName,
        component: &ComponentName,
    ) -> SeamResult<HeldReports> {
        let what = format!("the reports of {installation} of {component}");
        let read = self.read().map_err(|said| self.unreadable(&what, said))?;
        let filter = format!(
            "installation = {} and component = {}",
            literal(installation.as_str()),
            literal(component.as_str())
        );
        let mut reports: Vec<HeldReport> = Vec::new();
        for row in self.across("reports", &filter, &what)? {
            let envelope = envelope_of(&row, &what).map_err(|said| self.unreadable(&what, said))?;
            let index = digest_of(&row, "index").map_err(|said| self.unreadable(&what, said))?;
            if !reports.iter().any(|r| r.envelope == envelope) {
                reports.push(HeldReport { index, envelope });
            }
        }
        if reports.is_empty() && read == Read::Source {
            return Err(SeamError::absent(
                &self.source(),
                format!("reports of {installation} of {component}"),
            ));
        }
        Ok(HeldReports { reports, read })
    }

    /// Every refusal held, in the order recorded across the roots, each as
    /// recorded: absent where none is held, and unreadable with the sync's
    /// words where the store was never read from its source.
    pub fn refusals(&self) -> SeamResult<Vec<ActRefused>> {
        let what = "the refusals";
        self.read().map_err(|said| self.unreadable(what, said))?;
        let mut held: Vec<ActRefused> = Vec::new();
        for row in self.across("refusals", "1 = 1", what)? {
            held.push(refusal_of(&row).map_err(|said| self.unreadable(what, said))?);
        }
        if held.is_empty() {
            return Err(SeamError::absent(&self.source(), "refusals"));
        }
        Ok(held)
    }

    /// Each address that the links and moves of `repository` name: of the bound
    /// repository across its roots, and of another from its own records
    /// alone, each kind's in the order recorded; unreadable with the sync's
    /// words where the store was never read from its source
    /// (each-claim-that-timber-signs-names-its-repository-and-its-component).
    pub fn taken(&self, repository: &RepositoryName) -> SeamResult<Taken> {
        let what = format!("the addresses that the claims of {repository} name");
        self.read().map_err(|said| self.unreadable(&what, said))?;
        let asked = repository.lowercased().to_string();
        let roots = match asked == self.keeping.bound() {
            true => self.keeping.roots().to_vec(),
            false => vec![asked],
        };
        let roots: Vec<String> = roots.iter().map(|root| literal(root)).collect();
        let mut held = Vec::new();
        for (table, kind) in [
            ("publishes", ClaimKind::Link),
            ("promotions", ClaimKind::Promotion),
        ] {
            let sql = format!(
                "select * from \"{table}\" where repository in ({}) order by seq",
                roots.join(", ")
            );
            for row in self.rows(&sql, &what)? {
                let one = held_of(&row, kind, &what);
                held.extend(one.map_err(|said| self.unreadable(&what, said))?);
            }
        }
        Ok(Taken::of(held.iter().map(|(root, kind, envelope)| Took {
            root,
            kind: *kind,
            envelope,
        })))
    }

    /// The policy that `row` of `policies` holds. Where a change waits in
    /// it, its event is read from the store's log, since a line's null is
    /// told from a value left out there alone: the event's generated type
    /// holds the two alike.
    fn policy_in(&self, row: &Map<String, Value>, what: &str) -> SeamResult<DeclaredPolicy> {
        let unreadable = |said: String| self.unreadable(what, said);
        let policy = policy_of(row).map_err(unreadable)?;
        if policy.waits.is_empty() {
            return Ok(policy);
        }
        let seq = row
            .get("seq")
            .and_then(Value::as_u64)
            .ok_or_else(|| unreadable("a row holds no seq".into()))?;
        let events = logged_as(
            self.store,
            EventQuery {
                filter: Some(vec![<v1::Declared as livestore_schema::Event>::NAME.into()]),
                batch_size: Some(usize::try_from(seq).unwrap_or(usize::MAX)),
                ..EventQuery::default()
            },
        )
        .map_err(unreadable)?;
        let event = events
            .iter()
            .find(|event| event.number == seq)
            .ok_or_else(|| unreadable(format!("the log holds no event {seq}")))?;
        if holds_null_line(&event.args) {
            return Err(unreadable(LINE_WITH_NULL.into()));
        }
        Ok(policy)
    }

    /// Every policy held of the bound root, in the order recorded, each as
    /// recorded: absent where none is held, and unreadable with the sync's
    /// words where the store was never read from its source. A moved
    /// repository's policies are those recorded under its root now.
    pub fn policies(&self) -> SeamResult<Vec<DeclaredPolicy>> {
        let what = "the policies";
        self.read().map_err(|said| self.unreadable(what, said))?;
        let held = self
            .rows(
                &format!(
                    "select * from policies where repository = {} order by seq",
                    literal(self.keeping.bound())
                ),
                what,
            )?
            .iter()
            .map(|row| self.policy_in(row, what))
            .collect::<SeamResult<Vec<DeclaredPolicy>>>()?;
        if held.is_empty() {
            return Err(SeamError::absent(&self.source(), "policies"));
        }
        Ok(held)
    }

    /// Every signed policy held of the bound root, in the order recorded,
    /// each once by its envelope's digest, its envelope read back byte for
    /// byte, read as a chain is: absent where the store, read from its
    /// source, holds none
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    pub fn signed_policies(&self) -> SeamResult<HeldSignedPolicies> {
        let what = "the signed policies";
        let read = self.read().map_err(|said| self.unreadable(what, said))?;
        let mut signed: Vec<SignedPolicy> = Vec::new();
        for row in self.rows(
            &format!(
                "select * from signed_policies where repository = {} order by seq",
                literal(self.keeping.bound())
            ),
            what,
        )? {
            let held = signed_policy_of(&row).map_err(|said| self.unreadable(what, said))?;
            if !signed.iter().any(|s| s.envelope == held.envelope) {
                signed.push(held);
            }
        }
        if signed.is_empty() && read == Read::Source {
            return Err(SeamError::absent(&self.source(), "signed policies"));
        }
        Ok(HeldSignedPolicies { signed, read })
    }

    /// Where the store holds the envelope whose digest is `envelope`: the
    /// number of the first event that holds it, whichever repository
    /// recorded it, only while the store is read from its source; held with
    /// no place yet otherwise, since an event that waits takes another
    /// number where another host's reaches the object first; and absent
    /// where no event holds it
    /// (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
    pub fn place(&self, envelope: &Digest) -> SeamResult<Placed> {
        let what = format!("the place of {envelope}");
        // How the store is read comes first: a number read once the store
        // is its source is the object's, and one read before may not be.
        let settled = matches!(self.read(), Ok(Read::Source));
        let mut first: Option<u64> = None;
        for (table, column) in [
            ("promotions", "digest"),
            ("signed_policies", "digest"),
            ("reports", "digest"),
            ("publishes", "link_digest"),
        ] {
            let rows = self.rows(
                &format!(
                    "select seq from \"{table}\" where {column} = {} order by seq limit 1",
                    literal(envelope.as_str())
                ),
                &what,
            )?;
            if let Some(row) = rows.first() {
                let number = row
                    .get("seq")
                    .and_then(Value::as_u64)
                    .ok_or_else(|| self.unreadable(&what, "a row holds no event's number"))?;
                first = Some(first.map_or(number, |held| held.min(number)));
            }
        }
        let number = first.ok_or_else(|| {
            SeamError::absent(&self.source(), format!("an event that holds {envelope}"))
        })?;
        let (store, drive) = (STORE.to_string(), self.reading.drive.clone());
        Ok(if settled {
            Placed::At(Place {
                store,
                drive,
                host: self.reading.host.clone(),
                number,
            })
        } else {
            Placed::NoneYet { store, drive }
        })
    }

    /// The store's tree: its size and its root as weir reads them over the
    /// store's history, each event of a store kept on its host, and those
    /// that its object took of a synced one, the root in base64 with its
    /// padding; absent naming the store where its history holds no event.
    pub fn tree(&self) -> SeamResult<Tree> {
        let id = self.store.id();
        let head = self.store.head().map_err(|error| {
            self.unreadable(format!("the tree of the store {id}"), error.to_string())
        })?;
        if head.size == 0 {
            return Err(SeamError::absent(
                &self.source(),
                format!("events of the store {id}"),
            ));
        }
        Ok(Tree {
            store: STORE.into(),
            drive: self.reading.drive.clone(),
            size: head.size,
            root: root_words(&head.root),
        })
    }

    /// The root of the store's tree at each of `sizes`, over the events
    /// that [`LiveDriveStore::tree`] reads, computed from the log as it
    /// lies; none for a size past them.
    pub fn roots(&self, sizes: &[u64]) -> SeamResult<Vec<Option<Root>>> {
        let id = self.store.id();
        let what = format!("the tree of the store {id}");
        let head = self
            .store
            .head()
            .map_err(|error| self.unreadable(&what, error.to_string()))?;
        let reached = sizes.iter().copied().filter(|size| *size <= head.size);
        let Some(last) = reached.max() else {
            return Ok(vec![None; sizes.len()]);
        };
        let roots = chain_of(&Document {
            store: id.to_string(),
            class: String::new(),
            events: self.events_to(last, &what)?,
            heads: Vec::new(),
            before: Vec::new(),
            consistency: Vec::new(),
            included: Vec::new(),
        })
        .roots;
        Ok(sizes
            .iter()
            .map(|size| roots.get(size).map(root_words))
            .collect())
    }

    /// The first `last` events of the store's log, in the log's order, as
    /// the tree reads an event; none that LiveStore keeps on the client
    /// alone.
    fn events_to(&self, last: u64, what: &str) -> SeamResult<Vec<export::Event>> {
        logged(self.store, last).map_err(|said| self.unreadable(what, said))
    }

    /// The drive's registry, as the cloud names it with the sync token that
    /// the store's sync holds, none where it names none; unreadable with
    /// weir's words where the store has no such sync or the cloud gives no
    /// token (timber-binds-the-registry-of-the-checkouts-drive).
    pub async fn registry(&self) -> SeamResult<Option<SignedIn>> {
        let named = self
            .store
            .registry(REGISTRY_WITHIN)
            .await
            .map_err(|error| self.unreadable("the drive's registry", error.to_string()))?;
        Ok(named.map(|registry| SignedIn {
            name: registry.name,
            path: registry.path,
            hosted: registry.hosted,
        }))
    }

    /// The store's sync, read with no call to a remote.
    pub fn sync(&self) -> SeamResult<StoreSync> {
        Ok(sync_of(&self.store.health()))
    }
}

/// The first `last` events of `store`'s log, in the log's order, each as the
/// store's tree reads it; none that LiveStore keeps on the client alone. The
/// words why they cannot be read otherwise, a number below 0 among them.
pub(crate) fn logged(store: &OpenStore, last: u64) -> Result<Vec<export::Event>, String> {
    logged_as(
        store,
        EventQuery {
            batch_size: Some(usize::try_from(last).unwrap_or(usize::MAX)),
            ..EventQuery::default()
        },
    )
}

/// The events of `store`'s log that `query` asks, as [`logged`] gives them.
fn logged_as(store: &OpenStore, query: EventQuery) -> Result<Vec<export::Event>, String> {
    let log = store
        .log()
        .ok_or_else(|| format!("the store {} is shut", store.id()))?;
    let events = log.events(&query).map_err(|error| error.to_string())?;
    events
        .into_iter()
        .map(|event| {
            Ok(export::Event {
                number: number_of(event.seq_num.global)?,
                parent: number_of(event.parent_seq_num.global)?,
                name: event.name,
                args: event.args,
                client: event.client_id,
                session: event.session_id,
            })
        })
        .collect()
}

/// `at` as an event's number, or the words why it is none.
fn number_of(at: i64) -> Result<u64, String> {
    u64::try_from(at).map_err(|_| format!("the log numbers an event {at}, which is below 0"))
}

/// A tree's root as the ledger writes one: its 32 bytes in base64 with its
/// padding.
fn root_words(root: &TreeHash) -> Root {
    Root::new(base64::engine::general_purpose::STANDARD.encode(root.0))
}

/// A refusal's text as its event holds it in every store: with weir's
/// stand-in for each path of the computer and each secret, since a drive
/// that is local today sends its whole history once it joins a cloud
/// (no-tool-repeats-a-secret-or-a-private-name).
fn recorded_words(text: &str) -> String {
    weir_words::clean(text, &Known::default()).words
}

/// Writes `at` as the moment of the last read from the source to `path`,
/// beside it first and renamed, so a reader never sees half of it.
fn keep_moment(path: &Path, at: u64) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let beside = path.with_extension("new");
    std::fs::write(&beside, format!("{at}\n"))?;
    std::fs::rename(&beside, path)
}

/// An envelope as an event carries it: its own bytes in base64, whose
/// SHA-256 is its digest.
pub(crate) fn encoded(envelope: &Envelope) -> String {
    envelope.to_string()
}

/// The envelope a row carries, read back byte for byte and held to the
/// row's digest.
fn envelope_of(row: &Map<String, Value>, what: &str) -> Result<Envelope, String> {
    envelope_in(row, "envelope", "digest", what)
}

/// The envelope a row carries in its column `envelope`, read back byte
/// for byte and held to the digest in its column `digest`.
fn envelope_in(
    row: &Map<String, Value>,
    envelope: &str,
    digest: &str,
    what: &str,
) -> Result<Envelope, String> {
    let text = row
        .get(envelope)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{what}: a row holds no {envelope}"))?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(text)
        .map_err(|e| format!("{what}: an envelope is no base64: {e}"))?;
    let digest = digest_of(row, digest)?;
    if Digest::of(&bytes) != digest {
        return Err(format!(
            "{what}: the envelope held as {digest} has the digest {}",
            Digest::of(&bytes)
        ));
    }
    Envelope::read(&bytes).map_err(|e| format!("{what}: an envelope does not read: {e}"))
}

/// The digest in a row's column `column`.
fn digest_of(row: &Map<String, Value>, column: &str) -> Result<Digest, String> {
    let text = row
        .get(column)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("a row holds no {column}"))?;
    Digest::parse(text).map_err(|bad| bad.to_string())
}

/// The text in a row's column `column`.
fn text_of<'r>(row: &'r Map<String, Value>, column: &str) -> Result<&'r str, String> {
    row.get(column)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("a row holds no {column}"))
}

/// The event of `policy`, recorded under the root `bound` now, in the policy
/// file's own keys: what runs each installation's apply as the file's `runs`,
/// with a CI job's machine beside `ci`, and its address as written, each left
/// out where it has none
/// (an-installations-address-is-declared-in-its-policy), and its rules for
/// an agent's act, always; and each channel with the channel it promotes
/// from and the installations its followers see, each left out where there
/// is none, and its gate in the gate's words, its `policy`, its `require` and its
/// `approvers`, the teams its policy names, the two lists empty where
/// there are none, what starts the repository's publish, left out where the
/// policy names nothing (a-publish-names-what-runs-it-as-an-apply-does),
/// and each change that waits
/// (a-stores-gate-records-use-the-gates-words,
/// every-gate-names-its-approvers-as-members).
fn declared(bound: v1::Repository, policy: &DeclaredPolicy) -> Result<v1::Declared, String> {
    let mut channels = Vec::new();
    for c in &policy.channels {
        channels.push(v1::DeclaredChannelsItem {
            component: v1::Component(c.component.to_string()),
            channel: v1::Channel(c.channel.to_string()),
            promotes_from: c
                .promotes_from
                .as_ref()
                .map(|from| v1::Channel(from.to_string())),
            after: c
                .after
                .iter()
                .map(|e| v1::Installation(e.to_string()))
                .collect(),
            followers_see: c
                .followers_see
                .iter()
                .map(|e| v1::Installation(e.to_string()))
                .collect(),
            policy: c.policy.map(promotion_policy_written),
            require: c
                .require
                .iter()
                .map(claim_written)
                .collect::<Result<_, _>>()?,
            approvers: teams_written(&c.approvers),
        });
    }
    Ok(v1::Declared {
        repository: bound,
        branch: policy.branch.to_string(),
        revision: v1::Revision(policy.revision.to_string()),
        installations: policy
            .installations
            .iter()
            .map(|e| {
                Ok(v1::DeclaredInstallationsItem {
                    component: v1::Component(e.component.to_string()),
                    installation: v1::Installation(e.installation.to_string()),
                    channel: v1::Channel(e.channel.to_string()),
                    runs: runs_written(e)?,
                    address: e.address.as_ref().map(ToString::to_string),
                    agents: agents_written(&e.agents),
                })
            })
            .collect::<Result<_, String>>()?,
        channels,
        publish: policy.publish.as_ref().map(publish_written),
        waits: policy
            .waits
            .iter()
            .map(change_written)
            .collect::<Result<_, _>>()?,
        withdrawn: vec![],
        statement: None,
        at: utc(now()),
    })
}

/// A gate's promotion policy as the event writes it.
fn promotion_policy_written(policy: PromotionPolicy) -> v1::DeclaredChannelsItemPolicy {
    match policy {
        PromotionPolicy::Auto => v1::DeclaredChannelsItemPolicy::Auto,
        PromotionPolicy::Manual => v1::DeclaredChannelsItemPolicy::Manual,
    }
}

/// A gate's promotion policy read back from the event.
fn promotion_policy_read(written: &v1::DeclaredChannelsItemPolicy) -> PromotionPolicy {
    match written {
        v1::DeclaredChannelsItemPolicy::Auto => PromotionPolicy::Auto,
        v1::DeclaredChannelsItemPolicy::Manual => PromotionPolicy::Manual,
    }
}

/// Teams as an event writes them.
fn teams_written(teams: &[Team]) -> Vec<v1::Team> {
    teams
        .iter()
        .map(|team| v1::Team(team.to_string()))
        .collect()
}

/// Teams read back from an event.
fn teams_read(written: &[v1::Team]) -> Vec<Team> {
    written
        .iter()
        .map(|team| Team::new(team.0.as_str()))
        .collect()
}

/// An installation's rules for an agent's act as the event writes them; an
/// access is of `manual` rules alone, which a yes grants.
fn agents_written(rules: &AgentRules) -> v1::DeclaredInstallationsItemAgents {
    let approvers = teams_written(&rules.approvers);
    match rules.policy {
        PromotionPolicy::Auto => v1::DeclaredInstallationsItemAgents::Auto { approvers },
        PromotionPolicy::Manual => v1::DeclaredInstallationsItemAgents::Manual {
            access: rules.access.as_ref().map(|a| v1::Access(a.to_string())),
            approvers,
        },
    }
}

/// An installation's rules for an agent's act read back from the event.
fn agents_read(written: &v1::DeclaredInstallationsItemAgents) -> AgentRules {
    match written {
        v1::DeclaredInstallationsItemAgents::Auto { approvers } => AgentRules {
            policy: PromotionPolicy::Auto,
            approvers: teams_read(approvers),
            access: None,
        },
        v1::DeclaredInstallationsItemAgents::Manual { access, approvers } => AgentRules {
            policy: PromotionPolicy::Manual,
            approvers: teams_read(approvers),
            access: access.as_ref().map(|a| AccessTime::new(a.0.as_str())),
        },
    }
}

/// A claim a channel requires as the event writes it: its kind by
/// timber's name for it, mapped with no wildcard so a kind timber adds
/// fails to compile until the schema names it, each part that the claim
/// names, and its signers by name. A kind that no channel requires, a part
/// that the kind has no place for, and a report of no installation, each of
/// which the policy file refuses, are refused with words saying so and never
/// written, so no event shows a gate that asks less than it does.
fn claim_written(claim: &PolicyClaim) -> Result<v1::DeclaredChannelsItemRequireItem, String> {
    use v1::DeclaredChannelsItemRequireItem as Item;
    let signers = v1::Signers(claim.signers.iter().map(ToString::to_string).collect());
    let check = claim.check.as_ref().map(ToString::to_string);
    let installation = claim
        .installation
        .as_ref()
        .map(|e| v1::Installation(e.to_string()));
    let suite = claim.suite.as_ref().map(ToString::to_string);
    let soak_time = claim
        .soak_time
        .as_ref()
        .map(|time| v1::SoakTime(time.to_string()));
    let kind = claim.kind.name();
    let misplaced = |part: &str| {
        format!("a channel requires a {kind} naming a {part}, which a {kind} has no place for")
    };
    for (named, part, kinds) in [
        (
            check.is_some(),
            "check",
            &[ClaimKind::Verdict, ClaimKind::Check][..],
        ),
        (
            installation.is_some(),
            "installation",
            &[ClaimKind::Test, ClaimKind::Report],
        ),
        (suite.is_some(), "suite", &[ClaimKind::Test]),
        (soak_time.is_some(), "soak time", &[ClaimKind::Report]),
    ] {
        if named && !kinds.contains(&claim.kind) {
            return Err(misplaced(part));
        }
    }
    Ok(match claim.kind {
        ClaimKind::Provenance => Item::Provenance { signers },
        ClaimKind::Verdict => Item::Verdict { check, signers },
        ClaimKind::Check => Item::Check {
            check: check.ok_or("a channel requires a check that it does not name")?,
            signers,
        },
        ClaimKind::Test => Item::Test {
            installation,
            signers,
            suite,
        },
        ClaimKind::Review => Item::Review { signers },
        ClaimKind::Rebuild => Item::Rebuild { signers },
        ClaimKind::Promotion => Item::Promotion { signers },
        ClaimKind::LayoutPolicy => Item::LayoutPolicy { signers },
        ClaimKind::Report => Item::Report {
            installation: installation
                .ok_or("a channel requires a report of an installation that it does not name")?,
            signers,
            soak_time,
        },
        ClaimKind::Link => Item::Link { signers },
        ClaimKind::PolicyChange | ClaimKind::PolicyLanding | ClaimKind::Fetch => {
            return Err(format!(
                "a channel requires a {kind}, which no channel can require of a version"
            ))
        }
    })
}

/// A claim a channel requires, read back from the event.
fn claim_read(written: &v1::DeclaredChannelsItemRequireItem) -> Result<PolicyClaim, String> {
    use v1::DeclaredChannelsItemRequireItem as Item;
    let of = |kind, signers: &v1::Signers| PolicyClaim {
        kind,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: signers.0.iter().map(SignerId::new).collect(),
    };
    let installed = |e: &v1::Installation| InstallationName::new(e.0.as_str());
    Ok(match written {
        Item::Provenance { signers } => of(ClaimKind::Provenance, signers),
        Item::Verdict { check, signers } => PolicyClaim {
            check: check.as_deref().map(Check::new),
            ..of(ClaimKind::Verdict, signers)
        },
        Item::Check { check, signers } => PolicyClaim {
            check: Some(Check::new(check.as_str())),
            ..of(ClaimKind::Check, signers)
        },
        Item::Test {
            installation,
            signers,
            suite,
        } => PolicyClaim {
            installation: installation.as_ref().map(installed),
            suite: suite.as_deref().map(Suite::new),
            ..of(ClaimKind::Test, signers)
        },
        Item::Review { signers } => of(ClaimKind::Review, signers),
        Item::Rebuild { signers } => of(ClaimKind::Rebuild, signers),
        Item::Promotion { signers } => of(ClaimKind::Promotion, signers),
        Item::LayoutPolicy { signers } => of(ClaimKind::LayoutPolicy, signers),
        Item::Report {
            installation,
            signers,
            soak_time,
        } => PolicyClaim {
            installation: Some(installed(installation)),
            soak_time: soak_time
                .as_ref()
                .map(|time| SoakTime::parse(&time.0))
                .transpose()
                .map_err(|bad| bad.to_string())?,
            ..of(ClaimKind::Report, signers)
        },
        Item::Link { signers } => of(ClaimKind::Link, signers),
    })
}

/// What runs an installation's apply as the event writes it, the policy
/// file's `runs`: a table with one key for the binding, and the CI job's
/// machine beside `ci` where the policy names one. A machine beside any
/// other binding, or beside none, is refused.
fn runs_written(
    installation: &PolicyInstallation,
) -> Result<Option<v1::DeclaredInstallationsItemRuns>, String> {
    let applied_by = &installation.applied_by;
    if installation.machine.is_some() && !matches!(applied_by, Some(AppliedBy::Ci(_))) {
        return Err(MACHINE_ALONE.into());
    }
    let Some(applied_by) = applied_by else {
        return Ok(None);
    };
    let mut runs = v1::DeclaredInstallationsItemRuns {
        ci: None,
        kind: None,
        machine: installation.machine.clone(),
        schedule: None,
        preview: None,
    };
    match applied_by {
        AppliedBy::Ci(name) => runs.ci = Some(name.clone()),
        AppliedBy::Kind(name) => runs.kind = Some(name.clone()),
        AppliedBy::Schedule(name) => runs.schedule = Some(name.clone()),
        AppliedBy::Preview(name) => runs.preview = Some(name.clone()),
    }
    Ok(Some(runs))
}

/// What starts a publish as the event writes it, the policy file's
/// `[publish]`: its `runs`, a table with one key for the binding.
fn publish_written(started_by: &StartedBy) -> v1::DeclaredPublish {
    let mut runs = v1::DeclaredPublishRuns {
        ci: None,
        kind: None,
        schedule: None,
    };
    match started_by {
        StartedBy::Ci(name) => runs.ci = Some(name.clone()),
        StartedBy::Kind(name) => runs.kind = Some(name.clone()),
        StartedBy::Schedule(name) => runs.schedule = Some(name.clone()),
    }
    v1::DeclaredPublish { runs }
}

/// What starts a publish, read back from the event's `publish`, or why it
/// names no one binding.
fn publish_read(written: &v1::DeclaredPublish) -> Result<StartedBy, String> {
    let v1::DeclaredPublishRuns { ci, kind, schedule } = &written.runs;
    match (ci, kind, schedule) {
        (Some(name), None, None) => Ok(StartedBy::Ci(name.clone())),
        (None, Some(name), None) => Ok(StartedBy::Kind(name.clone())),
        (None, None, Some(name)) => Ok(StartedBy::Schedule(name.clone())),
        _ => Err(PUBLISH_OF_NOT_ONE.into()),
    }
}

/// Why a `publish` that names no binding or two is not read, a rule that the
/// store's schema cannot say.
const PUBLISH_OF_NOT_ONE: &str = "a publish's runs name not exactly one of ci, kind and schedule";

/// Why a change that waits is neither written nor read, each a rule that the
/// store's schema cannot say.
const CHANGE_OF_NOT_ONE: &str =
    "a change of the policy that waits names not exactly one of channel and installation";
const LINE_WITH_NO_VALUE: &str =
    "a change of the policy that waits holds a line with neither from nor to";
const LINE_WITH_NULL: &str = "a change of the policy that waits holds a line whose value is null";

/// A change of the policy that waits as the event writes it
/// (a-changed-policy-counts-once-an-approver-signs-it). A line whose value
/// is null is refused: a policy file holds none.
fn change_written(change: &WaitingChange) -> Result<v1::DeclaredWaitsItem, String> {
    let (channel, installation) = match &change.of {
        ChangeOf::Channel(name) => (Some(v1::Channel(name.to_string())), None),
        ChangeOf::Installation(name) => (None, Some(v1::Installation(name.to_string()))),
    };
    let changes = change
        .changes
        .iter()
        .map(|line| {
            let (from, to) = match &line.values {
                LineValues::Changed { from, to } => (Some(from), Some(to)),
                LineValues::Gone { from } => (Some(from), None),
                LineValues::New { to } => (None, Some(to)),
            };
            if from.into_iter().chain(to).any(Value::is_null) {
                return Err(LINE_WITH_NULL.to_string());
            }
            Ok(v1::DeclaredWaitsItemChangesItem {
                key: line.key.clone(),
                from: from.cloned(),
                to: to.cloned(),
            })
        })
        .collect::<Result<_, _>>()?;
    Ok(v1::DeclaredWaitsItem {
        component: v1::Component(change.component.to_string()),
        channel,
        installation,
        counted: v1::Revision(change.counted.to_string()),
        changes,
        may_sign: teams_written(&change.may_sign),
    })
}

/// Whether a line that waits holds a null in `args`, a `v1.Declared` event's
/// arguments as the store's log holds them.
fn holds_null_line(args: &Value) -> bool {
    let items = |of: &Value, key: &str| of[key].as_array().cloned().unwrap_or_default();
    items(args, "waits").iter().any(|change| {
        items(change, "changes").iter().any(|line| {
            ["from", "to"]
                .iter()
                .any(|side| line.get(side) == Some(&Value::Null))
        })
    })
}

/// A change that waits read back from the event, or why it does not read:
/// the store takes one that names both or neither of a channel and an
/// installation, or a line with no value. The event's generated type holds a
/// null as left out, so [`holds_null_line`] tells one.
fn change_read(written: &v1::DeclaredWaitsItem) -> Result<WaitingChange, String> {
    let of = match (&written.channel, &written.installation) {
        (Some(channel), None) => ChangeOf::Channel(ChannelName::new(channel.0.as_str())),
        (None, Some(installation)) => {
            ChangeOf::Installation(InstallationName::new(installation.0.as_str()))
        }
        _ => return Err(CHANGE_OF_NOT_ONE.into()),
    };
    let changes = written
        .changes
        .iter()
        .map(|line| {
            let values = match (line.from.clone(), line.to.clone()) {
                (Some(from), Some(to)) => LineValues::Changed { from, to },
                (Some(from), None) => LineValues::Gone { from },
                (None, Some(to)) => LineValues::New { to },
                (None, None) => return Err(LINE_WITH_NO_VALUE.to_string()),
            };
            Ok(WaitingLine {
                key: line.key.clone(),
                values,
            })
        })
        .collect::<Result<_, _>>()?;
    Ok(WaitingChange {
        component: ComponentName::new(written.component.0.as_str()),
        of,
        counted: Revision::new(written.counted.0.as_str()),
        changes,
        may_sign: teams_read(&written.may_sign),
    })
}

/// Why `runs` with a machine and no `ci` is neither written nor read.
const MACHINE_ALONE: &str = "an installation's runs name a machine with no ci beside it";

/// What runs an apply, read back from the event's `runs`, or why it names no
/// one binding. A machine stands beside `ci` alone
/// (the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies).
fn runs_read(written: &v1::DeclaredInstallationsItemRuns) -> Result<AppliedBy, String> {
    let v1::DeclaredInstallationsItemRuns {
        ci,
        kind,
        schedule,
        preview,
        machine,
    } = written;
    if machine.is_some() && ci.is_none() {
        return Err(MACHINE_ALONE.into());
    }
    match (ci, kind, schedule, preview) {
        (Some(name), None, None, None) => Ok(AppliedBy::Ci(name.clone())),
        (None, Some(name), None, None) => Ok(AppliedBy::Kind(name.clone())),
        (None, None, Some(name), None) => Ok(AppliedBy::Schedule(name.clone())),
        (None, None, None, Some(name)) => Ok(AppliedBy::Preview(name.clone())),
        _ => Err("an installation's runs name no one of ci, kind, schedule and preview".into()),
    }
}

/// The value of a row's json column `column`, which the store answers as
/// its text or as the value itself, read as `T`.
fn json_column<T: serde::de::DeserializeOwned>(
    row: &Map<String, Value>,
    column: &str,
) -> Result<T, String> {
    let read = match row.get(column) {
        Some(Value::String(json)) => serde_json::from_str(json),
        Some(other) => serde_json::from_value(other.clone()),
        None => return Err(format!("a row holds no {column}")),
    };
    read.map_err(|e| format!("a row's {column} do not read: {e}"))
}

/// The policy a row of `policies` holds: each installation with what runs
/// it, its address and its rules for an agent's act, each channel with
/// its gate, what starts the repository's publish, and each change that
/// waits, a part that the event leaves out read as none. For what starts a
/// publish none is not said, since an older timber's event has no `publish`
/// whatever its policy names.
fn policy_of(row: &Map<String, Value>) -> Result<DeclaredPolicy, String> {
    let installations: Vec<v1::DeclaredInstallationsItem> = json_column(row, "installations")?;
    let channels: Vec<v1::DeclaredChannelsItem> = json_column(row, "channels")?;
    let waits: Vec<v1::DeclaredWaitsItem> = json_column(row, "waits")?;
    let publish: Option<v1::DeclaredPublish> = match row.get("publish") {
        None | Some(Value::Null) => None,
        Some(_) => json_column(row, "publish")?,
    };
    Ok(DeclaredPolicy {
        branch: Branch::new(text_of(row, "branch")?),
        revision: Revision::new(text_of(row, "revision")?),
        installations: installations
            .iter()
            .map(|e| {
                Ok(PolicyInstallation {
                    component: ComponentName::new(e.component.0.as_str()),
                    installation: InstallationName::new(e.installation.0.as_str()),
                    channel: ChannelName::new(e.channel.0.as_str()),
                    applied_by: e.runs.as_ref().map(runs_read).transpose()?,
                    machine: e.runs.as_ref().and_then(|runs| runs.machine.clone()),
                    address: e.address.as_deref().map(InstallationAddress::new),
                    agents: agents_read(&e.agents),
                })
            })
            .collect::<Result<_, String>>()?,
        channels: channels
            .iter()
            .map(|c| {
                Ok(PolicyChannel {
                    component: ComponentName::new(c.component.0.as_str()),
                    channel: ChannelName::new(c.channel.0.as_str()),
                    promotes_from: c
                        .promotes_from
                        .as_ref()
                        .map(|from| ChannelName::new(from.0.as_str())),
                    after: c
                        .after
                        .iter()
                        .map(|e| InstallationName::new(e.0.as_str()))
                        .collect(),
                    followers_see: c
                        .followers_see
                        .iter()
                        .map(|e| InstallationName::new(e.0.as_str()))
                        .collect(),
                    policy: c.policy.as_ref().map(promotion_policy_read),
                    require: c
                        .require
                        .iter()
                        .map(claim_read)
                        .collect::<Result<_, String>>()?,
                    approvers: teams_read(&c.approvers),
                })
            })
            .collect::<Result<_, String>>()?,
        publish: publish.as_ref().map(publish_read).transpose()?,
        waits: waits.iter().map(change_read).collect::<Result<_, _>>()?,
    })
}

/// The link a row of `publishes` holds, read back byte for byte and held
/// to its digest, or none where the row holds neither; a row that holds
/// one of the two and not the other does not read
/// (timbers-records-are-events-of-its-store-for-each-drive).
fn link_of(row: &Map<String, Value>) -> Result<Option<Envelope>, String> {
    let what = format!(
        "the publish of {} of {}",
        text_of(row, "version")?,
        text_of(row, "component")?
    );
    match (named_of(row, "link")?, named_of(row, "link_digest")?) {
        (None, None) => Ok(None),
        (Some(_), Some(_)) => envelope_in(row, "link", "link_digest", &what).map(Some),
        (Some(_), None) => Err(format!("{what}: its row holds a link and no link's digest")),
        (None, Some(_)) => Err(format!("{what}: its row holds a link's digest and no link")),
    }
}

/// A version's notes as the event writes them. Their text holds weir's
/// stand-in for each secret and each path of a person's computer, which a
/// commit's message can name and no store takes
/// (no-tool-repeats-a-secret-or-a-private-name), and as many whole lines as
/// the event keeps; their digest names the notes as rendered.
fn notes_written(notes: &VersionNotes) -> v1::PublishedNotes {
    let text = weir_words::clean_name(&notes.text, &Known::default()).words;
    let kept = VersionNotes {
        text,
        ..notes.clone()
    }
    .kept();
    v1::PublishedNotes {
        last: kept.from.last,
        commits: kept
            .from
            .commits
            .iter()
            .map(|c| v1::Revision(c.to_string()))
            .collect(),
        text: kept.text,
        cut: kept.cut.then_some(true),
        digest: v1::Digest(kept.digest.to_string()),
    }
}

/// A version's notes read back from the event.
fn notes_read(written: v1::PublishedNotes) -> Result<VersionNotes, String> {
    Ok(VersionNotes {
        from: NotesFrom {
            last: written.last,
            commits: written
                .commits
                .into_iter()
                .map(|c| Revision::new(c.0))
                .collect(),
        },
        text: written.text,
        cut: written.cut.unwrap_or_default(),
        digest: Digest::parse(&written.digest.0).map_err(|bad| bad.to_string())?,
    })
}

/// The publish a row of `publishes` holds, with its outputs, its notes and
/// its link.
fn publish_of(row: &Map<String, Value>) -> Result<Publish, String> {
    let notes: Option<v1::PublishedNotes> = match row.get("notes") {
        None | Some(Value::Null) => None,
        Some(_) => json_column(row, "notes")?,
    };
    let outputs: Vec<v1::PublishedOutputsItem> = json_column(row, "outputs")?;
    Ok(Publish {
        component: ComponentName::new(text_of(row, "component")?),
        version: Version::new(text_of(row, "version")?),
        tag: text_of(row, "tag")?.to_string(),
        revision: Revision::new(text_of(row, "revision")?),
        branch: Branch::new(text_of(row, "branch")?),
        index: digest_of(row, "index")?,
        store: Source::new(Seam::Store, text_of(row, "store")?),
        outputs: outputs
            .into_iter()
            .map(|output| {
                Ok(VersionOutput {
                    name: EcosystemName::new(output.name),
                    digest: Digest::parse(&output.digest.0).map_err(|bad| bad.to_string())?,
                    projection: Ecosystem::new(output.projection),
                })
            })
            .collect::<Result<_, String>>()?,
        notes: notes.map(notes_read).transpose()?,
        link: link_of(row)?,
    })
}

/// The text in a row's column `column`, or none where it holds null.
fn named_of<'r>(row: &'r Map<String, Value>, column: &str) -> Result<Option<&'r str>, String> {
    match row.get(column) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(other) => Err(format!("a row's {column} is no text: {other}")),
    }
}

/// A source as an event holds it, its profile with no path and no secret.
fn source_written(source: &Source) -> v1::Source {
    v1::Source {
        seam: source_seam(source.seam),
        profile: recorded_words(&source.profile),
    }
}

/// A run's answer as its end holds it, each source's words with no path and
/// no secret, as a refusal's are.
fn answer_written(answer: &ApplyAnswer) -> v1::ApplyFinishedAnswer {
    match answer {
        ApplyAnswer::Converged { index } => v1::ApplyFinishedAnswer::Converged {
            index: v1::Digest(index.to_string()),
        },
        ApplyAnswer::Refused { source, words } => v1::ApplyFinishedAnswer::Refused {
            source: source_written(source),
            words: recorded_words(words),
        },
        ApplyAnswer::Unreadable { source, words } => v1::ApplyFinishedAnswer::Unreadable {
            source: source_written(source),
            words: recorded_words(words),
        },
        ApplyAnswer::Absent { source, words } => v1::ApplyFinishedAnswer::Absent {
            source: source_written(source),
            words: recorded_words(words),
        },
    }
}

/// The store's word for a refusal's seam, the seam's own.
fn source_seam(seam: Seam) -> v1::SourceSeam {
    match seam {
        Seam::Store => v1::SourceSeam::Store,
        Seam::Build => v1::SourceSeam::Build,
        Seam::Landing => v1::SourceSeam::Landing,
        Seam::Signer => v1::SourceSeam::Signer,
        Seam::Policy => v1::SourceSeam::Policy,
        Seam::Projection => v1::SourceSeam::Projection,
        Seam::Target => v1::SourceSeam::Target,
        Seam::DriveStore => v1::SourceSeam::DriveStore,
        Seam::Domain => v1::SourceSeam::Domain,
        Seam::History => v1::SourceSeam::History,
        Seam::Host => v1::SourceSeam::Host,
    }
}

/// The seam a refusal's source names in the store's words, read back as
/// [`source_seam`] writes it.
fn seam_of(seam: &v1::SourceSeam) -> Seam {
    match seam {
        v1::SourceSeam::Store => Seam::Store,
        v1::SourceSeam::Build => Seam::Build,
        v1::SourceSeam::Landing => Seam::Landing,
        v1::SourceSeam::Signer => Seam::Signer,
        v1::SourceSeam::Policy => Seam::Policy,
        v1::SourceSeam::Projection => Seam::Projection,
        v1::SourceSeam::Target => Seam::Target,
        v1::SourceSeam::DriveStore => Seam::DriveStore,
        v1::SourceSeam::Domain => Seam::Domain,
        v1::SourceSeam::History => Seam::History,
        v1::SourceSeam::Host => Seam::Host,
    }
}

/// The component that a signed policy's event names, none where it names the
/// one of a repository that declares none, as the policy answers it.
fn declared_component(written: v1::Component) -> Option<ComponentName> {
    (written.0 != REPOSITORY_COMPONENT).then(|| ComponentName::new(written.0))
}

/// The signed policy a row of `signed_policies` holds, its envelope held
/// to the row's digest.
fn signed_policy_of(row: &Map<String, Value>) -> Result<SignedPolicy, String> {
    let channels: Vec<v1::PolicySignedChannelsItem> = json_column(row, "channels")?;
    let installations: Vec<v1::PolicySignedInstallationsItem> = json_column(row, "installations")?;
    Ok(SignedPolicy {
        branch: Branch::new(text_of(row, "branch")?),
        revision: Revision::new(text_of(row, "revision")?),
        policy: digest_of(row, "policy")?,
        envelope: envelope_of(row, "the signed policy")?,
        channels: channels
            .into_iter()
            .map(|moved| {
                ChannelId::new(
                    declared_component(moved.component),
                    ChannelName::new(moved.channel.0),
                )
            })
            .collect(),
        installations: installations
            .into_iter()
            .map(|moved| InstallationId {
                component: declared_component(moved.component),
                name: InstallationName::new(moved.installation.0),
            })
            .collect(),
    })
}

/// The claim of `kind` that a row holds, its envelope held to the row's
/// digest: the root that holds it and its envelope, none for a publish with no
/// link.
type HeldClaim = (RepositoryName, ClaimKind, Envelope);

fn held_of(
    row: &Map<String, Value>,
    kind: ClaimKind,
    what: &str,
) -> Result<Option<HeldClaim>, String> {
    let root = text_of(row, "repository")?;
    let root = root
        .split_once('/')
        .map(|(owner, name)| RepositoryName {
            owner: owner.to_string(),
            name: name.to_string(),
        })
        .ok_or_else(|| format!("{root:?} names no owner and name"))?;
    let envelope = match kind {
        ClaimKind::Link => link_of(row)?,
        _ => Some(envelope_of(row, what)?),
    };
    Ok(envelope.map(|envelope| (root, kind, envelope)))
}

/// The refusal a row of `refusals` holds.
fn refusal_of(row: &Map<String, Value>) -> Result<ActRefused, String> {
    let act = match text_of(row, "act")? {
        "publish" => Act::Publish,
        "promote" => Act::Promote,
        "apply" => Act::Apply,
        "policy" => Act::Policy,
        other => return Err(format!("a refusal's act {other} is none of timber's")),
    };
    let source: v1::Source = match row.get("source") {
        Some(Value::String(json)) => serde_json::from_str(json),
        Some(other) => serde_json::from_value(other.clone()),
        None => return Err("a row holds no source".into()),
    }
    .map_err(|e| format!("a refusal's source does not read: {e}"))?;
    let seam = seam_of(&source.seam);
    let at = text_of(row, "at")?;
    Ok(ActRefused {
        act,
        branch: named_of(row, "branch")?.map(Branch::new),
        revision: named_of(row, "revision")?.map(Revision::new),
        component: named_of(row, "component")?.map(ComponentName::new),
        version: named_of(row, "version")?.map(Version::new),
        channel: named_of(row, "channel")?.map(timber_seams::ChannelName::new),
        installation: named_of(row, "installation")?.map(InstallationName::new),
        index: named_of(row, "index")?
            .map(Digest::parse)
            .transpose()
            .map_err(|bad| bad.to_string())?,
        source: Source::new(seam, source.profile),
        words: text_of(row, "words")?.to_string(),
        at: utc_seconds(at).ok_or_else(|| format!("a refusal's moment {at} is no UTC time"))?,
    })
}

/// The claims of a chain naming one predecessor, where two do
/// (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
fn fork(chain: &[(Envelope, Option<Digest>)]) -> Option<Why> {
    chain.iter().enumerate().find_map(|(i, (_, predecessor))| {
        let claims: Vec<Digest> = chain[i..]
            .iter()
            .filter(|(_, p)| p == predecessor)
            .map(|(envelope, _)| envelope.digest())
            .collect();
        (claims.len() > 1).then(|| Why::Fork {
            predecessor: predecessor.clone(),
            claims,
        })
    })
}

#[cfg(test)]
mod tests {
    use weir_resident::kit::{self, Kit, Setup};

    use super::super::conformance;
    use super::super::open::{self, LOCAL};
    use super::*;

    fn local() -> DriveId {
        DriveId::new(LOCAL).unwrap()
    }

    fn repository(name: &str) -> RepositoryName {
        RepositoryName {
            owner: "Acme".into(),
            name: name.into(),
        }
    }

    async fn opened(kit: &Kit) -> OpenStore {
        open::open(
            kit.state(),
            &local(),
            None,
            kit.tasks().tracker(),
            kit.tasks().token().child_token(),
        )
        .await
        .unwrap_or_else(|error| panic!("the store did not open: {error}"))
    }

    /// `policy`, landed on `branch`.
    fn on(branch: &str, policy: DeclaredPolicy) -> DeclaredPolicy {
        DeclaredPolicy {
            branch: Branch::new(branch),
            ..policy
        }
    }

    /// The policy of `revision` declaring `installation` of `lib`, following
    /// `beta` and applied by `applied_by`, and the channel `beta`.
    fn policy(revision: &str, installation: &str, applied_by: Option<AppliedBy>) -> DeclaredPolicy {
        DeclaredPolicy {
            branch: Branch::new("main"),
            revision: Revision::new(revision),
            installations: vec![PolicyInstallation {
                component: ComponentName::new("lib"),
                installation: InstallationName::new(installation),
                channel: ChannelName::new("beta"),
                applied_by,
                machine: None,
                address: None,
                agents: AgentRules::default(),
            }],
            channels: vec![PolicyChannel {
                component: ComponentName::new("lib"),
                channel: ChannelName::new("beta"),
                promotes_from: None,
                after: vec![],
                followers_see: vec![],
                policy: None,
                require: vec![],
                approvers: vec![],
            }],
            publish: None,
            waits: vec![],
        }
    }

    fn rows(store: &OpenStore) -> Vec<Map<String, Value>> {
        store
            .tables()
            .expect("the store is open")
            .rows("select * from policies order by seq", &[])
            .unwrap()
    }

    /// `casey`'s signed policy over `revision`, its envelope as made.
    fn signed(revision: &str) -> SignedPolicy {
        SignedPolicy {
            branch: Branch::new("main"),
            revision: Revision::new(revision),
            policy: Digest::of(b"the policy file"),
            envelope: Envelope::signed(
                timber_seams::IN_TOTO,
                format!("the policy at {revision}").into_bytes(),
                timber_seams::Signature {
                    signer: timber_seams::SignerId::new("casey"),
                    keyid: String::new(),
                    sig: vec![7, 7],
                    material: Some(serde_json::json!({ "bundle": "casey's" })),
                },
            ),
            channels: vec![of("lib", "stable")],
            installations: vec![
                InstallationId {
                    component: Some(ComponentName::new("lib")),
                    name: InstallationName::new("production"),
                },
                InstallationId {
                    component: None,
                    name: InstallationName::new("preview"),
                },
            ],
        }
    }

    #[test]
    fn a_number_below_0_is_an_error_and_never_event_0() {
        assert_eq!(number_of(0), Ok(0));
        assert_eq!(number_of(7), Ok(7));
        let said = number_of(-1).unwrap_err();
        assert!(said.contains("-1"), "{said}");
    }

    fn id(n: u32) -> timber_seams::ActId {
        timber_seams::ActId::parse(&format!("019b2f1e-7c40-7a11-9e2d-{n:012x}")).unwrap()
    }

    /// `live` of `site`.
    fn live_of_site() -> AppliedTo {
        AppliedTo {
            component: ComponentName::new("site"),
            installation: InstallationName::new("live"),
        }
    }

    /// The end of the run 2 under the start 1 with `answer`.
    fn ended(answer: ApplyAnswer, with: Option<EndsWith>) -> ApplyRecord {
        ApplyRecord::End {
            end: timber_seams::ApplyEnd {
                of: live_of_site(),
                start: id(1),
                run: id(2),
                answer,
                at: 1_767_226_000,
            },
            with: with.map(Box::new),
        }
    }

    fn unreadable(words: &str) -> ApplyAnswer {
        ApplyAnswer::Unreadable {
            source: Source::new(Seam::Host, "keys"),
            words: words.into(),
        }
    }

    /// The rows of the table `table`, in the order of the store's log.
    fn all_rows(store: &OpenStore, table: &str) -> Vec<Map<String, Value>> {
        let tables = store.tables().expect("the store is open");
        let sql = format!("select * from {table} order by seq");
        tables.rows(&sql, &[]).unwrap()
    }

    // Requirement: The table of starts keeps each of the five events

    /// Each of the five is a row that names its start, with the event as the
    /// store holds it, whole by its published form.
    #[test]
    fn the_table_of_starts_keeps_each_of_the_five_events() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let reading = Reading::new(kit.state(), &local(), false);
            let app = Keeping::new(&repository("App"), &[]);
            let app = LiveDriveStore::new(&store, &app, &reading);
            let of = live_of_site;
            let start = |n: u32, asked: Option<u32>| {
                ApplyRecord::Start(timber_seams::ApplyStart {
                    of: of(),
                    id: id(n),
                    channel: ChannelName::new("beta"),
                    index: Digest::of(b"0.4.0's index"),
                    try_: 1,
                    wait_until: 1_767_226_500,
                    replaces: None,
                    asked: asked.map(id),
                    at: 1_767_225_600,
                })
            };
            let records = [
                start(1, None),
                ApplyRecord::Begin(timber_seams::ApplyBegin {
                    of: of(),
                    start: id(1),
                    run: id(2),
                    at: 1_767_225_700,
                }),
                ended(unreadable("the keys' store is locked"), None),
                ApplyRecord::Again(timber_seams::ApplyAgain {
                    of: of(),
                    id: id(3),
                    start: id(1),
                    at: 1_767_226_100,
                }),
                start(4, Some(3)),
                ApplyRecord::Lapse(timber_seams::ApplyLapse {
                    of: of(),
                    start: id(4),
                    run: None,
                    at: 1_767_230_000,
                }),
            ];
            for record in &records {
                assert_eq!(app.record_apply(record).await.unwrap(), Stood::Held);
            }
            let rows = all_rows(&store, "starts");
            let held: Vec<(&str, &str)> = rows
                .iter()
                .map(|row| {
                    (
                        row["name"].as_str().unwrap(),
                        row["start"].as_str().unwrap(),
                    )
                })
                .collect();
            let (first, second) = (id(1), id(4));
            let (first, second) = (first.as_str(), second.as_str());
            assert_eq!(
                held,
                [
                    ("v1.ApplyStarted", first),
                    ("v1.ApplyJobStarted", first),
                    ("v1.ApplyFinished", first),
                    ("v1.ApplyRetryRequested", first),
                    ("v1.ApplyStarted", second),
                    ("v1.ApplyTimedOut", second),
                ]
            );
            let event = |n: usize| match &rows[n]["event"] {
                Value::String(text) => serde_json::from_str(text).unwrap(),
                other => other.clone(),
            };
            for (n, row) in rows.iter().enumerate() {
                assert_eq!(row["seq"], n + 1);
                assert_eq!(row["repository"], "acme/app");
                assert_eq!(
                    (&row["component"], &row["installation"]),
                    (&Value::from("site"), &Value::from("live"),)
                );
            }
            assert_eq!(event(0)["by"], "command-line");
            assert_eq!(event(1)["run"], id(2).as_str());
            assert_eq!(
                event(2)["answer"],
                serde_json::json!({
                    "type": "unreadable",
                    "source": { "seam": "host", "profile": "keys" },
                    "words": "the keys' store is locked",
                })
            );
            assert_eq!(event(3)["member"], Value::Null);
            assert_eq!(event(4)["asked"], id(3).as_str());
        });
    }

    // Requirement: What ends a run together is one commit

    #[test]
    fn a_report_and_its_end_are_one_commit() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let reading = Reading::new(kit.state(), &local(), false);
            let app = Keeping::new(&repository("App"), &[]);
            let app = LiveDriveStore::new(&store, &app, &reading);
            let index = Digest::of(b"0.4.0's index");
            let report = InstallationReport {
                installation: InstallationName::new("live"),
                component: ComponentName::new("site"),
                channel: ChannelName::new("beta"),
                index: index.clone(),
                envelope: signed("a").envelope,
            };
            // The store refuses an end that says nothing, and holds neither.
            let bad = ended(unreadable(""), Some(EndsWith::Report(report.clone())));
            let refused = app.record_apply(&bad).await;
            assert!(
                matches!(refused, Err(SeamError::Unreadable(_))),
                "{refused:?}"
            );
            assert!(all_rows(&store, "reports").is_empty());
            assert!(all_rows(&store, "starts").is_empty());

            let converged = ApplyAnswer::Converged { index };
            let good = ended(converged, Some(EndsWith::Report(report)));
            assert_eq!(app.record_apply(&good).await.unwrap(), Stood::Held);
            let (reports, starts) = (all_rows(&store, "reports"), all_rows(&store, "starts"));
            assert_eq!((reports.len(), starts.len()), (1, 1));
            assert_eq!(reports[0]["seq"].as_i64(), Some(1));
            assert_eq!(starts[0]["seq"].as_i64(), Some(2));
        });
    }

    /// A signed policy recorded twice is held once, by its envelope's
    /// digest, and answered back in the order recorded, its envelope byte
    /// for byte; another repository's are its own
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    #[test]
    fn a_signed_policy_recorded_twice_is_held_once() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let reading = Reading::new(kit.state(), &local(), false);
            let (app, site) = (
                Keeping::new(&repository("App"), &[]),
                Keeping::new(&repository("Site"), &[]),
            );
            let (app, site) = (
                LiveDriveStore::new(&store, &app, &reading),
                LiveDriveStore::new(&store, &site, &reading),
            );
            assert!(matches!(app.signed_policies(), Err(SeamError::Absent(_))));
            for made in [signed("a"), signed("a"), signed("b")] {
                app.record(&Record::SignedPolicy(made)).await.unwrap();
            }
            let held = app.signed_policies().unwrap();
            assert_eq!(held.signed, vec![signed("a"), signed("b")]);
            assert_eq!(held.read, Read::Source);
            assert!(matches!(site.signed_policies(), Err(SeamError::Absent(_))));
            let written = store
                .tables()
                .expect("the store is open")
                .rows("select * from signed_policies order by seq", &[])
                .unwrap();
            assert_eq!(written.len(), 2, "{written:?}");
            assert_eq!(written[0]["repository"], "acme/app");
            assert_eq!(written[0]["revision"], "a");
            assert_eq!(
                written[0]["digest"],
                serde_json::json!(signed("a").envelope.digest())
            );
        });
    }

    /// drive-store: A store with no backend. A promotion recorded in the
    /// drive `local` as the store's third event is at number 3 of the store
    /// `timber`, and an envelope the store holds nowhere is absent.
    #[test]
    fn a_store_with_no_backend_places_an_act_at_once() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let reading = Reading::new(kit.state(), &local(), false);
            let keeping = Keeping::new(&repository("App"), &[]);
            let drive_store = LiveDriveStore::new(&store, &keeping, &reading);
            for made in [signed("a"), signed("b")] {
                drive_store
                    .record(&Record::SignedPolicy(made))
                    .await
                    .unwrap();
            }
            let beta = ChannelId::new(None, ChannelName::new("beta"));
            let promotion = super::super::conformance::nth(&beta, 1);
            let digest = drive_store.append(&beta, &promotion, None).await.unwrap();
            assert_eq!(
                drive_store.place(&digest),
                Ok(Placed::At(Place {
                    store: "timber".into(),
                    drive: LOCAL.into(),
                    host: LOCAL.into(),
                    number: 3,
                }))
            );
            match drive_store.place(&signed("c").envelope.digest()) {
                Err(SeamError::Absent(absent)) => {
                    assert_eq!(absent.source, drive_store.source());
                }
                other => panic!("an envelope held nowhere answered {other:?}"),
            }
        });
    }

    /// The rule reads a renamed repository's events under each name that it was
    /// handed, in one order, and no other repository's.
    #[test]
    fn the_events_of_a_renamed_repository_are_read_across_its_names() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let reading = Reading::new(kit.state(), &local(), false);
            let id = |n: u32| {
                timber_seams::ActId::parse(&format!("019b2f1e-7c40-7a11-9e2d-{n:012x}"))
                    .expect("a UUID")
            };
            for (n, name) in [(1, "Old"), (2, "Site"), (3, "App")] {
                let keeping = Keeping::new(&repository(name), &[]);
                let drive_store = LiveDriveStore::new(&store, &keeping, &reading);
                let begin = ApplyRecord::Begin(timber_seams::ApplyBegin {
                    of: live_of_site(),
                    start: id(9),
                    run: id(n),
                    at: 1_767_225_700,
                });
                drive_store.record_apply(&begin).await.unwrap();
            }
            let read = |roots: &[RepositoryName]| {
                let keeping = Keeping::new(&repository("App"), roots);
                let drive_store = LiveDriveStore::new(&store, &keeping, &reading);
                let answered = drive_store.apply_events(Some(&live_of_site())).unwrap();
                let runs = answered
                    .events
                    .iter()
                    .map(|event| event.args["run"].clone());
                (runs.collect::<Vec<_>>(), answered.before)
            };
            let run = |n: u32| serde_json::Value::from(id(n).as_str());
            assert_eq!(read(&[]), (vec![run(3)], vec![]));
            let old = repository("Old").lowercased().to_string();
            assert_eq!(
                read(&[repository("Old")]),
                (vec![run(1), run(3)], vec![old])
            );
        });
    }

    /// An envelope that two events hold, as where two repositories of the
    /// drive record one, is placed at the first, whose head comes first.
    #[test]
    fn an_envelope_held_twice_is_placed_at_its_first_event() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let reading = Reading::new(kit.state(), &local(), false);
            let held = signed("a");
            for name in ["App", "Site", "Docs"] {
                let keeping = Keeping::new(&repository(name), &[]);
                let drive_store = LiveDriveStore::new(&store, &keeping, &reading);
                let made = if name == "App" {
                    signed("b")
                } else {
                    held.clone()
                };
                drive_store
                    .record(&Record::SignedPolicy(made))
                    .await
                    .unwrap();
                if name == "App" {
                    continue;
                }
                match drive_store.place(&held.envelope.digest()) {
                    Ok(Placed::At(place)) => assert_eq!(place.number, 2, "from {name}"),
                    other => panic!("{name} answered {other:?}"),
                }
            }
        });
    }

    /// drive-store: A write not yet taken. A synced store whose object
    /// cannot be reached holds the envelope with no place yet, and places
    /// it once the object took it and the copy caught up.
    #[test]
    fn a_write_that_waits_has_no_place_until_its_object_took_it() {
        use weir_resident::kit::cloud::TOKEN;
        use weir_resident::kit::Cloud;
        use weir_resident::tasks::Tasks;

        const DRIVE: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";
        let state = tempfile::TempDir::new().unwrap();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let cloud = Cloud::serve().await;
            cloud.refuse_upgrades_of(TOKEN, usize::MAX, 503);
            let attached = cloud.attached(state.path(), "acct-1");
            let mut attachment = weir_attach::read_attachment(&attached.host_toml)
                .unwrap()
                .expect("the host is attached");
            attachment.drives.push(weir_attach::Drive {
                id: DRIVE.into(),
                name: None,
                stores: vec![STORE.into()],
            });
            weir_attach::write_attachment(&attached.host_toml, &attachment).unwrap();
            let drive = DriveId::new(DRIVE).unwrap();
            let tasks = Tasks::new();
            let store = open::open(
                state.path(),
                &drive,
                Some(open::SyncBy::Host(attached)),
                tasks.tracker(),
                tasks.token().child_token(),
            )
            .await
            .unwrap();
            let reading = Reading::new(state.path(), &drive, false).on("hst-1".into());
            let keeping = Keeping::new(&repository("App"), &[]);
            let drive_store = LiveDriveStore::new(&store, &keeping, &reading);
            let made = signed("a");
            let digest = made.envelope.digest();
            drive_store
                .record(&Record::SignedPolicy(made))
                .await
                .unwrap();
            let waits = Placed::NoneYet {
                store: STORE.into(),
                drive: DRIVE.into(),
            };
            assert_eq!(drive_store.place(&digest), Ok(waits.clone()));
            assert_eq!(cloud.log(), []);

            cloud.refuse_upgrades_of(TOKEN, 0, 503);
            let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
            let placed = loop {
                let placed = drive_store.place(&digest).unwrap();
                if placed != waits || std::time::Instant::now() > until {
                    break placed;
                }
                tokio::time::sleep(std::time::Duration::from_millis(25)).await;
            };
            assert_eq!(cloud.log().len(), 1);
            assert_eq!(
                placed,
                Placed::At(Place {
                    store: STORE.into(),
                    drive: DRIVE.into(),
                    host: "hst-1".into(),
                    number: 1,
                })
            );
            store.shut().await.unwrap();
            tasks.tracker().close();
        });
    }

    /// A publish refused for a signed result that its registry lacks keeps
    /// the hash and the command that makes the result again, whole: the check
    /// of an event's fields takes neither for a secret or a path.
    #[test]
    fn a_refusal_of_a_result_not_stored_reads_back_whole() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let reading = Reading::new(kit.state(), &local(), false);
            let keeping = Keeping::new(&repository("App"), &[]);
            let drive_store = LiveDriveStore::new(&store, &keeping, &reading);
            let source = Source::new(Seam::Store, "registry registry.timber.dev/acme/shop");
            let (result, file) = (Digest::of(b"signed"), Digest::of(b"an archive"));
            let refusal = timber_seams::SeamError::refused(
                &source,
                timber_seams::Why::ResultNotStored {
                    check: Check::new("web:dist"),
                    result: result.clone(),
                    file: Some(file.clone()),
                    again: format!(
                        "sluice check {} --check web:dist --again",
                        "4f2a9c1b".repeat(5)
                    ),
                },
                None,
            );
            let refused = ActRefused {
                act: Act::Publish,
                branch: Some(Branch::new("main")),
                revision: Some(Revision::new("4f2a9c1b".repeat(5))),
                component: None,
                version: None,
                channel: None,
                installation: None,
                index: None,
                source,
                words: refusal.to_string(),
                at: 1_793_000_000,
            };
            drive_store
                .record(&Record::Refusal(refused.clone()))
                .await
                .unwrap();
            for hash in [result, file] {
                assert!(refused.words.contains(hash.as_str()), "{}", refused.words);
            }
            assert_eq!(drive_store.refusals(), Ok(vec![refused]));
        });
    }

    /// A refusal of the act `policy` is written as the event's act and
    /// read back as it was recorded, but for a path in its source and its
    /// words, which a store with no sync too holds as a stand-in.
    #[test]
    fn a_refusal_of_the_act_policy_reads_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let reading = Reading::new(kit.state(), &local(), false);
            let keeping = Keeping::new(&repository("App"), &[]);
            let drive_store = LiveDriveStore::new(&store, &keeping, &reading);
            let refused = ActRefused {
                act: Act::Policy,
                branch: Some(Branch::new("main")),
                revision: Some(Revision::new("4f2a9c1")),
                component: None,
                version: None,
                channel: None,
                installation: None,
                index: None,
                source: Source::new(Seam::Policy, "file /Users/alice/app/timber.toml"),
                words: "alice's signed policy in /Users/alice/app counts for no channel".into(),
                at: 1_793_000_000,
            };
            drive_store
                .record(&Record::Refusal(refused.clone()))
                .await
                .unwrap();
            let held = ActRefused {
                source: Source::new(Seam::Policy, "file <path>"),
                words: "alice's signed policy in <path> counts for no channel".into(),
                ..refused
            };
            assert_eq!(drive_store.refusals(), Ok(vec![held]));
        });
    }

    #[test]
    fn each_repositorys_policies_are_its_own() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let reading = Reading::new(kit.state(), &local(), false);
            let (app, site) = (
                Keeping::new(&repository("App"), &[]),
                Keeping::new(&repository("Site"), &[]),
            );
            let (app, site) = (
                LiveDriveStore::new(&store, &app, &reading),
                LiveDriveStore::new(&store, &site, &reading),
            );
            app.record(&Record::Policy(policy("4f2a9c1", "srv", None)))
                .await
                .unwrap();
            site.record(&Record::Policy(policy("7b0e3d9", "srv", None)))
                .await
                .unwrap();
            assert_eq!(app.policies(), Ok(vec![policy("4f2a9c1", "srv", None)]));
            assert_eq!(site.policies(), Ok(vec![policy("7b0e3d9", "srv", None)]));
            let written = rows(&store);
            assert_eq!(written.len(), 2, "{written:?}");
            assert_eq!(written[0]["repository"], "acme/app");
            assert_eq!(written[1]["repository"], "acme/site");
        });
    }

    /// A publish of `version` of `lib`.
    fn publish(version: &str) -> Record {
        Record::Publish(Publish {
            component: ComponentName::new("lib"),
            version: Version::new(version),
            tag: format!("lib-v{version}"),
            revision: Revision::new("4f2a9c1"),
            branch: Branch::new("main"),
            index: Digest::of(version.as_bytes()),
            store: Source::new(Seam::Store, "layout, /srv/timber"),
            outputs: vec![],
            notes: None,
            link: None,
        })
    }

    fn of(component: &str, channel: &str) -> ChannelId {
        ChannelId::new(
            Some(ComponentName::new(component)),
            ChannelName::new(channel),
        )
    }

    /// Two repositories, one that only publishes and one that only
    /// promotes, are both named, in order, whichever's records are kept.
    #[test]
    fn names_each_repository_that_publishes_or_promotes() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let reading = Reading::new(kit.state(), &local(), false);
            let (app, site) = (
                Keeping::new(&repository("App"), &[]),
                Keeping::new(&repository("Site"), &[]),
            );
            let (app, site) = (
                LiveDriveStore::new(&store, &app, &reading),
                LiveDriveStore::new(&store, &site, &reading),
            );
            assert_eq!(app.repositories(), Ok(vec![]));
            assert_eq!(app.channels(), Ok(vec![]));
            let next = of("lib", "next");
            site.append(&next, &conformance::nth(&next, 1), None)
                .await
                .unwrap();
            for version in ["0.1.0", "0.2.0"] {
                app.record(&publish(version)).await.unwrap();
            }
            let named: Vec<String> = site
                .repositories()
                .unwrap()
                .iter()
                .map(RepositoryName::to_string)
                .collect();
            assert_eq!(named, ["acme/app", "acme/site"]);
            assert_eq!(app.repositories(), site.repositories());
            assert_eq!(app.channels(), Ok(vec![]), "app promoted nothing");
            assert_eq!(site.channels(), Ok(vec![next]));
        });
    }

    /// A repository that moved has the channels of each of its roots, each
    /// once, and another repository's are not among them.
    #[test]
    fn names_the_channels_of_every_root_once() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let reading = Reading::new(kit.state(), &local(), false);
            let old = Keeping::new(&repository("Old"), &[]);
            let both = Keeping::new(&repository("App"), &[repository("Old")]);
            let site = Keeping::new(&repository("Site"), &[]);
            let [old, both, site] =
                [&old, &both, &site].map(|kept| LiveDriveStore::new(&store, kept, &reading));
            let (next, slow, web) = (of("lib", "next"), of("lib", "slow"), of("web", "next"));
            let first = conformance::nth(&next, 1);
            old.append(&next, &first, None).await.unwrap();
            old.append(&web, &conformance::nth(&web, 1), None)
                .await
                .unwrap();
            both.append(&slow, &conformance::nth(&slow, 1), None)
                .await
                .unwrap();
            both.append(&next, &conformance::nth(&next, 2), Some(&first.digest()))
                .await
                .unwrap();
            let other = of("app", "other");
            site.append(&other, &conformance::nth(&other, 1), None)
                .await
                .unwrap();
            assert_eq!(
                both.channels(),
                Ok(vec![next.clone(), slow.clone(), web.clone()])
            );
            assert_eq!(old.channels(), Ok(vec![next, web]));
        });
    }

    /// A publish of `version` of `lib` whose link names `repository`'s
    /// address, or says that it has none.
    fn linked(version: &str, repository: Option<&str>) -> Record {
        let Record::Publish(mut made) = publish(version) else {
            unreachable!("a publish");
        };
        let link = timber_seams::Link {
            index: made.index.clone(),
            revision: made.revision.clone(),
            verdicts: vec![],
        };
        let origin = timber_seams::Origin {
            address: repository.and_then(timber_seams::Address::parse),
            branch: None,
        };
        let claim = link.claim().naming(&origin, Some(&made.component));
        made.link = Some(timber_fakes::form::sealed(&claim, "host"));
        Record::Publish(made)
    }

    /// The addresses that a repository's claims name are answered across the
    /// bound repository's roots, and of another repository of the
    /// drive from its own records alone.
    #[test]
    fn names_what_it_took_across_the_roots_and_of_another_repository_apart() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let reading = Reading::new(kit.state(), &local(), false);
            let old = Keeping::new(&repository("Old"), &[]);
            let app = Keeping::new(&repository("App"), &[repository("Old")]);
            let site = Keeping::new(&repository("Site"), &[]);
            let [old, app, site] =
                [&old, &app, &site].map(|kept| LiveDriveStore::new(&store, kept, &reading));
            old.record(&linked("0.2.0", Some("https://github.com/acme/old")))
                .await
                .unwrap();
            app.record(&linked("0.3.0", None)).await.unwrap();
            site.record(&linked("0.4.0", Some("https://github.com/acme/site")))
                .await
                .unwrap();

            let taken = app.taken(&repository("App")).unwrap();
            let address = |at: &str| timber_seams::Address::parse(at).unwrap();
            let (olds, sites) = (
                address("https://github.com/acme/old"),
                address("https://github.com/acme/site"),
            );
            assert!(taken.earlier(&olds), "{taken:?}");
            assert!(!taken.earlier(&sites), "{taken:?}");

            let beside = app.taken(&repository("Site")).unwrap();
            assert!(beside.earlier(&sites), "{beside:?}");
            assert!(!beside.earlier(&olds), "{beside:?}");
            assert_eq!(beside, site.taken(&repository("site")).unwrap());
            assert_eq!(app.taken(&repository("None")), Ok(Taken::default()));
        });
    }

    /// A chain is appended and answered as signed, byte for byte, each event
    /// holding the envelope, its digest and the move before it.
    #[test]
    fn a_chain_is_answered_as_signed_byte_for_byte() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let reading = Reading::new(kit.state(), &local(), false);
            let keeping = Keeping::new(&repository("App"), &[]);
            let drive_store = LiveDriveStore::new(&store, &keeping, &reading);
            let beta = of("lib", "beta");
            let mut made: Vec<Envelope> = vec![];
            for n in 1..=4 {
                let head = made.last().map(Envelope::digest);
                let at = 1_793_000_000 + u64::from(n);
                let envelope = conformance::moved(&beta, n, head.clone(), at);
                drive_store
                    .append(&beta, &envelope, head.as_ref())
                    .await
                    .unwrap();
                made.push(envelope);
            }

            let chain = drive_store.chain(&beta).unwrap();
            assert_eq!(chain.claims, made);
            let canonicals = |envelopes: &[Envelope]| -> Vec<Vec<u8>> {
                envelopes.iter().map(|e| e.written().to_vec()).collect()
            };
            assert_eq!(canonicals(&chain.claims), canonicals(&made));
            assert_eq!(drive_store.channels(), Ok(vec![beta]));

            let written = store
                .tables()
                .expect("the store is open")
                .rows("select * from promotions order by seq", &[])
                .unwrap();
            assert_eq!(written.len(), made.len(), "{written:?}");
            for (n, (row, envelope)) in written.iter().zip(&made).enumerate() {
                assert_eq!(row["envelope"], serde_json::json!(encoded(envelope)));
                assert_eq!(row["digest"], serde_json::json!(envelope.digest()));
                assert_eq!(row["channel"], "beta");
                assert_eq!(row["component"], "lib");
                let before = n.checked_sub(1).map(|b| made[b].digest());
                assert_eq!(row["predecessor"], serde_json::json!(before));
            }
        });
    }

    /// The published example of a publish, a right record, its link then held
    /// under the digest of other bytes.
    #[test]
    fn a_link_held_under_another_digest_is_unreadable() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let example = open::tests::example_of("Published", 0);
            let mut event: v1::Published = serde_json::from_value(example).unwrap();
            event.repository = v1::Repository("acme/app".into());
            let another = Digest::of(b"another envelope");
            let link = event.link.as_mut().expect("the first example has a link");
            link.digest = v1::Digest(another.to_string());
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(&link.envelope.0)
                .unwrap();
            let named = format!(
                "the publish of {} of {}",
                event.version.0, event.component.0
            );
            store
                .commit(vec![Event::Published(event).input().unwrap()])
                .await
                .unwrap();
            let keeping = Keeping::new(&repository("App"), &[]);
            let reading = Reading::new(kit.state(), &local(), false);
            let drive_store = LiveDriveStore::new(&store, &keeping, &reading);
            match drive_store.published(None) {
                Err(SeamError::Unreadable(u)) => {
                    let said = u.said.unwrap_or_default();
                    assert!(said.contains(&named), "{said}");
                    assert!(said.contains(another.as_str()), "{said}");
                    assert!(said.contains(Digest::of(&bytes).as_str()), "{said}");
                }
                other => panic!("a link under another digest answered {other:?}"),
            }
        });
    }

    #[test]
    fn the_drive_stores_seam_is_written_in_the_schemas_word_and_read_back_as_the_drive_store() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let keeping = Keeping::new(&repository("App"), &[]);
            let reading = Reading::new(kit.state(), &local(), false);
            let drive_store = LiveDriveStore::new(&store, &keeping, &reading);
            let refused = ActRefused {
                act: Act::Promote,
                branch: None,
                revision: None,
                component: Some(ComponentName::new("lib")),
                version: Some(Version::new("0.2.0")),
                channel: Some(ChannelName::new("stable")),
                installation: None,
                index: None,
                source: Source::new(Seam::DriveStore, "drive, timber_local"),
                words: "the promotion is not after the head".into(),
                at: 1_700_000_000,
            };
            drive_store
                .record(&Record::Refusal(refused.clone()))
                .await
                .unwrap();
            let written = store
                .tables()
                .expect("the store is open")
                .rows("select * from refusals order by seq", &[])
                .unwrap();
            assert_eq!(written.len(), 1, "{written:?}");
            let source: Value = match &written[0]["source"] {
                Value::String(json) => serde_json::from_str(json).unwrap(),
                other => other.clone(),
            };
            assert_eq!(source["seam"], "drive_store", "{source}");
            let held = drive_store.refusals().unwrap();
            assert_eq!(held, vec![refused]);
            assert_eq!(held[0].source.seam, Seam::DriveStore);
        });
    }

    /// The newest policy that `App` holds of `main` in `store`.
    fn mains_newest(kit: &Kit, store: &OpenStore) -> Option<DeclaredPolicy> {
        held(kit, store)
            .unwrap()
            .into_iter()
            .rev()
            .find(|policy| policy.branch == Branch::new("main"))
    }

    /// Main's A, a bolt's B, and B again as main's landing of the bolt: the
    /// policy is compared with main's own newest, so main's newest is B, and
    /// B once more on main writes nothing
    /// (timbers-drive-store-holds-a-policy-once-where-its-newest-read-from-its-source-declares-the-same).
    #[test]
    fn a_merged_bolts_policy_is_written_for_main_too() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let made = [
                policy("4f2a9c1", "srv", None),
                on("bolt/next", policy("7b0e3d9", "preview", None)),
                policy("9c8d7e6", "preview", None),
            ];
            recorded(&kit, &store, &made).await;
            assert_eq!(held(&kit, &store), Ok(made.to_vec()));
            assert_eq!(mains_newest(&kit, &store), Some(made[2].clone()));
            recorded(&kit, &store, &[policy("a1b2c3d", "preview", None)]).await;
            assert_eq!(held(&kit, &store), Ok(made.to_vec()));
        });
    }

    /// The bolt's channel closed, as the cloud writes it, before main's
    /// publish: main's newest is the bolt's policy, under main's name.
    #[test]
    fn a_merged_bolts_policy_is_written_for_main_after_its_channel_closed() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let bolts = on("bolt/next", policy("7b0e3d9", "preview", None));
            let mains = policy("9c8d7e6", "preview", None);
            recorded(&kit, &store, &[policy("4f2a9c1", "srv", None), bolts]).await;
            let keeping = Keeping::new(&repository("App"), &[]);
            let reading = Reading::new(kit.state(), &local(), false);
            LiveDriveStore::new(&store, &keeping, &reading)
                .commit(
                    vec![Event::ChannelClosed(v1::ChannelClosed {
                        at: utc(1_793_000_000),
                        branch: "bolt/next".into(),
                        channel: v1::Channel("next".into()),
                        component: v1::Component("lib".into()),
                        repository: v1::Repository("acme/app".into()),
                    })],
                    "the close of a channel",
                )
                .await
                .unwrap();
            recorded(&kit, &store, std::slice::from_ref(&mains)).await;
            assert_eq!(mains_newest(&kit, &store), Some(mains));
        });
    }

    /// A store whose newest policy is a bolt's, and whose main landed the
    /// same with none written for it, holds main's own after main's next
    /// publish of it.
    #[test]
    fn a_main_left_behind_its_merged_bolt_is_right_after_its_next_publish() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let keeping = Keeping::new(&repository("App"), &[]);
            let reading = Reading::new(kit.state(), &local(), false);
            let standing = [
                policy("4f2a9c1", "srv", None),
                on("bolt/next", policy("7b0e3d9", "preview", None)),
            ];
            let events = standing
                .iter()
                .map(|policy| {
                    Event::Declared(declared(v1::Repository("acme/app".into()), policy).unwrap())
                })
                .collect();
            LiveDriveStore::new(&store, &keeping, &reading)
                .commit(events, "the policies that stand")
                .await
                .unwrap();
            assert_eq!(mains_newest(&kit, &store), Some(standing[0].clone()));
            let next = policy("b2c3d4e", "preview", None);
            recorded(&kit, &store, std::slice::from_ref(&next)).await;
            assert_eq!(mains_newest(&kit, &store), Some(next));
        });
    }

    /// `policy`, its first installation at `address`.
    fn at(policy: DeclaredPolicy, address: Option<&str>) -> DeclaredPolicy {
        let mut policy = policy;
        policy.installations[0].address = address.map(InstallationAddress::new);
        policy
    }

    /// The drive store of `App` in `store`, recording each of `made` in order.
    async fn recorded(kit: &Kit, store: &OpenStore, made: &[DeclaredPolicy]) {
        let keeping = Keeping::new(&repository("App"), &[]);
        let reading = Reading::new(kit.state(), &local(), false);
        let drive_store = LiveDriveStore::new(store, &keeping, &reading);
        for policy in made {
            drive_store
                .record(&Record::Policy(policy.clone()))
                .await
                .unwrap();
        }
    }

    /// The policies `App` holds in `store`.
    fn held(kit: &Kit, store: &OpenStore) -> SeamResult<Vec<DeclaredPolicy>> {
        let keeping = Keeping::new(&repository("App"), &[]);
        let reading = Reading::new(kit.state(), &local(), false);
        LiveDriveStore::new(store, &keeping, &reading).policies()
    }

    #[test]
    fn address_is_written_and_read_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let mut both = policy("4f2a9c1", "staging", None);
            both.installations[0].address =
                Some(InstallationAddress::new("https://staging.acme.example"));
            both.installations.push(PolicyInstallation {
                installation: InstallationName::new("prod"),
                address: None,
                ..both.installations[0].clone()
            });
            let event =
                serde_json::to_value(declared(v1::Repository("acme/app".into()), &both).unwrap())
                    .unwrap();
            assert_eq!(
                event["installations"][0]["address"], "https://staging.acme.example",
                "{event}"
            );
            assert!(
                event["installations"][1].get("address").is_none(),
                "{event}"
            );
            recorded(&kit, &store, std::slice::from_ref(&both)).await;
            let written = rows(&store);
            assert_eq!(written.len(), 1, "{written:?}");
            let installations: Value = json_column(&written[0], "installations").unwrap();
            assert_eq!(installations, event["installations"], "{written:?}");
            assert_eq!(held(&kit, &store), Ok(vec![both]));
        });
    }

    #[test]
    fn address_moved_writes_the_policy_again() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let made = [
                at(
                    policy("4f2a9c1", "staging", None),
                    Some("https://staging.acme.example"),
                ),
                at(
                    policy("7b0e3d9", "staging", None),
                    Some("https://stage.acme.example"),
                ),
            ];
            recorded(&kit, &store, &made).await;
            assert_eq!(held(&kit, &store), Ok(made.to_vec()));
            assert_eq!(rows(&store).len(), 2);
        });
    }

    #[test]
    fn address_given_where_there_was_none_writes_the_policy_again() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let made = [
                policy("4f2a9c1", "prod", None),
                at(
                    policy("7b0e3d9", "prod", None),
                    Some("https://acme.example"),
                ),
            ];
            recorded(&kit, &store, &made).await;
            assert_eq!(held(&kit, &store), Ok(made.to_vec()));
            assert_eq!(rows(&store).len(), 2);
        });
    }

    #[test]
    fn address_kept_by_a_later_landing_writes_nothing() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let first = at(
                policy("4f2a9c1", "staging", None),
                Some("https://staging.acme.example"),
            );
            let later = at(
                policy("7b0e3d9", "staging", None),
                Some("https://staging.acme.example"),
            );
            recorded(&kit, &store, &[first.clone(), later]).await;
            assert_eq!(held(&kit, &store), Ok(vec![first]));
            assert_eq!(rows(&store).len(), 1);
        });
    }

    /// What runs an apply is the policy file's own `runs`, a table of its one
    /// key, with the CI job's machine beside `ci` where the policy names one,
    /// and an installation's rules for an agent's act are always there.
    #[test]
    fn runs_and_the_rules_for_agents_are_written_in_the_files_keys_and_read_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let mut made = policy(
                "4f2a9c1",
                "ci",
                Some(AppliedBy::Ci("github-actions".into())),
            );
            made.installations.push(PolicyInstallation {
                installation: InstallationName::new("ci-on-a-machine"),
                machine: Some("macos-15".into()),
                ..made.installations[0].clone()
            });
            for (name, runs, agents) in [
                (
                    "kind",
                    Some(AppliedBy::Kind("timber/apply".into())),
                    AgentRules {
                        policy: PromotionPolicy::Auto,
                        approvers: vec![],
                        access: None,
                    },
                ),
                (
                    "schedule",
                    Some(AppliedBy::Schedule("dagu".into())),
                    AgentRules {
                        policy: PromotionPolicy::Manual,
                        approvers: vec![Team::new("@release")],
                        access: Some(AccessTime::new("30m")),
                    },
                ),
                (
                    "preview",
                    Some(AppliedBy::Preview("sluice".into())),
                    AgentRules::default(),
                ),
                ("none", None, AgentRules::default()),
            ] {
                made.installations.push(PolicyInstallation {
                    installation: InstallationName::new(name),
                    applied_by: runs,
                    machine: None,
                    agents,
                    ..made.installations[0].clone()
                });
            }
            let event =
                serde_json::to_value(declared(v1::Repository("acme/app".into()), &made).unwrap())
                    .unwrap();
            let written = |n: usize, key: &str| event["installations"][n].get(key).cloned();
            assert_eq!(
                (0..6).map(|n| written(n, "runs")).collect::<Vec<_>>(),
                [
                    Some(serde_json::json!({ "ci": "github-actions" })),
                    Some(serde_json::json!({ "ci": "github-actions", "machine": "macos-15" })),
                    Some(serde_json::json!({ "kind": "timber/apply" })),
                    Some(serde_json::json!({ "schedule": "dagu" })),
                    Some(serde_json::json!({ "preview": "sluice" })),
                    None,
                ],
                "{event}"
            );
            assert_eq!(
                [0, 2, 3, 4].map(|n| written(n, "agents")),
                [
                    Some(serde_json::json!({ "policy": "manual", "approvers": [] })),
                    Some(serde_json::json!({ "policy": "auto", "approvers": [] })),
                    Some(serde_json::json!({
                        "policy": "manual",
                        "approvers": ["@release"],
                        "access": "30m",
                    })),
                    Some(serde_json::json!({ "policy": "manual", "approvers": [] })),
                ],
                "{event}"
            );
            recorded(&kit, &store, std::slice::from_ref(&made)).await;
            assert_eq!(held(&kit, &store), Ok(vec![made]));
        });
    }

    /// A machine stands beside `ci` alone, in what timber writes and in what
    /// it reads.
    #[test]
    fn a_machine_with_no_ci_beside_it_is_neither_written_nor_read() {
        for runs in [None, Some(AppliedBy::Kind("timber/apply".into()))] {
            let mut made = policy("4f2a9c1", "srv", runs);
            made.installations[0].machine = Some("macos-15".into());
            let refused = declared(v1::Repository("acme/app".into()), &made).unwrap_err();
            assert_eq!(refused, MACHINE_ALONE);
        }
        for runs in [
            serde_json::json!({ "machine": "macos-15" }),
            serde_json::json!({ "kind": "timber/apply", "machine": "macos-15" }),
        ] {
            let written = serde_json::from_value(runs).unwrap();
            assert_eq!(runs_read(&written).unwrap_err(), MACHINE_ALONE);
        }
    }

    /// What starts a publish is the policy file's own `[publish]`, a `runs` of
    /// its one key, and a policy that names nothing writes no `publish`. A
    /// landing that changes it alone is a policy of its own
    /// (a-publish-names-what-runs-it-as-an-apply-does).
    #[test]
    fn what_starts_a_publish_is_written_in_the_files_keys_and_read_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let forms = [
                ("4f2a9c1", None, None),
                (
                    "7b0e3d9",
                    Some(StartedBy::Ci("github-actions".into())),
                    Some(serde_json::json!({ "runs": { "ci": "github-actions" } })),
                ),
                (
                    "9c8d7e6",
                    Some(StartedBy::Kind("timber/publish".into())),
                    Some(serde_json::json!({ "runs": { "kind": "timber/publish" } })),
                ),
                (
                    "a1b2c3d",
                    Some(StartedBy::Schedule("launchd".into())),
                    Some(serde_json::json!({ "runs": { "schedule": "launchd" } })),
                ),
                ("b2c3d4e", None, None),
            ];
            let mut made = vec![];
            for (revision, publish, form) in forms {
                let policy = DeclaredPolicy {
                    publish,
                    ..policy(revision, "srv", None)
                };
                let event = declared(v1::Repository("acme/app".into()), &policy).unwrap();
                let event = serde_json::to_value(event).unwrap();
                assert_eq!(event.get("publish").cloned(), form, "{event}");
                made.push(policy);
            }
            recorded(&kit, &store, &made).await;
            assert_eq!(held(&kit, &store), Ok(made));
        });
    }

    /// An event that an older timber wrote holds no `publish`: it reads as
    /// not said, and the landing that names one is recorded after it, though
    /// it declares the same otherwise.
    #[test]
    fn an_older_record_does_not_say_what_starts_a_publish() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let older = policy("4f2a9c1", "srv", None);
            let event = declared(v1::Repository("acme/app".into()), &older).unwrap();
            let args = serde_json::to_value(event).unwrap();
            assert!(args.get("publish").is_none(), "{args}");
            let input = Event::read("v1.Declared", args).unwrap().input().unwrap();
            store.commit(vec![input]).await.unwrap();
            assert_eq!(rows(&store)[0]["publish"], Value::Null);
            assert_eq!(held(&kit, &store).unwrap()[0].publish, None);

            let named = DeclaredPolicy {
                publish: Some(StartedBy::Kind("timber/publish".into())),
                ..policy("7b0e3d9", "srv", None)
            };
            recorded(&kit, &store, std::slice::from_ref(&named)).await;
            assert_eq!(held(&kit, &store), Ok(vec![older, named]));
        });
    }

    #[test]
    fn a_publish_of_no_binding_or_two_is_not_read() {
        for runs in [
            serde_json::json!({}),
            serde_json::json!({ "ci": "github-actions", "schedule": "launchd" }),
        ] {
            let written = serde_json::from_value(serde_json::json!({ "runs": runs })).unwrap();
            assert_eq!(publish_read(&written).unwrap_err(), PUBLISH_OF_NOT_ONE);
        }
    }

    /// A line of the policy file at `key`, with `values`.
    fn line(key: &[&str], values: LineValues) -> WaitingLine {
        WaitingLine {
            key: key.iter().map(ToString::to_string).collect(),
            values,
        }
    }

    /// `policy` with two changes that wait: of the channel `stable`, a line
    /// changed, one gone and a root's file by its digest, and of the
    /// installation `preview`, which is new.
    fn waiting(policy: DeclaredPolicy) -> DeclaredPolicy {
        let change = |of, changes| WaitingChange {
            component: ComponentName::new("lib"),
            of,
            counted: Revision::new("8d1e07b"),
            changes,
            may_sign: vec![Team::new("@owners")],
        };
        DeclaredPolicy {
            waits: vec![
                change(
                    ChangeOf::Channel(ChannelName::new("stable")),
                    vec![
                        line(
                            &["channels", "stable", "approvers"],
                            LineValues::Changed {
                                from: serde_json::json!(["@owners"]),
                                to: serde_json::json!(["@owners", "@ops"]),
                            },
                        ),
                        line(
                            &["channels", "stable", "confined"],
                            LineValues::Gone {
                                from: serde_json::json!(true),
                            },
                        ),
                        line(
                            &["roots", "acme.example/ci", "trusted_root"],
                            LineValues::Changed {
                                from: serde_json::json!(Digest::of(b"one root").to_string()),
                                to: serde_json::json!(Digest::of(b"another").to_string()),
                            },
                        ),
                    ],
                ),
                change(
                    ChangeOf::Installation(InstallationName::new("preview")),
                    vec![line(
                        &["installations", "preview"],
                        LineValues::New {
                            to: serde_json::json!({
                                "channel": "alpha/*",
                                "runs": { "preview": "sluice" },
                            }),
                        },
                    )],
                ),
            ],
            ..policy
        }
    }

    // Requirement: A Declared event names each line of the policy that waits

    /// Each change is written in the event's own form, a key's names apart
    /// and the side that is not there left out, and reads back the same. The
    /// store takes it, its URLs and digests among it.
    #[test]
    fn each_line_that_waits_is_written_by_its_key_and_read_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let mut made = waiting(policy("4f2a9c1", "srv", None));
            made.waits[0].changes.push(line(
                &["signers", "forge", "workflow"],
                LineValues::Changed {
                    from: serde_json::json!(
                        "https://github.com/acme/app/.github/workflows/sluice.yml@refs/heads/main"
                    ),
                    to: serde_json::json!(
                        "https://github.com/acme/app/.github/workflows/other.yml@refs/heads/main"
                    ),
                },
            ));
            let event =
                serde_json::to_value(declared(v1::Repository("acme/app".into()), &made).unwrap())
                    .unwrap();
            let stable = &event["waits"][0];
            assert_eq!(stable["channel"], "stable", "{event}");
            assert!(stable.get("installation").is_none(), "{event}");
            assert_eq!(
                stable["changes"][1],
                serde_json::json!({ "key": ["channels", "stable", "confined"], "from": true }),
            );
            assert_eq!(
                event["waits"][1],
                serde_json::json!({
                    "component": "lib",
                    "installation": "preview",
                    "counted": "8d1e07b",
                    "changes": [{
                        "key": ["installations", "preview"],
                        "to": { "channel": "alpha/*", "runs": { "preview": "sluice" } },
                    }],
                    "may_sign": ["@owners"],
                }),
            );
            recorded(&kit, &store, std::slice::from_ref(&made)).await;
            assert_eq!(held(&kit, &store), Ok(vec![made]));
        });
    }

    /// A signature or a later landing that leaves nothing waiting writes the
    /// policy again, though it declares the same installations and channels.
    #[test]
    fn a_policy_whose_waiting_changes_alone_differ_is_written_again() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let made = [
                waiting(policy("4f2a9c1", "srv", None)),
                policy("7b0e3d9", "srv", None),
            ];
            recorded(&kit, &store, &made).await;
            assert_eq!(held(&kit, &store), Ok(made.to_vec()));
        });
    }

    /// What the store's schema cannot say, the reader and the writer hold.
    #[test]
    fn a_change_outside_the_rules_its_schema_cannot_say_is_neither_written_nor_read() {
        let right = serde_json::json!({
            "component": "lib",
            "channel": "stable",
            "counted": "8d1e07b",
            "changes": [{ "key": ["channels", "stable", "policy"], "to": "auto" }],
            "may_sign": [],
        });
        let read = |written: Value| change_read(&serde_json::from_value(written).unwrap());
        assert!(read(right.clone()).is_ok());
        let mut both = right.clone();
        both["installation"] = serde_json::json!("srv");
        assert_eq!(read(both).unwrap_err(), CHANGE_OF_NOT_ONE);
        let mut neither = right.clone();
        neither.as_object_mut().unwrap().remove("channel");
        assert_eq!(read(neither).unwrap_err(), CHANGE_OF_NOT_ONE);
        for value in [
            serde_json::json!({ "key": ["channels"] }),
            serde_json::json!({ "key": ["channels"], "from": null, "to": null }),
        ] {
            let mut no_value = right.clone();
            no_value["changes"] = serde_json::json!([value]);
            assert_eq!(read(no_value).unwrap_err(), LINE_WITH_NO_VALUE);
        }

        for values in [
            LineValues::New { to: Value::Null },
            LineValues::Gone { from: Value::Null },
            LineValues::Changed {
                from: serde_json::json!("manual"),
                to: Value::Null,
            },
        ] {
            let mut made = waiting(policy("4f2a9c1", "srv", None));
            made.waits[0].changes[0].values = values;
            let refused = declared(v1::Repository("acme/app".into()), &made).unwrap_err();
            assert_eq!(refused, LINE_WITH_NULL);
        }
    }

    /// The cloud's table of the changes that a reader takes and refuses, each
    /// case as a store that another writer reached holds it: `stores/timber/cases.json`
    /// of boomdrive-cloud, byte for byte, which the cloud's readers are held
    /// to too.
    #[test]
    fn each_case_of_the_clouds_table_is_taken_or_refused_as_it_says() {
        let table: Value = serde_json::from_str(include_str!("cases.json")).unwrap();
        let cases = table["waits"].as_array().unwrap();
        assert!(cases.iter().any(|case| case["taken"] == true));
        assert!(cases.iter().any(|case| case["taken"] == false));
        for case in cases {
            let mut args = table["policy"].clone();
            args["repository"] = serde_json::json!("acme/app");
            args["waits"] = case["waits"].clone();
            let case = case.clone();
            kit::run(Setup::default(), |kit| async move {
                let store = opened(&kit).await;
                store
                    .commit(vec![EventInput::raw("v1.Declared", args)])
                    .await
                    .unwrap_or_else(|error| panic!("{}: {error}", case["case"]));
                let answer = held(&kit, &store);
                match (&answer, case["taken"].as_bool().unwrap()) {
                    (Ok(policies), true) => assert_eq!(
                        policies[0].waits.len(),
                        case["waits"].as_array().unwrap().len(),
                        "{}",
                        case["case"]
                    ),
                    (Err(SeamError::Unreadable(_)), false) => {}
                    _ => panic!("{} answered {answer:?}", case["case"]),
                }
            });
        }
    }

    /// A publish keeps each output its index names and its notes' text. A
    /// path of a person's computer in the notes is held as a stand-in, a
    /// text too long as its first whole lines, and the digest names the
    /// whole.
    #[test]
    fn a_publishs_outputs_and_notes_read_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let reading = Reading::new(kit.state(), &local(), false);
            let keeping = Keeping::new(&repository("App"), &[]);
            let drive_store = LiveDriveStore::new(&store, &keeping, &reading);
            let line = format!("{}\n", "é".repeat(999));
            let noted = |text: &str, cut| VersionNotes {
                from: NotesFrom {
                    last: Some("lib-v0.1.0".into()),
                    commits: vec![Revision::new("4f2a9c1")],
                },
                text: text.into(),
                cut,
                digest: Digest::of(b"the notes' artifact"),
            };
            let made = [
                (
                    "0.2.0",
                    noted("## 0.2.0\n", false),
                    noted("## 0.2.0\n", false),
                ),
                (
                    "0.3.0",
                    noted("- fix: read /Users/alice/app\n", false),
                    noted("- fix: read <path>\n", false),
                ),
                (
                    "0.4.0",
                    noted(&line.repeat(70), false),
                    noted(&line.repeat(65), true),
                ),
                (
                    "0.5.0",
                    noted(&"a ".repeat(timber_seams::MOST_NOTES), false),
                    noted("", true),
                ),
            ];
            let of_version = |version: &str, notes: &VersionNotes| {
                let Record::Publish(publish) = publish(version) else {
                    panic!("no publish")
                };
                Publish {
                    outputs: vec![VersionOutput {
                        name: EcosystemName::new("lib"),
                        digest: Digest::of(b"lib"),
                        projection: Ecosystem::new("npm"),
                    }],
                    notes: Some(notes.clone()),
                    ..publish
                }
            };
            for (version, given, _) in &made {
                drive_store
                    .record(&Record::Publish(of_version(version, given)))
                    .await
                    .unwrap();
            }
            let held: Vec<Publish> = made
                .iter()
                .map(|(version, _, held)| of_version(version, held))
                .collect();
            assert_eq!(drive_store.published(None), Ok(held));
        });
    }

    /// A claim of `kind` that `signer` alone may make, of `check` where it
    /// names one.
    fn claim(kind: ClaimKind, check: Option<&str>, signer: &str) -> PolicyClaim {
        PolicyClaim {
            kind,
            check: check.map(Check::new),
            installation: None,
            suite: None,
            soak_time: None,
            signers: vec![SignerId::new(signer)],
        }
    }

    /// [`policy`] of `revision` with its gates: `beta` auto, requiring a
    /// verdict of `test` from `landing`, and `stable`, bound to `beta`,
    /// `stable_policy`, requiring that verdict and a review from `qa`, and
    /// naming the teams `approvers`, its followers seeing `srv`.
    fn gated(revision: &str, stable_policy: PromotionPolicy, approvers: &[&str]) -> DeclaredPolicy {
        let mut gated = policy(revision, "srv", None);
        let verdict = claim(ClaimKind::Verdict, Some("test"), "landing");
        gated.channels[0].policy = Some(PromotionPolicy::Auto);
        gated.channels[0].require = vec![verdict.clone()];
        gated.channels.push(PolicyChannel {
            component: ComponentName::new("lib"),
            channel: ChannelName::new("stable"),
            promotes_from: Some(ChannelName::new("beta")),
            after: vec![],
            followers_see: vec![InstallationName::new("srv")],
            policy: Some(stable_policy),
            require: vec![verdict, claim(ClaimKind::Review, None, "qa")],
            approvers: approvers.iter().map(|a| Team::new(*a)).collect(),
        });
        gated
    }

    #[test]
    fn gate_is_written_and_read_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let made = gated("4f2a9c1", PromotionPolicy::Manual, &["@release"]);
            let event =
                serde_json::to_value(declared(v1::Repository("acme/app".into()), &made).unwrap())
                    .unwrap();
            assert_eq!(event["channels"][0]["policy"], "auto", "{event}");
            assert_eq!(
                event["channels"][0]["require"],
                serde_json::json!([{ "kind": "verdict", "check": "test", "signers": ["landing"] }]),
                "{event}"
            );
            assert_eq!(event["channels"][1]["policy"], "manual", "{event}");
            assert_eq!(
                event["channels"][1]["require"],
                serde_json::json!([
                    { "kind": "verdict", "check": "test", "signers": ["landing"] },
                    { "kind": "review", "signers": ["qa"] },
                ]),
                "{event}"
            );
            assert_eq!(
                event["channels"][1]["approvers"],
                serde_json::json!(["@release"]),
                "{event}"
            );
            recorded(&kit, &store, std::slice::from_ref(&made)).await;
            let written = rows(&store);
            assert_eq!(written.len(), 1, "{written:?}");
            let channels: Value = json_column(&written[0], "channels").unwrap();
            assert_eq!(channels, event["channels"], "{written:?}");
            assert_eq!(held(&kit, &store), Ok(vec![made]));
        });
    }

    #[test]
    fn gate_of_every_claim_kind_is_written_and_read_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let mut made = policy("4f2a9c1", "srv", None);
            made.channels[0].policy = Some(PromotionPolicy::Manual);
            made.channels[0].require = [
                ClaimKind::Provenance,
                ClaimKind::Verdict,
                ClaimKind::Check,
                ClaimKind::Test,
                ClaimKind::Review,
                ClaimKind::Rebuild,
                ClaimKind::Promotion,
                ClaimKind::LayoutPolicy,
                ClaimKind::Report,
                ClaimKind::Link,
            ]
            .into_iter()
            .map(|kind| PolicyClaim {
                installation: matches!(kind, ClaimKind::Report | ClaimKind::Test)
                    .then(|| InstallationName::new("us")),
                suite: (kind == ClaimKind::Test).then(|| Suite::new("e2e")),
                soak_time: (kind == ClaimKind::Report).then(|| SoakTime::parse("48h").unwrap()),
                ..claim(
                    kind,
                    (kind == ClaimKind::Check).then_some("cli:test-tools"),
                    "host",
                )
            })
            .collect();
            let event = declared(v1::Repository("acme/app".into()), &made).unwrap();
            Event::write("v1.Declared", serde_json::to_value(&event).unwrap())
                .expect("the store refused a claim kind");
            recorded(&kit, &store, std::slice::from_ref(&made)).await;
            assert_eq!(held(&kit, &store), Ok(vec![made]));
        });
    }

    #[test]
    fn gate_made_auto_by_a_later_landing_writes_the_policy_again() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let made = [
                gated("4f2a9c1", PromotionPolicy::Manual, &["@release"]),
                gated("7b0e3d9", PromotionPolicy::Auto, &[]),
            ];
            recorded(&kit, &store, &made).await;
            assert_eq!(held(&kit, &store), Ok(made.to_vec()));
            assert_eq!(rows(&store).len(), 2);
        });
    }

    #[test]
    fn gate_with_an_approver_added_writes_the_policy_again() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let made = [
                gated("4f2a9c1", PromotionPolicy::Manual, &["@release"]),
                gated("7b0e3d9", PromotionPolicy::Manual, &["@release", "@ops"]),
            ];
            recorded(&kit, &store, &made).await;
            assert_eq!(held(&kit, &store), Ok(made.to_vec()));
            assert_eq!(rows(&store).len(), 2);
        });
    }

    #[test]
    fn gate_kept_by_a_later_landing_writes_nothing() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let first = gated("4f2a9c1", PromotionPolicy::Manual, &["@release"]);
            let later = gated("7b0e3d9", PromotionPolicy::Manual, &["@release"]);
            recorded(&kit, &store, &[first.clone(), later]).await;
            assert_eq!(held(&kit, &store), Ok(vec![first]));
            assert_eq!(rows(&store).len(), 1);
        });
    }
}
