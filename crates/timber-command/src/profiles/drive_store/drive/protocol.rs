//! What a command and the serving process say over `drive-store.sock`, the
//! socket the serving process leads timber's stores on: JSON lines, the
//! serving process's `hello` with the protocol's version first, then each
//! ask of one drive's store for one repository and its answer, one line
//! each (residents-speak-json-lines-over-a-unix-socket,
//! timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use timber_seams::{
    ChannelId, ComponentName, Digest, Envelope, InstallationName, Record, RepositoryName,
    SeamResult,
};

use super::live::LiveDriveStore;
use crate::version::{self, Named};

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
///
/// A command speaks its own version alone. A question's form stays in each
/// later version, so another tool asks it of any serving process whose
/// `hello` names 8 or later. An answer to a question can gain a field within
/// a version, and loses and changes none, so an asker passes over a field
/// that it does not know, and one that the process does not give yet says
/// nothing.
pub const PROTOCOL: u32 = 8;

/// The serving process's first line: timber's name, the protocol's version,
/// and the serving process's own version, tree and build, which a serving
/// process that is older than them leaves out
/// (a-tool-reads-its-version-from-the-package-that-installed-it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    pub hello: String,
    pub protocol: u32,
    #[serde(flatten)]
    pub named: Option<Named>,
}

impl Hello {
    /// The `hello` this timber speaks.
    pub fn ours() -> Hello {
        Hello {
            hello: "timber".into(),
            protocol: PROTOCOL,
            named: Some(version::ours()),
        }
    }

    /// Whether who says it speaks this timber's protocol, whatever its
    /// version, its tree and its build.
    pub fn speaks_ours(&self) -> bool {
        self.hello == "timber" && self.protocol == PROTOCOL
    }
}

/// One of the drive store's operations.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Ask {
    Append {
        channel: ChannelId,
        promotion: Envelope,
        predecessor: Option<Digest>,
    },
    Chain {
        channel: ChannelId,
    },
    Record {
        record: Record,
    },
    Published {
        component: Option<ComponentName>,
    },
    Reports {
        installation: InstallationName,
        component: ComponentName,
    },
    Refusals,
    Policies,
    SignedPolicies,
    Sync,
    Read,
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

/// One line the serving process answers: what the operation answered, in
/// its machine-readable form, or why not.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub answer: SeamResult<Value>,
}

/// `ask` answered by `drive_store`, each answer in its machine-readable form.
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
        Ask::Published { component } => value(drive_store.published(component.as_ref())?),
        Ask::Reports {
            installation,
            component,
        } => value(drive_store.reports(&installation, &component)?),
        Ask::Refusals => value(drive_store.refusals()?),
        Ask::Policies => value(drive_store.policies()?),
        Ask::SignedPolicies => value(drive_store.signed_policies()?),
        Ask::Sync => value(drive_store.sync()?),
        Ask::Read => value(drive_store.read_now()?),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hello_names_protocol_8_and_the_process() {
        let ours = version::ours();
        assert_eq!(
            serde_json::to_value(Hello::ours()).unwrap(),
            serde_json::json!({
                "hello": "timber",
                "protocol": 8,
                "tree": ours.tree,
                "built_by": ours.built_by,
            })
        );
        let read = |said: Value| serde_json::from_value::<Hello>(said).unwrap();
        for before in [1, 2, 3, 4, 5, 6, 7] {
            let hello = read(serde_json::json!({ "hello": "timber", "protocol": before }));
            assert!(
                !hello.speaks_ours(),
                "a serving process of version {before} speaks ours"
            );
        }
        // One that names no build, and one of another build.
        let unnamed = read(serde_json::json!({ "hello": "timber", "protocol": 8 }));
        assert_eq!(unnamed.named, None);
        assert!(unnamed.speaks_ours());
        let other = read(serde_json::json!({
            "hello": "timber",
            "protocol": 8,
            "version": "0.31.0",
            "tree": "4e4289b5b03ec317e58e4f455e43e1035cde44f5",
            "built_by": "rustc 1.99.1 for aarch64-apple-darwin",
        }));
        assert_eq!(
            other
                .named
                .as_ref()
                .and_then(|named| named.version.as_deref()),
            Some("0.31.0")
        );
        assert!(other.speaks_ours());
        assert_eq!(
            serde_json::to_value(Ask::Policies).unwrap(),
            serde_json::json!({ "op": "policies" })
        );
        assert_eq!(
            serde_json::to_value(Ask::SignedPolicies).unwrap(),
            serde_json::json!({ "op": "signed_policies" })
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
