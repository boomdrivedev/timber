//! The fake drive store: per channel and its component
//! (a-channel-is-its-component-and-its-name), a chain of promotion
//! claims, each held with the predecessor it named, and the chain as it
//! last answered it, which it answers as last read once made
//! unreachable; and beside the chains, each publish, report, refusal,
//! policy and signed policy it is given, in memory, and the sync a test
//! sets, no backend where it sets none
//! (timbers-records-are-events-of-its-store-for-each-drive,
//! a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it);
//! and its tree, whose size counts the events it holds and whose root is a
//! function of that size alone, so the core's write of a store's head runs
//! over it (each-store-writes-its-signed-head-into-the-ledger).

use std::collections::{BTreeMap, BTreeSet};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::json;
use sha2::{Digest as _, Sha256};
use timber_seams::domain::{Root, Tree};
use timber_seams::keys::Place;
use timber_seams::{
    ActRefused, Chain, ChannelId, ComponentName, DeclaredPolicy, Digest, DriveStore, Envelope,
    HeldReport, HeldReports, HeldSignedPolicies, InstallationName, InstallationReport, NotesFrom,
    Placed, Publish, Read, Record, RepositoryName, Seam, SeamError, SeamResult, SignedPolicy,
    StoreSync, Why,
};

use timber_seams::{Claim, ClaimKind, NamedRepository, Taken, Took};

use crate::{Fake, Fault, Times, NOW};

/// The store, the drive and the host that the fake places each envelope in.
const STORE: &str = "timber";
const DRIVE: &str = "local";
const HOST: &str = "fake";

/// The root of the fake tree of `size` events: the SHA-256 of the words
/// `fake tree` and the size, in base64 with its padding, as a checkpoint
/// writes a root, a function of the size alone.
pub fn fake_root(size: u64) -> Root {
    words_root(&format!("fake tree {size}"))
}

/// The SHA-256 of `words` as a checkpoint writes a root.
fn words_root(words: &str) -> Root {
    Root::new(STANDARD.encode(Sha256::digest(words.as_bytes())))
}

/// The fake drive store's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriveStoreOp {
    Append,
    Chain,
    Record,
    Published,
    Reports,
    Refusals,
    Taken,
    Policies,
    SignedPolicies,
    Place,
    Sync,
    Read,
    Across,
    Tree,
    Roots,
}

/// The act of a record, which a test faults apart from the others: a
/// publish, a report, a refusal, a policy or a signed policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recording {
    Publish,
    Report,
    Refusal,
    Policy,
    SignedPolicy,
}

impl Recording {
    fn of(record: &Record) -> Recording {
        match record {
            Record::Publish(_) => Recording::Publish,
            Record::Report(_) => Recording::Report,
            Record::Refusal(_) => Recording::Refusal,
            Record::Policy(_) => Recording::Policy,
            Record::SignedPolicy(_) => Recording::SignedPolicy,
        }
    }
}

/// A promotion claim held, and the predecessor it named.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Link {
    promotion: Envelope,
    predecessor: Option<Digest>,
}

/// A claim another host appends to a channel's chain, held at its head
/// just before the fake's append to that channel that brings `left` to
/// none.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Interposed {
    channel: ChannelId,
    envelope: Envelope,
    left: usize,
}

/// Each channel's chain, in the order held; the claims other hosts append
/// between the fake's own appends; per channel, the claims it
/// last answered and when, by the fakes' clock, [`NOW`]; each publish,
/// report, refusal, policy and signed policy recorded, in order; per
/// installation and component, the reports it last answered and when;
/// when it last answered the signed policies from the source; when its own
/// read last answered from the source; the sync it answers; and the words
/// it answers with once unreachable. `events` holds the digest of the
/// envelope that each event holds, none where it holds none, in the order
/// recorded, so an event's number is its position from 1; `unplaced` the
/// envelopes a test scripted as held with no place yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriveStoreState {
    chains: BTreeMap<ChannelId, Vec<Link>>,
    events: Vec<Option<Digest>>,
    drive: String,
    unplaced: BTreeSet<Digest>,
    interposed: Vec<Interposed>,
    answered: BTreeMap<ChannelId, (Vec<Envelope>, u64)>,
    publishes: Vec<Publish>,
    reports: Vec<InstallationReport>,
    refusals: Vec<ActRefused>,
    policies: Vec<DeclaredPolicy>,
    /// Every promotion held, of whichever channel, in the order held.
    moves: Vec<Envelope>,
    /// The roots that the core last handed the store, oldest first.
    across: Vec<RepositoryName>,
    /// The records of each other repository of the drive.
    beside: BTreeMap<RepositoryName, Vec<Record>>,
    signed: Vec<SignedPolicy>,
    reported: BTreeMap<(InstallationName, ComponentName), (Vec<HeldReport>, u64)>,
    signed_answered: Option<u64>,
    read: Option<u64>,
    rebuilt: u64,
    sync: StoreSync,
    unreachable: Option<String>,
    recording: Vec<(Recording, Fault, Times)>,
}

