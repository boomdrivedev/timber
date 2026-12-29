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
use std::time::UNIX_EPOCH;

use base64::Engine;
use livestore_schema::EventInput;
use livestore_sqlite::EventQuery;
use serde_json::{Map, Value};
use timber_seams::domain::{Root, Tree};
use timber_seams::keys::Place;
use timber_seams::{
    canonical, utc, utc_seconds, Act, ActRefused, AppliedBy, Branch, Chain, ChannelId, ChannelName,
    Check, Claim, ClaimKind, CloudSync, ComponentName, DeclaredPolicy, Digest, Envelope,
    HeldReport, HeldReports, HeldSignedPolicies, InstallationAddress, InstallationName, NotesFrom,
    Placed, PolicyChannel, PolicyClaim, PolicyInstallation, Promotion, PromotionPolicy, Publish,
    PushRefusal, Read, Record, RepositoryName, Revision, Seam, SeamError, SeamResult, SignedPolicy,
    SignerId, Source, StoreSync, SyncFailure, Team, Version, Why,
};
use timber_seams::{Taken, Took};
use timber_verify::export::{self, chain_of, Document, TreeHash};
use weir_resident::health::SyncHealth;
use weir_resident::store::{DriveId, OpenStore};
use weir_words::Known;

use super::events::{v1, v3, Event};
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
            // A moment that cannot be kept leaves the read from the source
            // as it is; a later read answers unreadable where none is kept.
            let _ = keep_moment(self.reading.moment(), now());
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
                Read::Kept { said, .. } => Err(self.unreadable(&what, said)),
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
    /// whatever it holds. A policy a channel of which requires a check is
    /// refused before it is compared, and nothing of it is written, since
    /// the event names no kind for one and would show a gate that asks less
    /// than it does ([`check_not_kept`]).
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
                    notes: publish.notes.as_ref().map(|notes| v1::PublishedNotes {
                        last: notes.last.clone(),
                        commits: notes
                            .commits
                            .iter()
                            .map(|c| v1::Revision(c.to_string()))
                            .collect(),
                    }),
                    link: publish.link.as_ref().map(|link| v1::PublishedLink {
                        digest: v1::Digest(link.digest().to_string()),
                        envelope: v1::Envelope(encoded(link)),
                    }),
                    at: utc(now()),
                })
            }
            Record::Report(report) => {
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
                    return Ok(());
                }
                Event::Reported(v1::Reported {
                    repository: bound,
                    component: v1::Component(report.component.to_string()),
                    installation: v1::Installation(report.installation.to_string()),
                    channel: v1::Channel(report.channel.to_string()),
                    index: v1::Digest(report.index.to_string()),
                    digest: v1::Digest(digest.to_string()),
                    envelope: v1::Envelope(encoded(&report.envelope)),
                })
            }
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
                Event::PolicySigned(v3::PolicySigned {
                    repository: v3::Repository(self.keeping.bound().to_string()),
                    branch: signed.branch.to_string(),
                    revision: v3::Revision(signed.revision.to_string()),
                    policy: v3::Digest(signed.policy.to_string()),
                    digest: v3::Digest(digest.to_string()),
                    envelope: v3::Envelope(encoded(&signed.envelope)),
                })
            }
            Record::Policy(policy) => {
                if let Some(why) = check_not_kept(policy) {
                    return Err(SeamError::refused(&self.source(), why, None));
                }
                let what = format!("the policy of {}", policy.revision);
                if self.read() == Ok(Read::Source) {
                    let newest = self.rows(
                        &format!(
                            "select * from policies where repository = {} order by seq desc limit 1",
                            literal(self.keeping.bound())
                        ),
                        &what,
                    )?;
                    let held = match newest.first() {
                        Some(row) => policy_of(row)
                            .map_err(|said| self.unreadable(&what, said))?
                            .declares_the_same(policy),
                        None => policy.declares_nothing(),
                    };
                    if held {
                        return Ok(());
                    }
                }
                Event::V3Declared(
                    declared(v3::Repository(self.keeping.bound().to_string()), policy)
                        .map_err(|said| self.unreadable(&what, said))?,
                )
            }
            Record::Refusal(refused) => Event::V3Refused(v3::Refused {
                repository: v3::Repository(self.keeping.bound().to_string()),
                act: match refused.act {
                    Act::Publish => v3::RefusedAct::Publish,
                    Act::Accept => v3::RefusedAct::Accept,
                    Act::Promote => v3::RefusedAct::Promote,
                    Act::Apply => v3::RefusedAct::Apply,
                    Act::Policy => v3::RefusedAct::Policy,
                },
                branch: refused.branch.as_ref().map(ToString::to_string),
                revision: refused.revision.as_ref().map(ToString::to_string),
                component: refused.component.as_ref().map(ToString::to_string),
                version: refused.version.as_ref().map(ToString::to_string),
                channel: refused.channel.as_ref().map(ToString::to_string),
                installation: refused.installation.as_ref().map(ToString::to_string),
                index: refused.index.as_ref().map(ToString::to_string),
                source: v3::Source {
                    seam: source_seam(refused.source.seam),
                    profile: recorded_words(&refused.source.profile),
                },
                words: recorded_words(&refused.words),
                at: utc(refused.at),
            }),
        };
        let what = match &event {
            Event::Published(_) => "the record of a publish",
            Event::Reported(_) => "the record of a report",
            Event::Declared(_) | Event::V3Declared(_) => "the record of a policy",
            Event::Promoted(_) => "the record of a promotion",
            Event::Refused(_) | Event::V3Refused(_) => "the record of a refusal",
            Event::PolicySigned(_) => "the record of a signed policy",
            Event::ApplyStarted(_) => "the record of an apply's start",
        };
        self.commit(vec![event], what).await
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

    /// What the store took of `repository` before its claims had the names,
    /// and each address that its links and moves name: of the bound
    /// repository across its roots, and of another from its own records
    /// alone, each kind's in the order recorded; unreadable with the sync's
    /// words where the store was never read from its source
    /// (each-claim-that-timber-signs-names-its-repository-and-its-component).
    pub fn taken(&self, repository: &RepositoryName) -> SeamResult<Taken> {
        let what = format!("what the store took of {repository} before the names");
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
            ("reports", ClaimKind::Report),
            ("signed_policies", ClaimKind::PolicyChange),
        ] {
            let sql = format!(
                "select * from \"{table}\" where repository in ({}) order by seq",
                roots.join(", ")
            );
            for row in self.rows(&sql, &what)? {
                held.push(held_of(&row, kind, &what).map_err(|said| self.unreadable(&what, said))?);
            }
        }
        Ok(Taken::of(held.iter().map(
            |(root, kind, publishes, envelope)| Took {
                root,
                kind: *kind,
                publishes: publishes.as_ref(),
                envelope: envelope.as_ref(),
            },
        )))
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
            .map(|row| policy_of(row).map_err(|said| self.unreadable(what, said)))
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

    /// The store's sync, read with no call to a remote.
    pub fn sync(&self) -> SeamResult<StoreSync> {
        Ok(sync_of(&self.store.health()))
    }
}

