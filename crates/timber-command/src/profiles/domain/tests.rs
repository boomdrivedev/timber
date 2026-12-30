//! The store `ledger_local` in the resident kit's state folder: its folder
//! and its opening again, its one opening at a time, the events its check
//! refuses, each entry's leaf, the map between the published events and
//! the seam's, and the generated events and their spoken versions held to
//! the pinned set. The profile's own runtime runs on the kit's blocking
//! pool, so it runs beside the kit's paused clock.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use livestore_schema::EventInput;
use serde_json::{json, Value};
use timber_core::domain::{domain_made, holds, owner_registered, read, NAMESPACE, ONCE_BACK};
use timber_fakes::{SoftKey, SoftType};
use timber_seams::domain::{Entry, Head, KeyEvent, KeyLine, Ledger, Principal, Sshsig};
use timber_seams::{Digest, SeamError, Why};
use weir_resident::check::Unfit;
use weir_resident::kit::{self, Setup};
use weir_resident::store::{CommitError, Folders, SESSION};
use weir_words::SecretForm;

use super::events;
use super::local::LocalLedger;
use super::map::{FIRST, LATER, MACHINE_REGISTERED, MACHINE_REVOKED, REVOKED};
use super::open::{self, leaf, STORE_ID};
use super::{telling, MAKERS};
use crate::profiles::drive_store::drive::open::folders;

/// The check of the ledger's generated events.
#[path = "../../../examples/ledger-generated/check.rs"]
mod check;

/// `test` run with the kit's state folder on the kit's blocking pool, where
/// the profile runs its own runtime.
fn in_kit<T: Send + 'static>(test: impl FnOnce(PathBuf) -> T + Send + 'static) -> T {
    kit::run(Setup::default(), |kit| async move {
        let state = kit.state().to_path_buf();
        tokio::task::spawn_blocking(move || test(state))
            .await
            .expect("the test ran")
    })
}

const AT: &str = "2026-12-13T09:00:00Z";

fn key(seed: u8) -> SoftKey {
    SoftKey::new(SoftType::Plain, seed)
}

fn signed(key: &SoftKey, words: impl AsRef<[u8]>) -> Sshsig {
    Sshsig::new(key.sign(NAMESPACE, words.as_ref()).unwrap())
}

/// A domain's first entry, registering the key made from `seed`.
fn first(seed: u8) -> KeyEvent {
    KeyEvent::First {
        key: key(seed).line(),
        signature: signed(&key(seed), domain_made(&key(seed).line(), AT)),
        at: AT.into(),
    }
}

/// The owner's later key, the key made from `seed`, after `head`, in the
/// domain whose first entry is `first`.
fn later(first: &Entry, head: &Head, seed: u8) -> KeyEvent {
    later_by(&key(1), first, &first.leaf, head, seed)
}

/// [`later`] signed by the key `by`, after the owner's key event `previous`.
fn later_by(by: &SoftKey, first: &Entry, previous: &Digest, head: &Head, seed: u8) -> KeyEvent {
    let (domain, new) = (&first.leaf, key(seed));
    KeyEvent::Later {
        principal: Principal::Owner(domain.clone()),
        key: new.line(),
        previous: previous.clone(),
        head: head.clone(),
        signature: signed(by, owner_registered(domain, &new.line(), previous, head)),
        possession: signed(&new, holds(domain, &new.line())),
        at: "2026-12-13T09:01:00Z".into(),
    }
}

/// The example `n` of the published event `name`, `v<N>.<Name>`.
fn example(name: &str, n: usize) -> Value {
    let (version, event) = name.split_once('.').unwrap();
    let path = check::schema()
        .unwrap()
        .join(version)
        .join(format!("{event}.schema.json"));
    let file: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    file["examples"][n].clone()
}

/// LiveStore's input of the published event `name` with `args`, held to
/// no check, as a writer that skips the check would commit it.
fn input(name: &str, args: Value) -> EventInput {
    match name {
        FIRST => {
            EventInput::from(serde_json::from_value::<events::v1::LocalDomainMade>(args).unwrap())
        }
        MACHINE_REGISTERED => EventInput::from(
            serde_json::from_value::<events::v1::MachineKeyRegistered>(args).unwrap(),
        ),
        super::map::HEAD => {
            EventInput::from(serde_json::from_value::<events::v1::HeadWritten>(args).unwrap())
        }
        other => panic!("no test commits {other}"),
    }
}

