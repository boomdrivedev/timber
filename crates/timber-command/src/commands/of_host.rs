//! What another tool on this computer asks of timber about the host itself:
//! the entries of its own ledger of keys, which key signs for the person on
//! it, and that the ledger takes the head of the tool's store, which
//! timber signs (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself,
//! timbers-key-store-decides-which-key-signs). The serving process answers
//! each on `drive-store.sock`, and `timber ledger entries --json` and
//! `timber keys signing --json` give the same document where none runs, as
//! `timber ledger head --json` does for a head, from the same functions (every-record-is-readable-with-no-timber-process-running).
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
//! A head that is not taken fails nothing of the tool's: the document's
//! `warning` says that the head is not in the ledger and why, and `last` names
//! the ledger's newest head of the store, where it holds one. The next head
//! that timber takes covers every act before it.
//!
//! What the ledger tells a person and that refuses nothing, such as that no
//! last head of it was kept, is in the document's `warnings`, from the serving
//! process, whose standard error no one reads, and from the command alike
//! ([`telling`]).
//!
//! ```console
//! $ timber keys signing
//! the blue key signs for you on this computer, and asks for a touch
//!   /home/owner/.ssh/id_ed25519_sk
//!   sk-ssh-ed25519@openssh.com  SHA256:Ab1…
//! $ timber ledger entries
//! ledger_local holds 2 entries
//! entry 1  v1.LocalDomainMade  2026-12-13T09:00:00Z  sha256:9be0c1…
//! entry 2  v1.LocalOwnerKeyRegistered  2026-12-13T09:01:00Z  sha256:77ab…
//! ```

use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;
use timber_core::answer_json;
use timber_core::domain::{key_type, read, Domain};
use timber_core::given::{take, GivenHead, NotTaken, Taken};
use timber_seams::domain::KeyLine;
use timber_seams::{printable, SeamError, SeamResult};
use timber_verify::export::Event;
use weir_sign::Touch;

use crate::commands::now;
use crate::commands::serve::host::Host;
use crate::profiles::domain::open::{leaf, STORE_ID};
use crate::profiles::domain::signing::{kept, Kept};
use crate::profiles::domain::{telling, LocalLedger};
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

