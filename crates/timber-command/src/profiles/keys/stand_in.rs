//! A test's account's ledger, built event by event as the kit's fake cloud
//! writes it, each key event signed in `timber-key` by keys made in
//! software, and the host's copy of it, opened as timber opens one and
//! synced with that fake cloud on 127.0.0.1, which reaches no other
//! network (weir-residents-kit-makes-a-unit-test-the-easy-test).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use ed25519_dalek::{Signer as _, SigningKey};
use serde_json::{json, Value};
use tempfile::TempDir;
use timber_core::domain::{ask_machine_key, origin, NAMESPACE};
use timber_fakes::{SoftKey, SoftType};
use timber_seams::domain::{head_of as after_of, KeyEvent, Ledger as _, Root, Sshsig, StoreHead};
use timber_seams::keys::Place;
use timber_seams::Digest;
use timber_verify::export::{TreeHash, TIMBER_STORE};
use weir_attach::HeadWords;
use weir_ledger::Words;
use weir_resident::kit::cloud::{head_note, CLIENT, DOMAIN, HOST, SESSION};
use weir_resident::kit::Cloud;
use weir_resident::sync::Tokens;
use weir_resident::tasks::Tasks;

use super::account::{store_id, Copy};
use crate::commands::serve::drive_store::Leading;
use crate::commands::serve::host::Host as ServeHost;
use crate::profiles::domain::open::leaf;
use crate::profiles::domain::LocalLedger;
use crate::profiles::drive_store::drive::open::{call_labels, folders, Accounts, STORE};
use crate::profiles::drive_store::drive::protocol::SOCKET;

/// The account whose ledger a test writes.
pub(crate) const ACCOUNT: &str = "acct-1";

/// The drive of the acts of a test.
pub(crate) const DRIVE: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// The members of the account, by their ids.
pub(crate) const CASEY: &str = "mbr-00000000-0000-4000-9000-000000000001";
pub(crate) const DANA: &str = "mbr-00000000-0000-4000-9000-000000000002";

/// Another host of the account than [`HOST`].
pub(crate) const ANOTHER: &str = "hst-00000000000000000000000000000002";

/// The attach code of each host's registration.
const CODE: &str = "2a9d4f6c-3e1b-4a7d-8c5e-9f0b1d2e3c4a";

/// The cloud's origin and the attach code's digest that each host's attach
/// binds.
const ORIGIN: &str = "https://cloud.example";
const CODE_DIGEST: &str = "sha256:85bd7254a391e33fcc25fb2d7a9a3db401ad257d0f107b2f77a73afb41abd7f9";

/// The seeds of the plain keys of the test's own host and of any other.
const HOST_SEED: u8 = 9;
const ANOTHER_SEED: u8 = 11;

/// [`CASEY`]'s key, of the one type that the schema of
/// `v1.FirstKeyRegistered` takes. Its signature marks no touch
/// (no-gate-task-signs-with-a-persons-key), so weir's reader counts none.
pub(crate) fn member() -> SoftKey {
    SoftKey::new(SoftType::EcdsaSk, 1)
}

/// [`DANA`]'s key, of [`member`]'s type.
pub(crate) fn dana() -> SoftKey {
    SoftKey::new(SoftType::EcdsaSk, 2)
}

/// The key of the owner of the host's own domain, a plain one, which signs
/// that domain's key events.
pub(crate) fn owner() -> SoftKey {
    SoftKey::new(SoftType::Plain, 101)
}

/// The second key of the owner of the host's own domain.
pub(crate) fn owners_second() -> SoftKey {
    SoftKey::new(SoftType::Plain, 102)
}

/// The event `number` of timber's store in [`DRIVE`].
pub(crate) fn act(number: u64) -> Place {
    Place {
        store: "timber".into(),
        drive: DRIVE.into(),
        host: HOST.into(),
        number,
    }
}

/// The words of the fake cloud's heads and of timber's calls.
pub(crate) fn words() -> Words {
    Words::new(HeadWords::new(DOMAIN, "example").unwrap(), call_labels())
}

