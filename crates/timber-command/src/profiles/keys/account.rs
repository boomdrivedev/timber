//! The host's copy of an account's ledger, the store `ledger_<account>` in
//! `ledger/<account>/` of timber's state folder, since the cloud gives it
//! back (a-history-that-only-its-host-holds-lives-in-the-data-folder): opened through weir's own opening of it, synced
//! while its `host.toml` names the account, and read only through weir's
//! one reader, under the last head that the copy took
//! (the-ledgers-copy-opens-as-the-store-ledger-of-its-account,
//! weir-reads-the-hosts-copy-of-the-ledger-for-every-tool,
//! a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took).
//! timber writes no event into a copy, and names none of its events
//! (each-account-has-one-ledger-of-its-keys-and-its-stores-heads).
//!
//! [`Copy::read`] takes the ledger's newest signed head and reads the
//! ledger once under the last head taken. A take that cannot reach the
//! cloud leaves the last head in use, since an act that counts for good
//! under one head counts for good under each later one. A head refused is
//! unreadable until a take takes one, and so is a copy that has taken none.
//! [`Read`] answers the keys' seam from that one read.
//!
//! The ledger takes a store's head as its writer gives it, and weir's reader
//! gives it as the ledger holds it, so timber checks each head's signature
//! itself before the head holds an act, and one that does not check holds
//! nothing: a host's by a key that the ledger holds for that host there, and
//! a store's object's hourly one by a key that the cloud lists for its
//! heads, the current one or an earlier one, which a copy reads where the
//! ledger holds such a head
//! (each-store-writes-its-signed-head-into-the-ledger). Once a head by a
//! later key of the list stands in the ledger, no head after it counts by an
//! earlier one: the ledger's order says it, and never a time.

use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use ssh_key::PublicKey;
use timber_core::domain::{origin, states};
use timber_seams::domain::{KeyLine, Root};
use timber_seams::keys::{HeldHead, Holder, Place, PrincipalKind, Standing};
use timber_seams::{Digest, Seam, SeamError, SeamResult, Source};
use timber_verify::export::{head_key, read_head, HeadKey, TIMBER_STORE};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::HeadWords;
use weir_ledger::{Answer, At, HeadWriter, Ledger, Principal, Stop, StoreHead, Words};
use weir_resident::health::SyncHealth;
use weir_resident::ledger_head::{HeadError, HeadTake};
use weir_resident::store::{DriveId, OpenError, OpenStore, LEDGER, STORES};
use weir_resident::sync::{Attached, Backend};

use super::clouds::CloudKeys;
use crate::profiles::domain::moved::moved;
use crate::profiles::domain::open::LEDGERS;
use crate::profiles::drive_store::drive::open::{build, call_labels, folders, LOCAL};

/// How long a take of a head waits for the copy to hold it.
pub const WITHIN: Duration = Duration::from_secs(10);

/// The domain of the origin of each head that the cloud signs.
const HEADS_DOMAIN: &str = "boomdrive.dev";

/// The word of the address of the keys that sign the cloud's heads,
/// `/.well-known/boomdrive/tree-head-key`.
const HEADS_WORD: &str = "boomdrive";

/// The words that weir's reader takes from timber: the cloud's heads' and
/// the calls' that a host signs.
pub fn words() -> Words {
    let heads = HeadWords::new(HEADS_DOMAIN, HEADS_WORD).expect("the heads' words are words");
    Words::new(heads, call_labels())
}

/// The id of the copy of `account`'s ledger, `ledger_<account>`.
pub fn store_id(account: &str) -> String {
    format!("{LEDGER}_{account}")
}

/// The source that an answer of the ledger whose store is `id` names.
fn source(id: &str) -> Source {
    Source::new(Seam::Domain, id)
}

fn unreadable(id: &str, said: impl Into<String>) -> SeamError {
    SeamError::unreadable(&source(id), format!("the ledger {id}"), Some(said.into()))
}

/// The copy of `account`'s ledger not opened, with why: unreadable naming
/// the store.
pub fn unopened(account: &str, error: &OpenError) -> SeamError {
    unreadable(&store_id(account), error.to_string())
}

/// The host's open copy of one account's ledger.
pub struct Copy {
    store: OpenStore,
    words: Words,
    within: Duration,
    /// The keys that sign the cloud's heads, as the last read of their list
    /// gave them, none before the first. Held through each take and its
    /// read, so two commands' takes run one after the other.
    taking: tokio::sync::Mutex<Option<CloudKeys>>,
    /// Cancelled once the copy is shut, which ends a read of that list.
    ended: CancellationToken,
}

impl Copy {
    /// Opens the copy of `account`'s ledger in `ledger/<account>/` of
    /// timber's state folder `state`, moved there first where `stores/` of
    /// that folder holds it, synced through `attached`, its heads and its hosts'
    /// statements under `words`. Its end runs on `tasks`, when `stop` is
    /// cancelled or the copy is shut. Another process holding it is
    /// [`OpenError::Held`].
    pub async fn open(
        state: &Path,
        account: &str,
        attached: Attached,
        words: Words,
        tasks: &TaskTracker,
        stop: CancellationToken,
    ) -> Result<Copy, OpenError> {
        // The account's name is a folder's, so only an id names one.
        DriveId::new(account)?;
        let place = state.join(LEDGERS).join(account);
        let id = store_id(account);
        moved(&state.join(STORES).join(&id), &place.join(STORES).join(&id))?;
        let mut opening = weir_ledger::opening(&folders(&place), account, build());
        opening.attached = Some(attached);
        let ended = stop.child_token();
        let store = weir_resident::store::open(opening, tasks, stop).await?;
        Ok(Copy {
            store,
            words,
            within: WITHIN,
            taking: tokio::sync::Mutex::default(),
            ended,
        })
    }