fn stores(state: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(state.join("ledger/host/stores"))
        .map(|dir| {
            dir.filter_map(|entry| entry.ok())
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

// Requirement: The local domain's ledger is the store ledger_local

#[test]
fn the_ledger_lies_in_ledger_host_and_keeps_its_entries() {
    in_kit(|state| {
        let ledger = LocalLedger::at(&folders(&state));
        assert_eq!(
            ledger.folder().unwrap(),
            state.join("ledger/host/stores/ledger_local")
        );
        let one = ledger.append(None, &first(1)).unwrap();
        drop(ledger);
        assert_eq!(stores(&state), [STORE_ID]);

        let again = LocalLedger::at(&folders(&state));
        assert_eq!(again.entries().unwrap(), [one]);
        drop(again);
        assert_eq!(stores(&state), [STORE_ID], "another store was made");
    });
}

// Requirement: A ledger in the state folder is moved to the data folder once

/// A ledger found in `stores/` of the state folder is moved whole at its
/// first read, by a check that reads it once as by a command that holds it,
/// and the data folder keeps it from then on.
#[test]
fn a_ledger_in_the_state_folder_is_read_from_the_data_folder_and_moved_once() {
    in_kit(|state| {
        let at = weir_resident::store::Folders {
            data: state.join("data"),
            state: state.join("state"),
        };
        let one = LocalLedger::at(&at).append(None, &first(1)).unwrap();
        let (old, new) = (open::moved_from(&at.state), open::folder(&at.data));
        let ledgers: [fn(&LocalLedger) -> Vec<Entry>; 2] = [
            |ledger| ledger.entries().unwrap(),
            |ledger| {
                ledger
                    .entries_once()
                    .unwrap()
                    .expect("the host has a ledger")
            },
        ];
        for read in ledgers {
            std::fs::create_dir_all(old.parent().unwrap()).unwrap();
            std::fs::rename(&new, &old).unwrap();
            assert_eq!(read(&LocalLedger::at(&at)), std::slice::from_ref(&one));
            assert!(!old.exists(), "the state folder still holds the ledger");
            assert_eq!(read(&LocalLedger::at(&at)), std::slice::from_ref(&one));
            assert!(new.exists(), "the data folder holds no ledger");
        }
    });
}

// Requirement: A command opens the ledger alone and waits its turn

#[test]
fn a_ledger_another_opening_holds_past_the_wait_is_unreadable_naming_ledger_local() {
    in_kit(|state| {
        let holder = LocalLedger::at(&folders(&state));
        holder.append(None, &first(1)).unwrap();
        let waiting = LocalLedger::at(&folders(&state)).waiting(Duration::from_millis(100));
        for answer in [
            waiting.entries().map(drop),
            waiting.append(None, &first(2)).map(drop),
        ] {
            let Err(SeamError::Unreadable(unreadable)) = &answer else {
                panic!("a held ledger answered {answer:?}");
            };
            assert_eq!(unreadable.source, LocalLedger::source());
            assert!(unreadable.what.contains(STORE_ID), "{unreadable:?}");
            let said = unreadable.said.as_deref().unwrap_or_default();
            assert!(said.contains("another process holds the store"), "{said}");
        }
        drop(waiting);
        assert_eq!(
            holder.entries().unwrap().len(),
            1,
            "the held ledger was written"
        );
        drop(holder);
        let free = LocalLedger::at(&folders(&state)).waiting(Duration::from_millis(100));
        assert_eq!(free.entries().unwrap().len(), 1);
    });
}

#[test]
fn a_command_waits_while_another_holds_the_ledger() {
    in_kit(|state| {
        LocalLedger::at(&folders(&state))
            .append(None, &first(1))
            .unwrap();
        let holder = LocalLedger::at(&folders(&state));
        holder.entries().unwrap();
        let let_go = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            drop(holder);
        });
        let waiting = LocalLedger::at(&folders(&state)).waiting(Duration::from_secs(10));
        assert_eq!(waiting.entries().unwrap().len(), 1);
        let_go.join().unwrap();
    });
}

// Requirement: The ledger takes only events of its pinned schema

#[test]
fn an_event_its_check_refuses_is_refused_whole_naming_the_event() {
    kit::run(Setup::default(), |kit| async move {
        let tasks = kit.tasks();
        let store = open::open(
            &folders(kit.state()),
            tasks.tracker(),
            tasks.token().child_token(),
        )
        .await
        .unwrap();
        let mut bad = example(FIRST, 0);
        bad["key"] = json!("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5");
        let good = input(FIRST, example(FIRST, 0));
        let refused = store
            .commit(vec![good, input(FIRST, bad)])
            .await
            .unwrap_err();
        let CommitError::Unfit { at, event, why, .. } = &refused else {
            panic!("the commit was refused as {refused:?}");
        };
        assert_eq!((*at, event.as_str()), (2, FIRST), "{refused}");
        // The reason: the key is not of a key's form in the schema.
        assert!(matches!(why, Unfit::Schema(_)), "{why:?}");
        assert!(why.to_string().contains("/key fails `pattern`"), "{why}");
        let rows = store
            .tables()
            .unwrap()
            .rows("select * from entries", &[])
            .unwrap();
        assert!(
            rows.is_empty(),
            "the store took part of the commit: {rows:?}"
        );
        store.shut().await.unwrap();
    });
}

/// The arguments of `name`, an event whose schema gives no example.
fn made(name: &str) -> Value {
    match name {
        "v1.PlainKeyPolicyChanged" => json!({
            "setting": "allowed",
            "by": example("v1.MemberKeyRevoked", 0)["by"],
            "signature": signed(&key(1), name).as_str(),
            "at": AT,
        }),
        other => panic!("{other} has no example, and no test makes one"),
    }
}

/// Each published example of `name`, or the one that the test makes where
/// the schema gives none.
fn examples(name: &str) -> Vec<Value> {
    let (version, event) = name.split_once('.').unwrap();
    let path = check::schema()
        .unwrap()
        .join(version)
        .join(format!("{event}.schema.json"));
    let file: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    match file["examples"].as_array() {
        Some(examples) if !examples.is_empty() => examples.clone(),
        _ => vec![made(name)],
    }
}

/// A person's public key, a signature and a tree's root are no secret: the
/// ledger takes each example of each event, but a head that the cloud wrote,
/// which a computer's own ledger has none of.
#[test]
fn every_example_is_committed_but_a_head_that_the_cloud_wrote() {
    kit::run(Setup::default(), |kit| async move {
        let tasks = kit.tasks();
        let store = open::open(
            &folders(kit.state()),
            tasks.tracker(),
            tasks.token().child_token(),
        )
        .await
        .unwrap();
        let mut clouds = 0;
        for name in events::NAMES {
            for (n, args) in examples(name).into_iter().enumerate() {
                let by_the_cloud = args["writtenBy"]["is"] == "cloud";
                let event = events::Event::write(name, args)
                    .unwrap_or_else(|why| panic!("example {n} of {name}: {why}"));
                let committed = store.commit(vec![event.input().unwrap()]).await;
                if !by_the_cloud {
                    committed.unwrap_or_else(|why| panic!("example {n} of {name}: {why}"));
                    continue;
                }
                clouds += 1;
                let refused = committed.unwrap_err();
                assert!(
                    matches!(&refused, CommitError::Unfit { event, .. } if event == name),
                    "{refused:?}"
                );
                let said = refused.to_string();
                assert!(said.contains("/writtenBy/is"), "{said}");
                assert!(said.contains("names the cloud"), "{said}");
            }
        }
        assert!(clouds > 0, "no example is of a head that the cloud wrote");
        store.shut().await.unwrap();
    });
}

/// Each field of the ledger's events that says in `is` who stands for the
/// event, by its event.
const WHO_STANDS: [(&str, &str); 4] = [
    ("v1.FirstKeyRegistered", "vouchedBy"),
    ("v1.HeadWritten", "writtenBy"),
    ("v1.HostKeyRevoked", "removedBy"),
    ("v1.RoleGranted", "givenBy"),
];

/// An event says who stands for it in one field: one that lacks the field,
/// or a property of its kind, or whose kind is none, or that holds a property
/// of another kind, is refused.
#[test]
fn an_event_that_does_not_say_in_one_kind_who_stands_for_it_is_refused() {
    for (name, field) in WHO_STANDS {
        let kinds = examples(name);
        // Each property that a kind of the field has, with a value of it.
        let mut properties = serde_json::Map::new();
        for args in &kinds {
            properties.extend(args[field].as_object().unwrap().clone());
        }
        properties.insert("colour".into(), json!("red"));
        for args in kinds {
            events::check(name, &args).unwrap_or_else(|why| panic!("{name}: {why}"));
            let refused = |change: &dyn Fn(&mut Value)| {
                let mut changed = args.clone();
                change(&mut changed);
                assert!(
                    events::check(name, &changed).is_err(),
                    "{name} is taken: {changed}"
                );
            };
            refused(&|args| {
                args.as_object_mut().unwrap().remove(field);
            });
            refused(&|args| args[field] = Value::Null);
            refused(&|args| args[field]["is"] = json!("script"));
            for (property, value) in &properties {
                if args[field].get(property).is_some() {
                    refused(&|args| {
                        args[field].as_object_mut().unwrap().remove(property);
                    });
                } else {
                    refused(&|args| args[field][property] = value.clone());
                }
            }
        }
    }
}

/// An entry of the ledger with no `writtenBy`, or with a kind that is none,
/// reads as no head, and one of an earlier version by its name alone, which
/// the core refuses the ledger for.
#[test]
fn a_head_that_does_not_say_who_wrote_it_is_not_read() {
    let domain = Digest::of(b"a domain");
    let head = example(super::map::HEAD, 1);
    let mut lacks = head.clone();
    lacks.as_object_mut().unwrap().remove("writtenBy");
    let mut other = head;
    other["writtenBy"]["is"] = json!("script");
    for args in [lacks, other] {
        let why = super::map::key_event(super::map::HEAD, &args, &domain).unwrap_err();
        assert!(why.contains("v1.HeadWritten cannot be read"), "{why}");
    }
    let earlier = "v4.LocalDomainMade";
    assert_eq!(
        super::map::key_event(earlier, &example(FIRST, 0), &domain).unwrap(),
        KeyEvent::Unmapped {
            name: earlier.into()
        }
    );
}

/// A private key's text is a secret in each field that holds a public value,
/// and the refusal names the field alone.
#[test]
fn a_private_key_in_a_public_field_is_refused_naming_the_field_alone() {
    let private =
        ssh_key::PrivateKey::random(&mut ssh_key::rand_core::OsRng, ssh_key::Algorithm::Ed25519)
            .unwrap()
            .to_openssh(ssh_key::LineEnding::LF)
            .unwrap();
    let (spoken, fields) = (open::spoken(), super::fields::fields());
    for name in events::NAMES {
        let of_event = fields.identifiers.iter().filter(|(event, _)| event == name);
        for (_, field) in of_event {
            let mut held = 0;
            for mut args in examples(name) {
                let Some(value) = args.pointer_mut(field) else {
                    continue;
                };
                *value = json!(private.as_str());
                held += 1;
                let refused = weir_resident::check::check(
                    &spoken, &fields, None, "client", None, name, &args,
                )
                .unwrap_err();
                assert!(
                    matches!(
                        &refused,
                        Unfit::Secret { field: named, form: SecretForm::PrivateKey, .. }
                            if named == field
                    ),
                    "{name}: {refused:?}"
                );
            }
            assert!(held > 0, "no example of {name} holds {field}");
        }
    }
}

/// The first entry with a private key's text in `key` is refused by the
/// store itself, which takes nothing of it.
#[test]
fn a_first_entry_that_holds_a_private_key_is_refused_and_writes_nothing() {
    in_kit(|state| {
        let ledger = LocalLedger::at(&folders(&state));
        let private = ssh_key::PrivateKey::random(
            &mut ssh_key::rand_core::OsRng,
            ssh_key::Algorithm::Ed25519,
        )
        .unwrap()
        .to_openssh(ssh_key::LineEnding::LF)
        .unwrap();
        let KeyEvent::First { signature, at, .. } = first(1) else {
            unreachable!()
        };
        let event = KeyEvent::First {
            key: KeyLine::new(private.as_str()),
            signature,
            at,
        };
        let refused = format!("{:?}", ledger.append(None, &event).unwrap_err());
        for line in private.lines() {
            assert!(!refused.contains(line), "the refusal repeats the key");
        }
        assert_eq!(ledger.entries().unwrap(), []);
    });
}

/// The schema is read for its public fields, and each shared type whose form
/// takes base64 is one of the public ones, or names a store or its drive. So a new type of key fails here until someone says which it is.
#[test]
fn each_shared_type_that_can_look_like_a_secret_is_named_public_or_is_a_name() {
    let versions: Vec<u32> = super::fields::SCHEMAS.iter().map(|v| v.number).collect();
    assert_eq!(versions, events::VERSIONS);
    for version in &super::fields::SCHEMAS {
        let shared: Value = serde_json::from_str(version.shared.unwrap()).unwrap();
        for (name, of) in shared["$defs"].as_object().unwrap() {
            let mixed = of["pattern"]
                .as_str()
                .is_some_and(|pattern| pattern.contains("A-Za-z0-9"));
            let known = super::fields::PUBLIC.contains(&name.as_str())
                || ["store_drive", "store_id"].contains(&name.as_str());
            assert!(!mixed || known, "v{}: {name}", version.number);
        }
    }
}

#[test]
fn an_append_of_an_event_its_check_refuses_is_refused_and_writes_nothing() {
    in_kit(|state| {
        let ledger = LocalLedger::at(&folders(&state));
        let KeyEvent::First { signature, at, .. } = first(1) else {
            unreachable!()
        };
        // A P-256 key that is no security key's is of no form that the
        // schema gives a person's key.
        let other = KeyEvent::First {
            key: KeyLine::new("ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBDL5xYb2d6zw0ghoTkKIDNTAkGEjZUWzeVDD5WtIRSDInRrck13jDr1H6a1sroRRX6FaoUn4lfRv9NcvLcS8a1Q="),
            signature,
            at,
        };
        let refused = ledger.append(None, &other).unwrap_err();
        let SeamError::Refused(refusal) = &refused else {
            panic!("an event of no key's form answered {refused:?}");
        };
        let said = refusal.said.as_deref().unwrap_or_default();
        assert!(said.contains(FIRST), "{said}");
        assert!(said.contains("/key fails `pattern`"), "{said}");
        assert_eq!(ledger.entries().unwrap(), []);
    });
}

#[test]
fn the_events_spoken_are_the_generated_ones_of_the_versions_marked_stable_or_beta() {
    let marks: Value = serde_json::from_slice(
        &std::fs::read(check::schema().unwrap().join("marks.json")).unwrap(),
    )
    .unwrap();
    let offered: Vec<u32> = marks
        .as_array()
        .unwrap()
        .iter()
        .filter(|mark| mark["mark"] == "stable" || mark["mark"] == "beta")
        .map(|mark| u32::try_from(mark["version"].as_u64().unwrap()).unwrap())
        .collect();
    assert_eq!(events::VERSIONS, [1], "the ledger has one version");
    assert_eq!(events::VERSIONS, offered.as_slice());
    assert_eq!(super::open::spoken().names, events::NAMES);
    assert!(MAKERS.is_empty());
}

#[test]
fn the_generated_events_are_what_weir_writes() {
    let generated = check::generated();
    let schema = check::schema().unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(
        check::differences(&schema, &generated).unwrap(),
        Vec::<String>::new()
    );
}

/// Every file of the folder `from` copied into the folder `to`, folders
/// and all.
fn copied(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() {
            copied(&path, &to.join(entry.file_name()));
        } else {
            std::fs::copy(&path, to.join(entry.file_name())).unwrap();
        }
    }
}

