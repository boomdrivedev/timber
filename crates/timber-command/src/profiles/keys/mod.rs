//! The keys of the host's ledgers: the profile of
//! [`LedgerKeys`](timber_seams::keys::LedgerKeys) over the store
//! `ledger_local`, the host's own trust domain, and the copy of each
//! account's ledger that a `host.toml` attaches
//! (each-account-has-one-ledger-of-its-keys-and-its-stores-heads). A domain
//! is found by its digest: `ledger_local` where its first entry is that
//! digest, else an attached account's copy, the account that names the
//! command's drive first.
//!
//! `ledger_local` is read once and let go, its keys and its stores' heads
//! folded by the core's one reading of it ([`timber_core::domain`]). An
//! account's copy is read by the serving process, which alone syncs it, and
//! which a command starts where none answers; a command never opens a copy,
//! since one that syncs with nothing holds nothing. A CI job has neither
//! copy nor serving process, so there an account's domain is unreadable.
//!
//! Each ledger is read at a command's first ask of a key and at no other
//! time, so a command that checks no person's signature opens none, and
//! every ask is answered from that read until the command lets its store
//! go ([`HostKeys::let_go`]).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::de::DeserializeOwned;
use timber_core::domain::{self, Domain};
use timber_seams::domain::KeyLine;
use timber_seams::keys::{first_own, HeldHead, Holder, LedgerKeys, OwnTree, Place, Standing};
use timber_seams::{Digest, RepositoryName, Seam, SeamError, SeamResult, Source};
use weir_resident::store::DriveId;

use super::domain::open::STORE_ID;
use super::domain::LocalLedger;
use super::drive_store::drive::client::{LetGo, Starter};
use super::drive_store::drive::open::{Accounts, Attaching};
use super::drive_store::drive::protocol::{AskKeys, AskedKeys};
use super::drive_store::drive::reach::{Asking, Put, Reaching};

pub mod account;
mod clouds;

#[cfg(test)]
mod conformance;
#[cfg(test)]
pub(crate) mod stand_in;
#[cfg(test)]
mod tests;

/// The profile's name, the source of an answer that no one ledger gives.
pub const LEDGERS: &str = "ledgers";

/// Why a host that no account attaches holds no copy of a domain's ledger.
const NO_ACCOUNT: &str =
    "this host holds no copy of it: no host.toml attaches the host to an account";

/// Why a CI job holds no copy of an account's ledger.
const IN_A_JOB: &str = "a CI job holds no copy of an account's ledger";

/// The source that an answer of no one ledger names.
fn source() -> Source {
    Source::new(Seam::Domain, LEDGERS)
}

/// The domain `domain` held by no ledger of this host, with why: unreadable
/// naming it, and never an absence or a ledger that holds no key.
fn unheld(domain: &Digest, why: impl Into<String>) -> SeamError {
    SeamError::unreadable(
        &source(),
        format!("the ledger of the domain {domain}"),
        Some(why.into()),
    )
}

/// Why this host holds no copy of a domain's ledger, `held` saying what each
/// account's ledger is of.
pub(crate) fn no_copy(held: &[String]) -> String {
    if held.is_empty() {
        NO_ACCOUNT.to_string()
    } else {
        format!("this host holds no copy of it: {}", held.join(", "))
    }
}

/// The domain `domain` that none of the accounts attaching the host has a
/// ledger of: `held` says what each account's ledger is of, and `unread`
/// names each `host.toml` that does not read.
pub(crate) fn of_no_account(domain: &Digest, held: &[String], unread: &[String]) -> SeamError {
    let mut why = no_copy(held);
    for host_toml in unread {
        why.push_str("; ");
        why.push_str(host_toml);
    }
    unheld(domain, why)
}

/// What a command has read of the ledgers: the host's own domain, none
/// where the host has none, with how many entries the command had appended
/// to its ledger then, so a head that the command writes is read; and the connection whose one read answers for
/// each account.
#[derive(Default)]
struct Kept {
    local: Option<(u64, Option<Arc<Domain>>)>,
    asking: Option<Asking>,
}