impl DriveStoreState {
    /// The root of the store's own tree at `size`: another at each size
    /// once a test rebuilt the store.
    fn root(&self, size: u64) -> Root {
        match self.rebuilt {
            0 => fake_root(size),
            times => words_root(&format!("fake tree {size} rebuilt {times}")),
        }
    }

    /// Each promotion of the chains that `moves` lacks added to it: called
    /// before each append, so a chain holds at most what one act left.
    fn settle(&mut self) {
        for link in self.chains.values().flatten() {
            if !self.moves.contains(&link.promotion) {
                self.moves.push(link.promotion.clone());
            }
        }
    }

    /// What the store took of `repository`, as [`Taken::of`] makes it: of
    /// another repository of the drive from its own records, and else from
    /// the store's own, each held under the root that its claim names among
    /// those the store reads across, and under `repository` where it names
    /// none of them.
    fn taken(&mut self, repository: &RepositoryName) -> Taken {
        self.settle();
        if let Some(records) = self.beside.get(&repository.lowercased()) {
            return Taken::of(records.iter().filter_map(|record| took(repository, record)));
        }
        let own = self
            .publishes
            .iter()
            .cloned()
            .map(Record::Publish)
            .chain(self.reports.iter().cloned().map(Record::Report))
            .chain(self.signed.iter().cloned().map(Record::SignedPolicy))
            .collect::<Vec<_>>();
        let moves = self.moves.iter().map(|envelope| Took {
            root: repository,
            kind: ClaimKind::Promotion,
            publishes: None,
            envelope: Some(envelope),
        });
        let held = own.iter().filter_map(|record| took(repository, record));
        Taken::of(moves.chain(held).map(|mut held| {
            let named = held.envelope.and_then(Claim::from_envelope);
            if let Some(NamedRepository::At(address)) = named.map(|claim| claim.names()) {
                let root = self.across.iter().find(|root| address.ends_in(root));
                held.root = root.unwrap_or(repository);
            }
            held
        }))
    }

    /// The latest moment the drive store answered from the source: its read,
    /// a chain, reports or the signed policies.
    fn last_read(&self) -> Option<u64> {
        self.read
            .into_iter()
            .chain(self.answered.values().map(|(_, at)| *at))
            .chain(self.reported.values().map(|(_, at)| *at))
            .chain(self.signed_answered)
            .max()
    }

    /// The source's words where it cannot be reached and the drive store never
    /// answered from it, which its read, its publishes and its refusals
    /// answer unreadable with, and its policies too.
    fn never_read(&self) -> Option<&String> {
        self.unreachable
            .as_ref()
            .filter(|_| self.last_read().is_none())
    }
}

impl Default for DriveStoreState {
    fn default() -> Self {
        DriveStoreState {
            chains: BTreeMap::new(),
            events: Vec::new(),
            drive: DRIVE.into(),
            unplaced: BTreeSet::new(),
            interposed: Vec::new(),
            answered: BTreeMap::new(),
            publishes: Vec::new(),
            reports: Vec::new(),
            refusals: Vec::new(),
            policies: Vec::new(),
            moves: Vec::new(),
            across: Vec::new(),
            beside: BTreeMap::new(),
            signed: Vec::new(),
            reported: BTreeMap::new(),
            signed_answered: None,
            read: None,
            rebuilt: 0,
            sync: StoreSync::NoBackend,
            unreachable: None,
            recording: Vec::new(),
        }
    }
}

/// A drive store in memory.
pub type FakeDriveStore = Fake<DriveStoreState, DriveStoreOp>;

impl Default for FakeDriveStore {
    fn default() -> Self {
        Self::new()
    }
}

/// The claims of a chain naming one predecessor, where two do
/// (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
fn fork(chain: &[Link]) -> Option<Why> {
    chain.iter().enumerate().find_map(|(i, link)| {
        let claims: Vec<Digest> = chain[i..]
            .iter()
            .filter(|l| l.predecessor == link.predecessor)
            .map(|l| l.promotion.digest())
            .collect();
        (claims.len() > 1).then(|| Why::Fork {
            predecessor: link.predecessor.clone(),
            claims,
        })
    })
}

/// The claim that `record` holds under `root`, none where it holds none.
fn took<'a>(root: &'a RepositoryName, record: &'a Record) -> Option<Took<'a>> {
    let (kind, publishes, envelope) = match record {
        Record::Publish(p) => (ClaimKind::Link, Some(&p.index), p.link.as_ref()),
        Record::Report(r) => (ClaimKind::Report, None, Some(&r.envelope)),
        Record::SignedPolicy(s) => (ClaimKind::PolicyChange, None, Some(&s.envelope)),
        Record::Refusal(_) | Record::Policy(_) => return None,
    };
    Some(Took {
        root,
        kind,
        publishes,
        envelope,
    })
}

impl FakeDriveStore {
    /// `record` held as `repository`'s, another one of the store's drive.
    pub fn record_beside(&self, repository: &RepositoryName, record: &Record) {
        let mut state = self.state();
        let held = state.beside.entry(repository.lowercased()).or_default();
        held.push(record.clone());
    }

    pub fn new() -> Self {
        Fake::with(Seam::DriveStore, DriveStoreState::default())
    }