#[test]
fn the_check_names_the_generated_file_that_a_moved_pin_differs_from() {
    let pinned = check::schema().unwrap_or_else(|why| panic!("{why}"));
    let moved = tempfile::TempDir::new().unwrap();
    copied(&pinned, moved.path());
    // The moved pin holds an event that the committed Rust lacks.
    let mut event: Value = serde_json::from_slice(
        &std::fs::read(moved.path().join("v1/LocalOwnerKeyRevoked.schema.json")).unwrap(),
    )
    .unwrap();
    event["title"] = json!("A local owner's key retired");
    std::fs::write(
        moved.path().join("v1/LocalOwnerKeyRetired.schema.json"),
        serde_json::to_vec_pretty(&event).unwrap(),
    )
    .unwrap();
    // The version's file and the module that lists its events differ.
    let generated = check::generated();
    let named = check::differences(moved.path(), &generated).unwrap();
    let files: Vec<String> = ["mod.rs", "v1.rs"]
        .iter()
        .map(|file| {
            format!(
                "{}: differs from what weir schema gen writes",
                generated.join(file).display()
            )
        })
        .collect();
    assert_eq!(named, files);
}

#[test]
fn the_check_with_no_pinned_set_names_timber_published_schemas() {
    for set in [None, Some(std::ffi::OsString::new())] {
        let why = check::schema_in(set).unwrap_err();
        assert!(why.contains(check::PUBLISHED), "{why}");
        assert_eq!(check::PUBLISHED, "TIMBER_PUBLISHED_SCHEMAS");
    }
}

// Requirement: Each entry's leaf is the family's one form

#[test]
fn an_entrys_leaf_is_the_familys_leaf_of_its_event_as_the_log_records_it() {
    kit::run(Setup::default(), |kit| async move {
        let tasks = kit.tasks();
        let store = open::open(
            &folders(kit.state()),
            tasks.tracker(),
            tasks.token().child_token(),
        )
        .await
        .unwrap();
        let args = example(FIRST, 0);
        store
            .commit(vec![input(FIRST, args.clone())])
            .await
            .unwrap();
        let expected = leaf(&timber_verify::export::Event {
            number: 1,
            parent: 0,
            name: FIRST.into(),
            args,
            client: store.client_id().to_string(),
            session: SESSION.into(),
        });
        let read = |store: &weir_resident::store::OpenStore| {
            store
                .tables()
                .unwrap()
                .rows("select leaf from entries where seq = 1", &[])
                .unwrap()[0]["leaf"]
                .clone()
        };
        assert_eq!(read(&store), json!(expected));
        store.shut().await.unwrap();
        drop(store);

        let again = open::open(
            &folders(kit.state()),
            tasks.tracker(),
            tasks.token().child_token(),
        )
        .await
        .unwrap();
        assert_eq!(
            read(&again),
            json!(expected),
            "the leaf changed at a new opening"
        );
        again.shut().await.unwrap();
    });
}

// Requirement: No entry of the ledger is removed or rewritten

#[test]
fn an_append_leaves_each_entry_as_it_was_written() {
    in_kit(|state| {
        let ledger = LocalLedger::at(&folders(&state));
        let one = ledger.append(None, &first(1)).unwrap();
        let event = later(&one, &one.head(), 2);
        let two = ledger.append(Some(&one.head()), &event).unwrap();
        assert_eq!((one.number, two.number), (1, 2));
        assert_eq!(two.event, event, "the later key read back otherwise");
        drop(ledger);
        let read = LocalLedger::at(&folders(&state)).entries().unwrap();
        assert_eq!(read, [one, two]);
    });
}

// The map between the published events and the seam's.

#[test]
fn the_first_entry_and_a_later_key_read_back_as_written() {
    in_kit(|state| {
        let ledger = LocalLedger::at(&folders(&state));
        let one = ledger.append(None, &first(1)).unwrap();
        assert_eq!(one.event, first(1));
        let entries = ledger.entries().unwrap();
        assert_eq!(entries, std::slice::from_ref(&one));
        let event = later(&one, &one.head(), 3);
        let KeyEvent::Later { principal, .. } = &event else {
            unreachable!()
        };
        assert_eq!(principal, &Principal::Owner(one.leaf.clone()));
        let two = ledger.append(Some(&one.head()), &event).unwrap();
        assert_eq!(two.event, event);
    });
}

