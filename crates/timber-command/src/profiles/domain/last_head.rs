//! The last head of the host's own ledger that timber read: the ledger's
//! domain, its size and its tree's root there, kept in timber's state folder,
//! in `ledger/host/last-head.json`, and never beside the ledger, where one
//! restore would put both back. No signature of a cloud says how many entries
//! a computer's own ledger holds, so a ledger that ends before its last head,
//! or gives another root there, is refused, naming what is missing and what
//! to do, and one that goes on from it is taken. A ledger that is not there at
//! all is judged by the same head, as one that ends before its first entry
//! (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation,
//! a-key-the-ledger-has-held-is-never-registered-in-it-again).
//!
//! Whether the entries go on from the last head is weir's reader's to say, by
//! its [`Known::Last`]
//! (a-capability-is-built-once-in-the-context-responsible-for-it). It reads
//! each signature again too, so it is asked only where the ledger's head is
//! not the one kept. What else it refuses of the entries, timber's own read
//! of them refuses.
//!
//! A head is kept only once every entry up to it is judged and taken: a
//! ledger with an entry that fails a check is refused by whoever reads it, and
//! the backup that brings it back ends before that entry, so the head kept
//! stays where the ledger was last whole.
//!
//! A computer that keeps no head, at its first start with this timber or with
//! its state folder emptied, has nothing to hold its ledger to: it says so
//! once, keeps the head that it finds, and goes on. Where nobody hears it, as
//! in a layout that the serving process serves, it keeps no head, so the next
//! read that someone hears says it. Where a file stands in the place of a
//! folder on the way to the head, none can lie there, so none is kept. A head
//! that does not read for any other reason is no head that is not there, and
//! refuses the ledger
//! (absent-refused-and-unreadable-are-three-answers).

use std::fs;
use std::io::ErrorKind::{NotADirectory, NotFound};
use std::path::Path;

use serde::{Deserialize, Serialize};
use timber_core::domain::ONCE_BACK;
use timber_verify::export::{leaf, Event, TreeHash};
use weir_ledger::{Known, Ledger, Unread};
use weir_resident::ledger_head::HeadAt;

use super::signing::written;
use crate::profiles::keys::account::words;

/// The version of the file's form.
const VERSION: u32 = 1;

/// The last head as its file holds it: the digest of the ledger's first
/// entry, its size and its tree's root there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Kept {
    version: u32,
    domain: String,
    size: u64,
    root: TreeHash,
}

/// The ledger in `ledger`, the folder that a backup puts back, and the file
/// `kept` of its last head.
#[derive(Clone, Copy, Debug)]
pub struct LastHead<'a> {
    pub kept: &'a Path,
    pub ledger: &'a Path,
}