    /// The copy whose takes wait `within` for it to hold a head, in place
    /// of [`WITHIN`].
    pub fn waiting(self, within: Duration) -> Copy {
        Copy { within, ..self }
    }

    /// The copy's store.
    pub fn store(&self) -> &OpenStore {
        &self.store
    }

    /// The ledger's newest head taken, and the ledger read once under the
    /// last head that the copy took. A take that did not reach the cloud,
    /// or whose head the copy did not come to hold in time, leaves the last
    /// head in use. Unreadable, naming the store, where the last head that
    /// a take judged is refused, in weir's words; where the copy has taken
    /// no head, with why the take took none; and where weir's reader
    /// refuses the copy, in its words, which name the entry and its event
    /// (a-gate-check-fails-what-it-cannot-read).
    pub async fn read(&self) -> SeamResult<Read> {
        let mut clouds = self.taking.lock().await;
        let id = self.store.id();
        let taken = self
            .store
            .take_ledger_head(self.words.head(), self.within)
            .await;
        // A take whose call the cloud answered, in whatever way, still reads
        // the list of the keys.
        let reached = match &taken {
            Err(HeadError::Call(not)) => !not.is_tried_again(),
            Err(HeadError::AtLimit { .. }) => false,
            _ => true,
        };
        let none = match taken {
            Ok(HeadTake::Taken { .. } | HeadTake::Kept { .. }) => None,
            Ok(HeadTake::NoSnapshot) => Some("the cloud keeps no snapshot of the ledger".into()),
            Err(
                unreached @ (HeadError::Call(_)
                | HeadError::AtLimit { .. }
                | HeadError::Behind { .. }),
            ) => Some(unreached.to_string()),
            Err(refused) => return Err(unreadable(id, refused.to_string())),
        };
        // A head refused before stands refused until a take takes one,
        // whatever this take came to.
        if let SyncHealth::Cloud(cloud) = self.store.health() {
            if let Some(refusal) = cloud.head_refusal {
                return Err(unreadable(id, refusal.to_string()));
            }
        }
        let ledger = Ledger::read(&self.store, &self.words).map_err(|unread| {
            unreadable(
                id,
                match none {
                    Some(why) if matches!(unread, weir_ledger::Unread::NoHead { .. }) => {
                        format!("{unread}: {why}")
                    }
                    _ => unread.to_string(),
                },
            )
        })?;
        let hourly = ledger.heads().iter().any(|head| wrote(head).is_none());
        let unread = match hourly && reached {
            true => match self.clouds_keys().await {
                Ok(keys) => {
                    *clouds = Some(keys);
                    None
                }
                Err(why) => Some(why),
            },
            false => none_of_the_keys(reached),
        };
        Ok(Read {
            id: id.to_string(),
            origins: self.words.head().clone(),
            clouds: clouds.clone().ok_or_else(|| unread.unwrap_or_default()),
            ended: OnceLock::new(),
            host: match self.store.backend() {
                Backend::Cloud { host, .. } => Some(host.clone()),
                Backend::Given { .. } | Backend::None => None,
            },
            ledger,
        })
    }

    /// The keys that sign the cloud's heads, read at the copy's cloud within
    /// the bound of a take's wait; or why they were not read.
    async fn clouds_keys(&self) -> Result<CloudKeys, String> {
        let (Backend::Cloud { origin, .. } | Backend::Given { origin, .. }) = self.store.backend()
        else {
            return Err("the copy syncs with no cloud".into());
        };
        let keys = CloudKeys::read(origin, self.words.head(), self.within);
        tokio::select! {
            keys = tokio::time::timeout(self.within, keys) => keys.unwrap_or_else(|_| {
                Err(format!("the cloud did not give them in {:?}", self.within))
            }),
            () = self.ended.cancelled() => Err("the copy was shut".into()),
        }
    }

    /// Shuts the copy.
    pub async fn shut(&self) {
        self.ended.cancel();
        let _ = self.store.shut().await;
    }
}

/// Why a read holds no key of the cloud's heads that it did not ask for.
fn none_of_the_keys(reached: bool) -> Option<String> {
    (!reached).then(|| "the cloud was not reached".to_string())
}

/// The host that wrote `head`, by its id: none where the cloud did.
fn wrote(head: &StoreHead) -> Option<&str> {
    match &head.writer {
        HeadWriter::Host(host) => Some(host),
        HeadWriter::Cloud => None,
    }
}

/// Whether `head`'s checkpoint is a note of `origin` at the size and the
/// root that its entry gives, whoever signed it.
fn states_its_tree(head: &StoreHead, origin: &str) -> bool {
    states(&head.checkpoint, origin, head.size, &Root::new(&head.root)).is_ok()
}

