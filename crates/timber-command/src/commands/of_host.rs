//! What another tool on this computer asks timber about the host itself: the
//! entries of its own ledger of keys, and which key signs for the person on
//! it (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself,
//! timbers-key-store-decides-which-key-signs). The serving process answers
//! each on `drive-store.sock`, and `timber ledger entries --json` and
//! `timber keys signing --json` give the same document where none runs, from
//! the same functions (every-record-is-readable-with-no-timber-process-running).
//!
//! The document is the one answer form with the member `version` beside
//! `answer`. `absent` always means that this computer has no ledger, or no
//! key that signs, and its words name `timber init --key <file>`; what could
//! not be read is `unreadable`, and never `absent`
//! (absent-refused-and-unreadable-are-three-answers).
//!
//! timber gives the entries as the store's log holds them, and gives none
//! where a key entry fails a check, as weir's reader refuses such a ledger;
//! a store's head that is not proved is given with the rest. The asking tool
//! still checks each entry itself through weir's reader, whose event each one
//! is. Of the key it reads the public half alone, `<file>.pub`, and looks
//! whether the file is there without opening it.
//!
//! ```console
//! $ timber keys signing
//! the blue key signs for you on this computer, and asks for a touch
//!   /home/owner/.ssh/id_ed25519_sk
//!   sk-ssh-ed25519@openssh.com  SHA256:Ab1…
//! $ timber ledger entries
//! ledger_local holds 2 entries
//! entry 1  v4.LocalDomainMade  2026-12-13T09:00:00Z  sha256:9be0c1…
//! entry 2  v4.LocalOwnerKeyRegistered  2026-12-13T09:01:00Z  sha256:77ab…
//! ```

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;
use timber_core::answer_json;
use timber_core::domain::{key_type, read, Domain};
use timber_seams::domain::KeyLine;
use timber_seams::{printable, SeamError, SeamResult};
use timber_verify::export::Event;
use weir_sign::Touch;

use crate::profiles::domain::open::{leaf, STORE_ID};
use crate::profiles::domain::signing::{kept, Kept};
use crate::profiles::domain::LocalLedger;
use crate::profiles::drive_store::drive::protocol::AboutHost;
use crate::render;

/// The version of both documents. A field can be added within a version, and
/// none is taken away or changed.
pub const VERSION: u32 = 1;

/// Every entry of the host's own ledger from the first, each the event as the
/// log of `store` records it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Entries {
    pub store: &'static str,
    pub entries: Vec<Event>,
}

/// The key that signs for the person on this computer: its name, the file
/// that `ssh-keygen -Y sign -f` takes, whether a touch signs with it, its
/// public half with its fingerprint, and the program that `ssh-keygen` runs as
/// `SSH_ASKPASS` for its passphrase, left out where the person set none
/// (rollway-signs-with-the-key-that-timber-names).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SigningKey {
    pub name: String,
    pub file: PathBuf,
    pub touch: bool,
    pub key: KeyLine,
    pub fingerprint: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub askpass: Option<PathBuf>,
}

fn no_ledger() -> SeamError {
    SeamError::absent(
        &LocalLedger::source(),
        "a ledger of keys on this computer: it has none; make one with timber init --key <file>",
    )
}

/// `answer`, where what was not there is no answer to the question, such as
/// a folder that no variable places: unreadable, since `absent` tells a tool
/// that there is no ledger.
fn unplaced<T>(answer: SeamResult<T>) -> SeamResult<T> {
    answer.map_err(|not| match not {
        SeamError::Absent(absent) => SeamError::unreadable(&absent.source, absent.what, None),
        not => not,
    })
}

/// Every entry of `ledger` from the first, whole and as written; absent where
/// the host has no ledger, which this does not make, and unreadable where the
/// ledger's folder is there with no entry, or where a key entry fails a check,
/// naming it.
pub fn entries(ledger: &LocalLedger) -> SeamResult<Entries> {
    let entries = unplaced(ledger.events_once())?.ok_or_else(no_ledger)?;
    read(&LocalLedger::entries_of(&entries)?)?;
    Ok(Entries {
        store: STORE_ID,
        entries,
    })
}

