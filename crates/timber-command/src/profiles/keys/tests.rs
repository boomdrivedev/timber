//! The keys of a host's ledgers over its own ledger, opened alone, and an
//! account's copy, read by a serving process of the test's own that syncs
//! with weir's fake cloud: where a domain is found, when the serving
//! process is started, and what is unreadable naming the domain.

use std::io::Write as _;
use std::os::unix::net::UnixListener;
use std::sync::atomic::{AtomicUsize, Ordering};

use timber_fakes::{all_own, none_own, SoftKey};
use timber_seams::domain::Ledger as _;
use timber_seams::keys::PrincipalKind;
use timber_seams::{ClaimKind, NamedSigner, SignedAs, Signer as _, SignerId, IN_TOTO};
use timber_verify::profiles::signer::host_key::{pae, NAMESPACE as CLAIMS};

use super::stand_in::{act, answering, dana, host_key, key_of, member, owner, write_to, Host, Log};
use super::stand_in::{ACCOUNT, ANOTHER, CHUCK, DANA, DRIVE};
use super::*;
use crate::profiles::drive_store::drive::open::{folders, local};
use crate::profiles::drive_store::drive::protocol::{Hello, PROTOCOL, SOCKET};
use crate::profiles::signer::person_key::PersonKey;

/// A starter that counts its starts and runs `then`.
fn starting(then: impl Fn() + Send + Sync + 'static) -> (Starter, Arc<AtomicUsize>) {
    let starts = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&starts);
    let start: Starter = Arc::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
        then();
        Ok(())
    });
    (start, starts)
}

/// The keys of `host`'s ledgers for a command of the drive `local`.
fn keys(host: &Host, job: bool, start: Starter) -> HostKeys {
    HostKeys::new(
        host.state.path(),
        &local(),
        LocalLedger::at(&folders(host.state.path())),
        Some(&host.accounts()),
        job,
        Ok(timber_seams::RepositoryName {
            owner: "acme".into(),
            name: "app".into(),
        }),
        start,
    )
}

/// An account's ledger whose first entry registers `chuck`'s key, and its
/// domain.
fn chucks() -> (Log, Digest) {
    let mut log = Log::new();
    log.first_key(CHUCK, &member());
    let domain = Digest::parse(&log.domain()).unwrap();
    (log, domain)
}

/// The answer of a key that a member of an account holds.
fn held(principal: &Digest, revoked: Option<u64>) -> SeamResult<Holder> {
    held_by(principal, PrincipalKind::Member, revoked)
}

fn held_by(principal: &Digest, kind: PrincipalKind, revoked: Option<u64>) -> SeamResult<Holder> {
    Ok(Holder::Held {
        principal: principal.clone(),
        kind,
        registered: 1,
        revoked,
    })
}

/// An unreadable answer, what it names and what it says.
fn unreadable<T: std::fmt::Debug>(answer: SeamResult<T>) -> (String, String) {
    match answer {
        Err(SeamError::Unreadable(u)) => (u.what, u.said.unwrap_or_default()),
        other => panic!("answered {other:?}"),
    }
}

/// The host's own domain is answered from `ledger_local`, which is let go
/// after its one read, with no serving process started, and an act by the
/// heads of its store.
#[test]
fn the_hosts_own_domain_is_read_from_ledger_local_and_let_go() {
    let host = Host::new();
    let domain = host.makes_domain();
    let head = host.writes_head("local", 5);
    let (start, starts) = starting(|| ());
    let keys = keys(&host, false, start);
    assert_eq!(
        keys.holder(&domain, &owner().line()),
        held_by(&domain, PrincipalKind::Owner, None),
        "the owner's id is the first entry's digest"
    );
    assert_eq!(keys.holder(&domain, &dana().line()), Ok(Holder::Never));
    let place = |number| Place {
        drive: "local".into(),
        host: "local".into(),
        ..act(number)
    };
    let by = |number, own: &OwnTree| {
        keys.standing(&domain, &owner().line(), &domain, Some(&place(number)), own)
    };
    let standing = |number| by(number, &all_own);
    assert_eq!(standing(5), Ok(Standing::ForGood { entry: head }));
    assert_eq!(standing(6), Ok(Standing::Waits));
    assert_eq!(
        by(5, &none_own),
        Ok(Standing::Waits),
        "a head of another tree holds an act"
    );
    let other = LocalLedger::at(&folders(host.state.path())).waiting(std::time::Duration::ZERO);
    assert_eq!(other.entries().unwrap().len(), 3, "the store was kept");
    assert_eq!(starts.load(Ordering::SeqCst), 0);
}

