//! The policy seam bound to the policy file: `.config/timber.toml` read
//! with git from the tree of the revision asked, never from a checkout
//! (the-policy-is-read-from-a-landed-revision), and each root file that it
//! names from the same tree, but for one answer: what the policy declares
//! for timber's workflow is read from the checkout's working tree, with no
//! git, since the workflow is made there and lands with it. Beside the
//! seam, `timber check` reads a checkout's, through
//! [`PolicyFile::read_in`], which governs nothing and is no operation of
//! the seam. This profile takes the files alone: the reading
//! of the file's text, its words and its answers, is timber-verify's
//! [`policy`](timber_verify::policy), which the check of a followed
//! channel's moves reads the same file through with no checkout
//! (a-follower-counts-a-followed-move-only-where-the-publishers-check-would).
//!
//! Every operation at a revision begins by reading the givens' fragment and
//! resolving the revision in the repository, so a fragment or a repository that cannot be
//! read answers unreadable with the parser's or git's words before any
//! absent (absent-refused-and-unreadable-are-three-answers). The first
//! policy is read along the revision's first-parent line, from the
//! revisions git lists as changing the file
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).

use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use timber_core::reading::{followed, Stated};
use timber_seams::{
    ActionCommit, Audience, ChannelId, ChannelPattern, Declarations, DeclaredInstallation,
    InstallationName, Keeping, NamedSigner, PinnedDomain, Policy, PolicyChannels, ReleaseBinding,
    Required, RequiredClaim, Revision, SeamError, SeamResult, Secrets, SignedOver, Source,
    StartedBy, ToolTold, UnknownKey, WorkflowPolicy,
};
pub use timber_verify::policy::POLICY_FILE;
use timber_verify::policy::{in_the_checkout, source, Givens, Parsed, ReadFrom, GIVENS};

use crate::profiles::run::{Ran, Tool, GIT_REPOSITORY_ENV};

#[cfg(test)]
mod tests;

/// The policy seam bound to the policy file of the repository at a path,
/// with the givens' fragment laid beneath it.
#[derive(Clone, Debug)]
pub struct PolicyFile {
    repository: PathBuf,
    git: Tool,
    givens: SeamResult<Givens>,
    /// Whether a revision is read as an older one, without the keys that
    /// timber does not know.
    older: bool,
}

impl PolicyFile {
    /// The policy file of the repository at `repository`, read with
    /// `git` as found on `PATH`.
    pub fn new(repository: impl Into<PathBuf>) -> PolicyFile {
        PolicyFile::with_givens(repository, GIVENS)
    }

    /// The policy file of the repository at `repository` with the
    /// fragment `givens` laid beneath it in place of the one shipped, so
    /// nothing but a fragment names a given channel.
    pub fn with_givens(repository: impl Into<PathBuf>, givens: &str) -> PolicyFile {
        PolicyFile {
            repository: repository.into(),
            git: Tool::new("git", source()),
            givens: Givens::read(givens),
            older: false,
        }
    }

    /// The policy seam and this profile, as every answer names them.
    pub fn source(&self) -> &Source {
        self.git.source()
    }

    /// git run in the repository with `args`, answering when it exits
    /// with one of `allowed`.
    fn git<S: AsRef<OsStr>>(&self, args: &[S], allowed: &[i32]) -> SeamResult<Ran> {
        let mut all = vec![OsStr::new("-C"), self.repository.as_os_str()];
        all.extend(args.iter().map(AsRef::as_ref));
        self.git
            .output(None, &all, GIT_REPOSITORY_ENV, &[], allowed)
    }