#[test]
fn an_append_after_another_head_is_refused_naming_the_head() {
    in_kit(|state| {
        let ledger = LocalLedger::at(&folders(&state));
        let one = ledger.append(None, &first(1)).unwrap();
        let refused = ledger.append(None, &first(2)).unwrap_err();
        let SeamError::Refused(refusal) = &refused else {
            panic!("an append after no head answered {refused:?}");
        };
        assert_eq!(
            refusal.why,
            Why::NotLedgersHead {
                head: Some(one.head())
            }
        );
        assert_eq!(ledger.entries().unwrap(), [one]);
    });
}

#[test]
fn a_later_key_of_another_owner_and_an_event_not_mapped_are_refused() {
    in_kit(|state| {
        let ledger = LocalLedger::at(&folders(&state));
        let one = ledger.append(None, &first(1)).unwrap();
        let stranger = Entry {
            leaf: Digest::of(b"another domain's first entry"),
            ..one.clone()
        };
        for event in [
            later(&stranger, &one.head(), 2),
            KeyEvent::Unmapped {
                name: MACHINE_REGISTERED.into(),
            },
        ] {
            let refused = ledger.append(Some(&one.head()), &event).unwrap_err();
            assert!(
                matches!(&refused, SeamError::Refused(r) if r.why == Why::Said),
                "{event:?} answered {refused:?}"
            );
        }
        assert_eq!(ledger.entries().unwrap(), [one]);
    });
}

#[test]
fn an_event_the_profile_does_not_map_is_read_by_its_name() {
    kit::run(Setup::default(), |kit| async move {
        let tasks = kit.tasks();
        let store = open::open(
            &folders(kit.state()),
            tasks.tracker(),
            tasks.token().child_token(),
        )
        .await
        .unwrap();
        store
            .commit(vec![
                input(FIRST, example(FIRST, 0)),
                input(MACHINE_REGISTERED, example(MACHINE_REGISTERED, 0)),
            ])
            .await
            .unwrap();
        store.shut().await.unwrap();
        drop(store);
        let state = kit.state().to_path_buf();
        let entries =
            tokio::task::spawn_blocking(move || LocalLedger::at(&folders(&state)).entries())
                .await
                .unwrap()
                .unwrap();
        assert!(
            matches!(entries[0].event, KeyEvent::First { .. }),
            "{entries:?}"
        );
        assert_eq!(
            entries[1].event,
            KeyEvent::Unmapped {
                name: MACHINE_REGISTERED.into()
            }
        );
    });
}

#[test]
fn the_published_later_key_reads_with_its_owner_and_the_head_its_signer_read() {
    let first = example(FIRST, 0);
    let later = example(LATER, 0);
    let domain = Digest::parse(later["previous"].as_str().unwrap()).unwrap();
    let read = super::map::key_event(LATER, &later, &domain).unwrap();
    let KeyEvent::Later {
        principal,
        head,
        previous,
        ..
    } = &read
    else {
        panic!("the later key read as {read:?}");
    };
    assert_eq!(principal, &Principal::Owner(domain.clone()));
    assert_eq!(previous, &domain);
    assert_eq!(head.number, later["size"].as_u64().unwrap());
    assert_eq!(head.leaf.as_str(), later["head"].as_str().unwrap());
    let written = super::map::published(&read, Some(&domain)).unwrap();
    assert_eq!(written.args(), later);
    let made = super::map::key_event(FIRST, &first, &domain).unwrap();
    assert_eq!(
        super::map::published(&made, None).unwrap().args(),
        first,
        "the first entry wrote back otherwise"
    );
}

/// An `ecdsa-sha2-nistp256` key's line, as KMS's P-256 key's public half
/// reads in OpenSSH's form, from `seed`.
fn kms_line(seed: u8) -> timber_seams::domain::KeyLine {
    let key = p256::ecdsa::SigningKey::from_slice(&[seed; 32]).unwrap();
    let point = key.verifying_key().to_encoded_point(false);
    let data = ssh_key::public::KeyData::Ecdsa(ssh_key::public::EcdsaPublicKey::NistP256(point));
    timber_seams::domain::KeyLine::new(weir_sign::key_line(&ssh_key::PublicKey::new(data, "")))
}

/// The ARN of a key in KMS, of the published form.
const ARN: &str = "arn:aws:kms:eu-west-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";

#[test]
fn the_published_revocations_and_machine_keys_read_and_write_back_as_published() {
    let local = example(MACHINE_REGISTERED, 1);
    let domain = Digest::parse(local["by"].as_str().unwrap()).unwrap();
    let revoked = example(REVOKED, 0);
    let read = super::map::key_event(REVOKED, &revoked, &domain).unwrap();
    let KeyEvent::Revoked {
        principal, head, ..
    } = &read
    else {
        panic!("the revocation read as {read:?}");
    };
    assert_eq!(principal, &Principal::Owner(domain.clone()));
    assert_eq!(head.number, revoked["size"].as_u64().unwrap());
    let written = super::map::published(&read, Some(&domain)).unwrap();
    assert_eq!(written.args(), revoked);
    let read = super::map::key_event(MACHINE_REGISTERED, &local, &domain).unwrap();
    let KeyEvent::MachineRegistered {
        machine,
        kms,
        previous,
        by,
        ..
    } = &read
    else {
        panic!("the machine's key read as {read:?}");
    };
    assert_eq!(machine, "deploy");
    assert_eq!(kms.as_deref(), local["kms"].as_str());
    assert_eq!(
        previous.as_ref().map(Digest::as_str),
        local["previous"].as_str()
    );
    assert_eq!(by, &domain);
    let written = super::map::published(&read, Some(&domain)).unwrap();
    assert_eq!(written.args(), local);
    for (name, member) in [
        (MACHINE_REGISTERED, example(MACHINE_REGISTERED, 0)),
        (MACHINE_REVOKED, example(MACHINE_REVOKED, 0)),
    ] {
        assert_eq!(
            super::map::key_event(name, &member, &domain).unwrap(),
            KeyEvent::Unmapped { name: name.into() },
            "a machine's event a member signed is read by its name"
        );
    }
    let revoked = KeyEvent::MachineRevoked {
        machine: "deploy".into(),
        key: kms_line(7),
        previous: Digest::of(b"deploy's key registered"),
        head: Head {
            number: 4,
            leaf: Digest::of(b"entry 4"),
        },
        by: domain.clone(),
        signature: signed(&key(1), "machine-revoked"),
        at: AT.into(),
    };
    let written = super::map::published(&revoked, Some(&domain)).unwrap();
    assert_eq!(written.name(), MACHINE_REVOKED);
    assert_eq!(
        super::map::key_event(MACHINE_REVOKED, &written.args(), &domain).unwrap(),
        revoked
    );
}

#[test]
fn a_revocation_of_another_owners_key_is_refused_and_writes_nothing() {
    let domain = Digest::of(b"the domain");
    let revoked = KeyEvent::Revoked {
        principal: Principal::Machine("delta".into()),
        key: key(2).line(),
        previous: domain.clone(),
        head: Head {
            number: 1,
            leaf: domain.clone(),
        },
        signature: signed(&key(1), "owner-revoked"),
        at: AT.into(),
    };
    let refused = super::map::published(&revoked, Some(&domain)).unwrap_err();
    assert!(refused.contains("the machine delta"), "{refused}");
}