/// account-ledger-copy: No serving process. The process is started at the
/// first ask of a key, not before, and answers from the account's copy.
#[test]
fn an_accounts_domain_starts_the_serving_process_where_none_answers() {
    let host = Host::new();
    let (log, domain) = chucks();
    let _cloud = host.attach(ACCOUNT, &[DRIVE], &log);
    let (leading, state) = (host.leading(), host.state.path().to_path_buf());
    let (start, starts) = starting(move || answering(&state, &leading));
    let keys = keys(&host, false, start);
    assert_eq!(starts.load(Ordering::SeqCst), 0);
    assert!(!host.state.path().join("stores").exists());
    assert_eq!(keys.holder(&domain, &member().line()), held(&domain, None));
    assert_eq!(
        keys.standing(&domain, &member().line(), &domain, None, &all_own),
        Ok(Standing::Waits)
    );
    assert_eq!(starts.load(Ordering::SeqCst), 1);
    assert!(host.holds_copy(ACCOUNT));
}

/// A command counts every act against one read until it lets its store go,
/// and reads again after.
#[test]
fn a_let_go_reads_the_ledgers_again() {
    let host = Host::new();
    let (mut log, domain) = chucks();
    let line = key_of(ANOTHER).line();
    let cloud = host.attach(ACCOUNT, &[], &log);
    host.serve(&host.leading());
    let (start, _) = starting(|| ());
    let keys = keys(&host, false, start);
    let second = keys.clone();
    assert_eq!(keys.holder(&domain, &line), Ok(Holder::Never));
    let registered = log.host_key(ANOTHER);
    write_to(&cloud, &log.from(registered));
    assert_eq!(
        second.holder(&domain, &line),
        Ok(Holder::Never),
        "a second handle read on its own"
    );
    keys.let_go()();
    assert_eq!(
        second.holder(&domain, &line),
        Ok(Holder::Held {
            principal: Digest::parse(&log.digest(registered)).unwrap(),
            kind: PrincipalKind::Host,
            registered,
            revoked: None,
        })
    );
}

/// account-ledger-copy: A process that a newer timber started.
#[test]
fn a_serving_process_of_another_version_is_unreadable_naming_both() {
    let host = Host::new();
    let (log, domain) = chucks();
    let _cloud = host.attach(ACCOUNT, &[], &log);
    let listener = UnixListener::bind(host.state.path().join(SOCKET)).unwrap();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let other = Hello {
                protocol: PROTOCOL - 1,
                ..Hello::of(&crate::version::word(), false)
            };
            let _ = writeln!(stream, "{}", serde_json::to_string(&other).unwrap());
        }
    });
    let (start, starts) = starting(|| ());
    let (what, said) = unreadable(keys(&host, false, start).holder(&domain, &member().line()));
    assert!(what.contains(domain.as_str()), "{what}");
    assert!(
        said.contains(&format!("protocol {}", PROTOCOL - 1))
            && said.contains(&format!("speaks {PROTOCOL}")),
        "{said}"
    );
    assert_eq!(starts.load(Ordering::SeqCst), 0);
}

/// account-ledger-copy: a serving process that cannot be started is
/// unreadable naming the ledger and why.
#[test]
fn a_serving_process_that_cannot_be_started_is_unreadable_saying_why() {
    let host = Host::new();
    let (log, domain) = chucks();
    let _cloud = host.attach(ACCOUNT, &[], &log);
    let start: Starter = Arc::new(|| {
        Err(SeamError::unreadable(
            &Source::new(Seam::Host, "serve"),
            "timber serve",
            Some("no such program".into()),
        ))
    });
    let (what, said) = unreadable(keys(&host, false, start).holder(&domain, &member().line()));
    assert!(what.contains(domain.as_str()), "{what}");
    assert!(said.contains("no such program"), "{said}");
}

