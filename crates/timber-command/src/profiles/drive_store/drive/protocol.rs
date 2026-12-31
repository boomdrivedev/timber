//! What a command and the serving process say over `drive-store.sock`, the
//! socket the serving process leads timber's stores on: JSON lines, the
//! serving process's `hello` with the protocol's version first, then each
//! ask, of one drive's store for one repository or of the ledgers that the
//! process keeps, and its answer, one line each (residents-speak-json-lines-over-a-unix-socket,
//! timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers).

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use timber_core::given::GivenHead;
use timber_seams::domain::KeyLine;
use timber_seams::keys::Place;
use timber_seams::{
    AppliedTo, ApplyRecord, ChannelId, ComponentName, Digest, Envelope, InstallationName, Record,
    RepositoryName, Seam, SeamError, SeamResult, Source,
};

use super::live::LiveDriveStore;

/// The socket in timber's state folder the serving process leads the
/// stores on.
pub const SOCKET: &str = "drive-store.sock";

/// The version of the protocol, which the `hello` names: an asker that
/// speaks another asks nothing of it. Version 2 takes the record of a
/// policy and the ask `policies`, which a serving process of version 1
/// cannot read. Version 3 carries a publish's link, which a serving
/// process of version 2 would take and drop, since a publish reads
/// unknown fields without refusal. Version 4 names the installation in
/// its records and its asks under the keys `installation` and
/// `installations`, which a serving process of version 3 cannot read.
/// Version 6 names the promotion a refused append was given beside the
/// claim at the head, and takes the record of a signed policy and the ask
/// `signed_policies`, which a command or a serving process of version 5 or
/// before cannot read
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
/// Version 7 names the drive store's seam `drive_store` in each answer's
/// source, which a command or a serving process of version 6 cannot read,
/// and is spoken on `drive-store.sock`. Version 8 answers a [`Question`],
/// which a serving process of version 7 reads as an ask that does not read.
/// Version 9 says in the `hello` which timber runs and whether a service
/// manager started it, takes the ask to take over ([`TakeOver`]), which a
/// serving process of version 8 or before cannot read, and writes a last
/// line as it ends ([`Ends`])
/// (an-older-client-never-ends-a-newer-resident,
/// the-service-manager-starts-each-resident). The forms of the `hello`, of
/// that ask and of the last line stay in each later version, so a timber of
/// any version from 9 reads them of another. Version 10 takes the ask
/// `place` and `tree` of a drive's store and the asks `holder` and
/// `standing` of a ledger, which a serving process of version 9 cannot read
/// (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
/// Version 11 takes the ask `roots` of a drive's store and the ask `heads`
/// of a ledger, and asks `standing` by the entry of the head that holds the
/// act, since a head holds an act only by the store's own tree; a serving
/// process of version 10 or before would count by a head's size alone.
/// Version 12 answers a question of the host ([`OfHost`]), which a serving
/// process of version 11 reads as a question of a drive that does not read.
/// Version 13 takes the head of another tool's store ([`OfStore`]), which a
/// serving process of version 12 or before reads as an ask that does not read.
/// Version 14 carries each envelope as its own bytes in base64, where a
/// serving process of version 13 or before reads an object.
/// Version 15 gives an error of an answer to a question as one object
/// `error` (every-tool-prints-an-error-in-one-json-form), and each time of an
/// answer as text in UTC, in a field whose name ends in `_at`
/// (a-recorded-time-is-rfc-3339-in-a-field-named-at), neither of which a
/// command of an earlier version can read. Version 16 takes each output and
/// the notes of a publish, the rules for agents' acts of a policy's
/// installation, and the channels that a signed policy moves, which a
/// serving process of version 15 or before would take and drop. Version 17
/// takes the asks `registry` and `registry_statement`, which a serving process
/// of version 16 or before cannot read
/// (timber-binds-the-registry-of-the-checkouts-drive,
/// a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token).
/// Version 18 takes what starts a repository's publish in the record of a
/// policy, which a serving process of version 17 or before would take and drop
/// (a-publish-names-what-runs-it-as-an-apply-does).
/// Version 19 takes the record of an apply's start, its run's begin and end,
/// a lapse and an ask (`record_apply`), and the ask `apply_events`, which a
/// serving process of version 18 or before cannot read, so no command hands
/// one a start
/// (each-run-of-an-apply-records-its-begin-and-its-end-under-its-start).
///
/// A command speaks its own version alone. A question's form stays in each
/// later version, so another tool asks it of any serving process whose
/// `hello` names 15 or later, and gives a head to one that names 13 or
/// later. An answer to a question can gain a field within
/// a version, and loses and changes none, so an asker passes over a field
/// that it does not know, and one that the process does not give yet says
/// nothing.
pub const PROTOCOL: u32 = 19;