#[test]
fn a_revocation_and_each_machines_keys_read_back_from_ledger_local_as_written() {
    in_kit(|state| {
        let ledger = LocalLedger::at(&folders(&state));
        let one = ledger.append(None, &first(1)).unwrap();
        let domain = one.leaf.clone();
        let delta = KeyEvent::MachineRegistered {
            machine: "delta".into(),
            key: SoftKey::new(SoftType::Plain, 5).line(),
            kms: None,
            previous: None,
            head: one.head(),
            by: domain.clone(),
            signature: signed(&key(1), "machine-registered"),
            at: AT.into(),
        };
        let two = ledger.append(Some(&one.head()), &delta).unwrap();
        let deploy = KeyEvent::MachineRegistered {
            machine: "deploy".into(),
            key: kms_line(7),
            kms: Some(ARN.into()),
            previous: None,
            head: two.head(),
            by: domain.clone(),
            signature: signed(&key(1), "machine-registered"),
            at: AT.into(),
        };
        let three = ledger.append(Some(&two.head()), &deploy).unwrap();
        let gone = KeyEvent::MachineRevoked {
            machine: "delta".into(),
            key: SoftKey::new(SoftType::Plain, 5).line(),
            previous: two.leaf.clone(),
            head: three.head(),
            by: domain.clone(),
            signature: signed(&key(1), "machine-revoked"),
            at: AT.into(),
        };
        let four = ledger.append(Some(&three.head()), &gone).unwrap();
        let revoked = KeyEvent::Revoked {
            principal: Principal::Owner(domain.clone()),
            key: key(1).line(),
            previous: domain.clone(),
            head: four.head(),
            signature: signed(&key(1), "owner-revoked"),
            at: AT.into(),
        };
        let five = ledger.append(Some(&four.head()), &revoked).unwrap();
        for (entry, event) in [
            (&two, &delta),
            (&three, &deploy),
            (&four, &gone),
            (&five, &revoked),
        ] {
            assert_eq!(&entry.event, event);
        }
        drop(ledger);
        let read = LocalLedger::at(&folders(&state)).entries().unwrap();
        assert_eq!(read, [one, two, three, four, five]);
    });
}

// Requirement: A store's head is a v1.HeadWritten of the ledger

/// The checkpoint of the head of `timber_local` at size 12, as a host
/// signs one.
const CHECKPOINT: &str = "boomdrive.dev/timber/local/hst-21fe31dfa154a261626bf854046fd227\n12\nbQwYhLVQM2np+Hnphq8LrWkFlWAEJFblSyfJk0GNEw8=\n\n\u{2014} boomdrive.dev/timber/local/hst-21fe31dfa154a261626bf854046fd227 W1/Q/kcZw59FIpJrpoik3X3sU+m40KRZWLnUvonK6mb4w71WLBiLcJK3C1K5oCTWpXtFZ14SF1TZokYCvfIkb/6mEyU=\n";

/// The head of `timber_local` at size 12, with [`CHECKPOINT`].
fn store_head() -> KeyEvent {
    KeyEvent::Head(timber_seams::domain::StoreHead {
        store: "timber".into(),
        drive: "local".into(),
        host: "hst-21fe31dfa154a261626bf854046fd227".into(),
        size: 12,
        root: timber_seams::domain::Root::new("bQwYhLVQM2np+Hnphq8LrWkFlWAEJFblSyfJk0GNEw8="),
        checkpoint: CHECKPOINT.into(),
        at: "2026-12-15T10:00:00Z".into(),
    })
}

/// A head appended after the domain's first entry reads back as that head
/// once the ledger is opened anew, its checkpoint byte for byte, as the
/// published `v1.HeadWritten`, and its leaf is the one that the check of a
/// drive's export gives for the event as the store's log records it.
#[test]
fn a_head_appended_reads_back_as_written_once_the_ledger_is_opened_anew() {
    kit::run(Setup::default(), |kit| async move {
        let state = kit.state().to_path_buf();
        let written = {
            let state = state.clone();
            tokio::task::spawn_blocking(move || {
                let ledger = LocalLedger::at(&folders(&state));
                let one = ledger.append(None, &first(1)).unwrap();
                let head = ledger.append(Some(&one.head()), &store_head()).unwrap();
                vec![one, head]
            })
            .await
            .unwrap()
        };
        let read = {
            let state = state.clone();
            tokio::task::spawn_blocking(move || LocalLedger::at(&folders(&state)).entries())
                .await
                .unwrap()
                .unwrap()
        };
        assert_eq!(read, written);
        assert_eq!(read[1].event, store_head());
        let KeyEvent::Head(head) = &read[1].event else {
            panic!("the head read back as {:?}", read[1].event);
        };
        assert_eq!(head.checkpoint.as_bytes(), CHECKPOINT.as_bytes());

        let tasks = kit.tasks();
        let store = open::open(
            &folders(kit.state()),
            tasks.tracker(),
            tasks.token().child_token(),
        )
        .await
        .unwrap();
        let logged = store
            .log()
            .unwrap()
            .events(&livestore_sqlite::EventQuery::default())
            .unwrap();
        assert_eq!(logged[1].name, super::map::HEAD);
        assert_eq!(logged[1].args["checkpoint"], json!(CHECKPOINT));
        let expected = leaf(&timber_verify::export::Event {
            number: 2,
            parent: 1,
            name: logged[1].name.clone(),
            args: logged[1].args.clone(),
            client: logged[1].client_id.clone(),
            session: logged[1].session_id.clone(),
        });
        assert_eq!(read[1].leaf.to_string(), expected);
        store.shut().await.unwrap();
    });
}

/// A head that the cloud wrote is answered by its name, and one that a host
/// wrote reads as a head.
#[test]
fn a_head_reads_as_one_where_a_host_wrote_it() {
    let domain = Digest::of(b"a domain");
    let clouds = example(super::map::HEAD, 2);
    assert_eq!(clouds["writtenBy"], json!({"is": "cloud"}));
    assert_eq!(
        super::map::key_event(super::map::HEAD, &clouds, &domain).unwrap(),
        KeyEvent::Unmapped {
            name: super::map::HEAD.into()
        }
    );
    let published = example(super::map::HEAD, 1);
    let KeyEvent::Head(head) =
        super::map::key_event(super::map::HEAD, &published, &domain).unwrap()
    else {
        panic!("v1.HeadWritten's example read as no head");
    };
    assert_eq!(
        (head.store.as_str(), head.drive.as_str(), head.size),
        ("sluice", "local", 3)
    );
    assert_eq!(head.checkpoint, published["checkpoint"].as_str().unwrap());
    let written = super::map::published(&KeyEvent::Head(head), Some(&domain)).unwrap();
    assert_eq!(written.name(), super::map::HEAD);
    assert_eq!(written.input().unwrap().args(), &published);
}

/// The first head of a store that started over reads as the same head without
/// what it started over from, and one whose `startedOverFrom` lacks its root
/// cannot be read.
#[test]
fn the_first_head_of_a_store_that_started_over_reads_as_a_head() {
    let domain = Digest::of(b"a domain");
    let read = |args: &Value| super::map::key_event(super::map::HEAD, args, &domain);
    let plain = example(super::map::HEAD, 1);
    let mut first = plain.clone();
    first["startedOverFrom"] = json!({ "size": 175, "root": plain["root"] });
    let head = read(&first).unwrap();
    assert!(matches!(head, KeyEvent::Head(_)), "{head:?}");
    assert_eq!(head, read(&plain).unwrap());
    first["startedOverFrom"] = json!({ "size": 175 });
    assert!(read(&first).unwrap_err().contains("cannot be read"));
}

// Requirement: A head's write holds the ledger only from its read to its append

/// Whether another opening reads the ledger in `state` with no wait.
fn free(state: &Path) -> bool {
    LocalLedger::at(&folders(state))
        .waiting(Duration::from_millis(100))
        .entries()
        .is_ok()
}

/// The ledger an act's binding hands its core is let go after each read
/// and each append, so another opening reads it at once between them and
/// after; `timber keys`' ledger holds it from its first read on.
#[test]
fn an_acts_ledger_is_held_for_each_read_and_each_append_alone() {
    in_kit(|state| {
        let ledger = LocalLedger::at(&folders(&state)).each_call();
        let one = ledger.append(None, &first(1)).unwrap();
        assert!(free(&state), "the act's ledger is held after its append");
        let read = ledger.entries().unwrap();
        assert_eq!(read, std::slice::from_ref(&one));
        assert!(free(&state), "the act's ledger is held after its read");
        let head = ledger.append(Some(&one.head()), &store_head()).unwrap();
        assert!(
            free(&state),
            "the act's ledger is held after the head's append"
        );
        assert_eq!(ledger.entries().unwrap(), [one, head]);

        let keys = LocalLedger::at(&folders(&state));
        keys.entries().unwrap();
        assert!(
            !free(&state),
            "timber keys' ledger is let go after its read"
        );
        drop(keys);
        assert!(free(&state));
    });
}