/// The keys of the host's ledgers, read for one command. Its clones share
/// its reads.
#[derive(Clone)]
pub struct HostKeys {
    drive: DriveId,
    local: LocalLedger,
    accounts: Option<PathBuf>,
    job: bool,
    repository: SeamResult<RepositoryName>,
    reaching: Reaching,
    kept: Arc<Mutex<Kept>>,
}

impl HostKeys {
    /// The keys of the ledgers in timber's state folder `state`, for a
    /// command of `drive`: `local`, the host's own ledger, and the copy of
    /// each account of the accounts folder `accounts`, asked of the serving
    /// process that `start` starts, for `repository`, for which the command
    /// asks the process that follows an older one to lead each drive whose
    /// events wait. In a CI job, `job`, no account's copy is asked for.
    /// Nothing is opened or asked here.
    pub fn new(
        state: &Path,
        drive: &DriveId,
        local: LocalLedger,
        accounts: Option<&Path>,
        job: bool,
        repository: SeamResult<RepositoryName>,
        start: Starter,
    ) -> HostKeys {
        HostKeys {
            drive: drive.clone(),
            local,
            accounts: accounts.map(Path::to_path_buf),
            job,
            repository,
            reaching: Reaching::new(state, start),
            kept: Arc::default(),
        }
    }

    /// What lets go of the command's reads of the ledgers, so its next ask
    /// reads them again.
    pub fn let_go(&self) -> LetGo {
        let kept = Arc::clone(&self.kept);
        Arc::new(move || *kept.lock().unwrap_or_else(PoisonError::into_inner) = Kept::default())
    }

    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The host's own domain as its ledger gives it now, read again once the
    /// command appended to it, where it is `domain`; none where it is
    /// another or the host has none.
    fn own_domain(&self, domain: &Digest) -> SeamResult<Option<Arc<Domain>>> {
        let mut kept = self.kept();
        let appended = self.local.appended();
        if kept.local.as_ref().is_none_or(|(at, _)| *at != appended) {
            let entries = self.local.entries_once()?.unwrap_or_default();
            kept.local = Some((appended, domain::read(&entries)?.map(Arc::new)));
        }
        let local = kept.local.as_ref().and_then(|(_, local)| local.as_ref());
        Ok(local.filter(|local| local.digest == *domain).cloned())
    }

    /// `ask` answered by the serving process, of a domain that is not the
    /// host's own, which the words of a domain held nowhere name too.
    fn ask_account<T: DeserializeOwned>(&self, ask: AskKeys) -> SeamResult<T> {
        let mut kept = self.kept();
        let local = kept.local.as_ref().and_then(|(_, local)| local.as_ref());
        let also = local.map(|local| format!("{STORE_ID} is of the domain {}", local.digest));
        self.account(&mut kept.asking, ask)
            .map_err(|not| match (not, also) {
                (SeamError::Unreadable(mut none), Some(also)) if none.source == source() => {
                    none.said = Some(match none.said {
                        Some(said) => format!("{said}; {also}"),
                        None => also,
                    });
                    SeamError::Unreadable(none)
                }
                (not, _) => not,
            })
    }

