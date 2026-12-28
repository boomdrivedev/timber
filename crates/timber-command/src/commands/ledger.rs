//! `timber ledger stores [--json]`: each store whose signed head the
//! host's trust domain's ledger holds and counts, its newest head's size
//! and root, its entry, when it was written and the machine that signed
//! it, and each head that counts for nothing with why
//! (each-store-writes-its-signed-head-into-the-ledger). The word `ledger`
//! is the trust domain's, as the term gives it.
//!
//! Like `timber keys`, it binds nothing: it opens the store `ledger_local`
//! of timber's data folder itself, reads it through the core's read of
//! the domain, and `stores` and `entries` write nothing; a host whose ledger holds no entry
//! answers absent naming `timber init`, and no store is made.
//!
//! ```console
//! $ timber ledger stores
//! domain local sha256:9be0c2…
//! timber  local  size 12  root bQwYhLVQM2np+Hnphq8LrWkFlWAEJFblSyfJk0GNEw8=  entry 7  2026-12-15T10:00:00Z  delta
//! timber  d1     size 3   root 8KC60fL2sp05/U+C5fErQgdgMwvlNyE+O/SIP4pd1lY=  entry 9  2026-12-15T10:05:00Z  delta
//! entry 8 counts for nothing: its checkpoint is signed by no machine's standing key
//! ```
//!
//! `timber ledger entries [--json]` gives every entry of that ledger, whole,
//! to a tool on the host ([`of_host`]), and `timber ledger head
//! [--json]` takes the signed head of such a tool's store into it.

use std::io::{self, Write};

use clap::{Args, Subcommand};
use timber_core::domain::{stores, Stores};
use timber_seams::domain::Ledger;
use timber_seams::SeamResult;

use crate::commands::init::domain::ROOT;
use crate::commands::of_host;
use crate::profiles::domain::LocalLedger;
use crate::render;

#[derive(Debug, Args)]
pub struct LedgerArgs {
    #[command(subcommand)]
    pub what: LedgerWhat,
}

/// What of the host's trust domain's ledger to show.
#[derive(Debug, Subcommand)]
pub enum LedgerWhat {
    /// Each store whose signed head the ledger holds and counts, with its
    /// newest head, and each head that counts for nothing with why.
    Stores(StoresArgs),
    /// Every entry of the ledger from the first, whole and as written, for a
    /// tool that checks each one itself. timber gives none where a key entry
    /// fails a check.
    Entries(EntriesArgs),
    /// Take the signed head of another tool's store into the ledger, once
    /// timber checked that this computer's machine key signed it and that it
    /// goes on from the store's last head there. The serving process takes it
    /// on its socket; a tool runs this where none answers. Standard input is
    /// the head as one JSON object: `store`, `drive`, `size`, `root`,
    /// `checkpoint`, and, where the ledger holds a head of the store, `before`
    /// and `events`, the subtrees up to that head and each event after it.
    Head(HeadArgs),
}

