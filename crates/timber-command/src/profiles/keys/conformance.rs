//! The keys' group over the profile, once with the domain in the store
//! `ledger_local` and once with it in an account's ledger, whose copy a
//! serving process of the rig's own syncs with weir's fake cloud.

use timber_conformance::seams::keys::{self, KeysRig, Registered, Written};
use timber_conformance::{run, Rig};
use timber_core::domain::{ask_person_key, ask_revoke, read, Ask, Domain, Revocation, NAMESPACE};
use timber_fakes::SoftKey;
use timber_seams::domain::{Ledger, Sshsig};
use timber_seams::keys::PrincipalKind;
use weir_resident::kit::cloud::HOST;

use super::stand_in::{
    act, key_of, member, owner, owners_second, Host, Log, ACCOUNT, ANOTHER, CHUCK,
};
use super::*;
use crate::profiles::drive_store::drive::open::{folders, local};

/// The keys of a host that holds the one ledger the rig wrote.
struct HostRig {
    name: &'static str,
    keys: HostKeys,
    written: Written,
    /// The host, whose folders and cloud the keys read, dropped after them.
    _host: Host,
}

impl HostRig {
    fn new(name: &'static str, host: Host, written: Written) -> HostRig {
        let keys = HostKeys::new(
            host.state.path(),
            &local(),
            LocalLedger::at(&folders(host.state.path())),
            Some(&host.accounts()),
            false,
            Ok(timber_seams::RepositoryName {
                owner: "acme".into(),
                name: "app".into(),
            }),
            Arc::new(|| panic!("the rig's serving process answers already")),
        );
        HostRig {
            name,
            keys,
            written,
            _host: host,
        }
    }
}

impl Rig for HostRig {
    fn profile(&self) -> String {
        self.name.into()
    }
}

impl KeysRig for HostRig {
    fn keys(&self) -> &dyn LedgerKeys {
        &self.keys
    }

    fn written(&self) -> Written {
        self.written.clone()
    }
}

fn registered(key: &SoftKey, principal: &Digest, kind: PrincipalKind, entry: u64) -> Registered {
    Registered {
        key: key.line(),
        principal: principal.clone(),
        kind,
        entry,
    }
}

/// The host's own ledger: the owner's first key, their second, a head of
/// timber's store in the drive `local` at size 5, and the revocation of the
/// second, signed by the first.
fn over_ledger_local() -> HostRig {
    let host = Host::new();
    let made = host.makes_domain();
    // Each writer opens the store for its one write and lets it go.
    let read_now = || {
        read(
            &LocalLedger::at(&folders(host.state.path()))
                .entries()
                .unwrap(),
        )
    };
    let domain = || -> Domain { read_now().unwrap().expect("the domain was made") };
    let signed = |key: &SoftKey, message: &[u8]| Sshsig::new(key.sign(NAMESPACE, message).unwrap());
    let write = |ask: &Ask| {
        let possession = ask.possession.as_ref().map(|m| signed(&owners_second(), m));
        let event = ask.signed(signed(&owner(), &ask.message), possession);
        let ledger = LocalLedger::at(&folders(host.state.path()));
        ledger.append(Some(&ask.head), &event).unwrap().number
    };
    let at = "2026-12-14T10:00:00Z";
    let second =
        write(&ask_person_key(&domain(), &owner().line(), &owners_second().line(), at).unwrap());
    let head = host.writes_head("local", 5);
    let fingerprint = timber_core::domain::fingerprint(&owners_second().line());
    let Revocation::Ask(ask) = ask_revoke(&domain(), &owner().line(), &fingerprint, at).unwrap()
    else {
        panic!("the second key is revoked already");
    };
    let revocation = write(&ask);
    let place = |number| Place {
        drive: "local".into(),
        host: "local".into(),
        ..act(number)
    };
    let written = Written {
        stands: registered(&owner(), &made, PrincipalKind::Owner, 1),
        revoked: registered(&owners_second(), &made, PrincipalKind::Owner, second),
        domain: made,
        revocation: Some(revocation),
        head,
        held: place(5),
        waiting: place(6),
        late: place(7),
    };
    HostRig::new("ledger_local", host, written)
}

/// An account's ledger: `chuck`'s key, another host's, and a head of timber's
/// store at size 5. No key is revoked in it, since a member signs a revocation
/// with a touch, which no key of a test marks
/// (no-gate-task-signs-with-a-persons-key).
fn over_an_accounts_copy() -> HostRig {
    let host = Host::new();
    let mut log = Log::new();
    let first = log.first_key(CHUCK, &member());
    let second = log.host_key(ANOTHER);
    log.host_key(HOST);
    let head = log.head(5);
    host.attach(ACCOUNT, &[], &log);
    host.serve(&host.leading());
    let id = |entry| Digest::parse(&log.digest(entry)).unwrap();
    let written = Written {
        domain: id(first),
        stands: registered(&member(), &id(first), PrincipalKind::Member, first),
        revoked: registered(&key_of(ANOTHER), &id(second), PrincipalKind::Host, second),
        revocation: None,
        head,
        held: act(5),
        waiting: act(6),
        late: act(7),
    };
    HostRig::new("an account's copy", host, written)
}

#[test]
fn the_keys_group_over_ledger_local() {
    let report = run(keys::GROUP, &keys::scenarios(), &|| {
        Box::new(over_ledger_local())
    });
    assert_eq!(report.not_applicable, [], "{report}");
    report.assert();
}

#[test]
fn the_keys_group_over_an_accounts_copy() {
    let report = run(keys::GROUP, &keys::scenarios(), &|| {
        Box::new(over_an_accounts_copy())
    });
    assert_eq!(report.not_applicable, [], "{report}");
    report.assert();
}
