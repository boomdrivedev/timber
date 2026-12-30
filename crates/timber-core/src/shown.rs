//! What a person is shown before an apply puts a version live, once every
//! check of it passed: the version that runs and the one that would, who
//! built it, and what changed of the policy since the version that runs
//! (each-apply-checks-the-whole-move-it-runs,
//! the-policy-is-read-from-a-landed-revision). It decides nothing and
//! refuses nothing that an apply asked nothing would not.

use timber_seams::{
    utc_seconds, Branch, ChannelId, Claim, ClaimKind, Component, ComponentName, Digest,
    InstallationName, Moved, Outcome, PolicyDigests, SeamError, SeamResult, Seams, SignerId,
    Source, Version,
};
use timber_verify::checking::Versions;
use timber_verify::run::Run;

use crate::check::{self, Chained, Gathered, Subject};
use crate::names;
use crate::promotion::{head_move, held};
use crate::release::{newest_known, newest_landed, AsOf, NewestKnown, APPLY};
use crate::{
    acted_reports, is_of_notes, newest_of, reporters, tell, Governed, History, Landed, Newest,
    Provenance, LOCAL,
};

/// One apply as a person is shown it before it is made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplyShown {
    pub installation: InstallationName,
    pub component: ComponentName,
    /// The version that would be put live.
    pub version: Version,
    pub before: RunsBefore,
    /// Each signer that the policy names whose build record the version
    /// carries, in the order of its artifacts.
    pub built_by: Vec<BuiltBy>,
    pub policy: PolicyShown,
    /// As of when that policy is known, where the landing's remote does not
    /// answer; none where it is the newest landing's.
    pub as_of: Option<AsOf>,
}

/// What the installation runs, by its newest report that counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunsBefore {
    /// Nothing ran.
    Nothing,
    /// No report that counts says which version runs, and the target does not
    /// say that nothing does.
    Unreported,
    Version(Version),
}

/// Who built a version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuiltBy {
    pub signer: SignerId,
    /// Whether the build counts as a confined executor's: one whose place no
    /// session could reach. The policy lets no signer claim it yet, so none
    /// counts as one: what a provenance states of its
    /// [`Executor`](timber_seams::Executor) is a record and no proof
    /// (a-channels-policy-says-which-executors-it-trusts).
    pub sealed: bool,
    /// When the build ran, in seconds since the Unix epoch, where the signed
    /// record says.
    pub at: Option<u64>,
}

/// What is shown of the policy that judged the apply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PolicyShown {
    /// The tables of the installation and of its channel, line by line,
    /// where no version that ran is known.
    Tables(Vec<String>),
    /// Each line that changed since the revision of the version that runs,
    /// in the file's order; none where none did.
    Changed(Vec<ChangedLine>),
    /// Why the policy at that revision could not be read.
    Unread(SeamError),
}

/// One line of the policy that was added or taken away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedLine {
    pub added: bool,
    pub text: String,
}

/// How the yes to an apply is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Yes {
    /// By a person who reads what is shown and then types it.
    Typed,
    /// Before anything is shown, or by no one.
    Given,
}

impl Yes {
    /// The newest landing of `branch`, whose policy an apply takes. Where the
    /// landing's remote does not answer, only a person who is told so and then
    /// types their yes may go on by the newest one known here
    /// (the-policy-is-read-from-a-landed-revision).
    pub fn newest(
        self,
        seams: &Seams,
        history: &History,
        branch: &Branch,
    ) -> SeamResult<NewestKnown> {
        match self {
            Yes::Typed => newest_known(seams, history, branch, &APPLY),
            Yes::Given => newest_landed(seams, history, branch).map(|landed| NewestKnown {
                landed,
                as_of: None,
            }),
        }
    }
}

/// What an apply shows, and what it was read from: a person's yes is to
/// this and to nothing else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Agreed {
    pub(crate) shown: ApplyShown,
    /// The claim of the move at the channel's head.
    head: Digest,
    policy: PolicyDigests,
    /// The default branch's, where the branch is another.
    placed_by: Option<PolicyDigests>,
    /// The newest report that counts.
    reported: Option<Digest>,
}

/// An apply whose every check passed: what is shown is read from it.
pub(crate) struct Checked<'a, 'g> {
    pub(crate) seams: &'a Seams,
    pub(crate) history: &'a History,
    pub(crate) branch: &'a Branch,
    pub(crate) at_head: &'a Landed,
    /// What the branch may reach, and where that is placed.
    pub(crate) governed: &'a Governed,
    /// As of when the policy there is known, where the remote does not answer.
    pub(crate) as_of: Option<&'a AsOf>,
    pub(crate) yes: Yes,
    pub(crate) component: &'a Component,
    pub(crate) channel: &'a ChannelId,
    pub(crate) installation: &'a InstallationName,
    /// The claim of the move at the channel's head.
    pub(crate) head: &'a Digest,
    pub(crate) version: &'a Version,
    pub(crate) index: &'a Digest,
    pub(crate) gathered: &'a Gathered<'g>,
    /// False only where the target says that the installation runs nothing.
    pub(crate) runs: bool,
}

