//! A target: where an installation runs, converged by its own reconciler
//! on the version its channel names.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    AppliedBy, ChannelId, CredentialName, Digest, Envelope, Given, IssueKey, OutputName, Proof,
    SeamResult, Source, TargetProfile, Version,
};

text! {
    /// An installation, by name.
    InstallationName
}

/// One target, the channel it follows with its component
/// (a-channel-is-its-component-and-its-name), whether it waits for an
/// approver rather than moving on its own
/// (a-channel-moves-only-from-the-version-it-is-at,
/// an-environment-that-waits-converges-only-by-a-promotion), and the
/// target's own settings as the policy answered them, its `target`
/// table's one key's table as written (timber-keeps-no-credential).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Installation {
    pub name: InstallationName,
    pub channel: ChannelId,
    pub waits: bool,
    pub settings: serde_json::Value,
}

/// The head of an installation's channel as the core read it from the
/// chain: the digest of the index its head promotion moved to, or
/// absent naming the channel where the chain holds none
/// (a-channels-head-is-read-from-its-chain). A target that is pushed to
/// answers it; one that pulls answers what its own reading of the
/// channel gives.
pub type Head<'a> = &'a dyn Fn() -> SeamResult<Digest>;

/// An index, its version, the version's tag, and the store the index's
/// record names, which the core made once it verified the claims it was
/// told to require (a-reconciler-verifies-before-every-apply); a profile
/// is handed one and never makes one. The tag is the version's name in
/// the shared history, the component's prefix followed by the version, as
/// its publish claimed it
/// (the-version-is-derived-and-claimed-before-anything-is-packed). The
/// store is the one the version is read in, as the record keeps it, which
/// the target opens through the binding's opener
/// (a-published-version-stays-where-it-was-published). Its issues are those
/// that its commits name, or the answer given in their place where those
/// commits cannot be read, which each reader of them judges
/// (absent-refused-and-unreadable-are-three-answers). Its proof is what
/// was signed for it, or the answer given in its place, and none where
/// none was gathered; the member is left out of the JSON then. Its moves are
/// those of its channel, for a target that keeps them beside what it runs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verified {
    index: Digest,
    version: Version,
    tag: String,
    store: Source,
    #[serde(default = "no_issue", skip_serializing_if = "is_no_issue")]
    issues: SeamResult<Vec<IssueKey>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    proof: Option<SeamResult<Proof>>,
    #[serde(
        default,
        with = "crate::envelope::text",
        skip_serializing_if = "Vec::is_empty"
    )]
    moves: Vec<Envelope>,
}

fn no_issue() -> SeamResult<Vec<IssueKey>> {
    Ok(Vec::new())
}

fn is_no_issue(issues: &SeamResult<Vec<IssueKey>>) -> bool {
    issues.as_ref().is_ok_and(Vec::is_empty)
}

impl Verified {
    /// Made by the core alone, after its verify
    /// (a-reconciler-verifies-before-every-apply), with no issue,
    /// no proof and no move.
    pub fn new(index: Digest, version: Version, tag: impl Into<String>, store: Source) -> Self {
        Verified {
            index,
            version,
            tag: tag.into(),
            store,
            issues: no_issue(),
            proof: None,
            moves: Vec::new(),
        }
    }

    /// It with `issues`, those that its commits name, in order, or the
    /// answer given in their place.
    pub fn with_issues(self, issues: SeamResult<Vec<IssueKey>>) -> Self {
        Verified { issues, ..self }
    }

    /// The issues that the version's commits name, each once and in order,
    /// or why those commits cannot be read, which is not that it has none.
    pub fn issues(&self) -> SeamResult<&[IssueKey]> {
        match &self.issues {
            Ok(issues) => Ok(issues),
            Err(not) => Err(not.clone()),
        }
    }

    /// It with `proof`, what was signed for it, or the answer given in the
    /// proof's place, whole, where a part of it cannot be read.
    pub fn with_proof(self, proof: SeamResult<Proof>) -> Self {
        Verified {
            proof: Some(proof),
            ..self
        }
    }

    /// What was signed for the version, in one form; why it cannot be read
    /// where a part of it cannot; and none where none was gathered, as for
    /// a version that is not handed over yet.
    pub fn proof(&self) -> Option<SeamResult<&Proof>> {
        let proof = self.proof.as_ref()?;
        Some(proof.as_ref().map_err(Clone::clone))
    }