/// How an act stands by the entry `head`, that of the first head that holds
/// it, or by none, where its key was registered at the entry `registered`
/// and revoked at `revoked`.
fn stood(registered: u64, revoked: Option<u64>, head: Option<u64>) -> Standing {
    let before = |entry: u64| head.is_none_or(|head| entry < head);
    if !before(registered) {
        return Standing::NeverHeld;
    }
    match (revoked.filter(|entry| before(*entry)), head) {
        (Some(entry), _) => Standing::Revoked { entry },
        (None, Some(entry)) => Standing::ForGood { entry },
        (None, None) => Standing::Waits,
    }
}

/// One read of an account's ledger, under one head: what a command asks
/// of it is answered from here.
pub struct Read {
    id: String,
    host: Option<String>,
    ledger: Ledger,
    /// The words of the origin of each head that the cloud signs.
    origins: HeadWords,
    /// The keys that sign the cloud's heads, or why they were not read.
    clouds: Result<CloudKeys, String>,
    /// For each of those keys, the entry of the first head by a later one,
    /// past which it counts for nothing, none where the ledger holds none.
    ended: OnceLock<Vec<Option<u64>>>,
}

/// What the check of a head's signature gives.
enum Checked {
    Counts,
    Nothing,
    /// An hourly head by a key that the cloud's list does not hold, by the
    /// key's fingerprint.
    Unlisted(String),
}

impl Read {
    /// The digest of the domain whose ledger it is, that of its first
    /// entry: none where the head holds no entry.
    pub fn domain(&self) -> Option<&str> {
        self.ledger.domain()
    }

    /// The size of the head that the ledger was read under.
    pub fn size(&self) -> u64 {
        self.ledger.head().size
    }

    fn unreadable(&self, said: impl Into<String>) -> SeamError {
        unreadable(&self.id, said)
    }

    /// `value`, resting on every entry under the head: unreadable naming
    /// the entry and the event that the read stopped before, where it
    /// stopped.
    fn settled<T>(&self, value: T, stale: Option<Stop>) -> SeamResult<T> {
        match stale {
            None => Ok(value),
            Some(stop) => Err(self.unreadable(stop.to_string())),
        }
    }

    /// `line` as a public key.
    fn key(&self, line: &KeyLine) -> SeamResult<PublicKey> {
        PublicKey::from_openssh(line.as_str())
            .map_err(|error| self.unreadable(format!("{line} is no OpenSSH public key: {error}")))
    }

    /// weir's answer of who holds `key` at the head.
    fn held(&self, key: &PublicKey) -> SeamResult<Answer<Option<weir_ledger::Held>>> {
        self.ledger
            .holder(key, At::Head)
            .map_err(|behind| self.unreadable(behind.to_string()))
    }

    /// The id of the principal that `held` names.
    fn id(&self, held: &weir_ledger::Held) -> SeamResult<Digest> {
        let id = self
            .ledger
            .id(&held.principal)
            .ok_or_else(|| self.unreadable(format!("{} has no first key event", held.principal)))?;
        Digest::parse(&id).map_err(|bad| self.unreadable(bad.to_string()))
    }

    /// Who holds `line` at the head. A registration read stands, since no
    /// later entry registers its key for another; that no one holds the key
    /// is unreadable where the read stopped before an event it does not
    /// know, which could register it.
    pub fn holder(&self, line: &KeyLine) -> SeamResult<Holder> {
        let answer = self.held(&self.key(line)?)?;
        match answer.value {
            Some(held) => Ok(Holder::Held {
                principal: self.id(&held)?,
                kind: match held.principal {
                    weir_ledger::Principal::Member(_) => PrincipalKind::Member,
                    weir_ledger::Principal::Machine(_) => PrincipalKind::Machine,
                    weir_ledger::Principal::Host(_) => PrincipalKind::Host,
                },
                registered: held.registered,
                revoked: held.revoked,
            }),
            None => self.settled(Holder::Never, answer.stale),
        }
    }

    /// The heads whose signature checks ([`Read::checked`]) and whose size
    /// reaches the act at `place`, in the ledger's order: of its store and
    /// drive, and of its host for the drive `local`, whose store is this
    /// host's own, so its heads are those that the host wrote as the account
    /// knows it. One whose signature does not check holds nothing and is left
    /// out, but for one by a key that the cloud does not list, which is
    /// given with that key's fingerprint and no root, so no store's tree is
    /// its; whether one is of the store's own tree the asker answers.
    pub fn heads(&self, place: &Place) -> SeamResult<Vec<HeldHead>> {
        let host = match &self.host {
            Some(host) if place.drive == LOCAL => host.clone(),
            _ => place.host.clone(),
        };
        let reaching = self.ledger.heads().iter().filter(|head| {
            let of_host = place.drive != LOCAL || wrote(head) == Some(host.as_str());
            head.store == place.store
                && head.drive == place.drive
                && of_host
                && head.size >= place.number
        });
        let mut heads = Vec::new();
        for head in reaching {
            let (root, unlisted) = match self.checked(head)? {
                Checked::Counts => (Root::new(&head.root), None),
                Checked::Unlisted(key) => (Root::new(""), Some(key)),
                Checked::Nothing => continue,
            };
            heads.push(HeldHead {
                entry: head.entry,
                size: head.size,
                root,
                unlisted,
            });
        }
        Ok(heads)
    }

