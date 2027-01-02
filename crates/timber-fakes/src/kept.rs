//! The fake of the addresses that the setup kept where an apply runs: per
//! installation, the one a test sets, and none where it sets none.

use std::collections::BTreeMap;

use serde_json::json;
use timber_seams::{ChannelId, Installation, InstallationName, KeptAddresses, Seam, SeamResult};

use crate::Fake;

/// The fake's one operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeptOp {
    Address,
}

/// Each address kept, by its installation's component and name, and what shows
/// that this is a job, none where it is a computer.
#[derive(Clone, Debug, Default)]
pub struct KeptState {
    kept: BTreeMap<String, String>,
    job: Option<String>,
}

/// The kept addresses in memory.
pub type FakeKept = Fake<KeptState, KeptOp>;

impl Default for FakeKept {
    fn default() -> Self {
        Self::new()
    }
}

/// `<component>/<installation>`.
fn named(channel: &ChannelId, name: &InstallationName) -> String {
    format!("{}/{name}", channel.component_name())
}

impl FakeKept {
    /// No address kept.
    pub fn new() -> Self {
        Fake::with(Seam::Host, KeptState::default())
    }

    /// `address` kept for the installation `of`, `<component>/<name>`.
    pub fn keep(&self, of: &str, address: &str) {
        self.state().kept.insert(of.into(), address.into());
    }

    /// From now this is a CI job, as the variable `shown` says.
    pub fn in_a_job(&self, shown: &str) {
        self.state().job = Some(shown.into());
    }
}

impl KeptAddresses for FakeKept {
    fn address(&self, installation: &Installation) -> SeamResult<Option<String>> {
        let of = named(&installation.channel, &installation.name);
        self.ask(
            KeptOp::Address,
            json!({ "installation": of }),
            format!("the address kept for {of}"),
            |s, _| Ok(s.kept.get(&of).cloned()),
        )
    }

    fn job(&self, _: &[String]) -> Option<String> {
        self.state().job.clone()
    }
}

#[cfg(test)]
mod tests {
    use timber_seams::{ChannelName, ComponentName, SeamError};

    use super::*;
    use crate::{Fault, Times};

    fn installation(component: Option<&str>, name: &str) -> Installation {
        Installation {
            name: InstallationName::new(name),
            channel: ChannelId::new(component.map(ComponentName::new), ChannelName::new("beta")),
            waits: false,
            settings: json!({}),
        }
    }

    #[test]
    fn it_answers_the_address_a_test_keeps_and_records_the_asking() {
        let kept = FakeKept::new();
        kept.keep("site/live", "awssm://eu-west-1");
        kept.keep("repository/live", "vault://kv/live");
        assert_eq!(
            kept.address(&installation(Some("site"), "live")),
            Ok(Some("awssm://eu-west-1".into()))
        );
        assert_eq!(
            kept.address(&installation(None, "live")),
            Ok(Some("vault://kv/live".into()))
        );
        let calls = kept.calls();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].op, KeptOp::Address);
        assert_eq!(calls[0].given, json!({ "installation": "site/live" }));
    }

    #[test]
    fn it_answers_none_where_a_test_keeps_none() {
        let kept = FakeKept::new();
        kept.keep("site/live", "awssm://eu-west-1");
        assert_eq!(kept.address(&installation(Some("api"), "live")), Ok(None));
    }

    #[test]
    fn it_answers_unreadable_in_the_words_a_test_scripts() {
        let kept = FakeKept::new();
        kept.fault(
            KeptOp::Address,
            Fault::Unreadable("the keychain is locked".into()),
            Times::Once,
        );
        let answer = kept.address(&installation(Some("site"), "live"));
        let Err(SeamError::Unreadable(u)) = answer else {
            panic!("answered {answer:?}, not unreadable")
        };
        assert_eq!(u.source.seam, Seam::Host);
        assert_eq!(u.said.as_deref(), Some("the keychain is locked"));
        assert_eq!(kept.address(&installation(Some("site"), "live")), Ok(None));
    }
}