    /// The commit `revision` names, resolved before anything is read at
    /// it (every-act-resolves-a-name-to-a-digest-first); absent when
    /// the repository holds none.
    fn commit(&self, revision: &Revision) -> SeamResult<String> {
        let ran = self.git(
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{revision}^{{commit}}"),
            ],
            &[0, 1],
        )?;
        if ran.code != Some(0) {
            return Err(SeamError::absent(
                self.source(),
                format!("revision {revision}"),
            ));
        }
        Ok(String::from_utf8_lossy(&ran.stdout).trim().to_string())
    }

    /// The file at `path` in `commit`'s tree, `None` where the tree holds
    /// no file there.
    fn blob(&self, commit: &str, path: &str) -> SeamResult<Option<Vec<u8>>> {
        let listed = self.git(&["ls-tree", "-z", commit, "--", path], &[0])?;
        let Some(blob) = String::from_utf8_lossy(&listed.stdout)
            .split('\0')
            .find_map(|entry| {
                let mut fields = entry.split_whitespace();
                (fields.nth(1) == Some("blob"))
                    .then(|| fields.next().map(str::to_string))
                    .flatten()
            })
        else {
            return Ok(None);
        };
        Ok(Some(self.git(&["cat-file", "blob", &blob], &[0])?.stdout))
    }

    /// The fragment, or unreadable naming it with the words it could not
    /// be read with, so a fragment one operation cannot read no other
    /// reads either.
    fn givens(&self) -> SeamResult<&Givens> {
        self.givens.as_ref().map_err(Clone::clone)
    }

    /// The file at `path` in the working tree, `None` where it holds no
    /// file there; unreadable naming the file and the checkout, with the
    /// system's words, where it is there and cannot be read.
    fn in_checkout(&self, path: &str) -> SeamResult<Option<Vec<u8>>> {
        match std::fs::read(self.repository.join(path)) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(SeamError::unreadable(
                self.source(),
                in_the_checkout(path),
                Some(e.to_string()),
            )),
        }
    }

    /// The policy file in the checkout's working tree, committed or not,
    /// with the fragment beneath it, judged as a revision's is, each root
    /// it names read from the same tree; no git is run. Only
    /// [`PolicyFile::workflow`] asks it
    /// (the-policy-is-read-from-a-landed-revision).
    fn checkout(&self) -> SeamResult<Parsed> {
        let givens = self.givens()?.clone();
        let text = self.in_checkout(POLICY_FILE)?;
        Parsed::new(ReadFrom::Checkout, givens, text, &|path| {
            self.in_checkout(path)
        })
    }

    /// The policy file at `revision` with the fragment beneath it: the
    /// fragment read first, then the revision resolved and its tree's
    /// file taken with git, and the text judged apart from git, each root
    /// it names taken with git from the same tree, never from a checkout
    /// (the-policy-is-read-from-a-landed-revision, 143). Read as the one
    /// in force, or as an older one's where this policy is
    /// ([`Policy::older`]).
    fn at(&self, revision: &Revision) -> SeamResult<Parsed> {
        let givens = self.givens()?.clone();
        let commit = self.commit(revision)?;
        let text = self.blob(&commit, POLICY_FILE)?;
        let read = if self.older {
            Parsed::older
        } else {
            Parsed::new
        };
        read(
            ReadFrom::Revision(revision.clone()),
            givens,
            text,
            &|path| self.blob(&commit, path),
        )
    }

    /// This policy, a revision of it read as an older one.
    fn of_older(&self) -> PolicyFile {
        PolicyFile {
            older: true,
            ..self.clone()
        }
    }

    /// Each key that timber does not know of the policy file in the
    /// working tree whose root is `checkout`, each a refusal of its own in
    /// the words that a read of the policy in force gives, apart from
    /// [`PolicyFile::read_in`], which judges the rest of the file as though
    /// they were not written, and which answers a file that cannot be read
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    pub fn unknown_in(&self, checkout: &Path) -> Vec<SeamError> {
        match in_working_tree(self.source(), checkout, POLICY_FILE) {
            Ok(Some(text)) => Parsed::unknown_in(&ReadFrom::Checked, &text),
            Ok(None) | Err(_) => Vec::new(),
        }
    }

    /// What the policy file in the working tree whose root is `checkout`
    /// states, committed or not: [`InCheckout::stated`] of
    /// [`PolicyFile::read_in`], for a reader that judges what an apply
    /// reads and nothing beside it.
    pub fn stated_in(&self, checkout: &Path) -> SeamResult<Stated> {
        Ok(self.read_in(checkout)?.stated)
    }

    /// The policy file in the working tree whose root is `checkout`,
    /// committed or not, for `timber check`, which governs nothing: a
    /// publish, a move and an apply read the policy at a landed revision
    /// (the-policy-is-read-from-a-landed-revision). It is read once, and
    /// each part answered from that one reading, so a part that cannot be
    /// read hides no other. The file, and each root it names, is read as
    /// git would hold it ([`in_working_tree`]), and judged as
    /// [`PolicyFile::at`] judges a revision's, so the two say the same
    /// words of the same tree, and these name no revision. A key that
    /// timber does not know is left out, for [`PolicyFile::unknown_in`] to
    /// answer. No git runs.
    /// Absent naming the file where the working tree holds none, and
    /// unreadable naming it where it cannot be read.
    pub fn read_in(&self, checkout: &Path) -> SeamResult<InCheckout> {
        let blob = |path: &str| in_working_tree(self.source(), checkout, path);
        let Some(text) = blob(POLICY_FILE)? else {
            return Err(SeamError::absent(
                self.source(),
                format!("{POLICY_FILE} in the working tree"),
            ));
        };
        let givens = self.givens()?.clone();
        let (read, signers) = Parsed::parted(ReadFrom::Checked, givens, Some(text), &blob)?;
        let required =
            |audience: Audience| signers.clone().and_then(|_| read.policy_for(&audience));
        let installations = read.installations();
        let declared = read.channels();
        let mut channels = Vec::new();
        let mut beside = Vec::new();
        for channel in declared.iter().flat_map(|declared| &declared.in_force) {
            match required(Audience::Channel(channel.channel.clone())) {
                Ok(asks) => channels.push((channel.channel.clone(), asks.claims().to_vec())),
                Err(not) => beside.push(not),
            }
        }
        // A pattern is no channel in force, so what its table can't hold is told
        // by the policy of a channel that it would make.
        for pattern in declared.iter().flat_map(|declared| &declared.patterns) {
            beside.extend(required(Audience::Channel(pattern.sample())).err());
        }
        let layout = required(Audience::Layout);
        beside.extend(layout.as_ref().err().cloned());
        beside.extend(required(Audience::Upstream).err());
        beside.retain(|not| !matches!(not, SeamError::Absent(_)));
        Ok(InCheckout {
            channels,
            layout,
            beside,
            kept: read.cache_kept(),
            publish: read.release().publish,
            patterns: declared.map(|declared| declared.patterns),
            stated: Stated {
                declarations: read.declarations(),
                acceptance: required(Audience::Acceptance),
                channels: followed(&installations)
                    .into_iter()
                    .map(|channel| required(Audience::Channel(channel)))
                    .collect(),
                action: read.workflow_action(),
                secrets: read.secrets(),
                tools: read.tools_told(),
                installations,
            },
            signers,
        })
    }

    /// The first policy reached from `revision`: the revisions git lists
    /// on its first-parent line that change the policy file, oldest first,
    /// `revision` among them, each read in turn until one lets a member
    /// claim a promotion ([`first_of`]); the fragment read first and the
    /// revision resolved before anything is listed
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    /// Each is read as an older one, so a key that timber does not know
    /// makes no later revision the first; `revision` itself is unreadable
    /// for one where it is read as the one in force.
    fn first_counted(&self, revision: &Revision) -> SeamResult<Option<Revision>> {
        self.givens()?;
        let commit = self.commit(revision)?;
        if !self.older {
            let text = self.blob(&commit, POLICY_FILE)?.unwrap_or_default();
            let from = ReadFrom::Revision(revision.clone());
            if let Some(unknown) = Parsed::unknown_in(&from, &text).into_iter().next() {
                return Err(unknown);
            }
        }
        let listed = self.git(
            &[
                "rev-list",
                "--first-parent",
                "--reverse",
                &commit,
                "--",
                POLICY_FILE,
            ],
            &[0],
        )?;
        let line = String::from_utf8_lossy(&listed.stdout)
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(Revision::new)
            .collect::<Vec<_>>();
        let older = self.of_older();
        Ok(first_of(&line, &|at| older.at(at)))
    }
}