// Requirement: A read of a ledger that is not there makes none

#[test]
fn a_read_of_a_ledger_that_is_not_there_answers_none_and_makes_none() {
    in_kit(|state| {
        for ledger in [
            LocalLedger::at(&folders(&state)),
            LocalLedger::at(&folders(&state)).each_call(),
        ] {
            assert_eq!(ledger.entries().unwrap(), []);
            assert!(
                !ledger.folder().unwrap().exists(),
                "a read made {}",
                ledger.folder().unwrap().display()
            );
        }
        assert_eq!(stores(&state), Vec::<String>::new());
    });
}

// Requirement: The ledger takes no head after the host's attach

/// An account's `host.toml` in the accounts folder `accounts`, as flume
/// writes it at the host's attach.
pub(crate) fn attach(accounts: &Path) -> PathBuf {
    let folder = accounts.join("acc-a");
    std::fs::create_dir_all(&folder).unwrap();
    let attachment = weir_attach::Attachment {
        host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
        account_id: "acc-a".into(),
        cloud_origin: weir_attach::Origin::of_address("http://127.0.0.1:9").unwrap(),
        drives: vec![weir_attach::Drive {
            id: "d1".into(),
            name: None,
            stores: Vec::new(),
        }],
        tools: Default::default(),
    };
    let host_toml = folder.join("host.toml");
    weir_attach::write_attachment(&host_toml, &attachment).unwrap();
    host_toml
}

/// On a host that holds an account's `host.toml`, a key event is taken
/// and a store's head is refused naming the file, the entries unchanged.
#[test]
fn a_head_after_the_hosts_attach_is_refused_naming_its_host_toml() {
    in_kit(|state| {
        let accounts = state.join("accounts");
        let ledger = LocalLedger::at(&folders(&state))
            .attached_in(Some(&accounts))
            .each_call();
        let one = ledger.append(None, &first(1)).unwrap();
        let host_toml = attach(&accounts);
        let refused = ledger.append(Some(&one.head()), &store_head()).unwrap_err();
        let SeamError::Refused(refusal) = &refused else {
            panic!("a head after the attach answered {refused:?}");
        };
        assert_eq!(refusal.source, LocalLedger::source());
        let said = refusal.said.as_deref().unwrap_or_default();
        assert!(said.contains(&host_toml.display().to_string()), "{said}");
        assert!(said.contains("takes no entry after its attach"), "{said}");
        assert_eq!(ledger.entries().unwrap(), [one]);
    });
}

// Requirement: The ledger is read from its log

/// Timber's folders under `at`, the state folder apart from the data folder,
/// as they lie on a computer.
fn apart(at: &Path) -> Folders {
    Folders {
        data: at.join("data"),
        state: at.join("state"),
    }
}

/// The entries of the store's table changed and taken away under it change
/// nothing that the ledger answers.
#[test]
fn the_entries_are_the_logs_whatever_the_table_holds() {
    in_kit(|scratch| {
        let at = apart(&scratch);
        let one = LocalLedger::at(&at).append(None, &first(1)).unwrap();
        let event = later(&one, &one.head(), 2);
        let two = LocalLedger::at(&at).append(Some(&one.head()), &event);
        let entries = [one, two.unwrap()];
        let tables: Vec<PathBuf> = std::fs::read_dir(open::folder(&at.data))
            .unwrap()
            .map(|file| file.unwrap().path())
            .filter(|file| {
                let name = file.file_name().unwrap().to_string_lossy();
                name.starts_with("state") && name.ends_with(".db")
            })
            .collect();
        assert_eq!(tables.len(), 1, "{tables:?}");
        let table = rusqlite::Connection::open(&tables[0]).unwrap();
        let gone = table
            .execute("delete from entries where seq = 2", [])
            .unwrap();
        assert_eq!(gone, 1);
        drop(table);
        assert_eq!(LocalLedger::at(&at).entries().unwrap(), entries);
        let once = LocalLedger::at(&at).entries_once().unwrap();
        assert_eq!(once.as_deref(), Some(&entries[..]));
    });
}

// Requirement: A ledger that lost its end is refused

/// `from`, a folder, copied to `to` in the place of what is there, as a
/// backup is made and put back.
fn put_back(from: &Path, to: &Path) {
    if to.exists() {
        std::fs::remove_dir_all(to).unwrap();
    }
    copied(from, to);
}

/// The words with which `act` is unreadable over the ledger at `at`, which is
/// let go again before the next act opens it.
fn refused_at<T: std::fmt::Debug>(
    at: &Folders,
    act: impl FnOnce(&LocalLedger) -> Result<T, SeamError>,
) -> String {
    let ledger = LocalLedger::at(at);
    unreadable(act(&ledger))
}

/// The words with which `answer` is unreadable.
fn unreadable<T: std::fmt::Debug>(answer: Result<T, SeamError>) -> String {
    match answer {
        Err(SeamError::Unreadable(not)) => not.said.unwrap_or_default(),
        other => panic!("the ledger answered {other:?}"),
    }
}

/// The ledger at `at`, and what it tells a person.
fn telling(at: &Folders) -> (LocalLedger, Arc<Mutex<Vec<String>>>) {
    let told = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&told);
    let ledger =
        LocalLedger::at(at).saying(move |words| into.lock().unwrap().push(words.to_string()));
    (ledger, told)
}

/// A ledger of two entries at `at`, and beside it a backup of its folder that
/// was made at the first.
fn with_a_backup_of_one(at: &Folders, backup: &Path) -> [Entry; 2] {
    let one = LocalLedger::at(at).append(None, &first(1)).unwrap();
    put_back(&open::backed_up(&at.data), backup);
    let event = later(&one, &one.head(), 2);
    let two = LocalLedger::at(at)
        .append(Some(&one.head()), &event)
        .unwrap();
    [one, two]
}

/// A backup older than the ledger's last entry is refused by each read and by
/// an append, naming the entry that is missing and what to do, and the folder
/// put back whole is taken again.
#[test]
fn a_ledger_put_back_without_its_last_entry_is_refused_naming_it() {
    in_kit(|scratch| {
        let at = apart(&scratch);
        let (backup, whole) = (scratch.join("backup"), scratch.join("whole"));
        let folder = open::backed_up(&at.data);
        let [one, two] = with_a_backup_of_one(&at, &backup);
        put_back(&folder, &whole);
        put_back(&backup, &folder);
        let event = later(&one, &one.head(), 3);
        for said in [
            refused_at(&at, |ledger| ledger.entries()),
            refused_at(&at, LocalLedger::entries_once),
            refused_at(&at, LocalLedger::events_once),
            refused_at(&at, |ledger| ledger.append(Some(&one.head()), &event)),
        ] {
            let kept = open::last_head(&at.state);
            for words in [
                "it ends at entry 1, and timber last read 2 entries of it: entry 2 is missing",
                &format!("Put {} back from a backup", folder.display()),
                &format!("move {} away", kept.display()),
                ONCE_BACK,
            ] {
                assert!(said.contains(words), "{said}");
            }
        }
        put_back(&whole, &folder);
        assert_eq!(LocalLedger::at(&at).entries().unwrap(), [one, two]);
    });
}

/// With its last head moved away, as the refusal says, the older ledger is
/// taken as it is, and it is held to that from then on.
#[test]
fn a_ledger_whose_last_head_is_moved_away_is_taken_and_says_so_once() {
    in_kit(|scratch| {
        let at = apart(&scratch);
        let backup = scratch.join("backup");
        let [one, _] = with_a_backup_of_one(&at, &backup);
        put_back(&backup, &open::backed_up(&at.data));
        std::fs::remove_file(open::last_head(&at.state)).unwrap();
        for times in [1, 0] {
            let (ledger, told) = telling(&at);
            for _ in 0..2 {
                assert_eq!(ledger.entries().unwrap(), std::slice::from_ref(&one));
            }
            let told = told.lock().unwrap();
            assert_eq!(told.len(), times, "{told:?}");
            for said in told.iter() {
                assert!(said.contains("the 1 entry that the ledger holds"), "{said}");
                assert!(said.contains(ONCE_BACK), "{said}");
            }
        }
        assert!(open::last_head(&at.state).exists());
    });
}