/// A runtime of the test's own, on the real clock.
pub(crate) fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap()
}

/// A ledger's events, each `(name, args)` in order, and the digest of each
/// principal's last key event.
#[derive(Debug, Default)]
pub(crate) struct Log {
    events: Vec<(&'static str, Value)>,
    last: BTreeMap<String, String>,
}

impl Log {
    pub(crate) fn new() -> Log {
        Log::default()
    }

    /// Appends the event `name` with `args`, and gives its entry.
    pub(crate) fn push(&mut self, name: &'static str, args: Value) -> u64 {
        self.events.push((name, args));
        self.events.len() as u64
    }

    fn push_key(&mut self, of: &str, name: &'static str, args: Value) -> u64 {
        let entry = self.push(name, args);
        self.last.insert(of.to_string(), self.digest(entry));
        entry
    }

    /// The digest of the entry `entry`, as the fake cloud writes it.
    pub(crate) fn digest(&self, entry: u64) -> String {
        let (name, args) = &self.events[usize::try_from(entry - 1).unwrap()];
        leaf(&timber_verify::export::Event {
            number: entry,
            parent: entry - 1,
            name: (*name).to_string(),
            args: args.clone(),
            client: CLIENT.to_string(),
            session: SESSION.to_string(),
        })
    }

    /// The domain's digest, that of the first entry.
    pub(crate) fn domain(&self) -> String {
        self.digest(1)
    }

    /// The events from the entry `from` on.
    pub(crate) fn from(&self, from: u64) -> Vec<(&'static str, Value)> {
        self.events[usize::try_from(from - 1).unwrap()..].to_vec()
    }

    /// Appends the first key of the member `of`, for which their sign-in five
    /// minutes before it stands, and gives its entry. A sign-in stands for
    /// one within ten minutes alone.
    pub(crate) fn first_key(&mut self, of: &str, key: &SoftKey) -> u64 {
        self.push_key(
            of,
            "v1.FirstKeyRegistered",
            json!({
                "member": of,
                "credential": "credential-1",
                "key": key.line(),
                "vouchedBy": {"is": "sign_in", "signedIn": "2026-12-14T08:55:00Z"},
                "at": "2026-12-14T09:00:00Z",
            }),
        )
    }

    /// Appends the revocation of the member `of`'s `key` by themself,
    /// signed by `signer`, and gives its entry. No key of a test marks a
    /// touch, so weir's reader refuses it, as it does each revocation of an
    /// account's ledger that a test can write
    /// (no-gate-task-signs-with-a-persons-key).
    pub(crate) fn revoke(&mut self, of: &str, key: &SoftKey, signer: &SoftKey) -> u64 {
        let previous = self.last[of].clone();
        let line = key.line();
        let act: String = [
            "timber-key/1",
            "revoked",
            &self.domain(),
            of,
            line.as_str(),
            &previous,
            of,
        ]
        .map(|line| format!("{line}\n"))
        .concat();
        let args = json!({
            "member": of,
            "key": line,
            "by": of,
            "previous": previous,
            "signature": signer.sign("timber-key", act.as_bytes()).unwrap(),
            "at": "2026-12-14T11:00:00Z",
        });
        self.push_key(of, "v1.MemberKeyRevoked", args)
    }

    /// Appends the registration of the key of `host`, [`key_of`], as the
    /// cloud writes it at the host's attach, which the key signed, and gives
    /// its entry.
    pub(crate) fn host_key(&mut self, host: &str) -> u64 {
        let args = json!({
            "host": host,
            "key": key_of(host).line(),
            "code": CODE,
            "signed": attach_signed(host),
            "at": "2026-12-14T09:30:00Z",
        });
        self.push_key(host, "v1.HostKeyRegistered", args)
    }

    /// Appends a head of timber's store in [`DRIVE`] at `size`, and gives
    /// its entry.
    pub(crate) fn head(&mut self, size: u64) -> u64 {
        self.head_of(DRIVE, HOST, size)
    }