/// What the policy file of a checkout says, each part the answer the
/// policy seam gives of it or why there is none
/// ([`PolicyFile::read_in`]): what an apply reads, the channel patterns,
/// the signers in the file's order, what each channel in force requires,
/// what starts a publish, how long cache entries are kept, and why each part
/// that no apply reads is refused. Where a signer cannot be read, the
/// claims that acceptance, the layout, upstream packages and each channel
/// require are unreadable in the signer's words, since they name signers, and
/// each other part is answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InCheckout {
    pub stated: Stated,
    pub patterns: SeamResult<Vec<ChannelPattern>>,
    pub signers: SeamResult<Vec<NamedSigner>>,
    /// Each channel in force whose claims read, with the claims that it
    /// requires.
    pub channels: Vec<(ChannelId, Vec<RequiredClaim>)>,
    /// The claims a layout requires, absent where the policy writes none.
    pub layout: SeamResult<Required>,
    /// Why the claims cannot be read of each channel in force, followed or
    /// not, of a channel that each pattern makes, of the layout and of upstream packages: the policy in force is
    /// refused for each, by the command that asks it.
    pub beside: Vec<SeamError>,
    pub kept: SeamResult<Keeping>,
    /// What starts a publish, none where the policy names nothing.
    pub publish: Option<StartedBy>,
}