/// An answer with no place for words keeps no head that no one heard of,
/// neither by its read nor by its append, and the next that has one tells it.
#[test]
fn what_no_one_hears_is_told_with_the_next_answer_that_has_a_place_for_it() {
    in_kit(|scratch| {
        let at = apart(&scratch);
        let kept = open::last_head(&at.state);
        let one = LocalLedger::at(&at).append(None, &first(1)).unwrap();
        std::fs::remove_file(&kept).unwrap();
        let event = later(&one, &one.head(), 2);
        telling::with_no_words(|| {
            let ledger = LocalLedger::at(&at);
            ledger.append(Some(&one.head()), &event).unwrap();
            assert_eq!(ledger.entries().unwrap().len(), 2);
        });
        assert!(!kept.exists(), "a head was kept that no one heard of");
        for times in [1, 0] {
            let (entries, words) = telling::with_words(|| LocalLedger::at(&at).entries().unwrap());
            assert_eq!(entries.len(), 2);
            assert_eq!(words.len(), times, "{words:?}");
        }
        assert!(kept.exists());
    });
}

/// A ledger's first entry says nothing of a last head, and entries that were
/// written with none kept since are taken.
#[test]
fn a_ledger_that_goes_on_from_its_last_head_is_taken() {
    in_kit(|scratch| {
        let at = apart(&scratch);
        let (ledger, told) = telling(&at);
        let one = ledger.append(None, &first(1)).unwrap();
        let kept = std::fs::read(open::last_head(&at.state)).unwrap();
        let event = later(&one, &one.head(), 2);
        let two = ledger.append(Some(&one.head()), &event).unwrap();
        let last = std::fs::read(open::last_head(&at.state)).unwrap();
        assert_ne!(kept, last, "the append kept no head");
        drop(ledger);
        // As a process that ended between the entry and its head leaves it.
        std::fs::write(open::last_head(&at.state), &kept).unwrap();
        assert_eq!(LocalLedger::at(&at).entries().unwrap(), [one, two]);
        assert_eq!(std::fs::read(open::last_head(&at.state)).unwrap(), last);
        assert_eq!(*told.lock().unwrap(), Vec::<String>::new());
    });
}

/// An entry that fails its check moves no last head, whichever read or append
/// comes upon it, so the backup made before it is taken; with no head kept,
/// nothing is said of a ledger that whoever reads it refuses.
#[test]
fn an_entry_that_fails_its_check_moves_no_last_head() {
    in_kit(|scratch| {
        let at = apart(&scratch);
        let (backup, folder) = (scratch.join("backup"), open::backed_up(&at.data));
        let kept = open::last_head(&at.state);
        let one = LocalLedger::at(&at).append(None, &first(1)).unwrap();
        put_back(&folder, &backup);
        let whole = std::fs::read(&kept).unwrap();

        let (ledger, told) = telling(&at);
        let bad = later_by(&key(3), &one, &one.leaf, &one.head(), 2);
        let two = ledger.append(Some(&one.head()), &bad).unwrap();
        ledger.append(Some(&two.head()), &store_head()).unwrap();
        let entries = ledger.entries().unwrap();
        assert!(read(&entries).is_err(), "the entry passed its check");
        assert_eq!(std::fs::read(&kept).unwrap(), whole);
        std::fs::remove_file(&kept).unwrap();
        ledger.events_once().unwrap();
        assert!(!kept.exists(), "a head was kept past the entry");
        drop(ledger);

        std::fs::write(&kept, &whole).unwrap();
        put_back(&backup, &folder);
        let (ledger, also) = telling(&at);
        assert_eq!(ledger.entries().unwrap(), [one]);
        for told in [told, also] {
            assert_eq!(*told.lock().unwrap(), Vec::<String>::new());
        }
    });
}

/// Other entries in the place of those that timber read are refused, whether
/// the ledger is as long or longer, and whether its first entry is another.
#[test]
fn a_ledger_of_other_entries_is_refused() {
    in_kit(|scratch| {
        let at = apart(&scratch);
        let backup = scratch.join("backup");
        let folder = open::backed_up(&at.data);
        let [one, _] = with_a_backup_of_one(&at, &backup);
        let kept = std::fs::read(open::last_head(&at.state)).unwrap();
        put_back(&backup, &folder);
        std::fs::remove_file(open::last_head(&at.state)).unwrap();
        let mut head = one.head();
        for seed in [3, 4] {
            let ledger = LocalLedger::at(&at);
            let event = later_by(&key(1), &one, &head.leaf, &head, seed);
            head = ledger.append(Some(&head), &event).unwrap().head();
            drop(ledger);
            let now = std::fs::read(open::last_head(&at.state)).unwrap();
            std::fs::write(open::last_head(&at.state), &kept).unwrap();
            let said = unreadable(LocalLedger::at(&at).entries());
            assert!(said.contains("one of its entries 1 to 2 is not"), "{said}");
            std::fs::write(open::last_head(&at.state), now).unwrap();
        }
        // Another computer's ledger, whose own last head is not here.
        let other = apart(&scratch.join("other"));
        LocalLedger::at(&other).append(None, &first(5)).unwrap();
        put_back(&open::backed_up(&other.data), &folder);
        let said = unreadable(LocalLedger::at(&at).entries());
        assert!(said.contains("another ledger"), "{said}");
        assert!(said.contains(one.leaf.as_str()), "{said}");
    });
}

/// A store that is there and lost every entry is refused, a first entry among
/// what it takes, and so is one whose store alone is gone, for the act that
/// begins a ledger too. With the ledger's folder moved away, that act alone
/// begins a new one, and says once that the old one is gone.
#[test]
fn an_emptied_ledger_is_refused_and_a_new_one_begins_once_its_folder_is_away() {
    in_kit(|scratch| {
        let at = apart(&scratch);
        LocalLedger::at(&at).append(None, &first(1)).unwrap();
        let store = open::folder(&at.data);
        std::fs::remove_dir_all(&store).unwrap();
        std::fs::create_dir(&store).unwrap();
        for said in [
            refused_at(&at, |ledger| ledger.entries()),
            refused_at(&at, |ledger| ledger.append(None, &first(2))),
        ] {
            assert!(said.contains("holds no entry"), "{said}");
            assert!(said.contains("entry 1 is missing"), "{said}");
        }
        let folder = open::backed_up(&at.data);
        std::fs::remove_dir_all(&store).unwrap();
        let begins = |at: &Folders| LocalLedger::at(at).beginning();
        for said in [
            unreadable(begins(&at).entries()),
            unreadable(begins(&at).append(None, &first(2))),
        ] {
            assert!(said.contains("it is not there"), "{said}");
            assert!(
                said.contains(&format!("move {} away", folder.display())),
                "{said}"
            );
            assert!(!store.exists(), "a new ledger began beside the old one");
        }
        std::fs::rename(&folder, scratch.join("away")).unwrap();
        let old = std::fs::read(open::last_head(&at.state)).unwrap();
        refused_at(&at, |ledger| ledger.append(None, &first(2)));
        // A last head that does not read refuses a new ledger too.
        std::fs::write(open::last_head(&at.state), "{}").unwrap();
        let said = unreadable(begins(&at).append(None, &first(2)));
        assert!(said.contains("does not read"), "{said}");
        std::fs::write(open::last_head(&at.state), &old).unwrap();
        assert!(!folder.exists());

        let (ledger, told) = telling(&at);
        let ledger = ledger.beginning();
        assert_eq!(ledger.entries().unwrap(), []);
        assert_eq!(*told.lock().unwrap(), Vec::<String>::new());
        let new = ledger.append(None, &first(2)).unwrap();
        drop(ledger);
        let (again, also) = telling(&at);
        assert_eq!(again.beginning().entries().unwrap(), [new]);
        assert_eq!(*also.lock().unwrap(), Vec::<String>::new());
        let old: Value = serde_json::from_slice(&old).unwrap();
        let told = told.lock().unwrap();
        assert_eq!(told.len(), 1, "{told:?}");
        for words in [
            "old ledger of keys, of 1 entry, is gone",
            "nothing that was signed before counts",
            old["domain"].as_str().unwrap(),
            "has to pin the new one",
            &format!("put the old folder back at {}", folder.display()),
            &format!("move {} away", open::last_head(&at.state).display()),
        ] {
            assert!(told[0].contains(words), "{told:?}");
        }
    });
}