/// `given` written into the ledger of `host`, once timber checked it, at the
/// moment `at`; absent where the host has no ledger, which this does not make.
/// The ledger is held from its read to the append, so of two tools that give a
/// head at once the second waits.
fn head(host: &Host, given: &GivenHead, at: u64) -> Result<Taken, NotTaken> {
    let ledger = host.ledger().attached_in(host.accounts().as_deref());
    let source = LocalLedger::source();
    let taken = take(&ledger, &source, &|| host.signer(), given, at).map_err(|not| NotTaken {
        not: unplaced::<Taken>(Err(not.not)).unwrap_err(),
        last: not.last,
    })?;
    match taken {
        Some(taken) => Ok(taken),
        None => Err(match unplaced(ledger.entries_once())? {
            Some(_) => ledger.emptied(),
            None => no_ledger(),
        }
        .into()),
    }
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

/// The document that `make` gives, what the ledger told while it was made
/// among its `warnings`.
fn telling_document(make: impl FnOnce() -> Value) -> Value {
    let (mut value, words) = telling::with_words(make);
    render::with_warnings(&mut value, &words);
    value
}

/// What a tool asked of the host, or why its question does not read, answered
/// over `ledger` as one document.
pub fn answered(about: Result<AboutHost, serde_json::Error>, ledger: &LocalLedger) -> Value {
    telling_document(|| match about {
        Ok(AboutHost::Ledger) => document(&entries(ledger)),
        Ok(AboutHost::SigningKey) => document(&signing_key(ledger)),
        Err(error) => document::<()>(&Err(SeamError::unreadable(
            &LocalLedger::source(),
            "the question",
            Some(error.to_string()),
        ))),
    })
}

/// The head that a tool gave, or why its line does not read, taken into the
/// ledger of `host`, as one document.
pub fn took(given: Result<GivenHead, serde_json::Error>, host: &Host) -> Value {
    telling_document(|| match given {
        Ok(given) => head_document(&given, &head(host, &given, now())),
        Err(error) => document(&unread_head(&error)),
    })
}

fn unread_head(error: &serde_json::Error) -> SeamResult<Taken> {
    Err(SeamError::unreadable(
        &LocalLedger::source(),
        "the store's head",
        Some(error.to_string()),
    ))
}

/// `answer` on `given` as a program reads it: beside an answer that is not
/// one, the ledger's newest head of the store, and the warning that the head
/// is not in the ledger, but where the host has no ledger to hold it.
fn head_document(given: &GivenHead, answer: &Result<Taken, NotTaken>) -> Value {
    let not = match answer {
        Ok(taken) => return document(&Ok(taken)),
        Err(not) => not,
    };
    let mut value = document::<()>(&Err(not.not.clone()));
    if let Some(warning) = head_warning(given, &not.not) {
        value["warning"] = warning.into();
    }
    if let Some(last) = &not.last {
        value["last"] = serde_json::to_value(last).expect("a head is plain data");
    }
    value
}

/// That `given` is not in the ledger, for `not`, as the tool shows it to the
/// person; none where the host has no ledger.
fn head_warning(given: &GivenHead, not: &SeamError) -> Option<String> {
    let why = match not {
        SeamError::Absent(_) => return None,
        SeamError::Refused(refusal) => refusal.said.clone(),
        SeamError::Unreadable(_) => None,
    };
    let why = why.unwrap_or_else(|| not.to_string());
    Some(given.left_out(why).to_string())
}

/// `timber ledger head` over this host's ledger, `given` holding the JSON
/// object that the socket takes as `store_head`, which holds events of the
/// tool's store, so no argument that another user can read gives it. A person reads the warning in
/// place of the refusal, whose words it holds.
pub fn head_command(given: &mut dyn Read, json: bool, out: &mut dyn Write) -> i32 {
    let host = match unplaced(Host::of_environment()) {
        Ok(host) => host,
        Err(not) => return told(json, || Err::<Taken, _>(not), taken_text, out),
    };
    let given: GivenHead = match serde_json::from_reader(given) {
        Ok(given) => given,
        Err(error) => return told(json, || unread_head(&error), taken_text, out),
    };
    let (answer, words) = heard(json, || head(&host, &given, now()));
    let mut document = head_document(&given, &answer);
    render::with_warnings(&mut document, &words);
    let _ = match (&answer, document["warning"].as_str()) {
        _ if json => render::document(out, &document),
        (Ok(taken), _) => taken_text(out, taken),
        (Err(_), Some(warning)) => writeln!(out, "{}", printable(warning)),
        (Err(not), None) => render::not(out, "", &not.not),
    };
    render::exit(&answer.map_err(|not| not.not))
}

/// `timber ledger entries` over this host's ledger.
pub fn entries_command(json: bool, out: &mut dyn Write) -> i32 {
    let answer = || unplaced(LocalLedger::of_host()).and_then(|ledger| entries(&ledger));
    told(json, answer, entries_text, out)
}

/// `timber keys signing` over this host's ledger.
pub fn signing_key_command(json: bool, out: &mut dyn Write) -> i32 {
    let answer = || unplaced(LocalLedger::of_host()).and_then(|ledger| signing_key(&ledger));
    told(json, answer, signing_key_text, out)
}

/// `answer` made, and what the ledger told meanwhile where the answer is one
/// document, `json`, which gives it to the tool; a person reads it on standard
/// error.
fn heard<T>(json: bool, answer: impl FnOnce() -> T) -> (T, Vec<String>) {
    match json {
        true => telling::with_words(answer),
        false => (answer(), Vec::new()),
    }
}

/// `answer` made and written to `out`, as its document or, by `text`, as a
/// person reads it; its exit code.
fn told<T: Serialize>(
    json: bool,
    answer: impl FnOnce() -> SeamResult<T>,
    text: fn(&mut dyn Write, &T) -> io::Result<()>,
    out: &mut dyn Write,
) -> i32 {
    let (answer, words) = heard(json, answer);
    let _ = match &answer {
        answer if json => {
            let mut value = document(answer);
            render::with_warnings(&mut value, &words);
            render::document(out, &value)
        }
        Ok(value) => text(out, value),
        Err(not) => render::not(out, "", not),
    };
    render::exit(&answer)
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

fn taken_text(out: &mut dyn Write, taken: &Taken) -> io::Result<()> {
    let already = if taken.written { "" } else { "already " };
    writeln!(
        out,
        "entry {} {already}holds the head of {}_{} at size {}",
        taken.entry,
        printable(&taken.store),
        printable(&taken.drive),
        taken.size
    )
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
pub(crate) mod tests {
    use std::os::unix::fs::PermissionsExt as _;

    use base64::Engine as _;
    use serde_json::json;
    use timber_core::domain::{
        ask_person_key, ask_revoke, domain_made, machine_registered, Revocation, NAMESPACE,
    };
    use timber_fakes::{SoftKey, SoftType, ToolTree};
    use timber_seams::domain::{KeyEvent, Ledger as _, Root, Sshsig, StoreHead};
    use timber_verify::export::{chain_of, checkpoint_text, Document, TreeHash};

    use super::*;
    use crate::profiles::domain::signing::{keep, Said};
    use crate::profiles::drive_store::drive::open::folders;
    use crate::profiles::setup::host::{waited, OwnStore};
    use crate::profiles::signer::host_key::own::name_in;
    use weir_attach::{Secret, SecretStore as _};
    use weir_bounded::Halt;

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

    /// `key` kept in the tests' store as the given key whose public half lies
    /// beside `file`.
    pub(crate) fn keep_as_the_given_key(file: &Path, key: &SoftKey) {
        let name = name_in(file.parent().unwrap()).unwrap();
        let secret = Secret::new(key.openssh_file("delta").into_bytes()).unwrap();
        waited(OwnStore.keep_secret(&name, &secret, &Halt::default())).unwrap();
    }

    /// A host whose folders lie under `at`, whose ledger holds the owner's key,
    /// 1, and the machine `delta`'s, 5, which is the host's given key.
    pub(crate) fn host_with_a_machine(at: &Path) -> Host {
        let host = Host {
            data: Some(at.join("data")),
            ..Host::of_state(&at.join("state"))
        };
        let (owner, delta) = (plain(1), plain(5));
        let ledger = host.ledger();
        let one = ledger.append(None, &first(&owner)).unwrap();
        let (id, head) = (one.leaf.clone(), one.head());
        let line = delta.line();
        let message = machine_registered(&id, "delta", &line, None, None, &head, &id);
        let event = KeyEvent::MachineRegistered {
            machine: "delta".into(),
            key: line.clone(),
            kms: None,
            previous: None,
            head: head.clone(),
            by: id,
            signature: signed(&owner, &message),
            at: AT.into(),
        };
        ledger.append(Some(&head), &event).unwrap();
        let key = at.join("data").join(crate::profiles::signer::HOST_KEY);
        std::fs::create_dir_all(key.parent().unwrap()).unwrap();
        keep_as_the_given_key(&key, &delta);
        std::fs::write(weir_sign::public_key_path(&key), format!("{line} delta\n")).unwrap();
        host
    }

    /// The head of a tool's store at `size`, as the tool gives it.
    pub(crate) fn tools_head(store: &str, size: u64, from: Option<u64>) -> Value {
        ToolTree::new(7).head(store, "d1", size, from)
    }

    /// What a tool that gives `head` is answered.
    fn gave(host: &Host, head: Value) -> Value {
        took(serde_json::from_value(head), host)
    }

    #[test]
    fn a_tools_head_is_taken_once_and_the_next_goes_on_from_it() {
        in_kit(|at| {
            let host = host_with_a_machine(&at);
            let given = tools_head("rollway", 1, None);
            let answer = gave(&host, given.clone());
            let root = given["root"].clone();
            let value = json!({
                "entry": 3, "store": "rollway", "drive": "d1", "size": 1,
                "root": root, "written": true,
            });
            assert_eq!(
                answer,
                json!({ "version": 1, "answer": "ok", "value": value })
            );
            let again = gave(&host, given);
            assert_eq!(again["value"]["written"], false, "{again}");
            assert_eq!(again["value"]["entry"], 3, "{again}");
            let refused = gave(&host, tools_head("rollway", 2, None));
            assert_eq!(refused["error"]["kind"], "refused", "{refused}");
            let last = json!({ "entry": 3, "size": 1, "root": root });
            assert_eq!(refused["last"], last, "{refused}");
            let warning = refused["warning"].as_str().unwrap();
            assert!(
                warning.starts_with("the head of rollway_d1 is not in the ledger: "),
                "{warning}"
            );
            let next = gave(&host, tools_head("rollway", 2, Some(1)));
            assert_eq!(next["value"]["entry"], 4, "{next}");
            let domain = read(&host.ledger().entries().unwrap()).unwrap().unwrap();
            assert_eq!(domain.uncounted_heads, []);
            assert_eq!(domain.newest_head("rollway", "d1").unwrap().size, 2);
        });
    }

    #[test]
    fn two_tools_that_give_a_head_at_once_are_both_taken() {
        in_kit(|at| {
            let host = host_with_a_machine(&at);
            let stores = ["boom", "rollway"];
            let answers: Vec<Value> = std::thread::scope(|scope| {
                let gives = stores.map(|store| {
                    let host = &host;
                    scope.spawn(move || gave(host, tools_head(store, 2, None)))
                });
                gives.into_iter().map(|give| give.join().unwrap()).collect()
            });
            let mut entries: Vec<u64> = answers
                .iter()
                .map(|answer| answer["value"]["entry"].as_u64().expect("an entry"))
                .collect();
            entries.sort_unstable();
            assert_eq!(entries, [3, 4], "{answers:?}");
            let domain = read(&host.ledger().entries().unwrap()).unwrap().unwrap();
            for store in stores {
                assert_eq!(domain.newest_head(store, "d1").unwrap().size, 2);
            }
        });
    }

    #[test]
    fn a_head_on_a_host_with_no_ledger_is_absent_and_makes_none() {
        in_kit(|at| {
            let host = Host {
                data: Some(at.join("data")),
                ..Host::of_state(&at.join("state"))
            };
            let answer = gave(&host, tools_head("rollway", 1, None));
            assert_eq!(answer["error"]["kind"], "absent", "{answer}");
            assert!(answer.to_string().contains("timber init"), "{answer}");
            assert_eq!(answer.get("warning"), None, "{answer}");
            assert!(!at.join("data/timber/ledger").exists());
        });
    }

    #[test]
    fn a_head_on_an_attached_host_is_refused_and_one_that_does_not_read_is_unreadable() {
        in_kit(|at| {
            let host = host_with_a_machine(&at);
            let mut wrong = tools_head("rollway", 1, None);
            wrong["host"] = json!("hst-0");
            let answer = gave(&host, wrong);
            assert_eq!(answer["error"]["kind"], "unreadable", "{answer}");
            assert!(answer.to_string().contains("host"), "{answer}");
            crate::profiles::domain::tests::attach(&host.accounts().unwrap());
            let answer = gave(&host, tools_head("rollway", 1, None));
            assert_eq!(answer["error"]["kind"], "refused", "{answer}");
            let warning = answer["warning"].as_str().unwrap();
            assert!(warning.contains("after its attach"), "{warning}");
            assert_eq!(host.ledger().entries().unwrap().len(), 2);
        });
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
            assert_eq!(one.name, "v1.LocalDomainMade");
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
                assert_eq!(answer["error"]["kind"], "unreadable", "{answer}");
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

    /// A ledger of no kept key's file names how to say it,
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
            assert_eq!(answer["error"]["kind"], "absent", "{answer}");
            assert_eq!(answer["version"], 1, "{answer}");
            let what = answer["error"]["what"].as_str().unwrap();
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
                assert_eq!(answer["error"]["kind"], "unreadable", "{answer}");
                assert!(answer.to_string().contains("holds no entry"), "{answer}");
            }
        });
    }

    /// A ledger that timber read and that is not there was lost: neither
    /// question and no head is told that the computer never had one.
    #[test]
    fn a_ledger_that_is_gone_is_unreadable_and_never_absent() {
        in_kit(|at| {
            let host = host_with_a_machine(&at);
            let folder = at.join("data/timber/ledger/host");
            std::fs::remove_dir_all(&folder).unwrap();
            let missing = "entries 1 to 2 are missing";
            for about in [AboutHost::Ledger, AboutHost::SigningKey] {
                let answer = answered(Ok(about), &host.ledger());
                assert_eq!(answer["error"]["kind"], "unreadable", "{answer}");
                assert!(answer.to_string().contains(missing), "{answer}");
            }
            let answer = gave(&host, tools_head("rollway", 1, None));
            assert_eq!(answer["error"]["kind"], "unreadable", "{answer}");
            let warning = answer["warning"].as_str().unwrap();
            assert!(warning.contains(missing), "{warning}");
            let mut out = Vec::new();
            let entries = told(true, || entries(&host.ledger()), entries_text, &mut out);
            let key = || signing_key(&host.ledger());
            let key = told(true, key, signing_key_text, &mut out);
            assert_eq!((entries, key), (3, 3));
            assert!(!folder.exists());
        });
    }

    /// A folder that cannot be looked in may hold a ledger.
    #[test]
    fn a_folder_that_cannot_be_looked_in_is_unreadable() {
        let at = tempfile::TempDir::new().unwrap();
        std::fs::write(at.path().join("ledger"), "a file in the folder's place").unwrap();
        for about in [AboutHost::Ledger, AboutHost::SigningKey] {
            let answer = answered(Ok(about), &ledger(at.path()));
            assert_eq!(answer["error"]["kind"], "unreadable", "{answer}");
        }
    }

    /// A host whose data folder no variable places may have a ledger, so it
    /// is not told as one that has none.
    #[test]
    fn a_folder_that_no_variable_places_is_unreadable() {
        let at = tempfile::TempDir::new().unwrap();
        for about in [AboutHost::Ledger, AboutHost::SigningKey] {
            let answer = answered(Ok(about), &LocalLedger::under(None, at.path()));
            assert_eq!(answer["error"]["kind"], "unreadable", "{answer}");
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
                     entry 1  v1.LocalDomainMade  {AT}  {}\n",
                    one.leaf
                )
            );
        });
    }
}