    /// `a` and `b` both held in `channel`'s chain naming its head as
    /// their predecessor, a fork that chain then refuses
    /// (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
    pub fn fork(&self, channel: &ChannelId, a: &Envelope, b: &Envelope) {
        let mut state = self.state();
        let state = &mut *state;
        let chain = state.chains.entry(channel.clone()).or_default();
        let predecessor = chain.last().map(|l| l.promotion.digest());
        for promotion in [a, b] {
            chain.push(Link {
                promotion: promotion.clone(),
                predecessor: predecessor.clone(),
            });
            state.events.push(Some(promotion.digest()));
        }
    }

    /// `envelope` held at the head of `channel`'s chain, naming the head
    /// then as its predecessor, just before the fake's `before`th append to
    /// that channel, counted from this call, as another host on the drive
    /// appends between two appends of one move; that append is then
    /// refused as not after the head unless it names `envelope`
    /// (each-promotion-of-one-act-is-appended-after-its-own-predecessor).
    pub fn interpose(&self, channel: &ChannelId, envelope: &Envelope, before: usize) {
        assert!(
            before > 0,
            "an append is interposed before the first or later"
        );
        self.state().interposed.push(Interposed {
            channel: channel.clone(),
            envelope: envelope.clone(),
            left: before,
        });
    }

    /// A drive store of its own holding every chain this one holds now, with
    /// its own record and nothing answered yet, as the drive store over a root
    /// a repository moved to reads the chains it moved with.
    pub fn chains_copied(&self) -> FakeDriveStore {
        let (chains, events) = {
            let state = self.state();
            (state.chains.clone(), state.events.clone())
        };
        Fake::with(
            Seam::DriveStore,
            DriveStoreState {
                chains,
                events,
                ..DriveStoreState::default()
            },
        )
    }

    /// The source holding the chains no longer answers, for `words`, its
    /// own: a chain answered before is answered as then, [`Read::Kept`]
    /// with the time of that answer and the words, one answered holding
    /// none as a chain of no claims; one never answered, and every append,
    /// unreadable with them; and the drive store's read as last read at the
    /// latest of those answers, and its read, its publishes, its refusals
    /// and its policies unreadable with them where none was answered; and
    /// a policy recorded is kept whatever it holds, since it cannot read
    /// its newest from the source
    /// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
    pub fn unreachable(&self, words: impl Into<String>) {
        self.state().unreachable = Some(words.into());
    }

    /// A record of `act` answers `fault`, holding nothing, from its next
    /// asking, for as long as `times` says, while a record of another act
    /// is held as ever; [`FakeDriveStore::heal_recording`] lifts it.
    pub fn fault_recording(&self, act: Recording, fault: Fault, times: Times) {
        self.state().recording.push((act, fault, times));
    }

    /// Every fault set on a record of `act` lifted.
    pub fn heal_recording(&self, act: Recording) {
        self.state().recording.retain(|(a, _, _)| *a != act);
    }

    /// The envelope whose digest is `envelope` is held with no place yet,
    /// as one whose event waits for the store's object, until
    /// [`FakeDriveStore::placed_now`].
    pub fn no_place_yet(&self, envelope: &Digest) {
        self.state().unplaced.insert(envelope.clone());
    }

    /// The store's object took the event that holds `envelope`, so it has
    /// its place.
    pub fn placed_now(&self, envelope: &Digest) {
        self.state().unplaced.remove(envelope);
    }

    /// The digest of the envelope that the event numbered `number` holds,
    /// read with no call: none where it holds none or no event has the
    /// number.
    pub fn envelope_at(&self, number: u64) -> Option<Digest> {
        let index = usize::try_from(number.checked_sub(1)?).ok()?;
        self.state().events.get(index).cloned().flatten()
    }

    /// The drive store answers `sync` as its store's sync from now.
    pub fn set_sync(&self, sync: StoreSync) {
        self.state().sync = sync;
    }

    /// The store holding the drive store deleted: every chain, publish, report,
    /// refusal and policy gone, as a host's lost copy of the drive `local` leaves
    /// it.
    pub fn deleted(&self) {
        let (sync, drive) = {
            let state = self.state();
            (state.sync.clone(), state.drive.clone())
        };
        *self.state() = DriveStoreState {
            sync,
            drive,
            ..DriveStoreState::default()
        };
    }

    /// The store is of `drive` from now, as its tree and each place name it.
    pub fn set_drive(&self, drive: impl Into<String>) {
        self.state().drive = drive.into();
    }

    /// The store deleted and begun anew: it holds nothing, its numbers
    /// begin at 1 again, and its tree has another root at each size than
    /// the one it had.
    pub fn rebuilt(&self) {
        let mut state = self.state();
        state.events.clear();
        state.chains.clear();
        state.answered.clear();
        state.publishes.clear();
        state.reports.clear();
        state.refusals.clear();
        state.policies.clear();
        state.signed.clear();
        state.reported.clear();
        state.unplaced.clear();
        state.signed_answered = None;
        state.read = None;
        state.rebuilt += 1;
    }

    /// Every refusal recorded, in the order recorded, read with no call.
    pub fn refusals_recorded(&self) -> Vec<ActRefused> {
        self.state().refusals.clone()
    }