impl Checked<'_, '_> {
    /// What a person is asked to say yes to.
    pub(crate) fn asked(&self) -> SeamResult<Agreed> {
        let head = self.at_head.revision();
        let newest = self.newest()?;
        let (before, policy) = match &newest {
            Some(Newest { report, .. }) => (
                RunsBefore::Version(report.version.clone()),
                self.changed(&report.version, &report.index)
                    .map_or_else(PolicyShown::Unread, PolicyShown::Changed),
            ),
            None => {
                let policy = self.seams.policy.as_ref();
                let (at_head, installation) = (self.at_head, self.installation);
                let tables =
                    self.governed
                        .written_for(policy, at_head, self.channel, installation)?;
                let before = match self.runs {
                    true => RunsBefore::Unreported,
                    false => RunsBefore::Nothing,
                };
                (
                    before,
                    PolicyShown::Tables(tables.lines().map(str::to_string).collect()),
                )
            }
        };
        Ok(Agreed {
            shown: ApplyShown {
                installation: self.installation.clone(),
                component: self.component.name.clone(),
                version: self.version.clone(),
                before,
                built_by: self.built_by()?,
                policy,
                as_of: self.as_of.cloned(),
            },
            head: self.head.clone(),
            policy: self.seams.policy.signed_over(head)?.digests(),
            placed_by: self.governed.placed_by(self.seams.policy.as_ref())?,
            reported: newest.map(|newest| newest.claim),
        })
    }

    /// Whether the branch, the channel or what the installation runs moved
    /// since `agreed` was read, so what was shown may stand no more. So too
    /// where the remote stopped answering since, or named a newer landing that
    /// could not be read, which the person was not told.
    pub(crate) fn moved(&self, agreed: &Agreed) -> SeamResult<bool> {
        let known = self.yes.newest(self.seams, self.history, self.branch)?;
        let told = known.as_of.as_ref().is_none_or(|now| {
            let told = |shown: &&AsOf| now.newer.is_none() || shown.newer == now.newer;
            self.as_of.filter(told).is_some()
        });
        if !told
            || known.landed.revision() != self.at_head.revision()
            || self.governed.moved(self.seams)?
        {
            return Ok(true);
        }
        let chain = held(self.seams.drive_store.as_ref(), self.channel)?;
        let head = head_move(self.channel, &chain)?.map(|head| head.envelope.digest());
        if head.as_ref() != Some(&agreed.head) {
            return Ok(true);
        }
        Ok(self.newest()?.map(|newest| newest.claim) != agreed.reported)
    }

    /// The newest report of the installation that counts, none where none
    /// does.
    fn newest(&self) -> SeamResult<Option<Newest>> {
        let reporters = reporters(self.seams, self.at_head)?;
        let mut reports = acted_reports(
            &Chained(self.seams.drive_store.as_ref()),
            self.installation,
            &self.component.name,
        )?;
        self.governed.of_its_place(&mut reports, &self.channel.name);
        match newest_of(self.seams, &reporters, &reports, None) {
            Ok(counted) => Ok(Some(counted.newest)),
            Err(SeamError::Absent(_)) => Ok(None),
            Err(not) => Err(not),
        }
    }

    /// The lines of the policy that changed between the revision of the
    /// version `version`, at `index`, and the landed head.
    fn changed(&self, version: &Version, index: &Digest) -> SeamResult<Vec<ChangedLine>> {
        let ran = Subject::At(Moved {
            version: version.clone(),
            index: index.clone(),
        });
        let gathered = Gathered::of(
            self.seams,
            self.history,
            &check::Asked {
                branch: self.branch,
                at_head: self.at_head,
                component: self.component,
                subject: &ran,
                counted: None,
                at: 0,
                acted: false,
            },
        );
        let since = gathered.located()?.landed.revision();
        let head = self.at_head.revision();
        let policy = self.seams.policy.as_ref();
        let before = policy.older().written(since)?.unwrap_or_default();
        let after = policy.written(head)?.unwrap_or_default();
        changed_lines(&before, &after).map_err(|e| {
            SeamError::unreadable(
                &Source::history(LOCAL),
                format!("what changed of the policy from {since} to {head}"),
                Some(e.message().to_string()),
            )
        })
    }