    /// Appends a head of timber's store in `drive`, written by `host`, at
    /// `size`, and gives its entry.
    pub(crate) fn head_of(&mut self, drive: &str, host: &str, size: u64) -> u64 {
        self.head_signed(drive, host, size, &key_of(host))
    }

    /// Appends a head of timber's store in `drive`, which names `host`, at
    /// `size`, signed by `key`, and gives its entry.
    pub(crate) fn head_signed(&mut self, drive: &str, host: &str, size: u64, key: &SoftKey) -> u64 {
        let args = head_args(
            json!({"is": "host", "host": host}),
            (STORE, drive, size),
            checkpoint(key, drive, host, size),
        );
        self.push("v1.HeadWritten", args)
    }

    /// Appends the hourly head of timber's store in [`DRIVE`] at `size`, as the
    /// store's object in the cloud writes it, signed by the key of `seed`,
    /// and gives its entry. The cloud's heads are signed by the key of the
    /// kit's own seed.
    pub(crate) fn hourly_head(&mut self, size: u64, seed: [u8; 32]) -> u64 {
        self.hourly_head_of(TIMBER_STORE, STORE, size, seed)
    }

    /// Appends the hourly head of the store `store` in [`DRIVE`], as its object,
    /// whose class is `class`, writes it, at `size`, signed by the key of
    /// `seed`, and gives its entry.
    pub(crate) fn hourly_head_of(
        &mut self,
        class: &str,
        store: &str,
        size: u64,
        seed: [u8; 32],
    ) -> u64 {
        let origin = format!("{DOMAIN}/{class}/{store}_{DRIVE}");
        let args = head_args(
            json!({"is": "cloud"}),
            (store, DRIVE, size),
            head_note(&origin, size, TREE, seed),
        );
        self.push("v1.HeadWritten", args)
    }
}

/// The fake cloud, which holds a ledger, and the host's copy of it in a
/// state folder of its own.
pub(crate) struct Scene {
    state: TempDir,
    pub(crate) cloud: Cloud,
    tasks: Tasks,
    pub(crate) copy: Copy,
}

impl Scene {
    /// The scene whose cloud wrote every event of `log`, and whose copy
    /// has taken no head.
    pub(crate) async fn over(log: &Log) -> Scene {
        let state = TempDir::new().unwrap();
        let cloud = Cloud::serve().await;
        let tasks = Tasks::new();
        let copy = Copy::open(
            state.path(),
            ACCOUNT,
            cloud.attached(state.path(), ACCOUNT),
            words(),
            tasks.tracker(),
            tasks.token().child_token(),
        )
        .await
        .unwrap();
        let scene = Scene {
            state,
            cloud,
            tasks,
            copy,
        };
        scene.write(&log.from(1));
        scene
    }

    /// timber's state folder of the scene.
    pub(crate) fn state(&self) -> &Path {
        self.state.path()
    }

    /// The copy shut and opened again, as a host's next serving process
    /// opens it, with `between` run while it is shut.
    pub(crate) async fn again(self, between: impl FnOnce(&Path)) -> Scene {
        self.copy.shut().await;
        let Scene {
            state,
            cloud,
            tasks,
            copy,
        } = self;
        drop(copy);
        between(state.path());
        let copy = Copy::open(
            state.path(),
            ACCOUNT,
            cloud.attached(state.path(), ACCOUNT),
            words(),
            tasks.tracker(),
            tasks.token().child_token(),
        )
        .await
        .unwrap();
        Scene {
            state,
            cloud,
            tasks,
            copy,
        }
    }

    /// The copy's store's id.
    pub(crate) fn id(&self) -> String {
        store_id(ACCOUNT)
    }