/// The first version of the protocol that takes [`TakeOver`].
pub const TAKES_OVER: u32 = 9;

/// The serving process's first line: timber's name, the protocol's
/// version, the version of timber that runs, empty where it has none,
/// whether a service manager started it, and the tree and the build of the
/// program that runs. A serving process of version 8 or before gives none
/// of the last four, and one of version 9 may leave out the tree and the
/// build, which then read as empty.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    pub hello: String,
    pub protocol: u32,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub managed: bool,
    #[serde(default)]
    pub tree: String,
    #[serde(default)]
    pub built_by: String,
    /// Who holds the core's address in the process's place, left out where
    /// the process has it, as one that is older than this member always has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address_taken: Option<Holder>,
}

/// Who holds the core's address in a serving process's place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Holder {
    /// The timber of another user, or of another home of this one.
    Timber,
    /// A program that is no timber.
    Program,
}

/// The name that a `hello` of timber gives.
pub const HELLO: &str = "timber";

impl Hello {
    /// The `hello` of a serving process of the timber `version`, which a
    /// service manager started where it is `managed`, with the tree and the
    /// build of this program.
    pub fn of(version: &str, managed: bool) -> Hello {
        let ours = crate::version::ours();
        Hello {
            hello: HELLO.into(),
            protocol: PROTOCOL,
            version: version.into(),
            managed,
            tree: ours.tree,
            built_by: ours.built_by,
            address_taken: None,
        }
    }
}

/// What an asker that would have the serving process end says of itself:
/// its version, empty for none, and whether it is a service manager's
/// start of timber, false where it says nothing of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TakeOver {
    pub version: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub managed: bool,
}

/// The line that asks the serving process to end, told from an [`Asked`]
/// by its one member. Its answer is [`Waiting`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskedToEnd {
    pub take_over: TakeOver,
}

/// What a serving process that ends for a [`TakeOver`] answers: the drives
/// in whose stores an event waits to sync, or may.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waiting {
    pub waiting: Vec<String>,
}

/// The last line on a connection that the serving process closes as it
/// ends, with no ask of it in progress. An asker that reads it in place of
/// an answer knows that its ask was not taken.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ends {
    pub ends: bool,
}

impl Ends {
    /// Whether `line` is the last line.
    pub fn is(line: &str) -> bool {
        serde_json::from_str::<Ends>(line).is_ok_and(|last| last.ends)
    }
}

/// One of the drive store's operations, or an ask of what the drive's
/// attachment gives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Ask {
    Append {
        channel: ChannelId,
        #[serde(with = "timber_seams::envelope::text")]
        promotion: Envelope,
        predecessor: Option<Digest>,
    },
    Chain {
        channel: ChannelId,
    },
    Record {
        record: Record,
    },
    RecordApply {
        record: ApplyRecord,
    },
    ApplyEvents {
        of: Option<AppliedTo>,
    },
    Published {
        component: Option<ComponentName>,
    },
    Reports {
        installation: InstallationName,
        component: ComponentName,
    },
    Refusals,
    /// A serving process of the same protocol from before this ask answers
    /// that it does not read, and then nothing counts by it.
    Taken {
        of: RepositoryName,
    },
    Policies,
    SignedPolicies,
    Place {
        envelope: Digest,
    },
    Sync,
    Read,
    Tree,
    Roots {
        sizes: Vec<u64>,
    },
    /// The drive's registry, as the cloud names it with the store's sync
    /// token, or none where it names none.
    Registry,
    /// The statement that signs the host in to the cloud's registry at
    /// `origin`, a credential, which the serving process answers itself.
    RegistryStatement {
        origin: String,
    },
}