    /// Every report recorded, in the order recorded.
    pub fn reports_recorded(&self) -> Vec<InstallationReport> {
        self.state().reports.clone()
    }

    /// Every publish recorded, in the order recorded, read with no call.
    pub fn publishes_recorded(&self) -> Vec<Publish> {
        self.state().publishes.clone()
    }

    /// The recorded publish of `index` names from now that its notes were
    /// rendered from `notes`, as one of another history does, or names
    /// nothing, as one of before notes.
    pub fn noted_from(&self, index: &Digest, notes: Option<NotesFrom>) {
        for publish in &mut self.state().publishes {
            if publish.index == *index {
                publish.notes = notes.clone();
            }
        }
    }

    /// Every policy kept, in the order kept, read with no call.
    pub fn policies_recorded(&self) -> Vec<DeclaredPolicy> {
        self.state().policies.clone()
    }

    /// Every signed policy held, in the order recorded, read with no call.
    pub fn signed_recorded(&self) -> Vec<SignedPolicy> {
        self.state().signed.clone()
    }
}

impl DriveStore for FakeDriveStore {
    fn append(
        &self,
        channel: &ChannelId,
        promotion: &Envelope,
        predecessor: Option<&Digest>,
    ) -> SeamResult<Digest> {
        let given =
            json!({ "channel": channel, "promotion": promotion, "predecessor": predecessor });
        self.ask(
            DriveStoreOp::Append,
            given,
            format!("the chain of {channel}"),
            |s, source| {
                s.settle();
                if let Some(words) = &s.unreachable {
                    let what = format!("the chain of {channel}");
                    return Err(SeamError::unreadable(source, what, Some(words.clone())));
                }
                let mut now = Vec::new();
                s.interposed.retain_mut(|i| {
                    if i.channel != *channel {
                        return true;
                    }
                    i.left -= 1;
                    if i.left == 0 {
                        now.push(i.envelope.clone());
                    }
                    i.left > 0
                });
                let chain = s.chains.entry(channel.clone()).or_default();
                for envelope in now {
                    let predecessor = chain.last().map(|l| l.promotion.digest());
                    s.events.push(Some(envelope.digest()));
                    chain.push(Link {
                        promotion: envelope,
                        predecessor,
                    });
                }
                if let Some(why) = fork(chain) {
                    return Err(SeamError::refused(source, why, None));
                }
                let head = chain.last().map(|l| l.promotion.digest());
                if head.as_ref() != predecessor {
                    let promotion = promotion.digest();
                    return Err(SeamError::refused(
                        source,
                        Why::NotHead { head, promotion },
                        None,
                    ));
                }
                chain.push(Link {
                    promotion: promotion.clone(),
                    predecessor: predecessor.cloned(),
                });
                s.events.push(Some(promotion.digest()));
                Ok(promotion.digest())
            },
        )
    }

    fn chain(&self, channel: &ChannelId) -> SeamResult<Chain> {
        let given = json!({ "channel": channel });
        self.ask(
            DriveStoreOp::Chain,
            given,
            format!("the chain of {channel}"),
            |s, source| {
                if let Some(words) = &s.unreachable {
                    return match s.answered.get(channel) {
                        Some((claims, at)) => Ok(Chain {
                            claims: claims.clone(),
                            read: Read::Kept {
                                at: *at,
                                said: words.clone(),
                            },
                        }),
                        None => Err(SeamError::unreadable(
                            source,
                            format!("the chain of {channel}"),
                            Some(words.clone()),
                        )),
                    };
                }
                let chain = match s.chains.get(channel) {
                    Some(chain) if !chain.is_empty() => chain,
                    _ => {
                        s.answered.insert(channel.clone(), (Vec::new(), NOW));
                        return Err(SeamError::absent(source, format!("chain of {channel}")));
                    }
                };
                if let Some(why) = fork(chain) {
                    return Err(SeamError::refused(source, why, None));
                }
                let claims: Vec<Envelope> = chain.iter().map(|l| l.promotion.clone()).collect();
                s.answered.insert(channel.clone(), (claims.clone(), NOW));
                Ok(Chain {
                    claims,
                    read: Read::Source,
                })
            },
        )
    }