    /// Who built the version: each signer that the policy at the head lets
    /// claim a provenance and that made one of an artifact of it, the notes'
    /// apart, each once, with the last moment that a check it carries ran on
    /// the artifact's build.
    fn built_by(&self) -> SeamResult<Vec<BuiltBy>> {
        let revision = self.gathered.located()?.landed.revision();
        let signers = self.seams.policy.signers(self.at_head.revision())?;
        let mut built: Vec<BuiltBy> = Vec::new();
        let read_for = names::ReadFor {
            repository: self.gathered.checking().repository,
            component: Some(&self.component.name),
        };
        for artifact in self.gathered.index(self.index)?.artifacts() {
            for envelope in self.gathered.claims_of(&artifact.digest)? {
                let Some(claim) = Claim::from_envelope(&envelope) else {
                    continue;
                };
                if claim.kind != ClaimKind::Provenance
                    || claim.revision != *revision
                    || is_of_notes(&claim)
                {
                    continue;
                }
                let told = tell(
                    &self.seams.signers,
                    &signers,
                    &artifact.digest,
                    &envelope,
                    Some(claim.kind),
                )?;
                let told = names::hold(told, &envelope, &read_for)?;
                let (true, Some(signer)) = (told.counts, told.made_by) else {
                    continue;
                };
                let at = ran_at(&claim, read_for.repository)?;
                match built.iter_mut().find(|by| by.signer == signer) {
                    Some(by) => by.at = by.at.max(at),
                    None => built.push(BuiltBy {
                        signer,
                        sealed: false,
                        at,
                    }),
                }
            }
        }
        Ok(built)
    }
}

/// When the last check that passed on the build of `claim`, a provenance,
/// ran, as the runs of `repository` that it carries say, each naming the address
/// that `claim` names; none where it carries none.
fn ran_at(claim: &Claim, repository: &dyn names::Repository) -> SeamResult<Option<u64>> {
    let repository = &names::Beside::of(repository, claim.names());
    let mut last = None;
    for carried in Provenance::of(claim).into_iter().flat_map(|p| p.carried) {
        if carried.outcome != Outcome::Pass || Some(&carried.build) != claim.build.as_ref() {
            continue;
        }
        let Ok(run) = Run::read(&carried.envelope) else {
            continue;
        };
        if names::of_result(&carried.envelope, &run, repository)?.is_none() {
            last = last.max(run.at.as_deref().and_then(utc_seconds));
        }
    }
    Ok(last)
}

/// Each line of `after` that `before` lacks and each that it alone holds, in
/// the order of the two, but the empty ones.
fn changed_lines(before: &str, after: &str) -> Result<Vec<ChangedLine>, git2::Error> {
    // A last line with no end is no other line than one with it.
    let ended = |text: &str| match text.is_empty() || text.ends_with('\n') {
        true => text.to_string(),
        false => format!("{text}\n"),
    };
    let (before, after) = (ended(before), ended(after));
    let mut options = git2::DiffOptions::new();
    options.context_lines(0).force_text(true);
    let patch = git2::Patch::from_buffers(
        before.as_bytes(),
        None,
        after.as_bytes(),
        None,
        Some(&mut options),
    )?;
    let mut changed = Vec::new();
    for hunk in 0..patch.num_hunks() {
        for line in 0..patch.num_lines_in_hunk(hunk)? {
            let line = patch.line_in_hunk(hunk, line)?;
            let added = match line.origin() {
                '+' => true,
                '-' => false,
                _ => continue,
            };
            let text = String::from_utf8_lossy(line.content());
            let text = text.trim_end();
            if !text.is_empty() {
                changed.push(ChangedLine {
                    added,
                    text: text.to_string(),
                });
            }
        }
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changed(before: &str, after: &str) -> Vec<String> {
        let lines = changed_lines(before, after).unwrap();
        lines
            .iter()
            .map(|line| format!("{}{}", if line.added { '+' } else { '-' }, line.text))
            .collect()
    }

    /// Each changed line alone, with no line around it, an empty line and
    /// the end of the last one being no change.
    #[test]
    fn a_policys_changed_lines_are_those_alone() {
        let before = "[channels.web.beta]\npolicy = \"manual\"\n";
        assert_eq!(changed(before, before), Vec::<String>::new());
        assert_eq!(changed(before, before.trim_end()), Vec::<String>::new());
        assert_eq!(
            changed(before, &format!("\n{before}\n")),
            Vec::<String>::new()
        );
        assert_eq!(
            changed(before, "[signers.studio]\n\n[channels.web.beta]\n"),
            ["+[signers.studio]", "-policy = \"manual\""]
        );
        assert_eq!(changed("", "a = 1\n"), ["+a = 1"]);
        assert_eq!(changed("a = 1\n", ""), ["-a = 1"]);
    }
}