/// The key that signs for the person on this computer: the one kept beside
/// `ledger`, where its public half is a standing key of the ledger's owner;
/// absent where the host has no ledger, or no such key.
pub fn signing_key(ledger: &LocalLedger) -> SeamResult<SigningKey> {
    let held = unplaced(ledger.entries_once())?.ok_or_else(no_ledger)?;
    let domain = read(&held)?.ok_or_else(|| ledger.emptied())?;
    let kept = unplaced(kept(ledger))?.ok_or_else(|| {
        SeamError::absent(
            &LocalLedger::source(),
            "a key that signs for you on this computer: none was named yet; name yours with timber init --key <file>",
        )
    })?;
    signs(kept, &domain)
}

/// `kept` as the key that signs for the owner of `domain`, read from its
/// public half alone; unreadable where that is another key than the one that
/// the person named, or where the file that signs, or the program that gives
/// its passphrase, is not there, which is looked at and never opened or run.
fn signs(kept: Kept, domain: &Domain) -> SeamResult<SigningKey> {
    let half = weir_sign::public_key_path(&kept.file);
    let not_read = |what: String, said: String| {
        SeamError::unreadable(&LocalLedger::source(), what, Some(said))
    };
    let unreadable = |said| not_read(format!("the public half {}", half.display()), said);
    let public =
        weir_sign::read_public_key(&half).map_err(|error| unreadable(error.to_string()))?;
    let touch = weir_sign::check_key_type(&public).map_err(|not| unreadable(not.to_string()))?;
    let key = KeyLine::new(weir_sign::key_line(&public));
    let fingerprint = weir_sign::fingerprint(&public);
    if fingerprint != kept.fingerprint {
        return Err(unreadable(
            "the file now holds another key than the one you named; run timber init --key again"
                .to_string(),
        ));
    }
    if domain.owner_key(&key).is_none() {
        return Err(SeamError::absent(
            &LocalLedger::source(),
            format!(
                "a key that signs for you on this computer: {fingerprint}, {}, is no standing key of the ledger's owner; name one that is with timber init --key <file>",
                kept.file.display()
            ),
        ));
    }
    let there = |what: &str, file: &Path| {
        let said = match std::fs::metadata(file) {
            Ok(found) if found.is_file() => return Ok(()),
            Ok(_) => "it is no file".to_string(),
            Err(error) => error.to_string(),
        };
        Err(not_read(format!("{what} {}", file.display()), said))
    };
    there("the key's file", &kept.file)?;
    if let Some(program) = &kept.askpass {
        there("the program that gives the key's passphrase,", program)?;
    }
    Ok(SigningKey {
        name: kept.name,
        file: kept.file,
        touch: touch == Touch::Yes,
        key,
        fingerprint,
        askpass: kept.askpass,
    })
}

/// `answer` as a program reads it, from the serving process and from the
/// command alike.
fn document<T: Serialize>(answer: &SeamResult<T>) -> Value {
    let mut value = answer_json(answer);
    value["version"] = VERSION.into();
    value
}

/// What a tool asked of the host, or why its question does not read, answered
/// over `ledger` as one document.
pub fn answered(about: Result<AboutHost, serde_json::Error>, ledger: &LocalLedger) -> Value {
    match about {
        Ok(AboutHost::Ledger) => document(&entries(ledger)),
        Ok(AboutHost::SigningKey) => document(&signing_key(ledger)),
        Err(error) => document::<()>(&Err(SeamError::unreadable(
            &LocalLedger::source(),
            "the question",
            Some(error.to_string()),
        ))),
    }
}

/// `timber ledger entries` over this host's ledger.
pub fn entries_command(json: bool, out: &mut dyn Write) -> i32 {
    let answer = unplaced(LocalLedger::of_host()).and_then(|ledger| entries(&ledger));
    told(json, &answer, entries_text, out)
}

/// `timber keys signing` over this host's ledger.
pub fn signing_key_command(json: bool, out: &mut dyn Write) -> i32 {
    let answer = unplaced(LocalLedger::of_host()).and_then(|ledger| signing_key(&ledger));
    told(json, &answer, signing_key_text, out)
}