    /// `ask` answered by the serving process from an account's copy, over
    /// the command's one connection, made at its first such ask. Where the
    /// process ends and did not take the ask, it is sent once more to the
    /// process that follows, which reads the ledgers again
    /// (an-older-client-never-ends-a-newer-resident).
    fn account<T: DeserializeOwned>(
        &self,
        asking: &mut Option<Asking>,
        ask: AskKeys,
    ) -> SeamResult<T> {
        let domain = ask.domain().clone();
        if self.job {
            return Err(unheld(&domain, IN_A_JOB));
        }
        if asking.is_none() {
            let attaching = self.attaching();
            if attaching.accounts.is_empty() {
                return Err(of_no_account(&domain, &[], &attaching.unread));
            }
        }
        let line = serde_json::to_string(&AskedKeys {
            drive: self.drive.as_str().to_string(),
            keys: ask,
        })
        .expect("an ask is plain data");
        for _ in 0..2 {
            let connection = match asking.take() {
                Some(connection) => connection,
                None => self
                    .serving()
                    .map_err(|not| unheld(&domain, not.to_string()))?,
            };
            match asking.insert(connection).put(&line, None) {
                Put::Answered(answer) => {
                    return serde_json::from_value(answer.answer?)
                        .map_err(|error| unheld(&domain, error.to_string()))
                }
                Put::Lost(said) => {
                    *asking = None;
                    return Err(unheld(&domain, self.reaching.unread(said).to_string()));
                }
                Put::Unread { why, .. } => {
                    *asking = None;
                    return Err(unheld(&domain, self.reaching.unread(why).to_string()));
                }
                Put::NotTaken => *asking = None,
            }
        }
        Err(unheld(
            &domain,
            "each serving process that answered ended before it took the ask",
        ))
    }

    /// The accounts whose `host.toml` attaches the host, the one of the
    /// command's drive first, and each `host.toml` that does not read.
    fn attaching(&self) -> Attaching {
        self.accounts
            .as_deref()
            .map(|folder| Accounts::at(folder).attaching(&self.drive))
            .unwrap_or_default()
    }

    /// The serving process, started where none answers.
    fn serving(&self) -> SeamResult<Asking> {
        let repository = self.repository.clone()?;
        match self.reaching.store(&repository)? {
            Some(asking) => Ok(asking),
            None => self.reaching.started(&repository),
        }
    }
}

impl LedgerKeys for HostKeys {
    /// A CI job holds no copy of an account's ledger, and nor does a host
    /// that no account attaches; one that is attached asks the serving
    /// process whose ledger each account's copy is. A `host.toml` that does
    /// not read may attach the host to the domain's account, so it is
    /// unreadable.
    fn unheld(&self, domain: &Digest) -> SeamResult<Option<String>> {
        if self.own_domain(domain)?.is_some() {
            return Ok(None);
        }
        if self.job {
            return Ok(Some(IN_A_JOB.into()));
        }
        let attaching = self.attaching();
        if !attaching.unread.is_empty() {
            return Err(of_no_account(domain, &[], &attaching.unread));
        }
        if attaching.accounts.is_empty() {
            return Ok(Some(NO_ACCOUNT.into()));
        }
        self.ask_account(AskKeys::Unheld {
            domain: domain.clone(),
        })
    }

    fn holder(&self, domain: &Digest, key: &KeyLine) -> SeamResult<Holder> {
        match self.own_domain(domain)? {
            Some(local) => Ok(local.holder(key)),
            None => self.ask_account(AskKeys::Holder {
                domain: domain.clone(),
                key: key.clone(),
            }),
        }
    }

    /// The host's own ledger answers whole. An account's is asked for the
    /// heads that reach the act, and then for its standing by the first of
    /// them that is of the store's own tree, since the store is the
    /// command's to ask.
    fn standing(
        &self,
        domain: &Digest,
        key: &KeyLine,
        principal: &Digest,
        place: Option<&Place>,
        own: &OwnTree,
    ) -> SeamResult<Standing> {
        if let Some(local) = self.own_domain(domain)? {
            return local.standing(key, principal, place, own);
        }
        let head = match place {
            Some(place) => {
                let heads: Vec<HeldHead> = self.ask_account(AskKeys::Heads {
                    domain: domain.clone(),
                    place: place.clone(),
                })?;
                first_own(&heads, own)?.map(|head| head.entry)
            }
            None => None,
        };
        self.ask_account(AskKeys::Standing {
            domain: domain.clone(),
            key: key.clone(),
            principal: principal.clone(),
            head,
        })
    }
}