/// account-ledger-copy: A policy that pins another account. The answer
/// names the domain asked and those the host holds, its own among them.
#[test]
fn a_domain_that_no_ledger_of_the_host_holds_is_unreadable_naming_it() {
    let host = Host::new();
    let own = host.makes_domain();
    let mut log = Log::new();
    log.first_key(DANA, &dana());
    let _cloud = host.attach(ACCOUNT, &[], &log);
    host.serve(&host.leading());
    let (start, _) = starting(|| ());
    let keys = keys(&host, false, start);
    let pinned = Digest::of(b"another account's first entry");
    for (what, said) in [
        unreadable(keys.holder(&pinned, &member().line())),
        unreadable(keys.standing(&pinned, &member().line(), &own, None, &all_own)),
    ] {
        assert!(what.contains(pinned.as_str()), "{what}");
        assert!(
            said.contains(&log.domain()) && said.contains(own.as_str()),
            "{said}"
        );
    }
}

/// A host that no account attaches starts no serving process to learn so.
#[test]
fn a_host_attached_to_no_account_starts_nothing() {
    let host = Host::new();
    let (_, domain) = chucks();
    let (start, starts) = starting(|| ());
    let (what, said) = unreadable(keys(&host, false, start).holder(&domain, &member().line()));
    assert!(what.contains(domain.as_str()), "{what}");
    assert!(said.contains("no host.toml attaches"), "{said}");
    assert_eq!(starts.load(Ordering::SeqCst), 0);
    assert!(!host.state.path().join("stores").exists());
}

/// account-ledger-copy: A CI job. It neither starts nor asks a serving
/// process, and the answer names the domain.
#[test]
fn in_a_ci_job_an_accounts_domain_is_unreadable_naming_it() {
    let host = Host::new();
    let (log, domain) = chucks();
    let _cloud = host.attach(ACCOUNT, &[], &log);
    host.serve(&host.leading());
    let (start, starts) = starting(|| ());
    let (what, said) = unreadable(keys(&host, true, start).holder(&domain, &member().line()));
    assert!(what.contains(domain.as_str()), "{what}");
    assert!(said.contains("CI job"), "{said}");
    assert_eq!(starts.load(Ordering::SeqCst), 0);
    assert!(!host.holds_copy(ACCOUNT), "the serving process was asked");
}

/// A move that `key` signed, and a listing of `principal` as a person of
/// `domain`.
fn a_move(
    domain: &Digest,
    key: &SoftKey,
    principal: &Digest,
) -> (timber_seams::Envelope, NamedSigner) {
    let claim = timber_seams::Claim {
        subject: Digest::of(b"an index"),
        kind: ClaimKind::Promotion,
        revision: timber_seams::Revision::new("4f2a9c1"),
        build: None,
        body: serde_json::json!({}),
    };
    let claim = claim.naming(&timber_seams::Origin::NONE, None);
    let payload = claim.payload();
    let sig = key.sign(CLAIMS, &pae(IN_TOTO, &payload)).unwrap();
    let envelope = timber_seams::Envelope::signed(
        IN_TOTO,
        payload,
        timber_seams::Signature {
            signer: SignerId::new("listed"),
            keyid: String::new(),
            sig: sig.into_bytes(),
            material: None,
        },
    );
    let listing = NamedSigner {
        id: SignerId::new("listed"),
        verified_by: format!("{principal}@acme"),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: Some(timber_seams::Root {
            name: "acme".into(),
            domain: domain.clone(),
        }),
        machines: None,
        installations: None,
    };
    (envelope, listing)
}