/// `answer` written to `out`, as its document or, by `text`, as a person
/// reads it; its exit code.
fn told<T: Serialize>(
    json: bool,
    answer: &SeamResult<T>,
    text: fn(&mut dyn Write, &T) -> io::Result<()>,
    out: &mut dyn Write,
) -> i32 {
    let _ = match answer {
        _ if json => render::document(out, &document(answer)),
        Ok(value) => text(out, value),
        Err(not) => render::not(out, "", not),
    };
    render::exit(answer)
}

fn entries_text(out: &mut dyn Write, held: &Entries) -> io::Result<()> {
    let count = match held.entries.len() {
        1 => "1 entry".to_string(),
        n => format!("{n} entries"),
    };
    writeln!(out, "{} holds {count}", held.store)?;
    for event in &held.entries {
        let at = event.args.get("at").and_then(Value::as_str).unwrap_or("-");
        writeln!(
            out,
            "entry {}  {}  {}  {}",
            event.number,
            printable(&event.name),
            printable(at),
            leaf(event)
        )?;
    }
    Ok(())
}

fn signing_key_text(out: &mut dyn Write, key: &SigningKey) -> io::Result<()> {
    let touch = if key.touch {
        "asks for a touch"
    } else {
        "signs with no touch"
    };
    writeln!(
        out,
        "{} signs for you on this computer, and {touch}",
        printable(&key.name)
    )?;
    writeln!(out, "  {}", printable(&key.file.display().to_string()))?;
    writeln!(out, "  {}  {}", key_type(&key.key), key.fingerprint)?;
    if let Some(program) = &key.askpass {
        let program = printable(&program.display().to_string());
        writeln!(out, "  its passphrase comes from {program}")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use base64::Engine as _;
    use serde_json::json;
    use std::os::unix::fs::PermissionsExt as _;

    use timber_core::domain::{ask_person_key, ask_revoke, domain_made, Revocation, NAMESPACE};
    use timber_fakes::{SoftKey, SoftType};
    use timber_seams::domain::{KeyEvent, Ledger as _, Root, Sshsig, StoreHead};
    use timber_verify::export::{chain_of, checkpoint_text, Document, TreeHash};

    use super::*;
    use crate::profiles::domain::signing::{keep, Said};
    use crate::profiles::drive_store::drive::open::folders;

    const AT: &str = "2026-12-13T09:00:00Z";

    /// `test` run with the resident kit's state folder on the kit's
    /// blocking pool, where `ledger_local` runs its own runtime.
    fn in_kit(test: impl FnOnce(PathBuf) + Send + 'static) {
        weir_resident::kit::run(weir_resident::kit::Setup::default(), |kit| async move {
            let state = kit.state().to_path_buf();
            tokio::task::spawn_blocking(move || test(state))
                .await
                .expect("the test ran");
        });
    }

    fn ledger(at: &Path) -> LocalLedger {
        LocalLedger::at(&folders(at))
    }

    fn plain(seed: u8) -> SoftKey {
        SoftKey::new(SoftType::Plain, seed)
    }

    fn signed(key: &SoftKey, message: &[u8]) -> Sshsig {
        Sshsig::new(key.sign(NAMESPACE, message).unwrap())
    }

    /// The first entry of a domain whose owner's key is `key`.
    fn first(key: &SoftKey) -> KeyEvent {
        KeyEvent::First {
            key: key.line(),
            signature: signed(key, &domain_made(&key.line(), AT)),
            at: AT.into(),
        }
    }

    /// A head of a store at `size`, signed by a key that is no machine's of
    /// the domain.
    fn store_head(size: u64) -> KeyEvent {
        let host = timber_core::heads::host_id(&plain(9).line()).unwrap();
        let origin = timber_core::domain::origin("timber", "local", &host);
        let root = TreeHash([3; 32]);
        let text = checkpoint_text(&origin, size, root);
        KeyEvent::Head(StoreHead {
            store: "timber".into(),
            drive: "local".into(),
            host,
            size,
            root: Root::new(base64::engine::general_purpose::STANDARD.encode(root.0)),
            checkpoint: plain(9).sign_note(&text).unwrap(),
            at: AT.into(),
        })
    }

    /// The file of `key` under `at`: its public half, and in place of the
    /// private one a file that no one may open.
    fn file(at: &Path, name: &str, key: &SoftKey) -> PathBuf {
        let file = at.join(name);
        if !file.exists() {
            std::fs::write(&file, "").unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
        }
        std::fs::write(
            weir_sign::public_key_path(&file),
            format!("{} a comment\n", key.line()),
        )
        .unwrap();
        file
    }

    /// The person's word that the key is called `name`.
    fn called(name: &str) -> Said<'_> {
        Said {
            name: Some(name),
            ..Said::default()
        }
    }

    fn absent<T: std::fmt::Debug>(answer: SeamResult<T>) -> String {
        match answer {
            Err(SeamError::Absent(absent)) => absent.what,
            other => panic!("not absent: {other:?}"),
        }
    }

    // Requirement: timber gives every entry of the host's own ledger, whole

    /// More entries than LiveStore reads at once by itself, each but the
    /// first a head that no machine's key signed: each is given as written,
    /// in order, its leaf the store's own.
    #[test]
    fn every_entry_is_given_whole_from_the_first_with_each_head_not_proved() {
        in_kit(|at| {
            let made = plain(1);
            let of = ledger(&at);
            let mut head = of.append(None, &first(&made)).unwrap().head();
            for size in 1..120 {
                head = of.append(Some(&head), &store_head(size)).unwrap().head();
            }
            drop(of);
            let held = ledger(&at).entries().unwrap();
            let given = entries(&ledger(&at)).unwrap();
            assert_eq!(given.store, "ledger_local");
            assert_eq!(given.entries.len(), 120);
            for (n, (event, entry)) in given.entries.iter().zip(&held).enumerate() {
                assert_eq!(event.number, n as u64 + 1);
                assert_eq!(event.parent, n as u64);
                assert_eq!(leaf(event), entry.leaf.to_string());
            }
            let one = &given.entries[0];
            assert_eq!(one.name, "v4.LocalDomainMade");
            assert_eq!(one.args["key"], made.line().as_str());
            assert_eq!(one.args["at"], AT);
        });
    }

    /// The owner's second key, signed by a key that is not the owner's: both
    /// questions are refused whole, naming the entry, why and a backup.
    #[test]
    fn a_ledger_with_a_key_entry_that_fails_a_check_is_given_to_no_tool() {
        in_kit(|at| {
            let of = ledger(&at);
            let one = of.append(None, &first(&plain(1))).unwrap();
            keep(&of, &file(&at, "one", &plain(1)), Said::default()).unwrap();
            let domain = read(&of.entries().unwrap()).unwrap().unwrap();
            let ask = ask_person_key(&domain, &plain(1).line(), &plain(2).line(), AT).unwrap();
            let event = ask.signed(
                signed(&plain(3), &ask.message),
                Some(signed(&plain(2), ask.possession.as_ref().unwrap())),
            );
            of.append(Some(&one.head()), &event).unwrap();
            for about in [AboutHost::Ledger, AboutHost::SigningKey] {
                let answer = answered(Ok(about), &of);
                assert_eq!(answer["answer"], "unreadable", "{answer}");
                let words = answer.to_string();
                assert!(words.contains("entry 2"), "{words}");
                assert!(words.contains("by no standing owner key"), "{words}");
                assert!(
                    words.contains("a backup of timber's data folder"),
                    "{words}"
                );
            }
        });
    }

    /// What an asker keeps, the first entry's digest and the size and root of
    /// the whole, is read from the answer alone, and a later answer's first
    /// entries, to that size, give the same.
    #[test]
    fn a_later_answer_goes_on_from_the_digest_the_size_and_the_root_kept() {
        let roots = |given: Entries| {
            let document = Document {
                store: given.store.into(),
                class: String::new(),
                events: given.entries,
                heads: Vec::new(),
                before: Vec::new(),
                consistency: Vec::new(),
                included: Vec::new(),
            };
            chain_of(&document).roots
        };
        in_kit(move |at| {
            let of = ledger(&at);
            let one = of.append(None, &first(&plain(1))).unwrap();
            let two = of.append(Some(&one.head()), &store_head(1)).unwrap();
            let before = entries(&of).unwrap();
            of.append(Some(&two.head()), &store_head(2)).unwrap();
            let after = entries(&of).unwrap();
            assert_eq!(leaf(&before.entries[0]), one.leaf.to_string());
            assert_eq!(leaf(&after.entries[0]), one.leaf.to_string());
            assert_eq!((before.entries.len(), after.entries.len()), (2, 3));
            assert_eq!(roots(before)[&2], roots(after)[&2]);
        });
    }

    /// As the serving process writes it, the answer is one line, longer by
    /// each entry, and a part of it reads as no document.
    #[test]
    fn the_answer_is_one_line_that_grows_and_a_part_of_it_does_not_read() {
        in_kit(|at| {
            let of = ledger(&at);
            let head = of.append(None, &first(&plain(1))).unwrap().head();
            let line = || document(&entries(&of)).to_string();
            let one = line();
            of.append(Some(&head), &store_head(1)).unwrap();
            let two = line();
            assert!(two.len() > one.len());
            assert!(!two.contains('\n'), "{two}");
            let part = &two[..one.len()];
            assert!(serde_json::from_str::<Value>(part).is_err(), "{part}");
        });
    }

    // Requirement: timber names the key that signs for the person

    #[test]
    fn a_plain_key_is_named_with_its_file_and_no_touch() {
        in_kit(|at| {
            let file = file(&at, "id_ed25519", &plain(1));
            let of = ledger(&at);
            of.append(None, &first(&plain(1))).unwrap();
            keep(&of, &file, called("the desk's key")).unwrap();
            let answer = document(&signing_key(&of));
            assert_eq!(
                answer,
                json!({
                    "version": 1,
                    "answer": "ok",
                    "value": {
                        "name": "the desk's key",
                        "file": file,
                        "touch": false,
                        "key": plain(1).line().as_str(),
                        "fingerprint": weir_sign::fingerprint(&plain(1).public_key()),
                    },
                })
            );
        });
    }

    /// The program that gives the passphrase is named beside the key, and one
    /// that is not there leaves no key that signs.
    #[test]
    fn a_key_is_named_with_the_program_that_gives_its_passphrase() {
        in_kit(|at| {
            let key = file(&at, "id_ed25519", &plain(1));
            let of = ledger(&at);
            of.append(None, &first(&plain(1))).unwrap();
            let program = at.join("gives");
            let said = Said {
                askpass: Some(&program),
                ..Said::default()
            };
            keep(&of, &key, said).unwrap();
            match signing_key(&of) {
                Err(SeamError::Unreadable(not)) => {
                    assert!(not.what.contains("passphrase"), "{not:?}");
                    assert!(not.what.ends_with("gives"), "{not:?}");
                }
                other => panic!("no program answered {other:?}"),
            }
            // No one may read or run it: timber does neither.
            std::fs::write(&program, "").unwrap();
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o000)).unwrap();
            let named = signing_key(&of).unwrap();
            let answer = document(&Ok(&named));
            assert_eq!(answer["value"]["askpass"], json!(program), "{answer}");
            let mut text = Vec::new();
            signing_key_text(&mut text, &named).unwrap();
            let text = String::from_utf8(text).unwrap();
            let line = format!("  its passphrase comes from {}\n", program.display());
            assert!(text.ends_with(&line), "{text}");
        });
    }

    /// The domain is made with a plain key and its owner's key then set to
    /// the security key's line, since no test signs with a software key that
    /// marks a touch.
    #[test]
    fn a_security_key_is_named_as_one_that_asks_for_a_touch() {
        let at = tempfile::TempDir::new().unwrap();
        let fake = timber_fakes::FakeDomainLedger::new();
        fake.holds(first(&plain(1)));
        let domain = read(&fake.held()).unwrap().unwrap();
        for made in [SoftType::Ed25519Sk, SoftType::EcdsaSk] {
            let key = SoftKey::new(made, 3);
            let mut domain = domain.clone();
            domain.keys[0].key = key.line();
            let file = file(at.path(), "id_sk", &key);
            let fingerprint = weir_sign::fingerprint(&key.public_key());
            let kept = Kept::new("the blue key", &file, &fingerprint);
            let named = signs(kept, &domain).unwrap();
            assert!(named.touch);
            assert_eq!(named.file, file);
            assert_eq!(named.key, key.line());
            let mut text = Vec::new();
            signing_key_text(&mut text, &named).unwrap();
            let text = String::from_utf8(text).unwrap();
            assert!(
                text.starts_with(
                    "the blue key signs for you on this computer, and asks for a touch\n"
                ),
                "{text}"
            );
        }
    }

    /// A key that was named and then revoked signs for no one.
    #[test]
    fn a_revoked_key_is_absent_naming_timber_init() {
        in_kit(|at| {
            let of = ledger(&at);
            let one = of.append(None, &first(&plain(1))).unwrap();
            let domain = read(&of.entries().unwrap()).unwrap().unwrap();
            let ask = ask_person_key(&domain, &plain(1).line(), &plain(2).line(), AT).unwrap();
            let event = ask.signed(
                signed(&plain(1), &ask.message),
                Some(signed(&plain(2), ask.possession.as_ref().unwrap())),
            );
            let two = of.append(Some(&one.head()), &event).unwrap();
            keep(&of, &file(&at, "one", &plain(1)), Said::default()).unwrap();
            assert_eq!(signing_key(&of).unwrap().name, "one");
            let domain = read(&of.entries().unwrap()).unwrap().unwrap();
            let gone = weir_sign::fingerprint(&plain(1).public_key());
            let Revocation::Ask(ask) = ask_revoke(&domain, &plain(2).line(), &gone, AT).unwrap()
            else {
                panic!("the key was revoked already");
            };
            let event = ask.signed(signed(&plain(2), &ask.message), None);
            of.append(Some(&two.head()), &event).unwrap();
            let what = absent(signing_key(&of));
            assert!(what.contains(&gone), "{what}");
            assert!(what.contains("timber init --key"), "{what}");
        });
    }

    /// The owner's two keys both stand, and the file named for the one comes
    /// to hold the other: the first one's name is not given for it.
    #[test]
    fn a_file_that_holds_another_key_than_the_named_one_is_unreadable() {
        in_kit(|at| {
            let of = ledger(&at);
            let one = of.append(None, &first(&plain(1))).unwrap();
            let domain = read(&of.entries().unwrap()).unwrap().unwrap();
            let ask = ask_person_key(&domain, &plain(1).line(), &plain(2).line(), AT).unwrap();
            let event = ask.signed(
                signed(&plain(1), &ask.message),
                Some(signed(&plain(2), ask.possession.as_ref().unwrap())),
            );
            of.append(Some(&one.head()), &event).unwrap();
            let named = file(&at, "one", &plain(1));
            keep(&of, &named, called("the desk's key")).unwrap();
            assert_eq!(signing_key(&of).unwrap().name, "the desk's key");
            file(&at, "one", &plain(2));
            match signing_key(&of) {
                Err(SeamError::Unreadable(not)) => {
                    let said = not.said.unwrap_or_default();
                    assert!(said.contains("another key"), "{said}");
                    assert!(said.contains("timber init --key"), "{said}");
                }
                other => panic!("another key answered {other:?}"),
            }
            keep(&of, &named, Said::default()).unwrap();
            assert_eq!(signing_key(&of).unwrap().name, "one");
        });
    }

    /// The public half stays, and the file that signs is gone, is a folder,
    /// or is a link to a file that is gone.
    #[test]
    fn a_key_whose_file_is_not_there_is_unreadable_naming_the_file() {
        in_kit(|at| {
            let of = ledger(&at);
            of.append(None, &first(&plain(1))).unwrap();
            let key = file(&at, "one", &plain(1));
            keep(&of, &key, Said::default()).unwrap();
            let unread = || match signing_key(&of) {
                Err(SeamError::Unreadable(not)) => {
                    assert!(not.what.contains("the key's file"), "{not:?}");
                    assert!(not.what.ends_with("one"), "{not:?}");
                }
                other => panic!("no file answered {other:?}"),
            };
            let away = at.join("away");
            std::fs::rename(&key, &away).unwrap();
            unread();
            std::fs::create_dir(&key).unwrap();
            unread();
            std::fs::remove_dir(&key).unwrap();
            std::os::unix::fs::symlink(&away, &key).unwrap();
            assert_eq!(signing_key(&of).unwrap().file, key);
            std::fs::remove_file(&away).unwrap();
            unread();
        });
    }

    /// A ledger made before timber kept the key's file names how to say it,
    /// and a public half that is gone is no absence.
    #[test]
    fn a_ledger_with_no_key_named_is_absent_and_a_lost_public_half_unreadable() {
        in_kit(|at| {
            let of = ledger(&at);
            of.append(None, &first(&plain(1))).unwrap();
            let what = absent(signing_key(&of));
            assert!(what.contains("timber init --key"), "{what}");
            let gone = file(&at, "gone", &plain(1));
            keep(&of, &gone, Said::default()).unwrap();
            std::fs::remove_file(weir_sign::public_key_path(&gone)).unwrap();
            match signing_key(&of) {
                Err(SeamError::Unreadable(not)) => {
                    assert!(not.what.contains("gone.pub"), "{not:?}");
                }
                other => panic!("no public half answered {other:?}"),
            }
        });
    }

    // Requirement: A host with no ledger is told from an error

    #[test]
    fn a_host_with_no_ledger_is_absent_naming_timber_init_and_makes_none() {
        let at = tempfile::TempDir::new().unwrap();
        for about in [AboutHost::Ledger, AboutHost::SigningKey] {
            let answer = answered(Ok(about), &ledger(at.path()));
            assert_eq!(answer["answer"], "absent", "{answer}");
            assert_eq!(answer["version"], 1, "{answer}");
            let what = answer["absent"]["what"].as_str().unwrap();
            assert!(what.contains("timber init --key"), "{what}");
        }
        assert!(!at.path().join("ledger").exists());
    }

    /// A store whose files are gone, or that holds no entry, may be a ledger
    /// that was lost, and no answer says that the host never had one.
    #[test]
    fn a_ledger_emptied_of_its_entries_is_unreadable_and_never_absent() {
        in_kit(|at| {
            let of = ledger(&at);
            of.append(None, &first(&plain(1))).unwrap();
            let folder = of.folder().unwrap();
            drop(of);
            std::fs::remove_dir_all(&folder).unwrap();
            std::fs::create_dir(&folder).unwrap();
            // The first question opens the store, which makes its files again.
            for about in [AboutHost::Ledger, AboutHost::SigningKey, AboutHost::Ledger] {
                let answer = answered(Ok(about), &ledger(&at));
                assert_eq!(answer["answer"], "unreadable", "{answer}");
                assert!(answer.to_string().contains("holds no entry"), "{answer}");
            }
        });
    }

    /// A folder that cannot be looked in may hold a ledger.
    #[test]
    fn a_folder_that_cannot_be_looked_in_is_unreadable() {
        let at = tempfile::TempDir::new().unwrap();
        std::fs::write(at.path().join("ledger"), "a file in the folder's place").unwrap();
        for about in [AboutHost::Ledger, AboutHost::SigningKey] {
            let answer = answered(Ok(about), &ledger(at.path()));
            assert_eq!(answer["answer"], "unreadable", "{answer}");
        }
    }

    /// A host whose data folder no variable places may have a ledger, so it
    /// is not told as one that has none.
    #[test]
    fn a_folder_that_no_variable_places_is_unreadable() {
        let at = tempfile::TempDir::new().unwrap();
        for about in [AboutHost::Ledger, AboutHost::SigningKey] {
            let answer = answered(Ok(about), &LocalLedger::under(None, at.path()));
            assert_eq!(answer["answer"], "unreadable", "{answer}");
        }
    }

    #[test]
    fn the_entries_read_as_lines_for_a_person() {
        in_kit(|at| {
            let of = ledger(&at);
            let one = of.append(None, &first(&plain(1))).unwrap();
            let mut text = Vec::new();
            entries_text(&mut text, &entries(&of).unwrap()).unwrap();
            assert_eq!(
                String::from_utf8(text).unwrap(),
                format!(
                    "ledger_local holds 1 entry\n\
                     entry 1  v4.LocalDomainMade  {AT}  {}\n",
                    one.leaf
                )
            );
        });
    }
}
