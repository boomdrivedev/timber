//! A refusal the core answers, recorded through the drive store as a refusal
//! of its act after the answer is made: the act, what it names, the
//! refusing source and its words verbatim, and the moment
//! (timbers-records-are-events-of-its-store-for-each-drive). An answer
//! that is absent or unreadable records nothing
//! (absent-refused-and-unreadable-are-three-answers). A record that fails
//! leaves the answer and its exit as they are, with the drive store's words
//! beside the refusal. A refusal recorded writes the store's head after it
//! (each-store-writes-its-signed-head-into-the-ledger).

use timber_seams::{
    Act, ActRefused, Branch, ChannelName, ComponentName, Digest, InstallationName, Record,
    Revision, SeamError, SeamResult, Seams, Version,
};

use crate::heads;

/// What a refused act names, as its refusal is recorded: the act, the
/// branch, revision, component, version, channel, installation and index
/// where it names them, and its moment, in seconds since the Unix epoch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusing {
    pub act: Act,
    pub branch: Option<Branch>,
    pub revision: Option<Revision>,
    pub component: Option<ComponentName>,
    pub version: Option<Version>,
    pub channel: Option<ChannelName>,
    pub installation: Option<InstallationName>,
    pub index: Option<Digest>,
    pub at: u64,
}

impl Refusing {
    /// The act `act` at `at`, naming nothing yet.
    pub fn of(act: Act, at: u64) -> Refusing {
        Refusing {
            act,
            branch: None,
            revision: None,
            component: None,
            version: None,
            channel: None,
            installation: None,
            index: None,
            at,
        }
    }
}

/// `answer` as it is, its refusal recorded through the binding's drive store as
/// `refusing` names it, and the store's head written after it; where the
/// drive store cannot record it, the drive store's words beside the refusal.
pub fn recorded<T>(seams: &Seams, answer: SeamResult<T>, refusing: Refusing) -> SeamResult<T> {
    let Err(SeamError::Refused(mut refusal)) = answer else {
        return answer;
    };
    let words = SeamError::Refused(refusal.clone()).to_string();
    let record = Record::Refusal(ActRefused {
        act: refusing.act,
        branch: refusing.branch,
        revision: refusing.revision,
        component: refusing.component,
        version: refusing.version,
        channel: refusing.channel,
        installation: refusing.installation,
        index: refusing.index,
        source: refusal.source.clone(),
        words,
        at: refusing.at,
    });
    match seams.drive_store.record(&record) {
        Ok(()) => {
            heads::after(seams);
        }
        Err(not) => refusal.unrecorded = Some(not.to_string()),
    }
    Err(SeamError::Refused(refusal))
}