    /// Writes each of `events` as the cloud's own.
    pub(crate) fn write(&self, events: &[(&'static str, Value)]) {
        write_to(&self.cloud, events);
    }

    /// Shuts the copy and ends the scene.
    pub(crate) async fn end(self) {
        self.copy.shut().await;
        self.tasks.tracker().close();
        drop(self.state);
    }
}

/// A host with a state folder and an accounts folder of its own, whose
/// clouds and serving process a test stands in, each cloud on a runtime of
/// the host's.
pub(crate) struct Host {
    pub(crate) state: TempDir,
    runtime: tokio::runtime::Runtime,
    tokens: RefCell<Option<Arc<dyn Tokens>>>,
}

impl Host {
    /// A host that no account attaches.
    pub(crate) fn new() -> Host {
        Host {
            state: TempDir::new().unwrap(),
            runtime: runtime(),
            tokens: RefCell::new(None),
        }
    }

    /// The host's accounts folder.
    pub(crate) fn accounts(&self) -> PathBuf {
        self.state.path().join("accounts")
    }

    /// Attaches the host to `account`, whose `host.toml` names each drive
    /// of `drives`, at a cloud that wrote every event of `log`.
    pub(crate) fn attach(&self, account: &str, drives: &[&str], log: &Log) -> Cloud {
        let folder = self.accounts().join(account);
        std::fs::create_dir_all(&folder).unwrap();
        let cloud = self.runtime.block_on(Cloud::serve());
        let attached = cloud.attached(&folder, account);
        let mut attachment = weir_attach::read_attachment(&attached.host_toml)
            .unwrap()
            .expect("the host is attached");
        attachment
            .drives
            .extend(drives.iter().map(|drive| weir_attach::Drive {
                id: (*drive).to_string(),
                name: None,
                stores: vec![STORE.to_string()],
            }));
        weir_attach::write_attachment(&attached.host_toml, &attachment).unwrap();
        *self.tokens.borrow_mut() = Some(attached.tokens);
        write_to(&cloud, &log.from(1));
        cloud
    }

    /// The host's serving process, its stores synced with the clouds.
    pub(crate) fn leading(&self) -> Arc<Leading> {
        let accounts = match &*self.tokens.borrow() {
            Some(tokens) => Accounts::with_tokens(&self.accounts(), tokens.clone()),
            None => Accounts::at(&self.accounts()),
        };
        Arc::new(
            Leading::new(self.state.path(), Some(accounts))
                .unwrap()
                .under(words()),
        )
    }

    /// `leading` answering on the socket of the host's state folder, from a
    /// thread of its own.
    pub(crate) fn serve(&self, leading: &Arc<Leading>) {
        answering(self.state.path(), leading);
    }

    /// The host's own domain made, its owner's key [`owner`]: its digest.
    pub(crate) fn makes_domain(&self) -> Digest {
        let key = owner();
        let at = "2026-12-14T09:00:00Z";
        let made = timber_core::domain::domain_made(&key.line(), at);
        LocalLedger::at(&folders(self.state.path()))
            .append(
                None,
                &KeyEvent::First {
                    key: key.line(),
                    signature: Sshsig::new(key.sign(NAMESPACE, &made).unwrap()),
                    at: at.into(),
                },
            )
            .unwrap()
            .leaf
    }

    /// The head of timber's store in `drive` at `size` written into the
    /// host's own ledger, signed by the host's plain key, which [`owner`]
    /// registers for a machine first where no entry does, since only a
    /// machine's key signs a head that counts: the head's entry.
    pub(crate) fn writes_head(&self, drive: &str, size: u64) -> u64 {
        let at = "2026-12-14T09:30:00Z";
        let ledger = LocalLedger::at(&folders(self.state.path()));
        let entries = ledger.entries().unwrap();
        let domain = timber_core::domain::read(&entries).unwrap().unwrap();
        let key = host_key().line();
        if domain.machine_standing(&key).is_none() {
            let ask = ask_machine_key(&domain, &owner().line(), "host", &key, None, at).unwrap();
            let signature = Sshsig::new(owner().sign(NAMESPACE, &ask.message).unwrap());
            ledger
                .append(Some(&ask.head), &ask.signed(signature, None))
                .unwrap();
        }
        let after = after_of(&ledger.entries().unwrap());
        let host = timber_core::heads::host_id(&key).unwrap();
        let head = StoreHead {
            store: STORE.into(),
            drive: drive.into(),
            size,
            root: Root::new(ROOT),
            checkpoint: checkpoint(&host_key(), drive, &host, size),
            host,
            at: at.into(),
        };
        ledger
            .append(after.as_ref(), &KeyEvent::Head(head))
            .unwrap()
            .number
    }

    /// Whether the state folder holds a copy of `account`'s ledger.
    pub(crate) fn holds_copy(&self, account: &str) -> bool {
        self.state
            .path()
            .join("ledger")
            .join(account)
            .join("stores")
            .join(store_id(account))
            .exists()
    }
}

/// Writes each of `events` as `cloud`'s own.
pub(crate) fn write_to(cloud: &Cloud, events: &[(&'static str, Value)]) {
    for (name, args) in events {
        cloud.write(name, args.clone());
    }
}

/// The root of each head that a stand-in writes.
const ROOT: &str = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";

/// The hash that [`ROOT`] writes.
const TREE: TreeHash = TreeHash([1; 32]);

/// The key that signs each head that a stand-in writes: a plain one, as a
/// host's is.
pub(crate) fn host_key() -> SoftKey {
    SoftKey::new(SoftType::Plain, HOST_SEED)
}

/// The seed of the key of `host`.
fn seed_of(host: &str) -> u8 {
    match host {
        HOST => HOST_SEED,
        _ => ANOTHER_SEED,
    }
}

/// The key of `host`, as an account's ledger holds it: [`host_key`] for the
/// test's own host, and another for any other.
pub(crate) fn key_of(host: &str) -> SoftKey {
    SoftKey::new(SoftType::Plain, seed_of(host))
}

/// The `signed` of the attach of `host`, by its key: over the call's context,
/// the origin, the code's digest and the key's 32 bytes, each after a NUL
/// byte.
fn attach_signed(host: &str) -> Value {
    let key = SigningKey::from_bytes(&[seed_of(host); 32]);
    let mut context = b"boomdrive.v1 attach".to_vec();
    for field in [
        ORIGIN.as_bytes(),
        CODE_DIGEST.as_bytes(),
        key.verifying_key().as_bytes(),
    ] {
        context.push(0);
        context.extend_from_slice(field);
    }
    json!({
        "call": "attach",
        "origin": ORIGIN,
        "digest": CODE_DIGEST,
        "signature": URL_SAFE_NO_PAD.encode(key.sign(&context).to_bytes()),
    })
}

/// The checkpoint of timber's store in `drive` of `host` at `size`, signed
/// by `key`.
fn checkpoint(key: &SoftKey, drive: &str, host: &str, size: u64) -> String {
    let origin = origin(STORE, drive, host);
    key.sign_note(&format!("{origin}\n{size}\n{ROOT}\n"))
        .expect("a plain key signs a note")
}

/// The arguments of the head of `store` in `drive` at `size`, which
/// `written_by` says who wrote, with `checkpoint`.
fn head_args(
    written_by: Value,
    (store, drive, size): (&str, &str, u64),
    checkpoint: String,
) -> Value {
    json!({
        "store": store,
        "drive": drive,
        "writtenBy": written_by,
        "size": size,
        "root": ROOT,
        "checkpoint": checkpoint,
        "at": "2026-12-14T12:00:00Z",
    })
}

/// `leading` answering on the socket of the state folder `state`, from a
/// thread of its own.
pub(crate) fn answering(state: &Path, leading: &Arc<Leading>) {
    let listener = UnixListener::bind(state.join(SOCKET)).unwrap();
    let (leading, state) = (Arc::clone(leading), state.to_path_buf());
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let leading = Arc::clone(&leading);
            let host = ServeHost::of_state(&state);
            std::thread::spawn(move || leading.serve(stream, &host));
        }
    });
}