// Requirement: A ledger whose folder is gone is refused

/// With the ledger's whole folder gone, or its store's alone, each read and an
/// append is refused naming the entries that are missing and what to do, and
/// makes no folder; the folder put back whole is read as before.
#[test]
fn a_ledger_whose_folder_is_gone_is_refused_naming_what_is_missing() {
    in_kit(|scratch| {
        let at = apart(&scratch);
        let (backup, whole) = (scratch.join("backup"), scratch.join("whole"));
        let folder = open::backed_up(&at.data);
        let [one, two] = with_a_backup_of_one(&at, &backup);
        put_back(&folder, &whole);
        let kept = open::last_head(&at.state);
        for gone in [folder.clone(), open::folder(&at.data)] {
            std::fs::remove_dir_all(&gone).unwrap();
            for said in [
                refused_at(&at, |ledger| ledger.entries()),
                refused_at(&at, LocalLedger::entries_once),
                refused_at(&at, LocalLedger::events_once),
                refused_at(&at, |ledger| ledger.append(None, &first(3))),
            ] {
                for words in [
                    "it is not there, and timber last read 2 entries of it: entries 1 to 2 are missing",
                    &format!("Put {} back from a backup", folder.display()),
                    ONCE_BACK,
                    "take each key that you revoked out of the policy",
                    "timber init --key <file>",
                    &format!("move {} away", kept.display()),
                ] {
                    assert!(said.contains(words), "{said}");
                }
                assert!(!gone.exists(), "{} was made", gone.display());
            }
            put_back(&whole, &folder);
            let entries = LocalLedger::at(&at).entries().unwrap();
            assert_eq!(entries, [one.clone(), two.clone()]);
        }
    });
}

/// A gone ledger's last head that does not read is not read as none.
#[test]
fn a_gone_ledger_whose_last_head_does_not_read_is_refused_naming_the_file() {
    in_kit(|scratch| {
        let at = apart(&scratch);
        LocalLedger::at(&at).append(None, &first(1)).unwrap();
        let (folder, kept) = (open::backed_up(&at.data), open::last_head(&at.state));
        std::fs::remove_dir_all(&folder).unwrap();
        std::fs::write(&kept, "{}").unwrap();
        for said in [
            refused_at(&at, |ledger| ledger.entries()),
            refused_at(&at, LocalLedger::events_once),
            refused_at(&at, |ledger| ledger.append(None, &first(2))),
        ] {
            for words in [
                &format!("{} keeps how far", kept.display()),
                "does not read",
                "the ledger is not there",
                ONCE_BACK,
            ] {
                assert!(said.contains(words), "{said}");
            }
            assert!(!folder.exists(), "{} was made", folder.display());
        }
    });
}

/// A last head that does not read is not read as none.
#[test]
fn a_last_head_that_does_not_read_refuses_the_ledger_naming_its_file() {
    in_kit(|scratch| {
        let at = apart(&scratch);
        LocalLedger::at(&at).append(None, &first(1)).unwrap();
        let kept = open::last_head(&at.state);
        let mut later: Value = serde_json::from_slice(&std::fs::read(&kept).unwrap()).unwrap();
        later["version"] = json!(2);
        for text in ["", "{}", &later.to_string()] {
            std::fs::write(&kept, text).unwrap();
            let said = unreadable(LocalLedger::at(&at).entries());
            assert!(said.contains(&kept.display().to_string()), "{said}");
            assert!(said.contains("does not read"), "{said}");
        }
    });
}

/// A last head that cannot be written fails no read and no append, and the
/// person is told.
#[test]
fn a_last_head_that_cannot_be_kept_is_told_and_fails_nothing() {
    in_kit(|scratch| {
        let at = apart(&scratch);
        std::fs::create_dir_all(&at.state).unwrap();
        std::fs::write(at.state.join("ledger"), "a file in the folder's place").unwrap();
        let (ledger, told) = telling(&at);
        ledger.append(None, &first(1)).unwrap();
        let told = told.lock().unwrap();
        assert!(told[0].contains("could not be kept"), "{told:?}");
    });
}

/// A ledger that is there, beside a state folder where no last head can lie,
/// is one with no last head kept: each read and an append take it, and the
/// person hears both that none was kept and that it could not be.
#[test]
fn a_ledger_beside_a_state_folder_that_cannot_be_used_is_taken_and_told() {
    in_kit(|scratch| {
        let at = apart(&scratch);
        let one = LocalLedger::at(&at).append(None, &first(1)).unwrap();
        let folder = at.state.join("ledger");
        std::fs::remove_dir_all(&folder).unwrap();
        std::fs::write(&folder, "a file in the folder's place").unwrap();
        let (ledger, told) = telling(&at);
        assert_eq!(ledger.entries().unwrap(), std::slice::from_ref(&one));
        {
            let told = told.lock().unwrap();
            assert!(told[0].contains("timber kept no word"), "{told:?}");
            assert!(told[1].contains("could not be kept"), "{told:?}");
        }
        let event = later(&one, &one.head(), 2);
        let two = ledger.append(Some(&one.head()), &event).unwrap();
        assert_eq!(ledger.entries().unwrap(), [one, two]);
    });
}

/// With what `made` puts in the place of a last head that was kept, the ledger
/// is refused naming the file, while it is there and once it is gone, and no
/// new one begins, for the act that begins a ledger either.
fn refused_with_a_last_head(made: fn(&Path)) {
    in_kit(move |scratch| {
        let at = apart(&scratch);
        let one = LocalLedger::at(&at).append(None, &first(1)).unwrap();
        let (folder, kept) = (open::backed_up(&at.data), open::last_head(&at.state));
        made(&kept);
        let refused = |said: &str| {
            let named = format!("{} keeps how far", kept.display());
            assert!(said.contains(&named), "{said}");
            assert!(said.contains("does not read"), "{said}");
        };
        let second = later(&one, &one.head(), 2);
        refused(&refused_at(&at, |ledger| ledger.entries()));
        refused(&refused_at(&at, |ledger| {
            ledger.append(Some(&one.head()), &second)
        }));
        std::fs::remove_dir_all(&folder).unwrap();
        refused(&refused_at(&at, |ledger| ledger.entries()));
        refused(&refused_at(&at, |ledger| ledger.append(None, &first(2))));
        let begins = LocalLedger::at(&at).beginning();
        refused(&unreadable(begins.append(None, &first(2))));
        assert!(!folder.exists(), "{} was made", folder.display());
    });
}

/// A last head that timber may not read is not read as none.
#[test]
fn a_last_head_with_no_permission_refuses_the_ledger() {
    use std::os::unix::fs::PermissionsExt;
    refused_with_a_last_head(|kept| {
        std::fs::set_permissions(kept, std::fs::Permissions::from_mode(0o000)).unwrap();
    });
}

/// A folder in the last head's place is not read as none.
#[test]
fn a_folder_in_the_last_heads_place_refuses_the_ledger() {
    refused_with_a_last_head(|kept| {
        std::fs::remove_file(kept).unwrap();
        std::fs::create_dir(kept).unwrap();
    });
}

/// A link that leads to itself in the last head's place is not read as none.
#[test]
fn a_link_to_itself_in_the_last_heads_place_refuses_the_ledger() {
    refused_with_a_last_head(|kept| {
        std::fs::remove_file(kept).unwrap();
        std::os::unix::fs::symlink(kept, kept).unwrap();
    });
}