/// The first `last` events of `store`'s log, in the log's order, each as the
/// store's tree reads it; none that LiveStore keeps on the client alone. The
/// words why they cannot be read otherwise, a number below 0 among them.
pub(crate) fn logged(store: &OpenStore, last: u64) -> Result<Vec<export::Event>, String> {
    let log = store
        .log()
        .ok_or_else(|| format!("the store {} is shut", store.id()))?;
    let events = log
        .events(&EventQuery {
            batch_size: Some(usize::try_from(last).unwrap_or(usize::MAX)),
            ..EventQuery::default()
        })
        .map_err(|error| error.to_string())?;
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

/// An envelope as an event carries it: the base64 of its canonical JSON,
/// the bytes whose SHA-256 is its digest.
pub(crate) fn encoded(envelope: &Envelope) -> String {
    base64::engine::general_purpose::STANDARD.encode(canonical(envelope))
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
    serde_json::from_slice(&bytes).map_err(|e| format!("{what}: an envelope does not read: {e}"))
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

/// Why the store takes nothing of `policy`: the first check a channel of
/// it requires of a version; `None` where none does.
fn check_not_kept(policy: &DeclaredPolicy) -> Option<Why> {
    policy.channels.iter().find_map(|c| {
        let required = c.require.iter().find(|r| r.kind == ClaimKind::Check)?;
        Some(Why::CheckNotKept {
            component: c.component.clone(),
            channel: c.channel.clone(),
            check: required.check.clone()?,
        })
    })
}

/// The event of `policy`, recorded under the root `bound` now at version
/// 3, the version of timber's store that holds a channel's gate
/// (timbers-gate-and-signed-policy-are-version-3-of-its-store): what runs
/// each installation's apply written as the binding `by` and its `name`,
/// and its address as written, left out where it has none
/// (an-installations-address-is-declared-in-its-policy); and each
/// channel's gate in the gate's words, its `policy`, its `require` and its
/// `approvers`, the teams its policy names, the two lists empty where
/// there are none
/// (a-stores-gate-records-use-the-gates-words,
/// every-gate-names-its-approvers-as-members).
fn declared(bound: v3::Repository, policy: &DeclaredPolicy) -> Result<v3::Declared, String> {
    let mut channels = Vec::new();
    for c in &policy.channels {
        channels.push(v3::DeclaredChannelsItem {
            component: v3::Component(c.component.to_string()),
            channel: v3::Channel(c.channel.to_string()),
            bound_to: c.bound_to.as_ref().map(ToString::to_string),
            after: c
                .after
                .iter()
                .map(|e| v3::Installation(e.to_string()))
                .collect(),
            policy: c.policy.map(promotion_policy_written),
            require: c
                .require
                .iter()
                .map(claim_written)
                .collect::<Result<_, _>>()?,
            approvers: c.approvers.iter().map(ToString::to_string).collect(),
        });
    }
    Ok(v3::Declared {
        repository: bound,
        branch: policy.branch.to_string(),
        revision: v3::Revision(policy.revision.to_string()),
        installations: policy
            .installations
            .iter()
            .map(|e| v3::DeclaredInstallationsItem {
                component: v3::Component(e.component.to_string()),
                installation: v3::Installation(e.installation.to_string()),
                channel: v3::Channel(e.channel.to_string()),
                applied_by: e.applied_by.as_ref().map(applied_by_written),
                address: e.address.as_ref().map(ToString::to_string),
            })
            .collect(),
        channels,
        at: utc(now()),
    })
}

/// A gate's promotion policy as the event writes it.
fn promotion_policy_written(policy: PromotionPolicy) -> v3::DeclaredChannelsItemPolicy {
    match policy {
        PromotionPolicy::Auto => v3::DeclaredChannelsItemPolicy::Auto,
        PromotionPolicy::Manual => v3::DeclaredChannelsItemPolicy::Manual,
    }
}

/// A gate's promotion policy read back from the event.
fn promotion_policy_read(written: &v3::DeclaredChannelsItemPolicy) -> PromotionPolicy {
    match written {
        v3::DeclaredChannelsItemPolicy::Auto => PromotionPolicy::Auto,
        v3::DeclaredChannelsItemPolicy::Manual => PromotionPolicy::Manual,
    }
}

/// A claim a channel requires as the event writes it: its kind by
/// timber's name for it, mapped with no wildcard so a kind timber adds
/// fails to compile until the schema names it, its check and its
/// installation where it names them, and its signers by name. A fetch,
/// which the schema names no kind for, is no claim a channel requires:
/// the policy reads it under `[upstream]` alone
/// (timber-reads-public-packages-through-a-pull-through-cache), so a
/// channel requiring one is refused with words saying so, never written;
/// and so are a check, which [`check_not_kept`] refuses before, and one
/// requiring the record of a policy's landing, which the policy file
/// refuses
/// (a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it).
fn claim_written(claim: &PolicyClaim) -> Result<v3::DeclaredChannelsItemRequireItem, String> {
    use v3::DeclaredChannelsItemRequireItemKind as Kind;
    let kind = match claim.kind {
        ClaimKind::Provenance => Kind::Provenance,
        ClaimKind::Verdict => Kind::Verdict,
        ClaimKind::Test => Kind::Test,
        ClaimKind::Review => Kind::Review,
        ClaimKind::Rebuild => Kind::Rebuild,
        ClaimKind::Acceptance => Kind::Acceptance,
        ClaimKind::Promotion => Kind::Promotion,
        ClaimKind::Carried => Kind::Carried,
        ClaimKind::LayoutPolicy => Kind::LayoutPolicy,
        ClaimKind::Report => Kind::Report,
        ClaimKind::Link => Kind::Link,
        ClaimKind::PolicyChange => Kind::PolicyChange,
        ClaimKind::Fetch => {
            return Err(
                "a channel requires a fetch, which is required of public packages under [upstream] alone"
                    .into(),
            )
        }
        ClaimKind::Check => {
            return Err("a channel requires a check, which the event names no kind for".into())
        }
        ClaimKind::PolicyLanding => {
            return Err(
                "a channel requires a policy_landing, which the repository's timber workflow alone signs and no channel requires"
                    .into(),
            )
        }
    };
    Ok(v3::DeclaredChannelsItemRequireItem {
        kind,
        check: claim.check.as_ref().map(ToString::to_string),
        installation: claim
            .installation
            .as_ref()
            .map(|e| v3::Installation(e.to_string())),
        signers: claim.signers.iter().map(ToString::to_string).collect(),
    })
}

/// A claim a channel requires, read back from the event.
fn claim_read(written: &v3::DeclaredChannelsItemRequireItem) -> PolicyClaim {
    use v3::DeclaredChannelsItemRequireItemKind as Kind;
    let kind = match written.kind {
        Kind::Provenance => ClaimKind::Provenance,
        Kind::Verdict => ClaimKind::Verdict,
        Kind::Test => ClaimKind::Test,
        Kind::Review => ClaimKind::Review,
        Kind::Rebuild => ClaimKind::Rebuild,
        Kind::Acceptance => ClaimKind::Acceptance,
        Kind::Promotion => ClaimKind::Promotion,
        Kind::Carried => ClaimKind::Carried,
        Kind::LayoutPolicy => ClaimKind::LayoutPolicy,
        Kind::Report => ClaimKind::Report,
        Kind::Link => ClaimKind::Link,
        Kind::PolicyChange => ClaimKind::PolicyChange,
    };
    PolicyClaim {
        kind,
        check: written.check.as_deref().map(Check::new),
        installation: written
            .installation
            .as_ref()
            .map(|e| InstallationName::new(e.0.as_str())),
        signers: written.signers.iter().map(SignerId::new).collect(),
    }
}

/// What runs an apply as the event writes it: the binding by `by` and its
/// one name by `name`, since weir takes no union of strings.
fn applied_by_written(applied_by: &AppliedBy) -> v3::DeclaredInstallationsItemAppliedBy {
    use v3::DeclaredInstallationsItemAppliedByBy as By;
    let (by, name) = match applied_by {
        AppliedBy::Ci(name) => (By::Ci, name),
        AppliedBy::Kind(name) => (By::Kind, name),
        AppliedBy::Schedule(name) => (By::Schedule, name),
    };
    v3::DeclaredInstallationsItemAppliedBy {
        by,
        name: name.clone(),
    }
}

/// What runs an apply, read back from the event's `by` and `name`.
fn applied_by_read(written: &v3::DeclaredInstallationsItemAppliedBy) -> AppliedBy {
    use v3::DeclaredInstallationsItemAppliedByBy as By;
    let name = written.name.clone();
    match written.by {
        By::Ci => AppliedBy::Ci(name),
        By::Kind => AppliedBy::Kind(name),
        By::Schedule => AppliedBy::Schedule(name),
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
    read.map_err(|e| format!("a policy's {column} do not read: {e}"))
}

/// The policy a row of `policies` holds, each installation with its
/// address as the event holds it, and none where the event holds none, as
/// one written before addresses; and each channel with its gate as the
/// event holds it, a channel that names no `policy` read with no promotion
/// policy and one that names no `require` or `approvers` with none, as one
/// written before the gate's words. A row of a `v1.Declared` and one of a
/// `v3.Declared` read alike, since version 3's installations and channels
/// hold version 1's and each channel's gate beside them.
fn policy_of(row: &Map<String, Value>) -> Result<DeclaredPolicy, String> {
    let installations: Vec<v3::DeclaredInstallationsItem> = json_column(row, "installations")?;
    let channels: Vec<v3::DeclaredChannelsItem> = json_column(row, "channels")?;
    Ok(DeclaredPolicy {
        branch: Branch::new(text_of(row, "branch")?),
        revision: Revision::new(text_of(row, "revision")?),
        installations: installations
            .iter()
            .map(|e| PolicyInstallation {
                component: ComponentName::new(e.component.0.as_str()),
                installation: InstallationName::new(e.installation.0.as_str()),
                channel: ChannelName::new(e.channel.0.as_str()),
                applied_by: e.applied_by.as_ref().map(applied_by_read),
                address: e.address.as_deref().map(InstallationAddress::new),
            })
            .collect(),
        channels: channels
            .iter()
            .map(|c| PolicyChannel {
                component: ComponentName::new(c.component.0.as_str()),
                channel: ChannelName::new(c.channel.0.as_str()),
                bound_to: c.bound_to.as_deref().map(ChannelName::new),
                after: c
                    .after
                    .iter()
                    .map(|e| InstallationName::new(e.0.as_str()))
                    .collect(),
                policy: c.policy.as_ref().map(promotion_policy_read),
                require: c.require.iter().map(claim_read).collect(),
                approvers: c.approvers.iter().map(Team::new).collect(),
            })
            .collect(),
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

/// The publish a row of `publishes` holds, with its link.
fn publish_of(row: &Map<String, Value>) -> Result<Publish, String> {
    let notes = match row.get("notes") {
        None | Some(Value::Null) => None,
        Some(Value::String(json)) => serde_json::from_str::<Option<v1::PublishedNotes>>(json)
            .map_err(|e| format!("a publish's notes do not read: {e}"))?,
        Some(other) => serde_json::from_value::<Option<v1::PublishedNotes>>(other.clone())
            .map_err(|e| format!("a publish's notes do not read: {e}"))?,
    };
    Ok(Publish {
        component: ComponentName::new(text_of(row, "component")?),
        version: Version::new(text_of(row, "version")?),
        tag: text_of(row, "tag")?.to_string(),
        revision: Revision::new(text_of(row, "revision")?),
        branch: Branch::new(text_of(row, "branch")?),
        index: digest_of(row, "index")?,
        store: Source::new(Seam::Store, text_of(row, "store")?),
        notes: notes.map(|notes| NotesFrom {
            last: notes.last,
            commits: notes
                .commits
                .into_iter()
                .map(|c| Revision::new(c.0))
                .collect(),
        }),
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

/// The store's word for a refusal's seam. The store's schema names the
/// drive store's seam `ledger`, at version 3 as at version 1, so the drive
/// store's refusals are written with that word, as the store's events
/// already hold it and the cloud checks each event against its version;
/// each other seam is written as its own
/// (timbers-store-names-the-drive-stores-seam-ledger-in-version-1).
fn source_seam(seam: Seam) -> v3::SourceSeam {
    match seam {
        Seam::Store => v3::SourceSeam::Store,
        Seam::Build => v3::SourceSeam::Build,
        Seam::Landing => v3::SourceSeam::Landing,
        Seam::Signer => v3::SourceSeam::Signer,
        Seam::Policy => v3::SourceSeam::Policy,
        Seam::Projection => v3::SourceSeam::Projection,
        Seam::Target => v3::SourceSeam::Target,
        Seam::DriveStore => v3::SourceSeam::Ledger,
        // The store's schema has no word for the trust domain's ledger, of
        // which the host keeps the copy that refused.
        Seam::Domain => v3::SourceSeam::Host,
        Seam::History => v3::SourceSeam::History,
        Seam::Host => v3::SourceSeam::Host,
    }
}

/// The seam a refusal's source names in the store's words, read back as
/// [`source_seam`] writes it: the schema's `ledger` is the drive store.
fn seam_of(seam: &v3::SourceSeam) -> Seam {
    match seam {
        v3::SourceSeam::Store => Seam::Store,
        v3::SourceSeam::Build => Seam::Build,
        v3::SourceSeam::Landing => Seam::Landing,
        v3::SourceSeam::Signer => Seam::Signer,
        v3::SourceSeam::Policy => Seam::Policy,
        v3::SourceSeam::Projection => Seam::Projection,
        v3::SourceSeam::Target => Seam::Target,
        v3::SourceSeam::Ledger => Seam::DriveStore,
        v3::SourceSeam::History => Seam::History,
        v3::SourceSeam::Host => Seam::Host,
    }
}

/// The signed policy a row of `signed_policies` holds, its envelope held
/// to the row's digest.
fn signed_policy_of(row: &Map<String, Value>) -> Result<SignedPolicy, String> {
    Ok(SignedPolicy {
        branch: Branch::new(text_of(row, "branch")?),
        revision: Revision::new(text_of(row, "revision")?),
        policy: digest_of(row, "policy")?,
        envelope: envelope_of(row, "the signed policy")?,
    })
}

/// The claim of `kind` that a row holds, its envelope held to the row's
/// digest: the root that holds it, the index that it publishes where it is a
/// publish, and its envelope, none for a publish with no link.
type HeldClaim = (RepositoryName, ClaimKind, Option<Digest>, Option<Envelope>);

fn held_of(row: &Map<String, Value>, kind: ClaimKind, what: &str) -> Result<HeldClaim, String> {
    let root = text_of(row, "repository")?;
    let root = root
        .split_once('/')
        .map(|(owner, name)| RepositoryName {
            owner: owner.to_string(),
            name: name.to_string(),
        })
        .ok_or_else(|| format!("{root:?} names no owner and name"))?;
    Ok(match kind {
        ClaimKind::Link => (root, kind, Some(digest_of(row, "index")?), link_of(row)?),
        _ => (root, kind, None, Some(envelope_of(row, what)?)),
    })
}

/// The refusal a row of `refusals` holds.
fn refusal_of(row: &Map<String, Value>) -> Result<ActRefused, String> {
    let act = match text_of(row, "act")? {
        "publish" => Act::Publish,
        "accept" => Act::Accept,
        "promote" => Act::Promote,
        "apply" => Act::Apply,
        "policy" => Act::Policy,
        other => return Err(format!("a refusal's act {other} is none of timber's")),
    };
    let source: v3::Source = match row.get("source") {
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
                address: None,
            }],
            channels: vec![PolicyChannel {
                component: ComponentName::new("lib"),
                channel: ChannelName::new("beta"),
                bound_to: None,
                after: vec![],
                policy: None,
                require: vec![],
                approvers: vec![],
            }],
        }
    }

    fn rows(store: &OpenStore) -> Vec<Map<String, Value>> {
        store
            .tables()
            .expect("the store is open")
            .rows("select * from policies order by seq", &[])
            .unwrap()
    }

    /// `chuck`'s signed policy over `revision`, its envelope as made.
    fn signed(revision: &str) -> SignedPolicy {
        SignedPolicy {
            branch: Branch::new("main"),
            revision: Revision::new(revision),
            policy: Digest::of(b"the policy file"),
            envelope: Envelope::signed(
                timber_seams::IN_TOTO,
                format!("the policy at {revision}").into_bytes(),
                timber_seams::Signature {
                    signer: timber_seams::SignerId::new("chuck"),
                    keyid: String::new(),
                    sig: vec![7, 7],
                    material: Some(serde_json::json!({ "bundle": "chuck's" })),
                },
            ),
        }
    }

    #[test]
    fn a_number_below_0_is_an_error_and_never_event_0() {
        assert_eq!(number_of(0), Ok(0));
        assert_eq!(number_of(7), Ok(7));
        let said = number_of(-1).unwrap_err();
        assert!(said.contains("-1"), "{said}");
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
    /// address, or nothing.
    fn linked(version: &str, repository: Option<&str>) -> Record {
        let Record::Publish(mut made) = publish(version) else {
            unreachable!("a publish");
        };
        let link = timber_seams::Link {
            index: made.index.clone(),
            revision: made.revision.clone(),
            verdicts: vec![],
        };
        let claim = match repository {
            Some(address) => link.claim().naming(
                &timber_seams::Origin {
                    address: timber_seams::Address::parse(address),
                    branch: None,
                },
                Some(&made.component),
            ),
            None => link.claim(),
        };
        made.link = Some(timber_fakes::form::sealed(
            &claim,
            timber_fakes::Form::Before,
            "host",
        ));
        Record::Publish(made)
    }

    /// The versions that `taken` holds, of those that [`linked`] publishes.
    fn versions(taken: &Taken) -> Vec<&'static str> {
        ["0.1.0", "0.2.0", "0.3.0", "0.4.0"]
            .into_iter()
            .filter(|version| taken.version(&Digest::of(version.as_bytes())))
            .collect()
    }

    /// What the store took is answered across the bound repository's roots,
    /// in the order the store recorded it, and of another repository of the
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
            old.record(&publish("0.1.0")).await.unwrap();
            old.record(&linked("0.2.0", Some("https://github.com/acme/old")))
                .await
                .unwrap();
            app.record(&linked("0.3.0", None)).await.unwrap();
            site.record(&linked("0.4.0", None)).await.unwrap();

            let taken = app.taken(&repository("App")).unwrap();
            assert_eq!(versions(&taken), ["0.1.0"]);
            let address = timber_seams::Address::parse("https://github.com/acme/old").unwrap();
            assert!(taken.earlier(&address), "{taken:?}");

            let beside = app.taken(&repository("Site")).unwrap();
            assert_eq!(versions(&beside), ["0.4.0"]);
            assert_eq!(beside.addresses, []);
            assert_eq!(beside, site.taken(&repository("site")).unwrap());
            assert_eq!(app.taken(&repository("None")), Ok(Taken::default()));
        });
    }

    /// A chain that starts in one form and goes on in the other is appended
    /// and answered as signed, byte for byte, each event holding what it
    /// holds of a chain of one form.
    #[test]
    fn claim_form_a_chain_of_both_forms_is_answered_byte_for_byte() {
        use timber_fakes::{form::signed_in, Form};
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let reading = Reading::new(kit.state(), &local(), false);
            let keeping = Keeping::new(&repository("App"), &[]);
            let drive_store = LiveDriveStore::new(&store, &keeping, &reading);
            let beta = of("lib", "beta");
            let mut made: Vec<Envelope> = vec![];
            for (n, form) in (1..).zip([Form::Before, Form::Stays, Form::Before, Form::Stays]) {
                let head = made.last().map(Envelope::digest);
                let envelope = signed_in(form, || {
                    conformance::moved(&beta, n, head.clone(), 1_793_000_000 + u64::from(n))
                });
                drive_store
                    .append(&beta, &envelope, head.as_ref())
                    .await
                    .unwrap();
                made.push(envelope);
            }

            let chain = drive_store.chain(&beta).unwrap();
            assert_eq!(chain.claims, made);
            let canonicals = |envelopes: &[Envelope]| -> Vec<Vec<u8>> {
                envelopes.iter().map(canonical).collect()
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

    #[test]
    fn a_link_held_under_another_digest_is_unreadable() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let path = super::super::check::schema().join("v1/Published.schema.json");
            let file: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            let example = file["examples"][0].clone();
            let event: v1::Published = serde_json::from_value(example.clone()).unwrap();
            let link = event.link.clone().expect("the first example has a link");
            store
                .commit(vec![Event::Published(event).input().unwrap()])
                .await
                .unwrap();
            let keeping = Keeping::new(&repository("App"), &[]);
            let reading = Reading::new(kit.state(), &local(), false);
            let drive_store = LiveDriveStore::new(&store, &keeping, &reading);
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(&link.envelope.0)
                .unwrap();
            match drive_store.published(None) {
                Err(SeamError::Unreadable(u)) => {
                    let said = u.said.unwrap_or_default();
                    assert!(said.contains("the publish of 0.2.0 of lib"), "{said}");
                    assert!(said.contains(&link.digest.0), "{said}");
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
            assert_eq!(source["seam"], "ledger", "{source}");
            let held = drive_store.refusals().unwrap();
            assert_eq!(held, vec![refused]);
            assert_eq!(held[0].source.seam, Seam::DriveStore);
        });
    }

    #[test]
    fn applied_by_is_written_as_by_and_name_and_read_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let keeping = Keeping::new(&repository("App"), &[]);
            let reading = Reading::new(kit.state(), &local(), false);
            let drive_store = LiveDriveStore::new(&store, &keeping, &reading);
            let made = [
                (
                    policy("a1", "srv", Some(AppliedBy::Ci("github-actions".into()))),
                    serde_json::json!({ "by": "ci", "name": "github-actions" }),
                ),
                (
                    policy("b2", "srv", Some(AppliedBy::Kind("timber/apply".into()))),
                    serde_json::json!({ "by": "kind", "name": "timber/apply" }),
                ),
                (
                    policy("c3", "srv", Some(AppliedBy::Schedule("nightly".into()))),
                    serde_json::json!({ "by": "schedule", "name": "nightly" }),
                ),
                (policy("d4", "srv", None), Value::Null),
            ];
            for (policy, _) in &made {
                drive_store
                    .record(&Record::Policy(policy.clone()))
                    .await
                    .unwrap();
            }
            let written = rows(&store);
            for (row, (_, applied_by)) in written.iter().zip(&made) {
                let installations: Value = json_column(row, "installations").unwrap();
                assert_eq!(installations[0]["applied_by"], *applied_by, "{row:?}");
            }
            assert_eq!(
                drive_store.policies(),
                Ok(made.iter().map(|(policy, _)| policy.clone()).collect())
            );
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
                serde_json::to_value(declared(v3::Repository("acme/app".into()), &both).unwrap())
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

    #[test]
    fn address_left_out_of_an_event_written_before_reads_as_none() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let before: v1::Declared = serde_json::from_value(serde_json::json!({
                "repository": "acme/app",
                "branch": "main",
                "revision": "77b0e3d9a1c2b3d4e5f6a7b8c9d0e1f2a3b4c5d6",
                "installations": [
                    { "component": "lib", "installation": "site", "channel": "beta", "applied_by": null }
                ],
                "channels": [
                    { "component": "lib", "channel": "beta", "bound_to": null, "after": [] }
                ],
                "at": "2026-12-07T09:31:40Z",
            }))
            .unwrap();
            store
                .commit(vec![Event::Declared(before).input().unwrap()])
                .await
                .unwrap();
            let policies = held(&kit, &store).unwrap();
            assert_eq!(policies.len(), 1, "{policies:?}");
            assert_eq!(
                policies[0].installations[0].installation,
                InstallationName::new("site")
            );
            assert_eq!(policies[0].installations[0].address, None);
        });
    }

    /// A claim of `kind` that `signer` alone may make, of `check` where it
    /// names one.
    fn claim(kind: ClaimKind, check: Option<&str>, signer: &str) -> PolicyClaim {
        PolicyClaim {
            kind,
            check: check.map(Check::new),
            installation: None,
            signers: vec![SignerId::new(signer)],
        }
    }

    /// [`policy`] of `revision` with its gates: `beta` auto, requiring a
    /// verdict of `test` from `landing`, and `stable`, bound to `beta`,
    /// `stable_policy`, requiring that verdict and a review from `qa`, and
    /// naming the teams `approvers`.
    fn gated(revision: &str, stable_policy: PromotionPolicy, approvers: &[&str]) -> DeclaredPolicy {
        let mut gated = policy(revision, "srv", None);
        let verdict = claim(ClaimKind::Verdict, Some("test"), "landing");
        gated.channels[0].policy = Some(PromotionPolicy::Auto);
        gated.channels[0].require = vec![verdict.clone()];
        gated.channels.push(PolicyChannel {
            component: ComponentName::new("lib"),
            channel: ChannelName::new("stable"),
            bound_to: Some(ChannelName::new("beta")),
            after: vec![],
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
                serde_json::to_value(declared(v3::Repository("acme/app".into()), &made).unwrap())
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
                ClaimKind::Test,
                ClaimKind::Review,
                ClaimKind::Rebuild,
                ClaimKind::Acceptance,
                ClaimKind::Promotion,
                ClaimKind::Carried,
                ClaimKind::LayoutPolicy,
                ClaimKind::Report,
                ClaimKind::Link,
            ]
            .into_iter()
            .map(|kind| PolicyClaim {
                installation: (kind == ClaimKind::Report).then(|| InstallationName::new("us")),
                ..claim(kind, None, "host")
            })
            .collect();
            let event = declared(v3::Repository("acme/app".into()), &made).unwrap();
            Event::write("v3.Declared", serde_json::to_value(&event).unwrap())
                .expect("version 3 refused a claim kind");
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

    /// A policy whose `stable` requires a check is refused naming `stable`,
    /// its component and the check, and saying to take the entry out, though
    /// it differs from the newest held: no event is appended and the one
    /// before stays the newest. One that requires none is then held.
    #[test]
    fn a_policy_that_requires_a_check_is_refused_and_the_one_before_stays() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let first = gated("4f2a9c1", PromotionPolicy::Manual, &["@release"]);
            recorded(&kit, &store, std::slice::from_ref(&first)).await;
            let mut checked = gated("7b0e3d9", PromotionPolicy::Auto, &[]);
            checked.channels[1].require.push(claim(
                ClaimKind::Check,
                Some("cli:test-tools"),
                "forge",
            ));

            let keeping = Keeping::new(&repository("App"), &[]);
            let reading = Reading::new(kit.state(), &local(), false);
            let refused = LiveDriveStore::new(&store, &keeping, &reading)
                .record(&Record::Policy(checked))
                .await;
            let Err(SeamError::Refused(refusal)) = &refused else {
                panic!("a policy requiring a check answered {refused:?}")
            };
            assert_eq!(
                refusal.why,
                Why::CheckNotKept {
                    component: ComponentName::new("lib"),
                    channel: ChannelName::new("stable"),
                    check: Check::new("cli:test-tools"),
                }
            );
            let words = refusal.why.to_string();
            for named in [
                "stable of lib",
                "cli:test-tools",
                "cannot keep a required check yet",
                "take the entry out of the policy",
            ] {
                assert!(words.contains(named), "{named} is not in {words}");
            }
            assert_eq!(rows(&store).len(), 1);
            assert_eq!(held(&kit, &store), Ok(vec![first.clone()]));

            let later = gated("9c1d2e3", PromotionPolicy::Auto, &[]);
            recorded(&kit, &store, std::slice::from_ref(&later)).await;
            assert_eq!(held(&kit, &store), Ok(vec![first, later]));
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

    /// A `v1.Declared` event as one written before the gate's words: `beta`
    /// and `stable` of `lib`, `srv` following `beta`, naming no gate.
    fn written_before() -> v1::Declared {
        serde_json::from_value(serde_json::json!({
            "repository": "acme/app",
            "branch": "main",
            "revision": "4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c",
            "installations": [
                { "component": "lib", "installation": "srv", "channel": "beta", "applied_by": null }
            ],
            "channels": [
                { "component": "lib", "channel": "beta", "bound_to": null, "after": [] },
                { "component": "lib", "channel": "stable", "bound_to": "beta", "after": [] }
            ],
            "at": "2026-12-07T09:25:05Z",
        }))
        .unwrap()
    }

    #[test]
    fn gate_left_out_of_an_event_written_before_reads_as_none() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            store
                .commit(vec![Event::Declared(written_before()).input().unwrap()])
                .await
                .unwrap();
            let policies = held(&kit, &store).unwrap();
            assert_eq!(policies.len(), 1, "{policies:?}");
            assert_eq!(policies[0].channels.len(), 2, "{policies:?}");
            for channel in &policies[0].channels {
                assert_eq!(channel.policy, None, "{channel:?}");
                assert_eq!(channel.require, [], "{channel:?}");
                assert_eq!(channel.approvers, [], "{channel:?}");
            }
        });
    }

    #[test]
    fn gate_recorded_after_a_policy_from_before_writes_the_policy_again() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            store
                .commit(vec![Event::Declared(written_before()).input().unwrap()])
                .await
                .unwrap();
            let made = gated("7b0e3d9", PromotionPolicy::Manual, &["@release"]);
            recorded(&kit, &store, std::slice::from_ref(&made)).await;
            let policies = held(&kit, &store).unwrap();
            assert_eq!(policies.len(), 2, "{policies:?}");
            assert_eq!(policies[0].channels[1].policy, None, "{policies:?}");
            assert_eq!(policies[1], made);
            assert_eq!(rows(&store).len(), 2);
        });
    }
}
