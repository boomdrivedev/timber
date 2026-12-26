//! How a check that a channel requires stands for a version: what the
//! signed results at the version's revision come to, and the checks a
//! refusal and a wait name as not met
//! (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{ChannelId, Check, Digest, SignerId, Version};

/// How one required check stands for a version, of the signers that count
/// for it: `check`, in the landing's name of it, `signers`, and
/// `standing`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckStanding {
    pub check: Check,
    pub signers: Vec<SignerId>,
    #[serde(flatten)]
    pub standing: Standing,
}

/// What the signed results of a check at a version's revision come to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "standing", rename_all = "snake_case")]
pub enum Standing {
    /// `by` passed it, in the signed `envelope`.
    Passed { by: SignerId, envelope: Digest },
    /// `by`, a signer that counts for it, failed it.
    Failed { by: SignerId },
    /// No pass counts; `expired` passed it, and its identity has expired,
    /// where there is one
    /// (a-lapsed-signers-signature-is-made-and-expired).
    Missing {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expired: Option<SignerId>,
    },
}

/// A required check that a version does not meet, with the signers that
/// count for it and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckWanting {
    pub check: Check,
    pub signers: Vec<SignerId>,
    #[serde(flatten)]
    pub unmet: Unmet,
}

/// Why a required check is not met: a [`Standing`] but for a pass, and
/// written as one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "standing", rename_all = "snake_case")]
pub enum Unmet {
    /// `by`, a signer that counts for it, failed it.
    Failed { by: SignerId },
    /// No pass counts; `expired` passed it, and its identity has expired,
    /// where there is one.
    Missing {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expired: Option<SignerId>,
    },
}

impl CheckStanding {
    /// The check as one not met; none where it passed.
    pub fn wanting(&self) -> Option<CheckWanting> {
        let unmet = match &self.standing {
            Standing::Passed { .. } => return None,
            Standing::Failed { by } => Unmet::Failed { by: by.clone() },
            Standing::Missing { expired } => Unmet::Missing {
                expired: expired.clone(),
            },
        };
        Some(CheckWanting {
            check: self.check.clone(),
            signers: self.signers.clone(),
            unmet,
        })
    }
}

impl fmt::Display for CheckStanding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (&self.standing, self.wanting()) {
            (_, Some(wanting)) => write!(f, "{wanting}"),
            (Standing::Passed { by, .. }, _) => write!(f, "check {} passed by {by}", self.check),
            _ => write!(f, "check {}", self.check),
        }
    }
}

impl fmt::Display for CheckWanting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.unmet {
            Unmet::Failed { by } => write!(f, "check {} failed by {by}", self.check),
            Unmet::Missing { expired } => {
                let signers: Vec<&str> = self.signers.iter().map(SignerId::as_str).collect();
                let signers = if signers.is_empty() {
                    "no signer".to_string()
                } else {
                    signers.join(", ")
                };
                write!(f, "check {} missing (counted from {signers}", self.check)?;
                if let Some(expired) = expired {
                    write!(f, "; {expired} passed it, and its identity has expired")?;
                }
                f.write_str(")")
            }
        }
    }
}

/// `checks` in words, in their order.
pub(crate) fn checks_words(checks: &[CheckWanting]) -> String {
    checks
        .iter()
        .map(CheckWanting::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

/// The command that asks for the checks that `version` lacks for `channel`,
/// naming the component where the channel names one, as it does wherever the
/// repository declares any.
pub fn qualify_command(channel: &ChannelId, version: &Version) -> String {
    let command = format!("timber qualify {version} --for {}", channel.name);
    match &channel.component {
        Some(component) => format!("{command} --component {component}"),
        None => command,
    }
}

/// What a person does about `checks`, not met by `version` for `channel`:
/// the command that asks for the missing ones ([`qualify_command`]); and
/// where each failed, that the version cannot meet them, since a failure at its
/// revision stands.
pub(crate) fn asks_for(channel: &ChannelId, version: &Version, checks: &[CheckWanting]) -> String {
    let missing = checks
        .iter()
        .any(|c| matches!(c.unmet, Unmet::Missing { .. }));
    if !missing {
        return format!(
            "{version} cannot meet what failed; a later version starts with no check passed"
        );
    }
    let command = qualify_command(channel, version);
    format!("ask for what is missing with `{command}`")
}
