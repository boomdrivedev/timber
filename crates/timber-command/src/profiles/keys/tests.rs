//! The keys of a host's ledgers over its own ledger, opened alone, and an
//! account's copy, read by a serving process of the test's own that syncs
//! with weir's fake cloud: where a domain is found, when the serving
//! process is started, and what is unreadable naming the domain.

use std::io::Write as _;
use std::os::unix::net::UnixListener;
use std::sync::atomic::{AtomicUsize, Ordering};

use timber_fakes::{SoftKey, SoftType};
use timber_seams::domain::Ledger as _;
use timber_seams::keys::PrincipalKind;
use timber_seams::{ClaimKind, NamedSigner, SignedAs, Signer as _, SignerId, IN_TOTO};
use timber_verify::profiles::signer::host_key::{pae, NAMESPACE as CLAIMS};

use super::stand_in::{act, answering, dana, host_key, member, owner, write_to, Host, Log};
use super::stand_in::{ACCOUNT, CHUCK, DANA, DRIVE};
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
    let standing = |number| keys.standing(&domain, &owner().line(), &domain, Some(&place(number)));
    assert_eq!(standing(5), Ok(Standing::ForGood { entry: head }));
    assert_eq!(standing(6), Ok(Standing::Waits));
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
        keys.standing(&domain, &member().line(), &domain, None),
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
    let cloud = host.attach(ACCOUNT, &[], &log);
    host.serve(&host.leading());
    let (start, _) = starting(|| ());
    let keys = keys(&host, false, start);
    let second = keys.clone();
    assert_eq!(keys.holder(&domain, &member().line()), held(&domain, None));
    let revoked = log.revoke(CHUCK, &member(), &member());
    write_to(&cloud, &log.from(revoked));
    assert_eq!(
        second.holder(&domain, &member().line()),
        held(&domain, None),
        "a second handle read on its own"
    );
    keys.let_go()();
    assert_eq!(
        second.holder(&domain, &member().line()),
        held(&domain, Some(revoked))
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
        unreadable(keys.standing(&pinned, &member().line(), &own, None)),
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

/// What the profile of a person's key tells of a move that `key` signed,
/// where the policy lists `principal` as a person of `domain`.
fn told(
    person: &PersonKey,
    domain: &Digest,
    key: &SoftKey,
    principal: &Digest,
) -> SeamResult<timber_seams::Made> {
    let claim = timber_seams::Claim {
        subject: Digest::of(b"an index"),
        kind: ClaimKind::Promotion,
        revision: timber_seams::Revision::new("4f2a9c1"),
        build: None,
        body: serde_json::json!({}),
    };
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
    person.verify(&envelope, &[listing], SignedAs::Claim)
}

/// `answer`, a machine's move told as a person's, is refused naming the
/// machine.
fn is_a_machines(answer: SeamResult<timber_seams::Made>) {
    match answer {
        Err(SeamError::Refused(refused)) => {
            let said = refused.said.unwrap_or_default();
            assert!(said.contains("for the machine"), "{said}");
        }
        other => panic!("a machine's move answered {other:?}"),
    }
}

/// Only a member's key makes a person's act in an account's ledger, which
/// answers a machine's key as a machine's. Both keys are plain ones, which
/// mark no touch.
#[test]
fn only_a_members_key_makes_a_persons_act_in_an_accounts_ledger() {
    let host = Host::new();
    let (chuck, desk) = (
        SoftKey::new(SoftType::Plain, 21),
        SoftKey::new(SoftType::Plain, 22),
    );
    let mut log = Log::new();
    let first = log.first_key(CHUCK, &chuck);
    let registered = log.machine_key("desk", &desk, CHUCK, &chuck);
    let id = |entry| Digest::parse(&log.digest(entry)).unwrap();
    let domain = id(first);
    let _cloud = host.attach(ACCOUNT, &[], &log);
    host.serve(&host.leading());
    let (start, _) = starting(|| ());
    let keys = keys(&host, false, start);
    assert_eq!(
        keys.holder(&domain, &desk.line()),
        Ok(Holder::Held {
            principal: id(registered),
            kind: PrincipalKind::Machine,
            registered,
            revoked: None,
        })
    );
    let person = PersonKey::new(Box::new(keys));
    let member = told(&person, &domain, &chuck, &domain)
        .unwrap()
        .member
        .unwrap();
    assert_eq!(member.principal, domain);
    is_a_machines(told(&person, &domain, &desk, &id(registered)));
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
    is_a_machines(told(&person, &domain, &desk, &principal));
    assert_eq!(starts.load(Ordering::SeqCst), 0);
}