impl Ask {
    /// Whether the answer is a credential, which no word of timber's holds.
    pub fn answers_a_credential(&self) -> bool {
        matches!(self, Ask::RegistryStatement { .. })
    }
}

/// One line an asker writes: the drive whose store it asks, the
/// repository and its roots, oldest first, whose records it keeps, and
/// the operation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asked {
    pub drive: String,
    pub repository: RepositoryName,
    pub roots: Vec<RepositoryName>,
    pub ask: Ask,
}

/// One line another tool on the host writes: what it asks of a drive, the
/// repository it asks about, every repository of the drive where it names
/// none, and the number of the event of the drive's store that the answer
/// must hold (timber-answers-for-a-followed-repository-as-for-the-drives-own).
/// Its answer is in the form that `--json` gives each answer, since its
/// reader is not timber. A field it does not know is refused, so an asker
/// is never answered as if it had not written it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    pub question: About,
    pub drive: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<RepositoryName>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<u64>,
}

/// What a [`Question`] asks about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum About {
    /// Each channel's newest version, and the versions with their notes.
    Versions,
}

/// One line another tool on the host writes that asks about the host itself
/// and names no drive: its own ledger of keys, or the key that signs on it
/// (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself,
/// a-person-names-their-key-once-and-timber-asks-for-it). A field it does
/// not know is refused, as a [`Question`]'s is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfHost {
    pub question: AboutHost,
}

/// What an [`OfHost`] asks about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AboutHost {
    /// Every entry of the host's own ledger, from the first.
    Ledger,
    /// Which key signs for the person on this computer.
    SigningKey,
}

impl OfHost {
    /// What `line` asks about the host, or why it does not read; none where
    /// it asks nothing about the host.
    pub fn read(line: &str) -> Option<Result<AboutHost, serde_json::Error>> {
        let value: Value = serde_json::from_str(line).ok()?;
        AboutHost::deserialize(value.get("question")?).ok()?;
        Some(serde_json::from_value::<OfHost>(value).map(|asked| asked.question))
    }
}

/// One line another tool on the host writes that gives the head of its own
/// store, for timber to sign and write into the host's own ledger
/// (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself).
/// A field it does not know is refused, as a [`Question`]'s is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfStore {
    pub store_head: GivenHead,
}

impl OfStore {
    /// The member that a line of this form has, and no other line has.
    pub const MEMBER: &str = "store_head";

    /// The head that `line` gives, or why it does not read.
    pub fn read(line: &str) -> Result<GivenHead, serde_json::Error> {
        serde_json::from_str::<OfStore>(line).map(|given| given.store_head)
    }
}

/// One of the keys' operations, over the ledger of the domain it names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum AskKeys {
    /// Why no copy of an account's ledger on the host is of the domain, none
    /// where one is.
    Unheld {
        domain: Digest,
    },
    Holder {
        domain: Digest,
        key: KeyLine,
    },
    /// The heads that the ledger counts whose size reaches the act at
    /// `place`, in the ledger's order.
    Heads {
        domain: Digest,
        place: Place,
    },
    /// How an act that `key` signed as `principal` stands, `head` the entry
    /// of the first head of its store's own tree that holds it, none where
    /// no head does.
    Standing {
        domain: Digest,
        key: KeyLine,
        principal: Digest,
        head: Option<u64>,
    },
}

impl AskKeys {
    /// The digest of the domain asked.
    pub fn domain(&self) -> &Digest {
        match self {
            AskKeys::Unheld { domain }
            | AskKeys::Holder { domain, .. }
            | AskKeys::Heads { domain, .. }
            | AskKeys::Standing { domain, .. } => domain,
        }
    }
}

/// One line an asker of the keys writes: the command's drive, whose
/// account's ledger is looked in first, and the operation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskedKeys {
    pub drive: String,
    pub keys: AskKeys,
}

/// One line that the serving process reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    Store(Asked),
    Keys(AskedKeys),
}

impl Line {
    /// The line `line`: an ask of the keys where it holds `keys`, else an
    /// ask of a drive's store.
    pub fn read(line: &str) -> Result<Line, serde_json::Error> {
        let value: Value = serde_json::from_str(line)?;
        if value.get("keys").is_some() {
            serde_json::from_value(value).map(Line::Keys)
        } else {
            serde_json::from_value(value).map(Line::Store)
        }
    }
}