/// What the profile of a person's key tells of a move that `key` signed,
/// where the policy lists `principal` as a person of `domain`.
fn told(
    person: &PersonKey,
    domain: &Digest,
    key: &SoftKey,
    principal: &Digest,
) -> SeamResult<timber_seams::Made> {
    let (envelope, listing) = a_move(domain, key, principal);
    person.verify(&envelope, &[listing], SignedAs::Claim)
}

/// `answer`, the move of a principal of `kind`, which is no person, told as a
/// person's, is refused naming the kind.
fn is_no_persons(answer: SeamResult<timber_seams::Made>, kind: PrincipalKind) {
    match answer {
        Err(SeamError::Refused(refused)) => {
            let said = refused.said.unwrap_or_default();
            assert!(said.contains(&format!("for the {kind}")), "{said}");
        }
        other => panic!("the {kind}'s move answered {other:?}"),
    }
}

/// Only a member's key makes a person's act in an account's ledger, which
/// answers a host's key as a host's. The check of the member's signature is a
/// fake that answers that it holds and a touch made it, since no key of a
/// test marks one (no-gate-task-signs-with-a-persons-key).
#[test]
fn only_a_members_key_makes_a_persons_act_in_an_accounts_ledger() {
    let host = Host::new();
    let (mut log, domain) = chucks();
    let registered = log.host_key(ANOTHER);
    let principal = Digest::parse(&log.digest(registered)).unwrap();
    let _cloud = host.attach(ACCOUNT, &[], &log);
    host.serve(&host.leading());
    let (start, _) = starting(|| ());
    let person = PersonKey::new(Box::new(keys(&host, false, start)));
    let (envelope, listing) = a_move(&domain, &member(), &domain);
    let made = person
        .told_by_a_fake(&envelope, &[listing], &|_| {
            Ok((member().public_key(), weir_sign::Touch::Yes))
        })
        .unwrap()
        .member
        .unwrap();
    assert_eq!((made.principal, made.touch), (domain.clone(), true));
    is_no_persons(
        told(&person, &domain, &key_of(ANOTHER), &principal),
        PrincipalKind::Host,
    );
}

/// Only the owner's key makes a person's act in the host's own domain,
/// whose `ledger_local` answers a machine's key as a machine's.
#[test]
fn only_the_owners_key_makes_a_persons_act_in_the_hosts_own_ledger() {
    let host = Host::new();
    let domain = host.makes_domain();
    host.writes_head("local", 5);
    let (start, starts) = starting(|| ());
    let keys = keys(&host, false, start);
    let desk = host_key();
    let Ok(Holder::Held {
        principal,
        kind: PrincipalKind::Machine,
        ..
    }) = keys.holder(&domain, &desk.line())
    else {
        panic!("the host's key is no machine's");
    };
    let person = PersonKey::new(Box::new(keys));
    is_no_persons(
        told(&person, &domain, &desk, &principal),
        PrincipalKind::Machine,
    );
    assert_eq!(starts.load(Ordering::SeqCst), 0);
}

/// account-ledger-copy: A domain that this host holds no copy of. The host's
/// own domain and an attached account's are held, each other domain is not,
/// and a CI job and a host that no account attaches hold no account's; none
/// of these is unreadable.
#[test]
fn a_domain_is_unheld_only_where_this_host_holds_no_copy_of_its_ledger() {
    let host = Host::new();
    let own = host.makes_domain();
    let (log, domain) = chucks();
    let (start, starts) = starting(|| ());
    let alone = keys(&host, false, Arc::clone(&start));
    assert_eq!(alone.unheld(&own), Ok(None));
    let why = alone.unheld(&domain).unwrap().expect("no account attaches");
    assert!(why.contains("no host.toml attaches"), "{why}");

    let _cloud = host.attach(ACCOUNT, &[], &log);
    host.serve(&host.leading());
    let attached = keys(&host, false, Arc::clone(&start));
    assert_eq!(attached.unheld(&own), Ok(None));
    assert_eq!(attached.unheld(&domain), Ok(None));
    let another = Digest::of(b"another account's first entry");
    let why = attached.unheld(&another).unwrap().expect("another domain");
    assert!(why.contains(&log.domain()), "{why}");

    let job = keys(&host, true, start);
    assert_eq!(job.unheld(&own), Ok(None));
    let why = job.unheld(&domain).unwrap().expect("a CI job");
    assert!(why.contains("CI job"), "{why}");
    assert_eq!(starts.load(Ordering::SeqCst), 0);
}

