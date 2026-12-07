//! A refusal the core answers, recorded through the keeper as a refusal
//! of its act after the answer is made: the act, what it names, the
//! refusing source and its words verbatim, and the moment
//! (timbers-records-are-events-of-its-store-for-each-drive). An answer
//! that is absent or unreadable records nothing
//! (absent-refused-and-unreadable-are-three-answers). A record that fails
//! leaves the answer and its exit as they are, with the keeper's words
//! beside the refusal.

use timber_seams::{
    Act, ActRefused, ChannelName, ComponentName, EnvironmentName, Ledger, Record, Revision,
    SeamError, SeamResult, Version,
};

/// What a refused act names, as its refusal is recorded: the act, the
/// revision, component, version, channel and environment where it names
/// them, and its moment, in seconds since the Unix epoch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusing {
    pub act: Act,
    pub revision: Option<Revision>,
    pub component: Option<ComponentName>,
    pub version: Option<Version>,
    pub channel: Option<ChannelName>,
    pub environment: Option<EnvironmentName>,
    pub at: u64,
}

impl Refusing {
    /// The act `act` at `at`, naming nothing yet.
    pub fn of(act: Act, at: u64) -> Refusing {
        Refusing {
            act,
            revision: None,
            component: None,
            version: None,
            channel: None,
            environment: None,
            at,
        }
    }
}

/// `answer` as it is, its refusal recorded through `ledger` as `refusing`
/// names it; where the keeper cannot record it, the keeper's words beside
/// the refusal.
pub fn recorded<T>(
    ledger: &dyn Ledger,
    answer: SeamResult<T>,
    refusing: Refusing,
) -> SeamResult<T> {
    let Err(SeamError::Refused(mut refusal)) = answer else {
        return answer;
    };
    let words = SeamError::Refused(refusal.clone()).to_string();
    let record = Record::Refusal(ActRefused {
        act: refusing.act,
        revision: refusing.revision,
        component: refusing.component,
        version: refusing.version,
        channel: refusing.channel,
        environment: refusing.environment,
        source: refusal.source.clone(),
        words,
        at: refusing.at,
    });
    if let Err(not) = ledger.record(&record) {
        refusal.unrecorded = Some(not.to_string());
    }
    Err(SeamError::Refused(refusal))
}