    /// A signed policy's call names its envelope's digest beside it.
    fn record(&self, record: &Record) -> SeamResult<()> {
        let given = match record {
            Record::SignedPolicy(signed) => {
                json!({ "record": record, "digest": signed.envelope.digest() })
            }
            _ => json!({ "record": record }),
        };
        self.ask(DriveStoreOp::Record, given, "the record", |s, source| {
            let act = Recording::of(record);
            if let Some(i) = s.recording.iter().position(|(a, _, _)| *a == act) {
                let fault = match s.recording[i].2 {
                    Times::Once => s.recording.remove(i).1,
                    Times::UntilHealed => s.recording[i].1.clone(),
                };
                return Err(match fault {
                    Fault::Refused(words) => SeamError::refused(source, Why::Said, Some(words)),
                    Fault::Unreadable(words) => {
                        SeamError::unreadable(source, "the record", Some(words))
                    }
                });
            }
            match record {
                Record::Publish(publish) => {
                    let held = s
                        .publishes
                        .iter()
                        .any(|p| p.component == publish.component && p.version == publish.version);
                    if !held {
                        s.events.push(publish.link.as_ref().map(Envelope::digest));
                        s.publishes.push(publish.clone());
                    }
                }
                Record::Report(report) => {
                    let digest = report.envelope.digest();
                    if !s.reports.iter().any(|r| r.envelope.digest() == digest) {
                        s.events.push(Some(digest));
                        s.reports.push(report.clone());
                    }
                }
                Record::Refusal(refused) => {
                    s.events.push(None);
                    s.refusals.push(refused.clone());
                }
                Record::SignedPolicy(signed) => {
                    let digest = signed.envelope.digest();
                    if !s.signed.iter().any(|h| h.envelope.digest() == digest) {
                        s.events.push(Some(digest));
                        s.signed.push(signed.clone());
                    }
                }
                Record::Policy(policy) => {
                    // Only while reachable does the drive store read its newest
                    // policy from the source; once not, it keeps the policy
                    // whatever it holds.
                    let held = s.unreachable.is_none()
                        && match s.policies.last() {
                            Some(newest) => newest.declares_the_same(policy),
                            None => policy.declares_nothing(),
                        };
                    if !held {
                        s.events.push(None);
                        s.policies.push(policy.clone());
                    }
                }
            }
            Ok(())
        })
    }

    fn published(&self, component: Option<&ComponentName>) -> SeamResult<Vec<Publish>> {
        let given = json!({ "component": component });
        self.ask(
            DriveStoreOp::Published,
            given,
            "the publishes",
            |s, source| {
                let of = component.map_or("any component".to_string(), |c| c.to_string());
                if let Some(words) = s.never_read() {
                    let what = format!("the publishes of {of}");
                    return Err(SeamError::unreadable(source, what, Some(words.clone())));
                }
                let publishes: Vec<Publish> = s
                    .publishes
                    .iter()
                    .filter(|p| component.is_none_or(|c| *c == p.component))
                    .cloned()
                    .collect();
                if publishes.is_empty() {
                    return Err(SeamError::absent(source, format!("publishes of {of}")));
                }
                Ok(publishes)
            },
        )
    }

    fn reports(
        &self,
        installation: &InstallationName,
        component: &ComponentName,
    ) -> SeamResult<HeldReports> {
        let given = json!({ "installation": installation, "component": component });
        let what = format!("the reports of {installation} of {component}");
        self.ask(DriveStoreOp::Reports, given, what.clone(), |s, source| {
            let key = (installation.clone(), component.clone());
            if let Some(words) = &s.unreachable {
                return match s.reported.get(&key) {
                    Some((reports, at)) => Ok(HeldReports {
                        reports: reports.clone(),
                        read: Read::Kept {
                            at: *at,
                            said: words.clone(),
                        },
                    }),
                    None => Err(SeamError::unreadable(source, what, Some(words.clone()))),
                };
            }
            let reports: Vec<HeldReport> = s
                .reports
                .iter()
                .filter(|r| r.installation == *installation && r.component == *component)
                .map(|r| HeldReport {
                    index: r.index.clone(),
                    envelope: r.envelope.clone(),
                })
                .collect();
            s.reported.insert(key, (reports.clone(), NOW));
            if reports.is_empty() {
                return Err(SeamError::absent(
                    source,
                    format!("reports of {installation} of {component}"),
                ));
            }
            Ok(HeldReports {
                reports,
                read: Read::Source,
            })
        })
    }

    fn refusals(&self) -> SeamResult<Vec<ActRefused>> {
        self.ask(
            DriveStoreOp::Refusals,
            json!({}),
            "the refusals",
            |s, source| {
                if let Some(words) = s.never_read() {
                    return Err(SeamError::unreadable(
                        source,
                        "the refusals",
                        Some(words.clone()),
                    ));
                }
                if s.refusals.is_empty() {
                    return Err(SeamError::absent(source, "refusals"));
                }
                Ok(s.refusals.clone())
            },
        )
    }

    fn taken(&self, repository: &RepositoryName) -> SeamResult<Taken> {
        let what = format!("what the store took of {repository} before the names");
        self.ask(
            DriveStoreOp::Taken,
            json!({ "repository": repository }),
            what.clone(),
            |s, source| match s.never_read() {
                Some(words) => Err(SeamError::unreadable(source, what, Some(words.clone()))),
                None => Ok(s.taken(repository)),
            },
        )
    }

    fn policies(&self) -> SeamResult<Vec<DeclaredPolicy>> {
        self.ask(
            DriveStoreOp::Policies,
            json!({}),
            "the policies",
            |s, source| {
                if let Some(words) = s.never_read() {
                    return Err(SeamError::unreadable(
                        source,
                        "the policies",
                        Some(words.clone()),
                    ));
                }
                if s.policies.is_empty() {
                    return Err(SeamError::absent(source, "policies"));
                }
                Ok(s.policies.clone())
            },
        )
    }