/// One line the serving process answers: what the operation answered, in
/// its machine-readable form, or why not. What it answered can be a
/// credential, so its debug text holds none of it
/// (no-tool-repeats-a-secret-or-a-private-name).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub answer: SeamResult<Value>,
}

impl fmt::Debug for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.answer {
            Ok(_) => f.write_str("Answer(not shown)"),
            Err(not) => f.debug_tuple("Answer").field(not).finish(),
        }
    }
}

/// What an ask for a registry statement could not read, for `origin`.
pub fn statement_for(origin: &str) -> String {
    format!("the host's registry statement for {origin}")
}

/// `ask` answered by `drive_store`, each answer in its machine-readable form.
/// A registry statement is unreadable here: the serving process alone reads
/// the host's key, and answers that ask with no store.
pub async fn answer(drive_store: &LiveDriveStore<'_>, ask: Ask) -> SeamResult<Value> {
    fn value(answer: impl Serialize) -> Value {
        serde_json::to_value(answer).expect("a seam's answer is plain data")
    }
    Ok(match ask {
        Ask::Append {
            channel,
            promotion,
            predecessor,
        } => value(
            drive_store
                .append(&channel, &promotion, predecessor.as_ref())
                .await?,
        ),
        Ask::Chain { channel } => value(drive_store.chain(&channel)?),
        Ask::Record { record } => value(drive_store.record(&record).await?),
        Ask::RecordApply { record } => value(drive_store.record_apply(&record).await?),
        Ask::ApplyEvents { of } => value(drive_store.apply_events(of.as_ref())?),
        Ask::Published { component } => value(drive_store.published(component.as_ref())?),
        Ask::Reports {
            installation,
            component,
        } => value(drive_store.reports(&installation, &component)?),
        Ask::Refusals => value(drive_store.refusals()?),
        Ask::Taken { of } => value(drive_store.taken(&of)?),
        Ask::Policies => value(drive_store.policies()?),
        Ask::SignedPolicies => value(drive_store.signed_policies()?),
        Ask::Place { envelope } => value(drive_store.place(&envelope)?),
        Ask::Sync => value(drive_store.sync()?),
        Ask::Read => value(drive_store.read_now()?),
        Ask::Tree => value(drive_store.tree()?),
        Ask::Roots { sizes } => value(drive_store.roots(&sizes)?),
        Ask::Registry => value(drive_store.registry().await?),
        Ask::RegistryStatement { origin } => {
            return Err(SeamError::unreadable(
                &Source::new(Seam::DriveStore, "drive"),
                statement_for(&origin),
                Some("the serving process alone reads the host's key, and none was asked".into()),
            ))
        }
    })
}

#[cfg(test)]
mod tests {
    use timber_seams::{Branch, ChannelName, DeclaredPolicy, Revision, Sealed, StartedBy};

    use super::*;

    #[test]
    fn the_hello_names_protocol_19_its_version_who_started_it_and_its_build() {
        let line = |hello| serde_json::to_string(&hello).unwrap();
        assert_eq!(
            line(Hello::of("0.51.0", true)),
            r#"{"hello":"timber","protocol":19,"version":"0.51.0","managed":true,"tree":"unknown","built_by":"unknown"}"#
        );
        assert_eq!(
            line(Hello::of("", false)),
            r#"{"hello":"timber","protocol":19,"version":"","managed":false,"tree":"unknown","built_by":"unknown"}"#
        );
    }

    /// An append carries the promotion's envelope as its own bytes, as
    /// timber writes it and as another hand did, so its digest is the one it had.
    #[test]
    fn envelope_bytes_reach_the_serving_process_as_they_were_written() {
        let held = Sealed {
            payload_type: "t".into(),
            payload: b"a move".to_vec(),
            signatures: vec![],
        };
        let spaced = Envelope::read(
            br#"{ "payloadType": "t", "payload": "YSBtb3Zl", "signatures": [], "more": 1 }"#,
        )
        .unwrap();
        for promotion in [Envelope::of(held), spaced] {
            let ask = Ask::Append {
                channel: ChannelId {
                    component: Some(ComponentName::new("lib")),
                    name: ChannelName::new("beta"),
                },
                promotion: promotion.clone(),
                predecessor: None,
            };
            let line = serde_json::to_string(&ask).unwrap();
            let Ask::Append {
                promotion: read, ..
            } = serde_json::from_str(&line).unwrap()
            else {
                panic!("{line}")
            };
            assert_eq!(read.written(), promotion.written());
            assert_eq!(read.digest(), promotion.digest());
        }
    }

