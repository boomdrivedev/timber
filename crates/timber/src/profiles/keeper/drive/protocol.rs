//! What a command and the serving process say over `keeper.sock`, the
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

use super::keeper::StoreKeeper;

/// The socket in timber's state folder the serving process leads the
/// stores on.
pub const SOCKET: &str = "keeper.sock";

/// The version of the protocol, which the `hello` names: an asker that
/// speaks another asks nothing of it. Version 2 takes the record of a
/// policy and the ask `policies`, which a serving process of version 1
/// cannot read. Version 3 carries a publish's link, which a serving
/// process of version 2 would take and drop, since a publish reads
/// unknown fields without refusal. Version 4 names the installation in
/// its records and its asks under the keys `installation` and
/// `installations`, which a serving process of version 3 cannot read.
/// Version 6 names the keeper's seam `keeper` in each answer's source,
/// names the promotion a refused append was given beside the claim at the
/// head, and takes the record of a signed policy and the ask
/// `signed_policies`, which a command or a serving process of version 5 or
/// before cannot read
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
pub const PROTOCOL: u32 = 6;

/// The serving process's first line: timber's name and the protocol's
/// version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    pub hello: String,
    pub protocol: u32,
}

impl Hello {
    /// The `hello` this timber speaks.
    pub fn ours() -> Hello {
        Hello {
            hello: "timber".into(),
            protocol: PROTOCOL,
        }
    }
}

/// One of the keeper's operations.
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

/// One line the serving process answers: what the operation answered, in
/// its machine-readable form, or why not.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub answer: SeamResult<Value>,
}

/// `ask` answered by `keeper`, each answer in its machine-readable form.
pub async fn answer(keeper: &StoreKeeper<'_>, ask: Ask) -> SeamResult<Value> {
    fn value(answer: impl Serialize) -> Value {
        serde_json::to_value(answer).expect("a seam's answer is plain data")
    }
    Ok(match ask {
        Ask::Append {
            channel,
            promotion,
            predecessor,
        } => value(
            keeper
                .append(&channel, &promotion, predecessor.as_ref())
                .await?,
        ),
        Ask::Chain { channel } => value(keeper.chain(&channel)?),
        Ask::Record { record } => value(keeper.record(&record).await?),
        Ask::Published { component } => value(keeper.published(component.as_ref())?),
        Ask::Reports {
            installation,
            component,
        } => value(keeper.reports(&installation, &component)?),
        Ask::Refusals => value(keeper.refusals()?),
        Ask::Policies => value(keeper.policies()?),
        Ask::SignedPolicies => value(keeper.signed_policies()?),
        Ask::Sync => value(keeper.sync()?),
        Ask::Read => value(keeper.read_now()?),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hello_names_protocol_6() {
        assert_eq!(
            serde_json::to_value(Hello::ours()).unwrap(),
            serde_json::json!({ "hello": "timber", "protocol": 6 })
        );
        for before in [1, 2, 3, 4, 5] {
            let hello: Hello = serde_json::from_value(
                serde_json::json!({ "hello": "timber", "protocol": before }),
            )
            .unwrap();
            assert_ne!(
                hello,
                Hello::ours(),
                "a serving process of version {before} is ours"
            );
        }
        assert_eq!(
            serde_json::to_value(Ask::Policies).unwrap(),
            serde_json::json!({ "op": "policies" })
        );
        assert_eq!(
            serde_json::to_value(Ask::SignedPolicies).unwrap(),
            serde_json::json!({ "op": "signed_policies" })
        );
    }
}