    /// Whether `head`'s checkpoint is a signed note of its store's origin,
    /// its size and its root, signed by a key that signs that store's
    /// heads: for a head that names a host, a key that the ledger holds for
    /// the host at the head's entry, registered before it and not revoked
    /// before it; and for an hourly one, which the store's object wrote, a
    /// key that the cloud lists, where no head by a later one stands before
    /// it. An hourly one is unreadable where the list was not read.
    fn checked(&self, head: &StoreHead) -> SeamResult<Checked> {
        let Some(host) = wrote(head) else {
            return self.checked_hourly(head);
        };
        let standing = self
            .ledger
            .keys(&Principal::Host(host.to_string()), At::Entry(head.entry))
            .map_err(|behind| self.unreadable(behind.to_string()))?;
        let keys: Vec<HeadKey> = standing
            .value
            .iter()
            .filter_map(|standing| {
                let line = standing.key.to_openssh().ok()?;
                head_key(&line).ok()
            })
            .collect();
        let origin = origin(&head.store, &head.drive, host);
        let signed = read_head(&head.checkpoint, &origin, &keys).signed.is_ok();
        Ok(match signed && states_its_tree(head, &origin) {
            true => Checked::Counts,
            false => Checked::Nothing,
        })
    }

    /// [`Read::checked`] of an hourly head of timber's store.
    fn checked_hourly(&self, head: &StoreHead) -> SeamResult<Checked> {
        let keys = self.clouds.as_ref().map_err(|why| {
            self.unreadable(format!(
                "the keys that sign the cloud's heads, one of which signs its head at entry {}, were not read: {why}",
                head.entry
            ))
        })?;
        let store = format!("{}_{}", head.store, head.drive);
        let origin = self.origins.origin(TIMBER_STORE, &store);
        if !states_its_tree(head, &origin) {
            return Ok(Checked::Nothing);
        }
        let Some(by) = keys.signer(&head.checkpoint, &origin) else {
            let unlisted = keys.unlisted(&head.checkpoint, &origin);
            return Ok(unlisted.map_or(Checked::Nothing, Checked::Unlisted));
        };
        let ended = self.ended.get_or_init(|| self.ended_by(keys))[by];
        Ok(match ended.is_none_or(|later| head.entry < later) {
            true => Checked::Counts,
            false => Checked::Nothing,
        })
    }

    /// For each of `keys`, the entry of the ledger's first hourly head, of
    /// any store, that a later one of them signed.
    fn ended_by(&self, keys: &CloudKeys) -> Vec<Option<u64>> {
        let mut ended = vec![None; keys.len()];
        // The place of the latest key met, the earliest before any head.
        let mut latest = keys.len() - 1;
        for head in self.ledger.heads() {
            if latest == 0 {
                break;
            }
            if wrote(head).is_some() {
                continue;
            }
            let Some(origin) = self.hourly_origin(head) else {
                continue;
            };
            let by = keys.signer(&head.checkpoint, origin);
            if let Some(by) = by.filter(|by| *by < latest && states_its_tree(head, origin)) {
                ended[by + 1..=latest].fill(Some(head.entry));
                latest = by;
            }
        }
        ended
    }