    /// It with `moves`, those of its channel, oldest first.
    pub fn with_moves(self, moves: Vec<Envelope>) -> Self {
        Verified { moves, ..self }
    }

    /// Every move of the version's channel under its last one's address, up
    /// to the one that the apply judged, oldest first, whatever the
    /// installation runs; none where none were given. A proof's own moves
    /// begin at what runs, and a reader of what a target keeps may have taken
    /// any earlier one.
    pub fn moves(&self) -> &[Envelope] {
        &self.moves
    }

    /// The store the index's record names, as the record keeps it, which
    /// the version is read in.
    pub fn store(&self) -> &Source {
        &self.store
    }

    pub fn index(&self) -> &Digest {
        &self.index
    }

    pub fn version(&self) -> &Version {
        &self.version
    }

    /// The version's name in the shared history, the tag its publish
    /// claimed
    /// (the-version-is-derived-and-claimed-before-anything-is-packed).
    pub fn tag(&self) -> &str {
        &self.tag
    }
}

/// What an installation runs, by digest, and when it last converged, as
/// an RFC 3339 time. `note` is one line in timber's words that says what the
/// target did not do, none where it did all: the apply answers it, decides
/// nothing by it and signs no claim that holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Running {
    pub digest: Digest,
    pub converged_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// A setting of an installation that names outputs of its component, as
/// its target reads it: its key in the installation's table, whether the
/// table must give it, and the outputs it names, its default's where the
/// table gives none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputSetting {
    pub key: String,
    pub required: bool,
    pub names: Vec<OutputName>,
}

/// Where a target puts an installation's version for the channel that it is of.
/// Two installations of one place overwrite each other, and so do two channels
/// of one installation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetPlace {
    /// The place as the settings fill to it, as a refusal names it, such as `the
    /// stage preview of the stack web`; the same words for the same place.
    pub place: String,
    /// The same place by what else its settings fill to, where two tables can
    /// name one place by other words, as two of one program and stage that
    /// give the stack two names; none where `place` alone says it.
    pub also: Option<String>,
    /// The setting that says the place; none where the target has no such
    /// setting, or where another value of it can still say the same place.
    pub setting: Option<String>,
    /// Whether that setting can hold the channel, which then gives each channel
    /// a place of its own.
    pub holds_the_channel: bool,
    /// Why the target's system takes no such place, in words that follow `and`;
    /// none where it takes it.
    pub not_taken: Option<String>,
}

impl TargetPlace {
    /// The words of the one place that this and `other` are at; none where they
    /// are apart.
    pub fn met_by(&self, other: &TargetPlace) -> Option<&str> {
        let also = self.also.as_deref();
        let one = also.filter(|also| other.also.as_deref() == Some(also));
        match self.place == other.place {
            true => Some(&self.place),
            false => one,
        }
    }
}