    /// The record of a policy carries what starts the publish, and a serving
    /// process reads it as it was written.
    #[test]
    fn a_policys_record_carries_what_starts_a_publish() {
        let ask = Ask::Record {
            record: Record::Policy(DeclaredPolicy {
                branch: Branch::new("main"),
                revision: Revision::new("4f2a9c1"),
                installations: vec![],
                channels: vec![],
                publish: Some(StartedBy::Kind("timber/publish".into())),
                waits: vec![],
            }),
        };
        let line = serde_json::to_string(&ask).unwrap();
        assert!(
            line.contains(r#""publish":{"kind":"timber/publish"}"#),
            "{line}"
        );
        assert_eq!(serde_json::from_str::<Ask>(&line).unwrap(), ask);
    }

    #[test]
    fn a_hello_that_gives_less_reads_with_the_rest_empty() {
        for protocol in [7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19] {
            let line = format!(r#"{{"hello":"timber","protocol":{protocol}}}"#);
            let hello: Hello = serde_json::from_str(&line).unwrap();
            assert_eq!(
                hello,
                Hello {
                    hello: HELLO.into(),
                    protocol,
                    version: String::new(),
                    managed: false,
                    tree: String::new(),
                    built_by: String::new(),
                    address_taken: None,
                }
            );
        }
    }

    #[test]
    fn a_hello_names_who_holds_the_address_only_where_another_does() {
        let mut hello = Hello::of("0.51.0", true);
        let line = |hello: &Hello| serde_json::to_value(hello).unwrap();
        assert_eq!(line(&hello).get("address_taken"), None);
        for (holder, word) in [(Holder::Timber, "timber"), (Holder::Program, "program")] {
            hello.address_taken = Some(holder);
            assert_eq!(line(&hello)["address_taken"], word);
            assert_eq!(
                serde_json::from_value::<Hello>(line(&hello)).unwrap(),
                hello
            );
        }
    }

    #[test]
    fn the_line_that_asks_to_take_over_says_managed_only_where_it_is() {
        let command = r#"{"take_over":{"version":"0.51.0"}}"#;
        let service = r#"{"take_over":{"version":"0.51.0","managed":true}}"#;
        for (line, managed) in [(command, false), (service, true)] {
            let asked = AskedToEnd {
                take_over: TakeOver {
                    version: "0.51.0".into(),
                    managed,
                },
            };
            assert_eq!(serde_json::to_string(&asked).unwrap(), line);
            assert_eq!(serde_json::from_str::<AskedToEnd>(line).unwrap(), asked);
        }
        let waiting = Waiting {
            waiting: vec!["d1".into()],
        };
        let answer = Answer {
            answer: Ok(serde_json::to_value(waiting).unwrap()),
        };
        assert_eq!(
            serde_json::to_string(&answer).unwrap(),
            r#"{"answer":{"Ok":{"waiting":["d1"]}}}"#
        );
    }

    #[test]
    fn the_last_line_is_no_answer_and_no_answer_is_the_last_line() {
        let last = r#"{"ends":true}"#;
        assert_eq!(serde_json::to_string(&Ends { ends: true }).unwrap(), last);
        assert!(Ends::is(last));
        assert!(serde_json::from_str::<Answer>(last).is_err());
        for line in ["", r#"{"answer":{"Ok":null}}"#, r#"{"ends":false}"#] {
            assert!(!Ends::is(line), "{line}");
        }
    }

    #[test]
    fn the_asks_of_the_policies_and_the_tree_are_named_in_words() {
        assert_eq!(
            serde_json::to_value(Ask::Policies).unwrap(),
            serde_json::json!({ "op": "policies" })
        );
        assert_eq!(
            serde_json::to_value(Ask::SignedPolicies).unwrap(),
            serde_json::json!({ "op": "signed_policies" })
        );
        assert_eq!(
            serde_json::to_value(Ask::Tree).unwrap(),
            serde_json::json!({ "op": "tree" })
        );
    }

    #[test]
    fn a_given_head_reads_whole_and_takes_no_other_field() {
        let line = |more: &str| {
            format!(
                r#"{{"store_head":{{"store":"rollway","drive":"d1","size":12,"root":"AA=="{more}}}}}"#
            )
        };
        let given = OfStore::read(&line("")).unwrap();
        assert_eq!((given.store.as_str(), given.size), ("rollway", 12));
        assert_eq!((given.before, given.events), (vec![], vec![]));
        let hash = "0a".repeat(32);
        let event =
            r#"{"number":12,"parent":11,"name":"v1.A","args":null,"client":"c","session":"s"}"#;
        let more = format!(r#","before":["{hash}"],"events":[{event}]"#);
        let with = OfStore::read(&line(&more)).unwrap();
        assert_eq!((with.before.len(), with.events[0].number), (1, 12));
        for wrong in [
            r#","checkpoint":"c""#,
            r#","host":"hst-0""#,
            r#","before":["0A"]"#,
        ] {
            assert!(OfStore::read(&line(wrong)).is_err(), "{wrong}");
        }
        assert!(OfStore::read("{}").is_err());
    }

    #[test]
    fn a_question_of_the_host_names_no_drive_and_takes_no_other_field() {
        let read = |line: &str| OfHost::read(line).map(|read| read.map_err(|e| e.to_string()));
        assert_eq!(
            read(r#"{"question":"ledger"}"#),
            Some(Ok(AboutHost::Ledger))
        );
        assert_eq!(
            read(r#"{"question":"signing_key"}"#),
            Some(Ok(AboutHost::SigningKey))
        );
        let refused = read(r#"{"question":"ledger","drive":"d1"}"#);
        assert!(
            matches!(&refused, Some(Err(said)) if said.contains("drive")),
            "{refused:?}"
        );
        for of_no_host in [r#"{"question":"versions","drive":"d1"}"#, "{}", "no line"] {
            assert_eq!(read(of_no_host), None, "{of_no_host}");
        }
    }

    #[test]
    fn the_asks_of_the_registry_are_named_in_words() {
        assert_eq!(
            serde_json::to_value(Ask::Registry).unwrap(),
            serde_json::json!({ "op": "registry" })
        );
        let origin = "https://app.timber.dev";
        assert_eq!(
            serde_json::to_value(Ask::RegistryStatement {
                origin: origin.into()
            })
            .unwrap(),
            serde_json::json!({ "op": "registry_statement", "origin": origin })
        );
    }

    #[test]
    fn a_question_names_a_drive_and_may_name_a_repository_and_an_event() {
        let read = |line: &str| serde_json::from_str::<Question>(line);
        let whole = r#"{"question":"versions","drive":"d1","repository":{"owner":"acme","name":"app"},"event":42}"#;
        let question = Question {
            question: About::Versions,
            drive: "d1".into(),
            repository: Some(RepositoryName {
                owner: "acme".into(),
                name: "app".into(),
            }),
            event: Some(42),
        };
        assert_eq!(read(whole).unwrap(), question);
        assert_eq!(serde_json::to_string(&question).unwrap(), whole);
        let alone = r#"{"question":"versions","drive":"d1"}"#;
        let question = Question {
            repository: None,
            event: None,
            ..question
        };
        assert_eq!(read(alone).unwrap(), question);
        assert_eq!(serde_json::to_string(&question).unwrap(), alone);
        for (line, named) in [
            (r#"{"question":"versions"}"#, "drive"),
            (
                r#"{"question":"installations","drive":"d1"}"#,
                "installations",
            ),
            (
                r#"{"question":"versions","drive":"d1","events":42}"#,
                "events",
            ),
            (r#"{"question":"versions","drive":"d1","event":-1}"#, "-1"),
        ] {
            let refused = read(line).unwrap_err().to_string();
            assert!(refused.contains(named), "{line}: {refused}");
        }
    }
}
