//! The trust domain ledger's group over the store `ledger_local`, opened
//! alone in a state folder of each scenario's own; the ledger cut off by
//! a second opening that holds the store past the wait
//! (each-principals-key-events-form-their-own-chain).

use std::cell::RefCell;
use std::time::Duration;

use tempfile::TempDir;
use timber_conformance::seams::domain::{self, DomainRig};
use timber_conformance::{run, Rig};
use timber_seams::domain::Ledger;
use timber_seams::SeamError;

use super::local::LocalLedger;
use super::open::STORE_ID;
use crate::profiles::drive_store::drive::open::folders;

/// How long the rig's ledgers wait for a store another opening holds.
const WAIT: Duration = Duration::from_secs(1);

/// The store `ledger_local` of a state folder of the rig's own, and the
/// opening that holds it once the rig cuts the ledger off. The ledgers
/// drop before the folder.
struct LocalRig {
    ledger: LocalLedger,
    holder: RefCell<Option<LocalLedger>>,
    state: TempDir,
}

impl LocalRig {
    fn new() -> LocalRig {
        let state = TempDir::new().unwrap();
        LocalRig {
            ledger: LocalLedger::at(&folders(state.path())).waiting(WAIT),
            holder: RefCell::new(None),
            state,
        }
    }
}

impl Rig for LocalRig {
    fn profile(&self) -> String {
        STORE_ID.into()
    }
}

impl DomainRig for LocalRig {
    fn ledger(&self) -> &dyn Ledger {
        &self.ledger
    }

    /// A second opening holds the store, and the words a ledger that waits
    /// for it past the wait answers with, as a probe of the same wait reads
    /// them.
    fn unreachable(&self) -> String {
        let holder = LocalLedger::at(&folders(self.state.path()));
        // A read opens a store that is there, and makes none that is not.
        std::fs::create_dir_all(holder.folder().expect("the folder is placed"))
            .expect("the store's folder made");
        holder.entries().expect("the holder opens the store");
        *self.holder.borrow_mut() = Some(holder);
        let probe = LocalLedger::at(&folders(self.state.path())).waiting(WAIT);
        match probe.entries() {
            Err(SeamError::Unreadable(unreadable)) => unreadable.said.unwrap_or_default(),
            other => panic!("a held store answered {other:?}"),
        }
    }
}

#[test]
fn the_ledgers_group_over_ledger_local() {
    let report = run(domain::GROUP, &domain::scenarios(), &|| {
        Box::new(LocalRig::new())
    });
    assert_eq!(report.profile, STORE_ID);
    assert_eq!(report.not_applicable, [], "{report}");
    report.assert();
}