/// A target reads no setting but its own: a key of the installation's
/// settings it does not read answers unreadable naming it, so no
/// credential sits where the policy is written
/// (timber-keeps-no-credential). A target that can hold no marker of the
/// digest it applied answers current and report unreadable with the
/// reason, never a digest and never converged.
///
/// current, apply and report are each handed the credentials that the
/// target answered for the installation, and reach a credential in no
/// other way. A target hands each to its tool's runs of that operation
/// alone, and keeps none after it (timber-keeps-no-credential).
pub trait Target {
    /// The digest `installation`'s channel names, given `head`, the head
    /// the core read from its chain; absent when the channel is empty.
    fn desired(&self, installation: &Installation, head: Head<'_>) -> SeamResult<Digest>;

    /// An apply of `version`, which the reconciler has verified, starts on
    /// `installation`: asked before [`current`](Target::current), so that a target
    /// whose program is the repository's own reads what runs by the version's
    /// program and not by another's. What stops it stops the apply. A target whose
    /// read does not turn on the version has nothing to do.
    fn starts(
        &self,
        _installation: &Installation,
        _version: &Verified,
        _given: &Given,
    ) -> SeamResult<()> {
        Ok(())
    }

    /// The apply that last started is over, however it ended, its report read
    /// where it came to one: what the target made for it goes away.
    fn ended(&self) {}

    /// The digest `installation` runs; absent only where the target knows that
    /// nothing is live there yet; unreadable with the reason when its
    /// state cannot be read, or where the target holds no marker of what
    /// it applied, never a guess.
    fn current(&self, installation: &Installation, given: &Given) -> SeamResult<Digest>;

    /// The move that the deploy tool of `installation` last took, by the digest
    /// of its signed payload, where the target can ask the tool; none where it
    /// cannot or the tool took none. It says only how far back the proof of
    /// the next version begins, and nothing is judged by it.
    fn last_taken(
        &self,
        _installation: &Installation,
        _given: &Given,
    ) -> SeamResult<Option<Digest>> {
        Ok(None)
    }

    /// `installation` converged on `version`, which the reconciler has
    /// verified (a-reconciler-verifies-before-every-apply), or what
    /// stopped it.
    fn apply(
        &self,
        installation: &Installation,
        version: &Verified,
        given: &Given,
    ) -> SeamResult<()>;

    /// Whether `installation` keeps its version's moves beside what it runs,
    /// so that they are brought up to date for a version that runs already. It
    /// is read from the target's own settings alone and runs nothing.
    fn keeps_moves(&self, _installation: &Installation) -> SeamResult<bool> {
        Ok(false)
    }

    /// The moves and the proof that `version` carries, kept beside what
    /// `installation` runs, which is `version` already: it puts no version
    /// live. Asked only where [`keeps_moves`](Target::keeps_moves) says so.
    fn keep_moves(
        &self,
        _installation: &Installation,
        _version: &Verified,
        _given: &Given,
    ) -> SeamResult<()> {
        Ok(())
    }

    /// What `installation` runs and when it last converged, recorded
    /// where every asker reads it; absent as current is; unreadable with
    /// the reason where the target holds no marker of what it applied.
    fn report(&self, installation: &Installation, given: &Given) -> SeamResult<Running>;

    /// The SecretSpec name of each credential that `installation`'s
    /// settings name, each once, in order by name; none for a target
    /// that takes none. It is read from the target's own settings alone
    /// and opens no credential; where the settings cannot be read it is
    /// unreadable naming the key, as desired is
    /// (timber-keeps-no-credential).
    fn credentials(&self, installation: &Installation) -> SeamResult<Vec<CredentialName>>;

    /// The settings that the target is handed for an installation whose
    /// table holds `written` and which `runs` runs, none where nothing does:
    /// `written`, and what the target fills in where its table leaves it out,
    /// such as the name of the credential that `runs` gives. It changes
    /// nothing that is written, says nothing of a setting that it cannot
    /// read, and answers from its own code alone, as
    /// [`run_gives_credentials`](Target::run_gives_credentials) does. The core
    /// asks it before anything else and passes the answer on unread, to the
    /// target alone: what is signed, recorded or shown is as written.
    fn settings_handed(&self, written: &Value, runs: Option<&AppliedBy>) -> SeamResult<Value>;

    /// Whether `runs`, what runs an installation, gives the credentials
    /// that the target answers for it, so that none is a key of its place.
    /// The target answers it from its own code alone, runs nothing and
    /// opens no credential.
    fn run_gives_credentials(&self, runs: &AppliedBy) -> SeamResult<bool>;

    /// Each setting of `installation` whose value names an output or a
    /// list of outputs, a list that names none among them, in order by
    /// key; none for a target no setting of which names an output. It is
    /// read from the target's own settings alone, runs nothing and opens
    /// no credential; where the settings cannot be read it is unreadable
    /// naming the key, as desired is. The core reads each at the revision
    /// whose gate judged the version's landing
    /// (the-policy-is-read-from-a-landed-revision), and so names no
    /// target's key.
    fn outputs(&self, installation: &Installation) -> SeamResult<Vec<OutputSetting>>;

    /// The place that `installation`'s version goes to for the channel that it
    /// follows, a branch's own and never a pattern
    /// (each-bolt-moves-an-alpha-channel-of-its-own); none where no version
    /// overwrites another's, and where the target cannot know, as for the runs
    /// that a repository or a host defines. It is read from the target's own
    /// settings alone, runs nothing and opens no credential; where the settings
    /// cannot be read it is unreadable naming the key, as desired is.
    fn place(&self, installation: &Installation) -> SeamResult<Option<TargetPlace>>;

    /// From now each run of the target is made in `checkout`, at another revision
    /// of the repository than the one that it was bound in, and with none, in that
    /// one again. A target that runs nothing in a checkout has nothing to do.
    fn run_in(&self, _checkout: Option<&Path>) {}

    /// From now a program that an apply runs may ask the person at timber's
    /// terminal, where `person` says that the command has one there who gave no yes
    /// yet. Until it is called, and where it says none, each asks nothing. A target
    /// that runs no program that asks has nothing to do.
    fn asks(&self, _person: bool) {}
}

/// The binding's one maker of targets from the repository's definitions
/// (timber-meets-each-system-through-an-adapter).
pub trait Adapters {
    /// A target that applies through `definition`, the repository's
    /// definition of the adapter `name` as written, or unreadable naming
    /// the definition's table and what it cannot read; asked before any
    /// target is.
    fn defined(
        &self,
        name: &TargetProfile,
        definition: &serde_json::Value,
    ) -> SeamResult<Box<dyn Target>>;