impl LastHead<'_> {
    /// `events`, every entry of the ledger, whose head is `at`, held to the
    /// last head kept, and `at` kept as the last head from then on where each
    /// of them is `taken`, which is asked only of a head that is not kept yet.
    /// The words why the ledger is refused where it does not go on from there,
    /// or the file does not read; an entry that is not taken is the caller's to
    /// refuse. What a person is told and that refuses nothing goes to `say`:
    /// that no head was kept, after which `at` is kept only where someone
    /// heard it, or that `at` could not be kept.
    pub fn hold(
        &self,
        events: &[Event],
        at: &HeadAt,
        taken: &dyn Fn() -> bool,
        say: &dyn Fn(&str) -> bool,
    ) -> Result<(), String> {
        let last = self.read(true)?;
        match &last {
            Some(last) if last.size == at.size && last.root == at.root => return Ok(()),
            Some(last) => self.goes_on(last, events, true)?,
            None if events.is_empty() => return Ok(()),
            None => {}
        }
        if !taken() {
            return Ok(());
        }
        let heard = last.is_some()
            || say(&format!(
                "timber kept no word of how far this computer's ledger of keys went: it takes the {} that the ledger holds, keeps that in {}, and refuses the ledger from now on where one of them is missing; if you put the ledger back from a backup, {ONCE_BACK}",
                counted(at.size),
                self.kept.display()
            ));
        if heard {
            self.keep(events, at, say);
        }
        Ok(())
    }

    /// The ledger's store is not there: the words why it is refused where a
    /// head of it is kept, or the file does not read; nothing where no head is
    /// kept, as on a computer that never had a ledger.
    pub fn gone(&self) -> Result<(), String> {
        match self.read(false)? {
            Some(last) => self.goes_on(&last, &[], false),
            None => Ok(()),
        }
    }

    /// The ledger's store is not there, and a new ledger begins in its place:
    /// the words why it may not where the file does not read.
    pub fn may_begin(&self) -> Result<(), String> {
        self.read(false).map(drop)
    }

    /// The store took the first entry of a new ledger: where the head of an old
    /// one is still kept, `say` is told that the old one is gone, what follows
    /// and the way back.
    pub fn begun(&self, say: &dyn Fn(&str) -> bool) {
        if let Ok(Some(old)) = self.read(false) {
            say(&format!(
                "this computer's old ledger of keys, of {}, is gone, and a new one begins: nothing that was signed before counts in the new one, and each policy that pins the old domain, {}, has to pin the new one. To go back, put the old folder back at {}, in the place of the new one, and move {} away",
                counted(old.size),
                old.domain,
                self.ledger.display(),
                self.kept.display()
            ));
        }
    }

    /// Whether the head kept is at `size`: once [`LastHead::hold`] took a
    /// ledger of that size, whether its own head is the one kept.
    pub fn is_at(&self, size: u64) -> bool {
        matches!(self.read(true), Ok(Some(last)) if last.size == size)
    }

    /// `at`, the head of `events`, each of which was taken, kept as the last
    /// head, whatever was kept before. The ledger holds its entries whether the
    /// file is written or not, so one that cannot be is told to `say` and fails
    /// nothing.
    pub fn keep(&self, events: &[Event], at: &HeadAt, say: &dyn Fn(&str) -> bool) {
        let Some(first) = events.first() else {
            return;
        };
        let kept = Kept {
            version: VERSION,
            domain: format!("sha256:{}", leaf(first)),
            size: at.size,
            root: at.root,
        };
        let text = serde_json::to_vec_pretty(&kept).expect("a head is plain data");
        if let Err(error) = written(self.kept, &text) {
            say(&format!(
                "how far this computer's ledger of keys goes, {}, could not be kept in {}: {error}; until it is, timber does not notice where a later entry goes missing",
                counted(at.size),
                self.kept.display()
            ));
        }
    }

    /// The head that the file keeps; none where it is not there, or where a
    /// part of the path to it is a file, below which nothing lies. The words why
    /// it does not read otherwise, with the way on for a ledger that is `there`
    /// or is not.
    fn read(&self, there: bool) -> Result<Option<Kept>, String> {
        let unread = |why: String| {
            let way = if there {
                self.as_it_is()
            } else {
                format!(
                    "the ledger is not there either. Move {} away and put {} back from a backup; {ONCE_BACK}. {}",
                    self.kept.display(),
                    self.ledger.display(),
                    self.with_no_backup()
                )
            };
            format!(
                "{} keeps how far the ledger went, and it does not read: {why}; {way}",
                self.kept.display()
            )
        };
        let text = match fs::read(self.kept) {
            Ok(text) => text,
            Err(error) if matches!(error.kind(), NotFound | NotADirectory) => return Ok(None),
            Err(error) => return Err(unread(error.to_string())),
        };
        let kept: Kept =
            serde_json::from_slice(&text).map_err(|error| unread(error.to_string()))?;
        if kept.version != VERSION {
            return Err(unread(format!(
                "it is of version {}, and this timber reads {VERSION}",
                kept.version
            )));
        }
        Ok(Some(kept))
    }

    /// Whether `events` go on from `last`, as weir's reader judges it; the
    /// words of what is missing and what to do where they do not. The caller
    /// holds `events` to be a whole log from entry 1, each in its place, so
    /// weir comes to the last head before it refuses anything else. Whether the
    /// ledger's store is `there` chooses the words alone.
    fn goes_on(&self, last: &Kept, events: &[Event], there: bool) -> Result<(), String> {
        let known = Known::Last {
            domain: last.domain.clone(),
            head: HeadAt {
                size: last.size,
                root: last.root,
            },
        };
        let gone = match Ledger::read_entries(events.to_vec(), &known, &words()) {
            Err(Unread::AnotherDomain { found: None, .. }) => format!(
                "{}, and timber last read {} of it: {} missing",
                if there {
                    "its folder is there and holds no entry"
                } else {
                    "it is not there"
                },
                counted(last.size),
                run(1, last.size)
            ),
            Err(Unread::AnotherDomain {
                found: Some(found), ..
            }) => format!(
                "it is another ledger than the one that timber last read here: its first entry is {found}, and that one's was {}, with {}",
                last.domain,
                counted(last.size)
            ),
            Err(Unread::NotFromLast {
                size, root: None, ..
            }) => format!(
                "it ends at entry {size}, and timber last read {} of it: {} missing",
                counted(last.size),
                run(size + 1, last.size)
            ),
            Err(Unread::NotFromLast { root: Some(_), .. }) => format!(
                "one of its entries 1 to {} is not the one that timber last read there",
                last.size
            ),
            _ => return Ok(()),
        };
        let ledger = self.ledger.display();
        let way = if there {
            format!(
                "Put {ledger} back from a backup that holds every entry. With no such backup, {}",
                self.as_it_is()
            )
        } else {
            format!(
                "Put {ledger} back from a backup; {ONCE_BACK}. {}",
                self.with_no_backup()
            )
        };
        Err(format!(
            "{gone}; a key that was revoked there would count again. {way}"
        ))
    }

    /// What a person does where the ledger is not there and no backup holds it.
    fn with_no_backup(&self) -> String {
        format!(
            "With no backup, first take each key that you revoked out of the policy: without the old ledger, the policy alone says whether such a key counts. Then begin a new ledger: move {} away if any of it is there, and run timber init --key <file>. Or, on a computer that is to have no ledger, move {} away",
            self.ledger.display(),
            self.kept.display()
        )
    }

    /// How a person has timber take the ledger that is there.
    fn as_it_is(&self) -> String {
        format!(
            "move {} away, and timber takes the ledger as it is; {ONCE_BACK}",
            self.kept.display()
        )
    }
}

/// `count` entries, as a person reads it.
fn counted(count: u64) -> String {
    match count {
        1 => "1 entry".into(),
        n => format!("{n} entries"),
    }
}

/// The entries from `first` to `last` as the subject of what they are.
fn run(first: u64, last: u64) -> String {
    if first == last {
        format!("entry {last} is")
    } else {
        format!("entries {first} to {last} are")
    }
}