/// The file at `path` in the working tree `checkout`, as git would hold
/// it: a symbolic link's text for one, and `None` where there is no file,
/// or where a folder on the way to it is a symbolic link, which git holds
/// as a file; unreadable naming `path`, of `source`, where it cannot be
/// read.
pub(crate) fn in_working_tree(
    source: &Source,
    checkout: &Path,
    path: &str,
) -> SeamResult<Option<Vec<u8>>> {
    use std::io::ErrorKind::{NotADirectory, NotFound};
    let read = || -> std::io::Result<Option<Vec<u8>>> {
        let mut at = checkout.to_path_buf();
        let mut parts = Path::new(path).components().peekable();
        while let Some(part) = parts.next() {
            at.push(part);
            let kind = std::fs::symlink_metadata(&at)?.file_type();
            if parts.peek().is_some() {
                if !kind.is_dir() {
                    return Ok(None);
                }
            } else if kind.is_symlink() {
                let link = std::fs::read_link(&at)?;
                return Ok(Some(link.as_os_str().as_encoded_bytes().to_vec()));
            } else if kind.is_file() {
                return std::fs::read(&at).map(Some);
            }
        }
        Ok(None)
    };
    read().or_else(|e| match e.kind() {
        NotFound | NotADirectory => Ok(None),
        _ => Err(SeamError::unreadable(source, path, Some(e.to_string()))),
    })
}

/// The first of `line`, oldest first, whose policy lets a member claim a
/// promotion, as `at` reads it; none where none does. A revision whose
/// policy cannot be read lets none.
fn first_of(line: &[Revision], at: &dyn Fn(&Revision) -> SeamResult<Parsed>) -> Option<Revision> {
    line.iter()
        .find(|revision| at(revision).is_ok_and(|read| !read.signed_over().members.is_empty()))
        .cloned()
}

impl Policy for PolicyFile {
    fn policy_for(&self, revision: &Revision, audience: &Audience) -> SeamResult<Required> {
        self.at(revision)?.policy_for(audience)
    }

    fn channels(&self, revision: &Revision) -> SeamResult<PolicyChannels> {
        self.at(revision)?.channels()
    }

    fn installations(&self, revision: &Revision) -> SeamResult<Vec<DeclaredInstallation>> {
        self.at(revision)?.installations()
    }

    fn cache_kept(&self, revision: &Revision) -> SeamResult<Keeping> {
        self.at(revision)?.cache_kept()
    }

    fn declarations(&self, revision: &Revision) -> SeamResult<Declarations> {
        self.at(revision)?.declarations()
    }

    fn signers(&self, revision: &Revision) -> SeamResult<Vec<NamedSigner>> {
        Ok(self.at(revision)?.signers())
    }

    fn domains(&self, revision: &Revision) -> SeamResult<Vec<PinnedDomain>> {
        Ok(self.at(revision)?.domains())
    }

    fn signed_over(&self, revision: &Revision) -> SeamResult<SignedOver> {
        Ok(self.at(revision)?.signed_over())
    }

    fn first_counted(&self, revision: &Revision) -> SeamResult<Option<Revision>> {
        PolicyFile::first_counted(self, revision)
    }

    fn workflow_action(&self, revision: &Revision) -> SeamResult<Option<ActionCommit>> {
        self.at(revision)?.workflow_action()
    }

    fn secrets(&self, revision: &Revision) -> SeamResult<Option<Secrets>> {
        self.at(revision)?.secrets()
    }

    fn release(&self, revision: &Revision) -> SeamResult<ReleaseBinding> {
        Ok(self.at(revision)?.release())
    }

    fn tools_told(&self, revision: &Revision) -> SeamResult<Vec<ToolTold>> {
        self.at(revision)?.tools_told()
    }

    fn written(&self, revision: &Revision) -> SeamResult<Option<String>> {
        Ok(self.at(revision)?.written().map(str::to_string))
    }

    fn written_for(
        &self,
        revision: &Revision,
        channel: &ChannelId,
        installation: &InstallationName,
    ) -> SeamResult<String> {
        self.at(revision)?.written_for(channel, installation)
    }

    fn older(&self) -> Box<dyn Policy + '_> {
        Box::new(self.of_older())
    }

    fn unknown_keys(&self, revision: &Revision) -> SeamResult<Vec<UnknownKey>> {
        self.of_older().at(revision)?.unknown_keys(revision)
    }

    fn workflow(&self) -> SeamResult<WorkflowPolicy> {
        self.checkout()?.workflow()
    }
}