#[derive(Debug, Args)]
pub struct HeadArgs {
    /// Print the answer as one JSON document, in the words that the serving
    /// process answers with.
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct EntriesArgs {
    /// Print the answer as one JSON document, in the words that the serving
    /// process answers the question `ledger` with.
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct StoresArgs {
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

/// `timber ledger` asked over the store `ledger_local` of timber's data
/// folder, which this process's `XDG_DATA_HOME`, or `HOME`, places.
pub fn run(args: &LedgerArgs, out: &mut dyn Write) -> i32 {
    let stores_args = match &args.what {
        LedgerWhat::Stores(stores_args) => stores_args,
        LedgerWhat::Entries(entries) => return of_host::entries_command(entries.json, out),
        LedgerWhat::Head(given) => return of_host::head_command(&mut io::stdin(), given.json, out),
    };
    match LocalLedger::of_host() {
        Ok(ledger) => answer(stores_args, &ledger, out),
        Err(not) => {
            let answer: SeamResult<Stores> = Err(not);
            let _ = rendered(stores_args.json, &answer, out);
            render::exit(&answer)
        }
    }
}

/// `timber ledger stores` asked of the core over `ledger`, its answer rendered
/// to `out`; answers the exit code.
pub fn answer(stores_args: &StoresArgs, ledger: &dyn Ledger, out: &mut dyn Write) -> i32 {
    let answer = stores(ledger);
    let _ = rendered(stores_args.json, &answer, out);
    render::exit(&answer)
}

fn rendered(json: bool, answer: &SeamResult<Stores>, out: &mut dyn Write) -> io::Result<()> {
    match (answer, json) {
        (_, true) => render::json(out, answer),
        (Ok(stores), false) => text(out, stores),
        (Err(not), false) => render::not(out, "", not),
    }
}

/// The answer as a person reads it: the domain's digest, a line for each
/// store and drive's newest counted head, its columns aligned, and each
/// head that counts for nothing with why.
fn text(out: &mut dyn Write, stores: &Stores) -> io::Result<()> {
    writeln!(out, "domain {ROOT} {}", stores.domain)?;
    let width = |of: &dyn Fn(&timber_core::domain::CountedHead) -> usize| {
        stores.stores.iter().map(of).max().unwrap_or(0)
    };
    let store_width = width(&|h| h.store.len());
    let drive_width = width(&|h| h.drive.len());
    let size_width = width(&|h| h.size.to_string().len());
    for head in &stores.stores {
        writeln!(
            out,
            "{:<store_width$}  {:<drive_width$}  size {:<size_width$}  root {}  entry {}  {}  {}",
            head.store, head.drive, head.size, head.root, head.entry, head.at, head.machine
        )?;
    }
    for uncounted in &stores.uncounted {
        writeln!(
            out,
            "entry {} counts for nothing: {}",
            uncounted.entry, uncounted.why
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use base64::Engine as _;
    use clap::Parser;
    use serde_json::Value;
    use timber_core::domain::{ask_machine_key, domain_made, read, NAMESPACE};
    use timber_fakes::{FakeDomainLedger, SoftKey, SoftType};
    use timber_seams::domain::{Entry, KeyEvent, Root, Sshsig, StoreHead};
    use timber_verify::export::{checkpoint_text, TreeHash};

    use super::*;
    use crate::profiles::drive_store::drive::open::folders;
    use crate::{Cli, Command};

    const AT: &str = "2026-12-13T09:00:00Z";

    /// The host every head of these tests names.
    fn host() -> String {
        timber_core::heads::host_id(&delta().line()).unwrap()
    }

    fn owner() -> SoftKey {
        SoftKey::new(SoftType::Plain, 1)
    }

    /// The machine `delta`'s plain key.
    fn delta() -> SoftKey {
        SoftKey::new(SoftType::Plain, 5)
    }

    fn signed(key: &SoftKey, message: &[u8]) -> Sshsig {
        Sshsig::new(key.sign(NAMESPACE, message).unwrap())
    }

    /// A ledger of the owner's first key and the machine `delta`'s key.
    fn with_delta() -> FakeDomainLedger {
        let ledger = FakeDomainLedger::new();
        let key = owner();
        ledger.holds(KeyEvent::First {
            key: key.line(),
            signature: signed(&key, &domain_made(&key.line(), AT)),
            at: AT.into(),
        });
        let domain = read(&ledger.held()).unwrap().unwrap();
        let ask =
            ask_machine_key(&domain, &owner().line(), "delta", &delta().line(), None, AT).unwrap();
        ledger.holds(ask.signed(signed(&owner(), &ask.message), None));
        ledger
    }

    /// The head of `timber_<drive>` at `size` with the root of `seed`
    /// bytes, signed by `by` at `at`.
    fn head(drive: &str, size: u64, seed: u8, by: &SoftKey, at: &str) -> KeyEvent {
        let origin = timber_core::domain::origin("timber", drive, &host());
        let root = TreeHash([seed; 32]);
        KeyEvent::Head(StoreHead {
            store: "timber".into(),
            drive: drive.into(),
            host: host(),
            size,
            root: Root::new(base64::engine::general_purpose::STANDARD.encode(root.0)),
            checkpoint: by.sign_note(&checkpoint_text(&origin, size, root)).unwrap(),
            at: at.into(),
        })
    }

    /// The root of `seed` bytes as a head writes it.
    fn root(seed: u8) -> String {
        base64::engine::general_purpose::STANDARD.encode([seed; 32])
    }

    /// `timber ledger stores`, with `--json` where `json`, asked over
    /// `ledger`: its exit code and what it printed.
    fn ran(ledger: &dyn Ledger, json: bool) -> (i32, String) {
        let mut words = vec!["timber", "ledger", "stores"];
        if json {
            words.push("--json");
        }
        let cli = Cli::try_parse_from(words).unwrap();
        let Command::Ledger(args) = &cli.command else {
            panic!("timber ledger stores parsed as {:?}", cli.command);
        };
        let LedgerWhat::Stores(args) = &args.what else {
            panic!("timber ledger stores parsed as {:?}", args.what);
        };
        let mut out = Vec::new();
        let code = answer(args, ledger, &mut out);
        (code, String::from_utf8(out).unwrap())
    }

    // Requirement: timber ledger stores lists each store's newest head

    #[test]
    fn two_drives_each_print_their_newest_head_after_the_domain() {
        let ledger = with_delta();
        ledger.holds(head("local", 3, 3, &delta(), "2026-12-15T09:00:00Z"));
        let newer: Entry = ledger.holds(head("local", 12, 4, &delta(), "2026-12-15T10:00:00Z"));
        let d1: Entry = ledger.holds(head("d1", 3, 5, &delta(), "2026-12-15T10:05:00Z"));
        let (code, printed) = ran(&ledger, false);
        assert_eq!(code, 0, "{printed}");
        let digest = ledger.held()[0].leaf.to_string();
        assert_eq!(
            printed,
            [
                format!("domain local {digest}\n"),
                format!(
                    "timber  local  size 12  root {}  entry {}  2026-12-15T10:00:00Z  delta\n",
                    root(4),
                    newer.number
                ),
                format!(
                    "timber  d1     size 3   root {}  entry {}  2026-12-15T10:05:00Z  delta\n",
                    root(5),
                    d1.number
                ),
            ]
            .concat()
        );
    }

    #[test]
    fn a_head_that_counts_for_nothing_is_printed_with_why() {
        let ledger = with_delta();
        let stranger = ledger.holds(head(
            "local",
            3,
            3,
            &SoftKey::new(SoftType::Plain, 6),
            "2026-12-15T10:00:00Z",
        ));
        let (code, printed) = ran(&ledger, false);
        assert_eq!(code, 0, "{printed}");
        assert!(
            printed.ends_with(&format!(
                "entry {} counts for nothing: its checkpoint is signed by no machine's standing key\n",
                stranger.number
            )),
            "{printed}"
        );
        assert!(!printed.contains("timber  local"), "{printed}");
    }

    // Requirement: timber ledger stores answers as JSON on request

    #[test]
    fn one_head_as_json_names_the_domain_and_the_store() {
        let ledger = with_delta();
        let entry = ledger.holds(head("local", 12, 4, &delta(), "2026-12-15T10:00:00Z"));
        let (code, printed) = ran(&ledger, true);
        assert_eq!(code, 0, "{printed}");
        let document: Value = serde_json::from_str(&printed).unwrap();
        let value = &document["value"];
        assert_eq!(value["domain"], ledger.held()[0].leaf.as_str());
        let stores = value["stores"].as_array().unwrap();
        assert_eq!(stores.len(), 1, "{printed}");
        assert_eq!(stores[0]["store"], "timber");
        assert_eq!(stores[0]["drive"], "local");
        assert_eq!(stores[0]["size"], 12);
        assert_eq!(stores[0]["root"], root(4).as_str());
        assert_eq!(stores[0]["entry"], entry.number);
        assert_eq!(stores[0]["at"], "2026-12-15T10:00:00Z");
        assert_eq!(stores[0]["machine"], "delta");
        assert_eq!(value["uncounted"], serde_json::json!([]));
    }

    // Requirement: timber ledger stores with no domain is absent

    #[test]
    fn a_ledger_of_no_entry_is_absent_naming_timber_init_and_makes_no_store() {
        let (code, printed) = ran(&FakeDomainLedger::new(), false);
        assert_eq!(code, 4, "{printed}");
        assert!(printed.contains("timber init"), "{printed}");

        let state = tempfile::TempDir::new().unwrap();
        let ledger = LocalLedger::at(&folders(state.path()));
        let (code, printed) = ran(&ledger, true);
        assert_eq!(code, 4, "{printed}");
        assert!(printed.contains("timber init"), "{printed}");
        drop(ledger);
        assert!(
            !state.path().join("ledger/host").exists(),
            "timber ledger stores made ledger_local"
        );
    }
}