/// A `host.toml` that does not read may attach the host to the domain's
/// account, so whether the host holds a copy is unreadable, never none.
#[test]
fn an_attachment_that_does_not_read_leaves_the_copy_unreadable() {
    let host = Host::new();
    let folder = host.accounts().join(ACCOUNT);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("host.toml"), "not a table").unwrap();
    let (_, domain) = chucks();
    let (start, _) = starting(|| ());
    let (what, _) = unreadable(keys(&host, false, start).unheld(&domain));
    assert!(what.contains(domain.as_str()), "{what}");
}

/// The command's own write to the host's ledger is read by its next ask.
#[test]
fn the_hosts_own_ledger_is_read_again_once_the_command_wrote_to_it() {
    let host = Host::new();
    let domain = host.makes_domain();
    host.writes_head("local", 5);
    let (start, _) = starting(|| ());
    let ledger = LocalLedger::at(&folders(host.state.path()));
    let keys = HostKeys::new(
        host.state.path(),
        &local(),
        ledger.clone(),
        None,
        false,
        Ok(timber_seams::RepositoryName {
            owner: "acme".into(),
            name: "app".into(),
        }),
        start,
    );
    let desk = host_key().line();
    let revoked = || match keys.holder(&domain, &desk) {
        Ok(Holder::Held { revoked, .. }) => revoked,
        other => panic!("the host's key answered {other:?}"),
    };
    assert_eq!(revoked(), None);
    let entry = revokes(&ledger, &desk);
    assert_eq!(revoked(), Some(entry));
}

/// The owner's revocation of `key` in `ledger`, the host's own; its entry.
fn revokes(ledger: &LocalLedger, key: &KeyLine) -> u64 {
    let held = timber_core::domain::read(&ledger.entries().unwrap())
        .unwrap()
        .unwrap();
    let print = timber_core::domain::fingerprint(key);
    let at = "2026-12-14T10:00:00Z";
    let Ok(timber_core::domain::Revocation::Ask(ask)) =
        timber_core::domain::ask_revoke(&held, &owner().line(), &print, at)
    else {
        panic!("the key is not revoked")
    };
    let signature = owner()
        .sign(timber_core::domain::NAMESPACE, &ask.message)
        .unwrap();
    let signed = ask.signed(timber_seams::domain::Sshsig::new(signature), None);
    ledger.append(Some(&ask.head), &signed).unwrap().number
}

/// domain-ledger: A removed key stays removed where the ledger is gone. No ask
/// answers that the host holds no ledger of the domain, on which the policy
/// alone would count the key.
#[test]
fn a_revoked_key_is_unreadable_and_never_unheld_once_the_ledger_is_gone() {
    let host = Host::new();
    let domain = host.makes_domain();
    host.writes_head("local", 5);
    let ledger = LocalLedger::at(&folders(host.state.path()));
    let desk = host_key().line();
    let entry = revokes(&ledger, &desk);
    let store = ledger.folder().unwrap();
    drop(ledger);
    std::fs::remove_dir_all(&store).unwrap();
    let (start, starts) = starting(|| ());
    let keys = || keys(&host, false, Arc::clone(&start));
    for (what, said) in [
        unreadable(keys().unheld(&domain)),
        unreadable(keys().holder(&domain, &desk)),
        unreadable(keys().standing(&domain, &desk, &domain, None, &all_own)),
    ] {
        assert!(what.contains("this computer's ledger of keys"), "{what}");
        let missing = format!("entries 1 to {entry} are missing");
        assert!(said.contains(&missing), "{said}");
    }
    assert_eq!(starts.load(Ordering::SeqCst), 0);
    assert!(!store.exists());
}