    /// The origin that `head`'s checkpoint names, where it is one of the
    /// head's own store: `<domain>/<class>/<store id>`, whose class is the
    /// store's object's, of whichever tool.
    fn hourly_origin<'a>(&self, head: &'a StoreHead) -> Option<&'a str> {
        let named = head.checkpoint.lines().next()?;
        let class = named
            .strip_prefix(self.origins.domain())?
            .strip_prefix('/')?
            .strip_suffix(&format!("/{}_{}", head.store, head.drive))?;
        (!class.is_empty() && !class.contains('/')).then_some(named)
    }

    /// How an act that `line` signed as the principal whose id is
    /// `principal` stands, `head` the entry of the first head of its store's
    /// own tree that holds it: for good there where the key was registered
    /// before it and not revoked before it; and with no head, by the key's
    /// holder at the last one. An act that counts for good, and one whose
    /// key is revoked, rest on entries before any stop of the read, and
    /// every other answer is unreadable where the read stopped.
    pub fn standing(
        &self,
        line: &KeyLine,
        principal: &Digest,
        head: Option<u64>,
    ) -> SeamResult<Standing> {
        let answer = self.held(&self.key(line)?)?;
        let Some(held) = answer.value else {
            return self.settled(Standing::NeverHeld, answer.stale);
        };
        if self.id(&held)? != *principal {
            return Ok(Standing::NeverHeld);
        }
        match stood(held.registered, held.revoked, head) {
            Standing::Waits => self.settled(Standing::Waits, answer.stale),
            settled => Ok(settled),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use timber_fakes::all_own;
    use timber_seams::keys::first_own;
    use weir_resident::kit::cloud::{HOST, OTHER_SEED, SEED};

    use super::*;
    use crate::profiles::keys::clouds::tests::list;
    use crate::profiles::keys::stand_in::{
        act, dana, key_of, member, runtime, Log, Scene, ACCOUNT, ANOTHER, CASEY, DRIVE,
    };

    /// An unreadable answer's source and words.
    fn unread<T: std::fmt::Debug>(answer: SeamResult<T>) -> (String, String) {
        match answer {
            Err(SeamError::Unreadable(u)) => (u.source.profile, u.said.unwrap_or_default()),
            other => panic!("answered {other:?}"),
        }
    }

    /// How the act at `place` that `line` signed as `principal` stands in
    /// `read`, each head that reaches it of its store's own tree, the first
    /// that holds it told as the host's keys tell it, so one by an unlisted
    /// key holds nothing.
    fn standing(
        read: &Read,
        line: &KeyLine,
        principal: &Digest,
        place: Option<&Place>,
    ) -> SeamResult<Standing> {
        let head = match place {
            Some(place) => first_own(&read.heads(place)?, &all_own)?,
            None => None,
        };
        read.standing(line, principal, head.map(|head| head.entry))
    }

    /// A copy lies in `ledger/<account>/` of the state folder, and one that
    /// `stores/` of that folder holds is moved there whole, with the last
    /// head that it took (account-ledger-copy: A copy in the state folder's
    /// stores is moved once).
    #[test]
    fn a_copy_lies_in_its_accounts_folder_and_an_older_one_is_moved_there() {
        runtime().block_on(async {
            let mut log = Log::new();
            log.first_key(CASEY, &member());
            let scene = Scene::over(&log).await;
            let id = store_id(ACCOUNT);
            let new = |state: &Path| state.join("ledger").join(ACCOUNT).join("stores").join(&id);
            let old = |state: &Path| state.join("stores").join(&id);
            assert_eq!(scene.copy.store().folder(), new(scene.state()));
            let size = scene.copy.read().await.unwrap().size();
            let scene = scene
                .again(|state| {
                    std::fs::create_dir_all(state.join("stores")).unwrap();
                    std::fs::rename(new(state), old(state)).unwrap();
                })
                .await;
            assert_eq!(scene.copy.store().folder(), new(scene.state()));
            assert!(!old(scene.state()).exists(), "the copy was not moved");
            assert_eq!(scene.copy.read().await.unwrap().size(), size);
            scene.end().await;
        });
    }

    /// An act by a key registered at entry 2 and revoked at entry 5: a head
    /// between the two holds it for good, and with one after them, or none, the
    /// revocation counts. The entries are given here, since a revocation in an
    /// account's ledger is signed with a touch, which no key of a test marks
    /// (no-gate-task-signs-with-a-persons-key).
    #[test]
    fn an_act_stands_by_its_heads_place_beside_its_keys_two_entries() {
        for (head, standing) in [
            (Some(1), Standing::NeverHeld),
            (Some(2), Standing::NeverHeld),
            (Some(4), Standing::ForGood { entry: 4 }),
            (Some(6), Standing::Revoked { entry: 5 }),
            (None, Standing::Revoked { entry: 5 }),
        ] {
            assert_eq!(stood(2, Some(5), head), standing, "{head:?}");
        }
        assert_eq!(stood(2, None, Some(6)), Standing::ForGood { entry: 6 });
        assert_eq!(stood(2, None, None), Standing::Waits);
    }

    /// `casey`'s key at entry 1 and another host's at entry 2, with a head of
    /// the drive's store at size 41 after them: each answer of weir's is the
    /// seam's (seam-contracts: holder answers who holds a key, standing
    /// answers how an act stands).
    #[test]
    fn each_answer_of_weirs_reader_is_the_seams() {
        runtime().block_on(async {
            let mut log = Log::new();
            assert_eq!(log.first_key(CASEY, &member()), 1);
            log.host_key(ANOTHER);
            log.host_key(HOST);
            let head = log.head(41);
            let scene = Scene::over(&log).await;
            let read = scene.copy.read().await.unwrap();
            assert_eq!(read.domain(), Some(log.domain().as_str()));
            let id = |entry| Digest::parse(&log.digest(entry)).unwrap();
            assert_eq!(
                read.holder(&member().line()),
                Ok(Holder::Held {
                    principal: id(1),
                    kind: PrincipalKind::Member,
                    registered: 1,
                    revoked: None,
                })
            );
            assert_eq!(
                read.holder(&key_of(ANOTHER).line()),
                Ok(Holder::Held {
                    principal: id(2),
                    kind: PrincipalKind::Host,
                    registered: 2,
                    revoked: None,
                })
            );
            let stranger = timber_fakes::SoftKey::new(timber_fakes::SoftType::Plain, 109);
            assert_eq!(read.holder(&stranger.line()), Ok(Holder::Never));
            let caseys = |place: Option<&Place>| standing(&read, &member().line(), &id(1), place);
            let anothers =
                |place: Option<&Place>| standing(&read, &key_of(ANOTHER).line(), &id(2), place);
            let for_good = Ok(Standing::ForGood { entry: head });
            assert_eq!(caseys(Some(&act(41))), for_good);
            assert_eq!(caseys(Some(&act(42))), Ok(Standing::Waits));
            assert_eq!(caseys(None), Ok(Standing::Waits));
            assert_eq!(anothers(Some(&act(41))), for_good);
            assert_eq!(anothers(Some(&act(42))), Ok(Standing::Waits));
            assert_eq!(
                standing(&read, &member().line(), &id(2), Some(&act(41))),
                Ok(Standing::NeverHeld)
            );
            assert_eq!(
                standing(&read, &stranger.line(), &id(1), None),
                Ok(Standing::NeverHeld)
            );
            scene.end().await;
        });
    }

    /// How `casey`'s act at 5 stands in `log`, which opens with their key, as
    /// the host's copy of it reads.
    async fn caseys_act(log: &Log) -> SeamResult<Standing> {
        let scene = Scene::over(log).await;
        let id = Digest::parse(&log.digest(1)).unwrap();
        let read = scene.copy.read().await.unwrap();
        let stood = standing(&read, &member().line(), &id, Some(&act(5)));
        scene.end().await;
        stood
    }

    /// store-heads: A head that was not checked holds nothing. The ledger
    /// takes a head as the host gives it, so it holds an act only where a key
    /// that the ledger holds for that host there signed it.
    #[test]
    fn a_hosts_head_holds_an_act_only_by_a_key_the_ledger_holds_for_it_there() {
        let key = key_of(HOST);
        let cases: [(&str, &dyn Fn(&mut Log) -> Option<u64>); 5] = [
            ("the host's own key", &|log| {
                log.host_key(HOST);
                Some(log.head_signed(DRIVE, HOST, 5, &key))
            }),
            ("no key of the host", &|log| {
                log.head_signed(DRIVE, HOST, 5, &key);
                None
            }),
            ("another host's key", &|log| {
                log.host_key(HOST);
                log.host_key(ANOTHER);
                log.head_signed(DRIVE, HOST, 5, &key_of(ANOTHER));
                None
            }),
            ("a key registered after the head", &|log| {
                log.head_signed(DRIVE, HOST, 5, &key);
                log.host_key(HOST);
                None
            }),
            ("a later head that checks", &|log| {
                log.host_key(HOST);
                log.head_signed(DRIVE, HOST, 5, &key_of(ANOTHER));
                Some(log.head_signed(DRIVE, HOST, 6, &key))
            }),
        ];
        runtime().block_on(async {
            for (by, written) in cases {
                let mut log = Log::new();
                log.first_key(CASEY, &member());
                let stands = match written(&mut log) {
                    Some(entry) => Standing::ForGood { entry },
                    None => Standing::Waits,
                };
                assert_eq!(caseys_act(&log).await, Ok(stands), "signed by {by}");
            }
        });
    }

    /// account-ledger-copy: The hourly head of a store's object, which no
    /// host signs, holds an act by a key that the cloud lists alone: here by
    /// the one key of a list of one line.
    #[test]
    fn an_hourly_head_holds_an_act_only_by_the_key_of_the_clouds_heads() {
        runtime().block_on(async {
            for (seed, checks) in [(SEED, true), (OTHER_SEED, false)] {
                let mut log = Log::new();
                log.first_key(CASEY, &member());
                let entry = log.hourly_head(5, seed);
                let stands = match checks {
                    true => Standing::ForGood { entry },
                    false => Standing::Waits,
                };
                assert_eq!(caseys_act(&log).await, Ok(stands));
            }
        });
    }

    /// `casey`'s act at `number`, asked of the ledger that `written` writes
    /// after their key, where the cloud lists the keys of `seeds`, the current
    /// one first: the heads that reach it, each by its entry and the
    /// fingerprint of its unlisted key.
    async fn reaching(
        seeds: &[[u8; 32]],
        written: impl FnOnce(&mut Log),
        number: u64,
    ) -> Vec<(u64, Option<String>)> {
        let mut log = Log::new();
        log.first_key(CASEY, &member());
        written(&mut log);
        let scene = Scene::over(&log).await;
        let mut read = scene.copy.read().await.unwrap();
        read.clouds = Ok(list(seeds));
        let heads = read.heads(&act(number)).unwrap();
        scene.end().await;
        heads
            .into_iter()
            .map(|head| (head.entry, head.unlisted))
            .collect()
    }

    /// account-ledger-copy: Heads by an earlier key and then by the current
    /// one, and A head by an earlier key after one by a later. `SEED` is the
    /// earlier key.
    #[test]
    fn an_earlier_key_counts_until_a_head_by_a_later_one_stands() {
        const THIRD: [u8; 32] = [13; 32];
        runtime().block_on(async {
            let in_order = |log: &mut Log| {
                log.hourly_head(5, SEED);
                log.hourly_head(6, SEED);
                log.hourly_head(7, OTHER_SEED);
            };
            let all = [(2, None), (3, None), (4, None)];
            assert_eq!(reaching(&[OTHER_SEED, SEED], in_order, 5).await, all);
            let after = |log: &mut Log| {
                log.hourly_head(5, SEED);
                log.hourly_head(6, OTHER_SEED);
                log.hourly_head(9, SEED);
                log.hourly_head(8, OTHER_SEED);
            };
            assert_eq!(
                reaching(&[OTHER_SEED, SEED], after, 5).await,
                [(2, None), (3, None), (5, None)]
            );
            assert_eq!(reaching(&[OTHER_SEED, SEED], after, 9).await, []);
            // A head by the second of three keys ends the third alone.
            let three = |log: &mut Log| {
                log.hourly_head(5, SEED);
                log.hourly_head(6, OTHER_SEED);
                log.hourly_head(7, SEED);
                log.hourly_head(8, OTHER_SEED);
                log.hourly_head(9, THIRD);
                log.hourly_head(10, OTHER_SEED);
            };
            assert_eq!(
                reaching(&[THIRD, OTHER_SEED, SEED], three, 5).await,
                [(2, None), (3, None), (5, None), (6, None)]
            );
        });
    }

    /// account-ledger-copy: A later key's head of another store ends an
    /// earlier key for every store of the ledger.
    #[test]
    fn a_later_keys_head_of_any_store_ends_an_earlier_key() {
        runtime().block_on(async {
            let written = |log: &mut Log| {
                log.hourly_head(5, SEED);
                log.hourly_head_of("FlumeStore", "flume", 3, OTHER_SEED);
                log.hourly_head(6, SEED);
            };
            assert_eq!(reaching(&[OTHER_SEED, SEED], written, 5).await, [(2, None)]);
        });
    }

    /// account-ledger-copy: A head by a key that the list does not hold. It
    /// ends no key, and is named by its key's fingerprint with no root.
    #[test]
    fn a_head_by_an_unlisted_key_is_named_by_its_fingerprint() {
        runtime().block_on(async {
            let written = |log: &mut Log| {
                log.hourly_head(5, OTHER_SEED);
                log.hourly_head(6, SEED);
            };
            let heads = reaching(&[SEED], written, 5).await;
            let [(2, Some(key)), (3, None)] = heads.as_slice() else {
                panic!("answered {heads:?}");
            };
            assert_eq!(key.len(), 8, "{key}");
        });
    }

    /// account-ledger-copy: The keys of the cloud's heads, once read, serve while
    /// the cloud is out of reach; a copy that has read none answers an act
    /// that such a head reaches as unreadable, and never as one that waits.
    #[test]
    fn an_hourly_head_is_unreadable_where_the_key_of_the_clouds_heads_was_not_read() {
        runtime().block_on(async {
            let mut log = Log::new();
            log.first_key(CASEY, &member());
            let entry = log.hourly_head(5, SEED);
            let id = Digest::parse(&log.digest(1)).unwrap();
            let line = member().line();
            let scene = Scene::over(&log).await;
            scene.copy.read().await.unwrap();
            scene.cloud.answer_key(Some(404));
            let read = scene.copy.read().await.unwrap();
            assert_eq!(
                standing(&read, &line, &id, Some(&act(5))),
                Ok(Standing::ForGood { entry })
            );
            let scene = scene.again(|_| {}).await;
            let read = scene.copy.read().await.unwrap();
            let (named, said) = unread(standing(&read, &line, &id, Some(&act(5))));
            assert_eq!(named, scene.id());
            assert!(said.contains(&format!("entry {entry}")), "{said}");
            assert_eq!(
                standing(&read, &line, &id, Some(&act(6))),
                Ok(Standing::Waits)
            );
            scene.end().await;
        });
    }

    /// An act of the host's own store, in the drive `local`, is counted by
    /// a head that this host wrote, as the account names it.
    #[test]
    fn an_act_of_the_hosts_own_store_is_counted_by_this_hosts_heads() {
        runtime().block_on(async {
            let mut log = Log::new();
            log.first_key(CASEY, &member());
            log.host_key(HOST);
            log.host_key(ANOTHER);
            log.head_of(LOCAL, ANOTHER, 9);
            let mine = log.head_of(LOCAL, HOST, 7);
            let scene = Scene::over(&log).await;
            let read = scene.copy.read().await.unwrap();
            let id = Digest::parse(&log.digest(1)).unwrap();
            let own = Place {
                drive: LOCAL.into(),
                host: LOCAL.into(),
                ..act(7)
            };
            assert_eq!(
                standing(&read, &member().line(), &id, Some(&own)),
                Ok(Standing::ForGood { entry: mine })
            );
            scene.end().await;
        });
    }

    /// account-ledger-copy: A revocation reaches the next command, and One
    /// read for a command, both by a key registered, which a test can write.
    #[test]
    fn a_read_answers_under_its_one_head_and_the_next_takes_the_newest() {
        runtime().block_on(async {
            let mut log = Log::new();
            log.first_key(CASEY, &member());
            let line = key_of(ANOTHER).line();
            let scene = Scene::over(&log).await;
            let first = scene.copy.read().await.unwrap();
            let registered = log.host_key(ANOTHER);
            scene.write(&log.from(registered));
            assert_eq!(first.holder(&line), Ok(Holder::Never));
            let next = scene.copy.read().await.unwrap();
            assert_eq!((first.size(), next.size()), (1, 2));
            assert_eq!(first.holder(&line), Ok(Holder::Never));
            assert_eq!(
                next.holder(&line),
                Ok(Holder::Held {
                    principal: Digest::parse(&log.digest(registered)).unwrap(),
                    kind: PrincipalKind::Host,
                    registered,
                    revoked: None,
                })
            );
            scene.end().await;
        });
    }

    /// account-ledger-copy: The cloud cannot be reached.
    #[test]
    fn a_take_that_reaches_no_cloud_leaves_the_last_head_in_use() {
        runtime().block_on(async {
            let mut log = Log::new();
            log.first_key(CASEY, &member());
            let scene = Scene::over(&log).await;
            assert_eq!(scene.copy.read().await.unwrap().size(), 1);
            let revoked = log.revoke(CASEY, &member(), &member());
            scene.write(&log.from(revoked));
            scene.cloud.answer_key(Some(404));
            let read = scene.copy.read().await.unwrap();
            assert_eq!(read.size(), 1);
            assert!(matches!(
                read.holder(&member().line()),
                Ok(Holder::Held { revoked: None, .. })
            ));
            scene.end().await;
        });
    }

    /// account-ledger-copy: A rewritten ledger; and the refusal stands
    /// through a take that reaches no cloud, until a take takes a head.
    #[test]
    fn a_head_that_does_not_extend_the_last_is_unreadable_until_one_is_taken() {
        runtime().block_on(async {
            let mut log = Log::new();
            log.first_key(CASEY, &member());
            let scene = Scene::over(&log).await;
            scene.copy.read().await.unwrap();
            let next = log.head(3);
            scene.write(&log.from(next));
            scene.cloud.change_event(Some(1));
            let (named, said) = unread(scene.copy.read().await.map(|_| ()));
            assert_eq!(named, scene.id());
            assert!(said.contains("refused the head at size 2"), "{said}");
            assert!(said.contains(&scene.id()), "{said}");
            scene.cloud.answer_key(Some(404));
            let (_, still) = unread(scene.copy.read().await.map(|_| ()));
            assert_eq!(still, said);
            scene.cloud.answer_key(None);
            scene.cloud.change_event(None);
            assert_eq!(scene.copy.read().await.unwrap().size(), 2);
            scene.end().await;
        });
    }

    /// account-ledger-copy: A first opening with no cloud; and a cloud
    /// that keeps no snapshot of the ledger.
    #[test]
    fn a_copy_that_has_taken_no_head_is_unreadable_saying_why() {
        runtime().block_on(async {
            let mut log = Log::new();
            log.first_key(CASEY, &member());
            let scene = Scene::over(&log).await;
            scene.cloud.answer_key(Some(404));
            let (named, said) = unread(scene.copy.read().await.map(|_| ()));
            assert_eq!(named, scene.id());
            assert!(said.contains("it has taken no head"), "{said}");
            assert!(said.contains("404"), "{said}");
            scene.cloud.answer_key(None);
            scene.cloud.keep_no_snapshot();
            let (_, said) = unread(scene.copy.read().await.map(|_| ()));
            assert!(said.contains("keeps no snapshot"), "{said}");
            scene.end().await;
        });
    }

    /// account-ledger-copy: An event whose check fails.
    #[test]
    fn a_key_event_whose_signature_does_not_verify_is_unreadable_naming_it() {
        runtime().block_on(async {
            let mut log = Log::new();
            log.first_key(CASEY, &member());
            let wrong = log.revoke(CASEY, &member(), &dana());
            let scene = Scene::over(&log).await;
            let (named, said) = unread(scene.copy.read().await.map(|_| ()));
            assert_eq!(named, scene.id());
            assert!(said.contains(&format!("entry `{wrong}`")), "{said}");
            assert!(said.contains("v1.MemberKeyRevoked"), "{said}");
            scene.end().await;
        });
    }

    /// account-ledger-copy: A revocation could follow the unknown event,
    /// and An act settled before the unknown event. The event's version is
    /// one that no published set of the ledger holds, so no later weir knows
    /// it.
    #[test]
    fn past_an_event_weir_does_not_know_only_a_settled_answer_stands() {
        runtime().block_on(async {
            let mut log = Log::new();
            log.first_key(CASEY, &member());
            log.host_key(HOST);
            let head = log.head(41);
            let unknown = log.push(
                "v9.NoteWritten",
                json!({"note": "n-1", "at": "2026-12-14T12:00:00Z"}),
            );
            let scene = Scene::over(&log).await;
            let read = scene.copy.read().await.unwrap();
            let id = |entry| Digest::parse(&log.digest(entry)).unwrap();
            let caseys = |place: Option<&Place>| standing(&read, &member().line(), &id(1), place);
            assert_eq!(
                caseys(Some(&act(41))),
                Ok(Standing::ForGood { entry: head })
            );
            assert!(matches!(
                read.holder(&member().line()),
                Ok(Holder::Held { registered: 1, .. })
            ));
            let stranger = timber_fakes::SoftKey::new(timber_fakes::SoftType::Plain, 109);
            for unsettled in [
                unread(caseys(Some(&act(42)))),
                unread(caseys(None)),
                unread(read.holder(&stranger.line())),
                unread(standing(&read, &stranger.line(), &id(1), Some(&act(42)))),
            ] {
                let (named, said) = unsettled;
                assert_eq!(named, scene.id());
                assert!(said.contains(&format!("entry {unknown}")), "{said}");
                assert!(said.contains("v9.NoteWritten"), "{said}");
            }
            scene.end().await;
        });
    }
}