    /// From the source where reachable, the moment kept, absent where it
    /// holds none; once unreachable, every signed policy held as last read
    /// at the latest moment it answered from the source, and unreadable
    /// with the words where it answered none.
    fn signed_policies(&self) -> SeamResult<HeldSignedPolicies> {
        self.ask(
            DriveStoreOp::SignedPolicies,
            json!({}),
            "the signed policies",
            |s, source| {
                if let Some(words) = &s.unreachable {
                    return match s.last_read() {
                        Some(at) => Ok(HeldSignedPolicies {
                            signed: s.signed.clone(),
                            read: Read::Kept {
                                at,
                                said: words.clone(),
                            },
                        }),
                        None => Err(SeamError::unreadable(
                            source,
                            "the signed policies",
                            Some(words.clone()),
                        )),
                    };
                }
                s.signed_answered = Some(NOW);
                if s.signed.is_empty() {
                    return Err(SeamError::absent(source, "signed policies"));
                }
                Ok(HeldSignedPolicies {
                    signed: s.signed.clone(),
                    read: Read::Source,
                })
            },
        )
    }

    /// The number of the first event that holds the envelope, counted from
    /// 1, in the store `timber` of the drive `local` on the host `fake`;
    /// held with no place yet where a test scripts it so and once the
    /// source is unreachable.
    fn place(&self, envelope: &Digest) -> SeamResult<Placed> {
        self.ask(
            DriveStoreOp::Place,
            json!({ "envelope": envelope }),
            format!("the place of {envelope}"),
            |s, source| {
                let held = s
                    .events
                    .iter()
                    .position(|e| e.as_ref() == Some(envelope))
                    .ok_or_else(|| {
                        SeamError::absent(source, format!("an event that holds {envelope}"))
                    })?;
                let (store, drive) = (STORE.to_string(), s.drive.clone());
                if s.unplaced.contains(envelope) || s.unreachable.is_some() {
                    return Ok(Placed::NoneYet { store, drive });
                }
                Ok(Placed::At(Place {
                    store,
                    drive,
                    host: HOST.to_string(),
                    number: held as u64 + 1,
                }))
            },
        )
    }

    fn sync(&self) -> SeamResult<StoreSync> {
        self.ask(DriveStoreOp::Sync, json!({}), "the sync", |s, _| {
            Ok(s.sync.clone())
        })
    }

    /// The store `timber` of the fake's drive, its size the events held and
    /// its root [`fake_root`] of that size; absent naming the store where it
    /// holds none.
    fn tree(&self) -> SeamResult<Tree> {
        self.ask(DriveStoreOp::Tree, json!({}), "the tree", |s, source| {
            let size = s.events.len() as u64;
            if size == 0 {
                return Err(SeamError::absent(
                    source,
                    format!("events of the store {STORE}_{}", s.drive),
                ));
            }
            Ok(Tree {
                store: STORE.into(),
                drive: s.drive.clone(),
                size,
                root: s.root(size),
            })
        })
    }

    /// The root at each size: [`fake_root`] of it up to the events held,
    /// that of the tree that [`FakeDriveStore::rebuilt`] made once a test
    /// did, and none past them.
    fn roots(&self, sizes: &[u64]) -> SeamResult<Vec<Option<Root>>> {
        self.ask(
            DriveStoreOp::Roots,
            json!({ "sizes": sizes }),
            "the tree",
            |s, _| {
                let held = s.events.len() as u64;
                Ok(sizes
                    .iter()
                    .map(|size| (*size <= held).then(|| s.root(*size)))
                    .collect())
            },
        )
    }

    /// From the source where reachable, the moment kept; once
    /// unreachable, as last read at the latest moment it answered from
    /// the source, a chain, reports or its read, and unreadable with the
    /// words where it answered none.
    fn read(&self) -> SeamResult<Read> {
        self.ask(DriveStoreOp::Read, json!({}), "the read", |s, source| {
            let Some(words) = &s.unreachable else {
                s.read = Some(NOW);
                return Ok(Read::Source);
            };
            match s.last_read() {
                Some(at) => Ok(Read::Kept {
                    at,
                    said: words.clone(),
                }),
                None => Err(SeamError::unreadable(
                    source,
                    "the store, never read from its source",
                    Some(words.clone()),
                )),
            }
        })
    }

    /// Keeps the roots handed, by which it tells the root of each claim that
    /// names one, and reads every chain as one root's: the fake keeps one
    /// repository's records.
    fn across(&self, roots: &[RepositoryName]) {
        let _ = self.ask(
            DriveStoreOp::Across,
            json!({ "roots": roots }),
            "the roots",
            |s, _| {
                s.across = roots.to_vec();
                Ok(())
            },
        );
    }
}

/// What the fake drive store does that the drive store's group does not play: the
/// faults core tests script on a kind of record, and its policies once
/// it is cut off having never read from its source. Everything else it
/// answers is proved by the group alone, over the fake
/// (a-fake-is-proved-by-its-seams-suite-alone).
#[cfg(test)]
mod tests {
    use super::*;
    use timber_seams::{
        Act, Branch, ChannelName, PolicyChannel, PolicyInstallation, Revision, Source, Version,
    };