    /// From now each target that this makes runs in `checkout`, as
    /// [`Target::run_in`] says.
    fn run_in(&self, _checkout: Option<&Path>) {}

    /// From now each target that this makes asks as [`Target::asks`] says.
    fn asks(&self, _person: bool) {}
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use proptest::prelude::*;
    use serde_json::json;

    use super::*;
    use crate::proof::Bytes;
    use crate::{arbitrary, round_trip, Seam, SeamError};

    proptest! {
        #[test]
        fn running_note_reads_back_from_its_json(
            digest in arbitrary::digest(),
            note in prop::option::of(arbitrary::words()),
        ) {
            let converged_at = "2026-01-01T00:00:00Z".into();
            round_trip(Running { digest, converged_at, note });
        }
    }

    #[test]
    fn running_note_is_left_out_where_there_is_none() {
        let running = |note: Option<&str>| Running {
            digest: Digest::of(b"index"),
            converged_at: "2026-01-01T00:00:00Z".into(),
            note: note.map(str::to_string),
        };
        let mut before = json!({
            "digest": Digest::of(b"index"),
            "converged_at": "2026-01-01T00:00:00Z",
        });
        assert_eq!(json!(running(None)), before);
        assert_eq!(
            serde_json::from_value(before.clone()).ok(),
            Some(running(None))
        );
        before["note"] = json!("not sent");
        assert_eq!(json!(running(Some("not sent"))), before);
    }

    // Requirement: An apply hands over the version's proof

    fn verified() -> Verified {
        Verified::new(
            Digest::of(b"index"),
            Version::new("1.2.0"),
            "v1.2.0",
            Source::new(Seam::Store, "fake"),
        )
    }

    /// The JSON of a version with none is as it was before versions had one.
    #[test]
    fn verified_proof_is_left_out_where_there_is_none() {
        let written = json!(verified());
        assert_eq!(verified().proof(), None);
        assert_eq!(
            written,
            json!({
                "index": Digest::of(b"index"),
                "version": "1.2.0",
                "tag": "v1.2.0",
                "store": Source::new(Seam::Store, "fake"),
            })
        );
        round_trip(verified());
    }

    #[test]
    fn verified_proof_is_the_one_given() {
        let index = Digest::of(b"index");
        let indexes = BTreeMap::from([(index, Bytes(b"index".to_vec()))]);
        let proof = Proof::new(indexes, Default::default(), vec![], vec![]);
        let with = verified().with_proof(Ok(proof.clone()));
        assert_eq!(with.proof(), Some(Ok(&proof)));
        round_trip(with);
    }

    // Requirement: An apply hands over every move of the channel

    /// The JSON of a version with none is as it was before versions had them.
    #[test]
    fn moves_are_carried_as_given_and_none_without() {
        assert_eq!(verified().moves(), []);
        assert_eq!(json!(verified()).get("moves"), None);
        let signature = crate::Signature {
            signer: crate::SignerId::new("ci"),
            keyid: "k1".into(),
            sig: vec![7, 7],
            material: None,
        };
        let of =
            |payload: &[u8]| Envelope::signed(crate::IN_TOTO, payload.to_vec(), signature.clone());
        let moves = vec![of(b"first"), of(b"second")];
        let with = verified().with_moves(moves.clone());
        assert_eq!((with.moves(), with.proof()), (&moves[..], None));
        round_trip(with);
    }

    #[test]
    fn verified_proof_not_read_is_the_answer_given() {
        let store = Source::new(Seam::Store, "fake");
        let not = SeamError::unreadable(&store, "the claims", Some("503".into()));
        let with = verified().with_proof(Err(not.clone()));
        assert_eq!(with.proof(), Some(Err(not)));
        round_trip(with);
    }
}