    fn publish() -> Publish {
        Publish {
            component: ComponentName::new("lib"),
            version: Version::new("0.2.0"),
            tag: "lib/v0.2.0".into(),
            revision: Revision::new("4f2a9c1"),
            branch: Branch::new("main"),
            index: Digest::of(b"0.2.0's index"),
            store: Source::new(Seam::Store, "fake"),
            notes: None,
            link: None,
        }
    }

    fn refusal() -> ActRefused {
        ActRefused {
            act: Act::Publish,
            branch: Some(Branch::new("main")),
            revision: Some(Revision::new("4f2a9c1")),
            component: None,
            version: None,
            channel: None,
            installation: None,
            index: None,
            source: Source::new(Seam::Landing, "fake"),
            words: "refused: not landed".into(),
            at: NOW,
        }
    }

    fn policy(revision: &str) -> DeclaredPolicy {
        DeclaredPolicy {
            branch: Branch::new("main"),
            revision: Revision::new(revision),
            installations: vec![PolicyInstallation {
                component: ComponentName::new("lib"),
                installation: InstallationName::new("srv"),
                channel: ChannelName::new("beta"),
                applied_by: None,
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

    fn sealed(words: &[u8]) -> Envelope {
        Envelope::signed(
            "application/vnd.in-toto+json",
            words.to_vec(),
            timber_seams::Signature {
                signer: timber_seams::SignerId::new("main"),
                keyid: String::new(),
                sig: vec![1],
                material: None,
            },
        )
    }

    #[test]
    fn another_hosts_claim_before_the_second_append_refuses_it_naming_that_claim_and_it() {
        let drive_store = FakeDriveStore::new();
        let stable = ChannelId::new(None, ChannelName::new("stable"));
        let theirs = sealed(b"another host's promotion");
        let (first, second) = (sealed(b"the first"), sealed(b"the second"));
        drive_store.interpose(&stable, &theirs, 2);
        assert_eq!(
            drive_store.append(&stable, &first, None),
            Ok(first.digest()),
            "the first append"
        );
        match drive_store.append(&stable, &second, Some(&first.digest())) {
            Err(SeamError::Refused(r)) => assert_eq!(
                r.why,
                Why::NotHead {
                    head: Some(theirs.digest()),
                    promotion: second.digest(),
                }
            ),
            other => panic!("the second append answered {other:?}"),
        }
        assert_eq!(drive_store.chain(&stable).unwrap().claims, [first, theirs]);
    }

    /// seam-fakes: Two records placed, with the refusal between them taking
    /// a number too; and an envelope held twice at its first
    /// (seam-contracts: The drive store answers where it holds an act).
    #[test]
    fn each_event_takes_the_next_number_and_an_envelope_is_placed_at_its_first() {
        let drive_store = FakeDriveStore::new();
        let beta = ChannelId::new(None, ChannelName::new("beta"));
        let (promotion, policy) = (sealed(b"a move"), sealed(b"a signed policy"));
        let at = |number| {
            Ok(Placed::At(Place {
                store: "timber".into(),
                drive: "local".into(),
                host: "fake".into(),
                number,
            }))
        };
        let signed = SignedPolicy {
            branch: Branch::new("main"),
            revision: Revision::new("4f2a9c1"),
            policy: Digest::of(b"the policy file"),
            envelope: policy.clone(),
        };
        drive_store.append(&beta, &promotion, None).unwrap();
        drive_store.record(&Record::SignedPolicy(signed)).unwrap();
        assert_eq!(drive_store.place(&promotion.digest()), at(1));
        assert_eq!(drive_store.place(&policy.digest()), at(2));
        drive_store.record(&Record::Refusal(refusal())).unwrap();
        let next = sealed(b"the next move");
        drive_store
            .append(&beta, &next, Some(&promotion.digest()))
            .unwrap();
        let stable = ChannelId::new(None, ChannelName::new("stable"));
        drive_store.append(&stable, &promotion, None).unwrap();
        assert_eq!(drive_store.place(&next.digest()), at(4));
        assert_eq!(drive_store.place(&promotion.digest()), at(1));
        assert_eq!(drive_store.envelope_at(4), Some(next.digest()));
        assert_eq!(drive_store.envelope_at(3), None, "a refusal holds none");
        assert!(matches!(
            drive_store.place(&Digest::of(b"another")),
            Err(SeamError::Absent(_))
        ));
    }

    /// seam-contracts: A move that waits.
    #[test]
    fn an_envelope_scripted_to_wait_is_held_with_no_place_until_its_object_took_it() {
        let drive_store = FakeDriveStore::new();
        let beta = ChannelId::new(None, ChannelName::new("beta"));
        let promotion = sealed(b"a move");
        drive_store.append(&beta, &promotion, None).unwrap();
        let waits = Ok(Placed::NoneYet {
            store: "timber".into(),
            drive: "local".into(),
        });
        drive_store.no_place_yet(&promotion.digest());
        assert_eq!(drive_store.place(&promotion.digest()), waits);
        drive_store.placed_now(&promotion.digest());
        assert!(matches!(
            drive_store.place(&promotion.digest()),
            Ok(Placed::At(_))
        ));
        drive_store.unreachable("no route to the drive");
        assert_eq!(drive_store.place(&promotion.digest()), waits);
    }

    #[test]
    fn a_kind_of_record_scripted_unreadable_holds_none_of_it_and_another_kind_goes_through() {
        let drive_store = FakeDriveStore::new();
        for kind in [Recording::Publish, Recording::Policy] {
            drive_store.fault_recording(
                kind,
                Fault::Unreadable("disk full".into()),
                Times::UntilHealed,
            );
        }
        for faulted in [
            Record::Publish(publish()),
            Record::Policy(policy("4f2a9c1")),
        ] {
            match drive_store.record(&faulted) {
                Err(SeamError::Unreadable(u)) => {
                    assert_eq!(u.said.as_deref(), Some("disk full"), "{u:?}");
                }
                other => panic!("a faulted record answered {other:?}"),
            }
        }
        assert_eq!(drive_store.publishes_recorded(), []);
        assert_eq!(drive_store.policies_recorded(), []);
        drive_store.record(&Record::Refusal(refusal())).unwrap();
        assert_eq!(drive_store.refusals_recorded(), [refusal()]);

        drive_store.heal_recording(Recording::Publish);
        drive_store.record(&Record::Publish(publish())).unwrap();
        assert_eq!(drive_store.publishes_recorded(), [publish()]);
    }

    #[test]
    fn a_record_faulted_once_is_held_when_given_again() {
        let drive_store = FakeDriveStore::new();
        drive_store.fault_recording(
            Recording::Refusal,
            Fault::Refused("no room".into()),
            Times::Once,
        );
        assert!(matches!(
            drive_store.record(&Record::Refusal(refusal())),
            Err(SeamError::Refused(_))
        ));
        assert!(matches!(drive_store.refusals(), Err(SeamError::Absent(_))));
        drive_store.record(&Record::Refusal(refusal())).unwrap();
        assert_eq!(drive_store.refusals().unwrap(), [refusal()]);
    }

    #[test]
    fn a_drive_store_never_read_from_its_source_answers_its_policies_unreadable() {
        let never = FakeDriveStore::new();
        never.unreachable("connection refused");
        never.record(&Record::Policy(policy("4f2a9c1"))).unwrap();
        match never.policies() {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.said.as_deref(), Some("connection refused"), "{u:?}")
            }
            other => panic!("a drive store never read answered its policies {other:?}"),
        }
        assert_eq!(never.policies_recorded(), [policy("4f2a9c1")]);
    }

    fn signed(revision: &str) -> SignedPolicy {
        SignedPolicy {
            branch: Branch::new("main"),
            revision: Revision::new(revision),
            policy: Digest::of(b"the policy"),
            envelope: Envelope::signed("t", revision.as_bytes().to_vec(), {
                timber_seams::Signature {
                    signer: timber_seams::SignerId::new("chuck"),
                    keyid: String::new(),
                    sig: vec![1],
                    material: None,
                }
            }),
        }
    }

    /// A signed policy recorded is named in the calls with its revision
    /// and its envelope's digest, and answered back; recorded twice, it
    /// is held once (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    #[test]
    fn a_signed_policy_is_kept_once_by_its_envelopes_digest() {
        let drive_store = FakeDriveStore::new();
        assert!(matches!(
            drive_store.signed_policies(),
            Err(SeamError::Absent(_))
        ));
        let made = signed("4f2a9c1");
        drive_store
            .record(&Record::SignedPolicy(made.clone()))
            .unwrap();
        drive_store
            .record(&Record::SignedPolicy(made.clone()))
            .unwrap();
        let call = drive_store
            .calls()
            .into_iter()
            .find(|c| c.op == DriveStoreOp::Record)
            .unwrap();
        assert_eq!(call.given["record"]["revision"], "4f2a9c1");
        assert_eq!(call.given["digest"], json!(made.envelope.digest()));
        assert_eq!(
            drive_store.signed_policies().unwrap(),
            HeldSignedPolicies {
                signed: vec![made],
                read: Read::Source,
            }
        );
    }

    /// Once unreachable, the signed policies held are answered as last
    /// read, at the moment last read and with the words set; and a record
    /// of one scripted refused holds none.
    #[test]
    fn signed_policies_are_answered_as_last_read_and_a_record_scripted_refused_holds_none() {
        let drive_store = FakeDriveStore::new();
        drive_store
            .record(&Record::SignedPolicy(signed("a")))
            .unwrap();
        drive_store.signed_policies().unwrap();
        drive_store.unreachable("connection refused");
        assert_eq!(
            drive_store.signed_policies().unwrap(),
            HeldSignedPolicies {
                signed: vec![signed("a")],
                read: Read::Kept {
                    at: NOW,
                    said: "connection refused".into(),
                },
            }
        );
        let refused = FakeDriveStore::new();
        refused.fault_recording(
            Recording::SignedPolicy,
            Fault::Refused("no".into()),
            Times::Once,
        );
        assert!(matches!(
            refused.record(&Record::SignedPolicy(signed("a"))),
            Err(SeamError::Refused(_))
        ));
        assert_eq!(refused.signed_recorded(), vec![]);
        refused.record(&Record::Refusal(refusal())).unwrap();
    }
}
