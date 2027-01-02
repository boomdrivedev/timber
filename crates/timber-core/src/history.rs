//! The repository's history, which the core reads itself through git: the
//! files of a landed revision's tree, the commits that touch a
//! component's paths, a commit's message and the commit as the version
//! rule's tool reads it, and the tags that carry its prefix, read from
//! the local history and the shared one
//! (the-version-is-derived-from-history-after-the-landing,
//! the-version-is-derived-and-claimed-before-anything-is-packed,
//! the-policy-is-read-from-a-landed-revision,
//! a-version-belongs-to-a-declared-component,
//! a-versions-notes-are-rendered-by-the-version-rules-tool); and the
//! record of the roots the repository published under, `refs/timber/root`
//! beside the tags, read and written as the tags are claimed
//! (every-record-is-readable-with-no-timber-process-running); and each
//! component's mark, a ref of its own beside them
//! (each-version-carries-the-path-of-what-caused-it).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use git2::{ErrorCode, Object, ObjectType, Oid, Repository};
use git_cliff_core::commit::Commit as CliffCommit;
use glob::Pattern;
use regex::Regex;
use semver::Version;
use timber_seams::{
    Branch, ComponentName, Mark, ProvenAt, PushedRef, RepositoryName, Revision, Seam, SeamError,
    SeamResult, SharedHistory, Source, TreeMerge, Why, BOUND,
};

use crate::{GitCommand, Landed};

/// What the history's source names when the history read is the
/// repository's own, not a remote's.
pub const LOCAL: &str = "local";

/// A repository's history, opened at one path, the shared history its
/// remotes are reached as, and the way its revisions are merged.
pub struct History {
    path: PathBuf,
    git: Repository,
    cliff: git_cliff_core::repo::Repository,
    shared: Arc<dyn SharedHistory>,
    merges: Arc<dyn TreeMerge>,
    landing: Option<String>,
}

/// A commit: its revision and its message as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    pub revision: Revision,
    pub message: String,
}

/// A commit that changed a component's files: the commit, the id of its
/// tree, the files it changed of its own, and git's answer where the
/// commit merges parents git could not merge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub commit: Commit,
    pub tree: String,
    pub paths: BTreeSet<String>,
    pub unmerged: Option<SeamError>,
}

/// A tag carrying a component's prefix: its name, the semantic version
/// after the prefix, and the revision it names, peeled to the commit.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tag {
    pub name: String,
    pub version: Version,
    pub revision: Revision,
}

/// Whether a component's `paths` hold a path of the repository, relative
/// to its root, matched as git-cliff's own path filter matches a
/// commit's changed files: a pattern ending `/` holding everything under
/// it and a leading `./` dropped
/// (a-version-belongs-to-a-declared-component). Unreadable naming the
/// pattern with the parser's words where one is no glob.
pub fn paths_hold(paths: &[String]) -> SeamResult<impl Fn(&str) -> bool> {
    let patterns = paths
        .iter()
        .map(|path| {
            let path = match path.strip_suffix('/') {
                Some(dir) => format!("{dir}/**"),
                None => path.clone(),
            };
            let path = path.strip_prefix("./").unwrap_or(&path);
            Pattern::new(path).map_err(|e| {
                SeamError::unreadable(&local(), format!("the paths {path}"), Some(e.to_string()))
            })
        })
        .collect::<SeamResult<Vec<Pattern>>>()?;
    Ok(move |path: &str| patterns.iter().any(|p| p.matches_path(Path::new(path))))
}

fn local() -> Source {
    Source::history(LOCAL)
}

fn words(error: &git2::Error) -> Option<String> {
    Some(error.message().to_string())
}

impl History {
    /// The repository at `path`, a working tree or a bare repository,
    /// with no search of its parents, its remotes reached with the git
    /// command; unreadable naming the path with git's words when it is
    /// none.
    pub fn open(path: impl AsRef<Path>) -> SeamResult<History> {
        History::reaching(
            path,
            Arc::new(GitCommand::default()),
            Arc::new(GitCommand::default()),
        )
    }

    /// The repository at `path`, as [`History::open`] opens it, its
    /// remotes reached as `shared` and its revisions merged as `merges`.
    pub fn reaching(
        path: impl AsRef<Path>,
        shared: Arc<dyn SharedHistory>,
        merges: Arc<dyn TreeMerge>,
    ) -> SeamResult<History> {
        let path = path.as_ref().to_path_buf();
        let what = format!("the repository at {}", path.display());
        let git = Repository::open(&path)
            .map_err(|e| SeamError::unreadable(&local(), what.clone(), words(&e)))?;
        let cliff = git_cliff_core::repo::Repository::init(path.clone())
            .map_err(|e| SeamError::unreadable(&local(), what, Some(e.to_string())))?;
        Ok(History {
            path,
            git,
            cliff,
            shared,
            merges,
            landing: None,
        })
    }

    /// The history, `remote` the one that its landing reads, which each
    /// branch then shares whatever git's configuration says of it
    /// ([`History::remote`]); none leaves it to git's.
    pub fn landing_at(mut self, remote: Option<String>) -> History {
        self.landing = remote;
        self
    }

    /// The commit the landed revision names; unreadable when this
    /// repository does not hold it.
    fn commit(&self, revision: &Revision) -> SeamResult<git2::Commit<'_>> {
        self.git
            .find_commit_by_prefix(revision.as_str())
            .map_err(|e| {
                SeamError::unreadable(&local(), format!("the revision {revision}"), words(&e))
            })
    }

    /// The landed revision by its full git id, as tags name revisions.
    pub fn revision(&self, landed: &Landed) -> SeamResult<Revision> {
        Ok(Revision::new(
            self.commit(landed.revision())?.id().to_string(),
        ))
    }

    /// The file at `path` in the landed revision's tree, never the working
    /// tree's (the-policy-is-read-from-a-landed-revision); absent when the
    /// tree holds nothing there.
    pub fn blob(&self, landed: &Landed, path: &str) -> SeamResult<Vec<u8>> {
        self.file(landed.revision(), path)
    }

    /// The file at `path` in `revision`'s tree, never the working tree's
    /// (the-policy-is-read-from-a-landed-revision); absent when the tree
    /// holds nothing there.
    pub(crate) fn file(&self, revision: &Revision, path: &str) -> SeamResult<Vec<u8>> {
        let what = format!("{path} at {revision}");
        let unreadable = |e: git2::Error| SeamError::unreadable(&local(), what.clone(), words(&e));
        let tree = self.commit(revision)?.tree().map_err(unreadable)?;
        let entry = match tree.get_path(Path::new(path)) {
            Ok(entry) => entry,
            Err(e) if e.code() == ErrorCode::NotFound => {
                return Err(SeamError::absent(&local(), what));
            }
            Err(e) => return Err(unreadable(e)),
        };
        let object = entry.to_object(&self.git).map_err(unreadable)?;
        match object.into_blob() {
            Ok(blob) => Ok(blob.content().to_vec()),
            Err(_) => Err(SeamError::unreadable(
                &local(),
                what.clone(),
                Some(format!("{path} is a tree, not a file")),
            )),
        }
    }

    /// The path of each file under `folder` in the landed revision's tree,
    /// however deep, in git's order; empty where the tree holds no such
    /// folder.
    pub fn files_under(&self, landed: &Landed, folder: &str) -> SeamResult<Vec<String>> {
        let what = format!("{folder} at {}", landed.revision());
        let unreadable = |e: git2::Error| SeamError::unreadable(&local(), what.clone(), words(&e));
        let tree = self.commit(landed.revision())?.tree().map_err(unreadable)?;
        let entry = match tree.get_path(Path::new(folder)) {
            Ok(entry) => entry,
            Err(e) if e.code() == ErrorCode::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(unreadable(e)),
        };
        let object = entry.to_object(&self.git).map_err(unreadable)?;
        let Ok(under) = object.into_tree() else {
            return Ok(Vec::new());
        };
        let mut files = Vec::new();
        under
            .walk(git2::TreeWalkMode::PreOrder, |parent, entry| {
                if entry.kind() == Some(ObjectType::Blob) {
                    let name = String::from_utf8_lossy(entry.name_bytes());
                    files.push(format!("{folder}/{parent}{name}"));
                }
                git2::TreeWalkResult::Ok
            })
            .map_err(unreadable)?;
        Ok(files)
    }

    /// The commits the landed revision reaches, after `since` where it is
    /// given, that change a file matching one of `paths`, matched by
    /// git-cliff's own path filter
    /// (a-version-belongs-to-a-declared-component).
    pub fn commits(
        &self,
        landed: &Landed,
        since: Option<&Revision>,
        paths: &[String],
    ) -> SeamResult<Vec<Commit>> {
        let revision = self.commit(landed.revision())?.id();
        let range = match since {
            Some(since) => format!("{}..{revision}", self.commit(since)?.id()),
            None => revision.to_string(),
        };
        let what = format!("the commits of {range}");
        let patterns = paths
            .iter()
            .map(|p| Pattern::new(p))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| SeamError::unreadable(&local(), what.clone(), Some(e.to_string())))?;
        let commits = self
            .cliff
            .commits(Some(&range), Some(patterns), None, false)
            .map_err(|e| SeamError::unreadable(&local(), what, Some(e.to_string())))?;
        Ok(commits
            .iter()
            .map(|c| Commit {
                revision: Revision::new(c.id().to_string()),
                message: String::from_utf8_lossy(c.message_bytes()).into_owned(),
            })
            .collect())
    }

    /// Each commit the landed revision reaches and `last` does not that
    /// changed a file `paths` hold, oldest first, with those files
    /// (each-version-carries-the-path-of-what-caused-it). A commit's own
    /// changes are the files that differ from its parent's. A merge's are
    /// those that are as no parent holds them and not as git merges the
    /// parents either, each path git could not merge among them, so a
    /// landing that adds nothing of its own is not answered. git is asked
    /// to merge only where such a file may be, and never more than two
    /// parents. A merge git cannot make counts each file no parent holds,
    /// and keeps git's answer.
    pub fn changes_since(
        &self,
        landed: &Landed,
        last: &Revision,
        paths: &[String],
    ) -> SeamResult<Vec<Change>> {
        let holds = paths_hold(paths)?;
        let to = self.commit(landed.revision())?.id();
        let from = self.commit(last)?.id();
        let what = format!("what each commit from {last} to {to} changed");
        let unreadable = |e: git2::Error| SeamError::unreadable(&local(), what.clone(), words(&e));
        let mut walk = self.git.revwalk().map_err(unreadable)?;
        walk.set_sorting(git2::Sort::TOPOLOGICAL | git2::Sort::REVERSE)
            .map_err(unreadable)?;
        walk.push(to).map_err(unreadable)?;
        walk.hide(from).map_err(unreadable)?;

        let mut changes = Vec::new();
        for oid in walk {
            let commit = self
                .git
                .find_commit(oid.map_err(unreadable)?)
                .map_err(unreadable)?;
            let tree = commit.tree().map_err(unreadable)?;
            let parents: Vec<git2::Commit<'_>> = (0..commit.parent_count())
                .map(|n| commit.parent(n))
                .collect::<Result<_, _>>()
                .map_err(unreadable)?;
            let mut own = match parents.first() {
                Some(first) => {
                    let first = first.tree().map_err(unreadable)?;
                    self.differing(Some(&first), &tree)
                }
                None => self.differing(None, &tree),
            }
            .map_err(unreadable)?;
            own.retain(|path| holds(path));
            for parent in parents.iter().skip(1) {
                if own.is_empty() {
                    break;
                }
                let theirs = parent
                    .tree()
                    .and_then(|parent| self.differing(Some(&parent), &tree))
                    .map_err(unreadable)?;
                own.retain(|path| theirs.contains(path));
            }
            let mut unmerged = None;
            if let ([first, second], false) = (&parents[..], own.is_empty()) {
                let id = |commit: &git2::Commit<'_>| Revision::new(commit.id().to_string());
                match self.merges.merged(&self.path, &id(first), &id(second)) {
                    Ok(merged) => {
                        let theirs = Oid::from_str(&merged.tree)
                            .and_then(|oid| self.git.find_tree(oid))
                            .and_then(|merged| self.differing(Some(&merged), &tree))
                            .map_err(unreadable)?;
                        own.retain(|p| theirs.contains(p) || merged.conflicts.contains(p));
                    }
                    Err(not) => unmerged = Some(not),
                }
            }
            if !own.is_empty() {
                changes.push(Change {
                    commit: Commit {
                        revision: Revision::new(commit.id().to_string()),
                        message: String::from_utf8_lossy(commit.message_bytes()).into_owned(),
                    },
                    tree: tree.id().to_string(),
                    paths: own,
                    unmerged,
                });
            }
        }
        Ok(changes)
    }

    /// Each path whose file or mode differs between two trees, every path
    /// of `after` where `before` is none.
    fn differing(
        &self,
        before: Option<&git2::Tree<'_>>,
        after: &git2::Tree<'_>,
    ) -> Result<BTreeSet<String>, git2::Error> {
        let diff = self.git.diff_tree_to_tree(before, Some(after), None)?;
        Ok(diff
            .deltas()
            .flat_map(|delta| [delta.old_file().path(), delta.new_file().path()])
            .flatten()
            .map(|path| path.to_string_lossy().into_owned())
            .collect())
    }

    /// Whether a file that `paths` hold differs between the trees of
    /// `from` and `to`, added, removed or changed, matched as
    /// [`paths_hold`] matches a path: the test of whether a landing
    /// changed a component since the revision of its newest tag
    /// (a-components-paths-hold-every-file-its-release-is-built-from).
    /// Unreadable with git's words where either tree cannot be read.
    pub fn changes(&self, from: &Revision, to: &Revision, paths: &[String]) -> SeamResult<bool> {
        let holds = paths_hold(paths)?;
        let what = format!("the files that changed from {from} to {to}");
        let unreadable = |e: git2::Error| SeamError::unreadable(&local(), what.clone(), words(&e));
        let before = self.commit(from)?.tree().map_err(unreadable)?;
        let after = self.commit(to)?.tree().map_err(unreadable)?;
        let diff = self
            .git
            .diff_tree_to_tree(Some(&before), Some(&after), None)
            .map_err(unreadable)?;
        Ok(diff.deltas().any(|delta| {
            [delta.old_file().path(), delta.new_file().path()]
                .into_iter()
                .flatten()
                .any(|path| holds(&path.to_string_lossy()))
        }))
    }

    /// Whether the merge or the commit of `revision` changed a file that
    /// `paths` hold: whether one differs between its tree and its first
    /// parent's, or is in its tree where it has no parent, matched as
    /// [`paths_hold`] matches a path.
    pub fn changed_by(&self, revision: &Revision, paths: &[String]) -> SeamResult<bool> {
        let holds = paths_hold(paths)?;
        let unreadable = |e: git2::Error| {
            SeamError::unreadable(
                &local(),
                format!("the files that {revision} changed"),
                words(&e),
            )
        };
        let commit = self.held(revision)?;
        let before = match commit.parent_count() {
            0 => None,
            _ => Some(
                commit
                    .parent(0)
                    .and_then(|p| p.tree())
                    .map_err(unreadable)?,
            ),
        };
        let after = commit.tree().map_err(unreadable)?;
        let differing = self.differing(before.as_ref(), &after);
        let differing = differing.map_err(unreadable)?;
        Ok(differing.iter().any(|path| holds(path)))
    }

    /// The message of the commit `revision` names, as written, read from
    /// the local history alone and never a remote; absent naming the
    /// revision when the history holds no such commit
    /// (absent-refused-and-unreadable-are-three-answers,
    /// a-versions-notes-are-rendered-by-the-version-rules-tool).
    pub fn message(&self, revision: &Revision) -> SeamResult<String> {
        let commit = self.held(revision)?;
        Ok(String::from_utf8_lossy(commit.message_bytes()).into_owned())
    }

    /// The commit `revision` names as the version rule's tool reads one,
    /// its message, author, committer and whether it merges, from the
    /// local history alone; absent naming the revision when the history
    /// holds no such commit
    /// (absent-refused-and-unreadable-are-three-answers,
    /// a-versions-notes-are-rendered-by-the-version-rules-tool).
    pub(crate) fn cliff_commit(&self, revision: &Revision) -> SeamResult<CliffCommit<'static>> {
        Ok(CliffCommit::from(&self.held(revision)?))
    }

    /// The commit `revision` names in full, from the local history alone;
    /// absent naming it when the history holds no such commit.
    fn held(&self, revision: &Revision) -> SeamResult<git2::Commit<'_>> {
        let what = format!("the commit {revision}");
        let absent = || SeamError::absent(&local(), what.clone());
        let oid = Oid::from_str(revision.as_str()).map_err(|_| absent())?;
        match self.git.find_commit(oid) {
            Ok(commit) => Ok(commit),
            Err(e) if e.code() == ErrorCode::NotFound => Err(absent()),
            Err(e) => Err(SeamError::unreadable(&local(), what.clone(), words(&e))),
        }
    }

    /// Every tag carrying `prefix` then a semantic version, in the local
    /// history and the shared one, that names the landed revision or a
    /// revision it reaches
    /// (the-version-is-derived-and-claimed-before-anything-is-packed,
    /// a-version-belongs-to-a-declared-component). A tag only the shared
    /// history holds is read with `git ls-remote`, which writes nothing;
    /// a shared history that cannot be reached makes the read unreadable,
    /// never one of the local history alone.
    pub fn tags(&self, landed: &Landed, prefix: &str) -> SeamResult<Vec<Tag>> {
        let at = self.commit(landed.revision())?.id();
        let mut reached = Vec::new();
        for (tag, oid) in self.tags_at(landed, prefix)? {
            let descends = self.descends(at, oid).map_err(|e| {
                SeamError::unreadable(&local(), format!("the tags carrying {prefix}"), words(&e))
            })?;
            if descends {
                reached.push(tag);
            }
        }
        Ok(reached)
    }

    /// Every tag that [`History::tags`] reads, and those too that name a
    /// revision which the landed one does not reach.
    pub(crate) fn every_tag(&self, landed: &Landed, prefix: &str) -> SeamResult<Vec<Tag>> {
        let tags = self.tags_at(landed, prefix)?.into_iter();
        Ok(tags.map(|(tag, _)| tag).collect())
    }

    fn tags_at(&self, landed: &Landed, prefix: &str) -> SeamResult<Vec<(Tag, Oid)>> {
        let pattern = Regex::new(&format!("^{}(.+)$", regex::escape(prefix))).map_err(|e| {
            SeamError::unreadable(
                &local(),
                format!("the prefix {prefix}"),
                Some(e.to_string()),
            )
        })?;
        let version = |name: &str| {
            pattern
                .captures(name)
                .and_then(|c| Version::parse(&c[1]).ok())
        };
        let what = format!("the tags carrying {prefix}");
        let unreadable = |e: git2::Error| SeamError::unreadable(&local(), what.clone(), words(&e));

        let mut found = BTreeSet::new();
        let names = self.git.tag_names(None).map_err(unreadable)?;
        for name in &names {
            // A name that is not UTF-8 carries no prefix the policy declares.
            let Some(name) = name.map_err(unreadable)? else {
                continue;
            };
            let Some(v) = version(name) else { continue };
            let object = self
                .git
                .revparse_single(&format!("refs/tags/{name}"))
                .map_err(unreadable)?;
            if let Some(oid) = peeled(object).map_err(unreadable)? {
                found.insert((name.to_string(), v, oid));
            }
        }
        if let Some(remote) = self.remote(landed.branch())? {
            for (name, oid) in self.remote_tags(&remote, &format!("refs/tags/{prefix}*"))? {
                if let Some(v) = version(&name) {
                    found.insert((name, v, oid));
                }
            }
        }

        let tags = found.into_iter().map(|(name, version, oid)| {
            let revision = Revision::new(oid.to_string());
            let tag = Tag {
                name,
                version,
                revision,
            };
            (tag, oid)
        });
        Ok(tags.collect())
    }

    /// The revision that the tag `name`, which carries `prefix`, names, reached
    /// from the landed revision; none where no history that is read holds it.
    /// Where the landed revision was read as last fetched, the remote does not
    /// answer, and the local tag is the answer where there is one, since a tag
    /// names one revision for good: one whose revision that landing does not
    /// hold is refused as not landed as last fetched. A tag that the local
    /// history lacks is read as [`History::tags`] reads it.
    pub(crate) fn tagged(
        &self,
        landed: &Landed,
        prefix: &str,
        name: &str,
    ) -> SeamResult<Option<Revision>> {
        if let (Some((when, said)), Some(revision)) = (landed.read().away(), self.tag_at(name)?) {
            if self.reaches(landed.revision(), &revision)? {
                return Ok(Some(revision));
            }
            return Err(SeamError::refused(
                &Source::new(Seam::Landing, BOUND),
                Why::NotLandedAsFetched {
                    branch: landed.branch().clone(),
                    revision,
                    fetched: match when {
                        ProvenAt::Read(at) | ProvenAt::Merged(at) => at,
                    },
                },
                Some(said.into()),
            ));
        }
        let tags = self.tags(landed, prefix)?;
        let tag = tags.into_iter().find(|tag| tag.name == name);
        Ok(tag.map(|tag| tag.revision))
    }

    /// Whether `later` is `earlier` or a descendant of it, read from the
    /// local history alone; absent naming a revision the history lacks
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    pub fn reaches(&self, later: &Revision, earlier: &Revision) -> SeamResult<bool> {
        let (from, to) = (self.held(later)?.id(), self.held(earlier)?.id());
        self.descends(from, to).map_err(|e| {
            SeamError::unreadable(
                &local(),
                format!("whether {later} reaches {earlier}"),
                words(&e),
            )
        })
    }

    /// The revisions on `later`'s first-parent line that reach `earlier`
    /// and are not it, from `later` back, read from the local history
    /// alone: none where `later` does not reach `earlier`, and a revision
    /// of a branch merged into the line is not on it; absent naming a
    /// revision the history lacks
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    pub fn line_after(&self, later: &Revision, earlier: &Revision) -> SeamResult<Vec<Revision>> {
        let unreadable = |e: git2::Error| {
            SeamError::unreadable(
                &local(),
                format!("the first-parent line from {later} to {earlier}"),
                words(&e),
            )
        };
        let to = self.held(earlier)?.id();
        let mut at = Some(self.held(later)?);
        let mut line = Vec::new();
        while let Some(commit) = at {
            if commit.id() == to || !self.descends(commit.id(), to).map_err(unreadable)? {
                break;
            }
            line.push(Revision::new(commit.id().to_string()));
            at = commit.parents().next();
        }
        Ok(line)
    }

    /// The revisions before the landed one on its branch's own line,
    /// following each merge's first parent, nearest first, read from the
    /// local history alone
    /// (each-version-carries-the-path-of-what-caused-it).
    pub fn line_before(&self, landed: &Landed) -> SeamResult<Vec<Revision>> {
        let unreadable = |e: git2::Error| {
            SeamError::unreadable(
                &local(),
                format!("the first-parent line before {}", landed.revision()),
                words(&e),
            )
        };
        let mut at = self.commit(landed.revision())?;
        let mut line = Vec::new();
        while at.parent_count() > 0 {
            at = at.parent(0).map_err(unreadable)?;
            line.push(Revision::new(at.id().to_string()));
        }
        Ok(line)
    }

    /// Whether `from` is `to` or a descendant of it; a commit this
    /// repository does not hold is one no revision it holds reaches.
    fn descends(&self, from: Oid, to: Oid) -> Result<bool, git2::Error> {
        if from == to {
            return Ok(true);
        }
        match self.git.find_commit(to) {
            Ok(_) => self.git.graph_descendant_of(from, to),
            Err(e) if e.code() == ErrorCode::NotFound => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// The remote that holds the history every publisher of `branch`
    /// shares: the landing's ([`History::landing_at`]), and where that
    /// names none, the one `branch.<name>.remote` names, a setting that a
    /// bare clone lacks; none when neither names a remote, and the local
    /// history is then all that is known of it
    /// (the-version-is-derived-and-claimed-before-anything-is-packed).
    pub fn remote(&self, branch: &Branch) -> SeamResult<Option<String>> {
        if self.landing.is_some() {
            return Ok(self.landing.clone());
        }
        let key = format!("branch.{branch}.remote");
        let unreadable = |e: git2::Error| SeamError::unreadable(&local(), key.clone(), words(&e));
        match self.git.config().map_err(unreadable)?.get_string(&key) {
            Ok(remote) if remote == "." => Ok(None),
            Ok(remote) => Ok(Some(remote)),
            Err(e) if e.code() == ErrorCode::NotFound => Ok(None),
            Err(e) => Err(unreadable(e)),
        }
    }

    /// Whether `remote`, as a setting names one, is a remote's name and no
    /// address.
    pub fn names_a_remote(remote: &str) -> bool {
        git2::Remote::is_valid_name(remote)
    }

    /// The names of the repository's remotes. One with none shares its history
    /// with no other clone that it knows of.
    pub fn remotes(&self) -> SeamResult<Vec<String>> {
        let unreadable =
            |e: git2::Error| SeamError::unreadable(&local(), "the repository's remotes", words(&e));
        let remotes = self.git.remotes().map_err(unreadable)?;
        let mut names = Vec::new();
        for name in &remotes {
            names.extend(name.map_err(unreadable)?.map(String::from));
        }
        Ok(names)
    }

    /// The branch that `HEAD` names, also one with no commit yet; none where
    /// it names a commit.
    pub fn checked_out(&self) -> SeamResult<Option<Branch>> {
        let unreadable = |e: git2::Error| SeamError::unreadable(&local(), "HEAD", words(&e));
        let head = self.git.find_reference("HEAD").map_err(unreadable)?;
        let target = head.symbolic_target().map_err(unreadable)?;
        let branch = target.and_then(|name| name.strip_prefix("refs/heads/"));
        Ok(branch.map(Branch::new))
    }

    /// The address `remote.<remote>.url` names in the repository's git
    /// configuration, as written, no `insteadOf` applied: the first where it
    /// names several, which is the one that git fetches from, an empty one
    /// clearing those before it; none where it names no such remote
    /// (one-serving-process-answers-a-host).
    pub fn remote_url(&self, remote: &str) -> SeamResult<Option<String>> {
        let key = format!("remote.{remote}.url");
        let unreadable = |e: git2::Error| SeamError::unreadable(&local(), key.clone(), words(&e));
        let config = self.git.config().map_err(unreadable)?;
        let mut first: Option<String> = None;
        let mut urls = match config.multivar(&key, None) {
            Ok(urls) => urls,
            Err(e) if e.code() == ErrorCode::NotFound => return Ok(None),
            Err(e) => return Err(unreadable(e)),
        };
        while let Some(url) = urls.next() {
            let url = url.map_err(unreadable)?;
            if !url.has_value() {
                continue;
            }
            let url = String::from_utf8_lossy(url.value_bytes());
            match url.is_empty() {
                true => first = None,
                false => drop(first.get_or_insert_with(|| url.into_owned())),
            }
        }
        Ok(first)
    }

    /// The command that git runs in the repository to connect over SSH, as
    /// `core.sshCommand` names it; none where it names none.
    pub fn ssh_command(&self) -> SeamResult<Option<String>> {
        let key = "core.sshCommand";
        let unreadable = |e: git2::Error| SeamError::unreadable(&local(), key, words(&e));
        match self.git.config().map_err(unreadable)?.get_string(key) {
            Ok(command) => Ok(Some(command)),
            Err(e) if e.code() == ErrorCode::NotFound => Ok(None),
            Err(e) => Err(unreadable(e)),
        }
    }

    /// The tags `remote` holds matching `pattern`, each peeled to the
    /// revision it names.
    fn remote_tags(&self, remote: &str, pattern: &str) -> SeamResult<Vec<(String, Oid)>> {
        let what = format!("the tags of {remote}");
        let listed = self.shared.list(&self.path, remote, pattern, &what)?;
        let mut tags: Vec<(String, Oid)> = Vec::new();
        for (name, oid) in &listed {
            let Some(name) = name.strip_prefix("refs/tags/") else {
                continue;
            };
            let oid = Oid::from_str(oid).map_err(|e| {
                SeamError::unreadable(&Source::history(remote), what.clone(), words(&e))
            })?;
            match name.strip_suffix("^{}") {
                Some(name) => match tags.iter_mut().find(|(n, _)| n == name) {
                    Some(tag) => tag.1 = oid,
                    None => tags.push((name.to_string(), oid)),
                },
                None if !tags.iter().any(|(n, _)| n == name) => tags.push((name.to_string(), oid)),
                None => {}
            }
        }
        Ok(tags)
    }

    /// The revision the local tag `name` names, peeled, or none when the
    /// local history holds no such tag.
    pub(crate) fn tag_at(&self, name: &str) -> SeamResult<Option<Revision>> {
        let what = format!("the tag {name}");
        let unreadable = |e: git2::Error| SeamError::unreadable(&local(), what.clone(), words(&e));
        match self.git.revparse_single(&format!("refs/tags/{name}")) {
            Ok(object) => Ok(peeled(object)
                .map_err(unreadable)?
                .map(|oid| Revision::new(oid.to_string()))),
            Err(e) if e.code() == ErrorCode::NotFound => Ok(None),
            Err(e) => Err(unreadable(e)),
        }
    }

    /// A lightweight tag `name` at the landed revision in the local
    /// history, never forced over one already there
    /// (a-name-moves-only-from-the-digest-it-is-expected-at).
    pub(crate) fn make_tag(&self, name: &str, landed: &Landed) -> SeamResult<()> {
        let what = format!("the tag {name}");
        let commit = self.commit(landed.revision())?;
        self.git
            .tag_lightweight(name, commit.as_object(), false)
            .map(|_| ())
            .map_err(|e| SeamError::unreadable(&local(), what, words(&e)))
    }

    /// Removes the local tag `name`, made by a claim the shared history
    /// refused.
    pub(crate) fn drop_tag(&self, name: &str) -> SeamResult<()> {
        self.git
            .tag_delete(name)
            .map_err(|e| SeamError::unreadable(&local(), format!("the tag {name}"), words(&e)))
    }

    /// Pushes the local tag `name` to `remote` without force, as the
    /// shared history is reached (timber-keeps-no-credential).
    pub(crate) fn push_tag(&self, remote: &str, name: &str) -> SeamResult<PushedRef> {
        let what = format!("{remote}, pushing {name}");
        let tag = format!("refs/tags/{name}");
        self.shared.push(&self.path, remote, &tag, &tag, &what)
    }

    /// The revision the tag `name` names in `remote`'s history, peeled,
    /// or none when it holds no such tag.
    pub(crate) fn remote_tag(&self, remote: &str, name: &str) -> SeamResult<Option<Revision>> {
        let refname = format!("refs/tags/{name}");
        Ok(self
            .remote_tags(remote, &refname)?
            .into_iter()
            .find(|(n, _)| n == name)
            .map(|(_, oid)| Revision::new(oid.to_string())))
    }
}

/// The ref of the record of claimed versions that names each root the
/// repository published under, beside the version tags in the shared
/// history
/// (the-version-is-derived-and-claimed-before-anything-is-packed,
/// every-record-is-readable-with-no-timber-process-running).
pub const ROOT_REF: &str = "refs/timber/root";

/// The one file of each commit of [`ROOT_REF`]'s chain, naming its root.
const ROOT_FILE: &str = "root";

/// The record's roots as one read found them: the commit at the chain's
/// tip, none where nothing holds the ref, and each root from the first.
struct RootRecord {
    tip: Option<Oid>,
    roots: Vec<RepositoryName>,
}

impl History {
    /// The roots the record of claimed versions names, from the first,
    /// the last being where the repository's history is
    /// (the-version-is-derived-and-claimed-before-anything-is-packed,
    /// every-record-is-readable-with-no-timber-process-running). Where
    /// the landed branch names a remote, its [`ROOT_REF`] fetched into
    /// the repository's copy, which only moves forward: a remote holding
    /// less than the copy is unreadable naming the commits it lost, and
    /// one that cannot be reached is unreadable with git's words, never
    /// the copy alone. Where it names none, the repository's own ref; the
    /// empty list where neither holds it.
    pub fn roots(&self, landed: &Landed) -> SeamResult<Vec<RepositoryName>> {
        Ok(self.root_record(landed)?.roots)
    }

    /// The roots as [`History::roots`] last read them, from the repository's
    /// copy alone; empty where it holds none.
    pub(crate) fn roots_as_last_read(&self) -> SeamResult<Vec<RepositoryName>> {
        self.walk_roots(self.root_copy()?, &local())
    }

    /// `root`, lowercased, recorded after the record as read: a commit
    /// naming it on the chain's tip, pushed to the remote without force
    /// and the copy moved to it after, by the git command, so the host's
    /// own credential helper answers (timber-keeps-no-credential). A push
    /// refused is read again: done where the record's last root is now
    /// `root`, refused with git's words otherwise, and never retried
    /// (a-name-moves-only-from-the-digest-it-is-expected-at). With no
    /// remote, the own ref moved from the commit it was read at.
    pub fn record_root(&self, landed: &Landed, root: &RepositoryName) -> SeamResult<()> {
        let root = root.lowercased();
        let read = self.root_record(landed)?;
        let commit = self.root_commit(landed, &root, read.tip)?;
        let Some(remote) = self.remote(landed.branch())? else {
            return match self.move_root(commit, read.tip) {
                Ok(()) => Ok(()),
                Err(e) => self.recorded_after_all(landed, &root, local(), e.message().into()),
            };
        };
        match self.push_root(&remote, commit)? {
            PushedRef::Held => {
                // The remote holds it; the copy follows, and a copy moved
                // meanwhile is brought forward by the next read.
                let _ = self.move_root(commit, read.tip);
                Ok(())
            }
            PushedRef::Rejected(words) => {
                self.recorded_after_all(landed, &root, Source::history(&remote), words)
            }
        }
    }

    /// A write of `root` refused, for `words`, read again: done where the
    /// record's last root is now `root`, refused with the words otherwise.
    fn recorded_after_all(
        &self,
        landed: &Landed,
        root: &RepositoryName,
        source: Source,
        words: String,
    ) -> SeamResult<()> {
        let again = self.root_record(landed)?;
        if again.roots.last().map(RepositoryName::lowercased).as_ref() == Some(root) {
            return Ok(());
        }
        Err(SeamError::refused(&source, Why::Said, Some(words)))
    }

    /// The record as read now: the remote's where the landed branch names
    /// one, fetched into the copy, the repository's own ref otherwise.
    fn root_record(&self, landed: &Landed) -> SeamResult<RootRecord> {
        let copy = self.root_copy()?;
        let Some(remote) = self.remote(landed.branch())? else {
            return Ok(RootRecord {
                tip: copy,
                roots: self.walk_roots(copy, &local())?,
            });
        };
        let at = Source::history(&remote);
        let what = format!("the record of roots on {remote}");
        let listed = self
            .shared
            .list(&self.path, &remote, ROOT_REF, &what)?
            .into_iter()
            .find(|(name, _)| name == ROOT_REF)
            .map(|(_, oid)| Oid::from_str(&oid))
            .transpose()
            .map_err(|e| SeamError::unreadable(&at, what.clone(), words(&e)))?;
        let Some(theirs) = listed else {
            return match copy {
                None => Ok(RootRecord {
                    tip: None,
                    roots: Vec::new(),
                }),
                Some(copy) => Err(self.lost(&remote, copy, None)),
            };
        };
        self.shared.fetch(&self.path, &remote, ROOT_REF, &what)?;
        let unreadable = |e: git2::Error| SeamError::unreadable(&local(), ROOT_REF, words(&e));
        match copy {
            Some(copy) if copy == theirs => {}
            Some(copy) if self.descends(theirs, copy).map_err(unreadable)? => {
                self.move_root(theirs, Some(copy)).map_err(unreadable)?
            }
            Some(copy) => return Err(self.lost(&remote, copy, Some(theirs))),
            None => self.move_root(theirs, None).map_err(unreadable)?,
        }
        Ok(RootRecord {
            tip: Some(theirs),
            roots: self.walk_roots(Some(theirs), &at)?,
        })
    }

    /// The commit the repository's copy of [`ROOT_REF`] names, none where
    /// it holds no such ref.
    fn root_copy(&self) -> SeamResult<Option<Oid>> {
        match self.git.refname_to_id(ROOT_REF) {
            Ok(oid) => Ok(Some(oid)),
            Err(e) if e.code() == ErrorCode::NotFound => Ok(None),
            Err(e) => Err(SeamError::unreadable(&local(), ROOT_REF, words(&e))),
        }
    }

    /// The copy moved to `to` from `from`, or made where `from` is none,
    /// never over a ref moved meanwhile.
    fn move_root(&self, to: Oid, from: Option<Oid>) -> Result<(), git2::Error> {
        let message = "timber: the record of roots";
        match from {
            Some(from) => self
                .git
                .reference_matching(ROOT_REF, to, true, from, message)
                .map(|_| ()),
            None => self.git.reference(ROOT_REF, to, false, message).map(|_| ()),
        }
    }

    /// `remote` no longer holds what the copy read from it, the commits
    /// from `copy` that `theirs` does not reach.
    fn lost(&self, remote: &str, copy: Oid, theirs: Option<Oid>) -> SeamError {
        let mut lost = Vec::new();
        let walked = self.git.revwalk().and_then(|mut walk| {
            walk.push(copy)?;
            if let Some(theirs) = theirs {
                walk.hide(theirs)?;
            }
            walk.collect::<Result<Vec<Oid>, _>>()
        });
        match walked {
            Ok(oids) => lost.extend(oids.into_iter().rev().map(|o| o.to_string())),
            Err(_) => lost.push(copy.to_string()),
        }
        SeamError::unreadable(
            &Source::history(remote),
            format!(
                "the record of roots on {remote}, which no longer holds {}",
                lost.join(", ")
            ),
            Some(format!(
                "{remote}'s {ROOT_REF} does not descend from what this repository read"
            )),
        )
    }

    /// Each root the chain at `tip` names, from the first; unreadable
    /// naming the first commit with two parents, or naming no root, never
    /// answered in part.
    fn walk_roots(&self, tip: Option<Oid>, at: &Source) -> SeamResult<Vec<RepositoryName>> {
        let mut roots = Vec::new();
        let mut next = tip;
        while let Some(oid) = next {
            let what = format!("the record of roots at {oid}");
            let unreadable = |e: git2::Error| SeamError::unreadable(at, what.clone(), words(&e));
            let commit = self.git.find_commit(oid).map_err(unreadable)?;
            if commit.parent_count() > 1 {
                return Err(SeamError::unreadable(
                    at,
                    what,
                    Some(format!("{oid} has more than one parent")),
                ));
            }
            let named = commit
                .tree()
                .map_err(unreadable)?
                .get_name(ROOT_FILE)
                .and_then(|entry| entry.to_object(&self.git).ok())
                .and_then(|object| object.into_blob().ok())
                .and_then(|blob| root_named(blob.content()));
            let Some(root) = named else {
                return Err(SeamError::unreadable(
                    at,
                    what,
                    Some(format!("{oid} holds no {ROOT_FILE} naming a root")),
                ));
            };
            roots.push(root);
            next = commit.parent_ids().next();
        }
        roots.reverse();
        Ok(roots)
    }

    /// The commit naming `root` on `parent`.
    fn root_commit(
        &self,
        landed: &Landed,
        root: &RepositoryName,
        parent: Option<Oid>,
    ) -> SeamResult<Oid> {
        let what = format!("the record of roots, naming {root}");
        self.record_commit(landed, ROOT_FILE, &format!("{root}\n"), parent, &what)
    }

    /// A record's commit on `parent`, its tree the one file `file` holding
    /// `text` and its message the same, written by timber at the landed
    /// revision's time, so no index or working tree is touched and the
    /// clock is not read; unreadable naming `what` with git's words.
    fn record_commit(
        &self,
        landed: &Landed,
        file: &str,
        text: &str,
        parent: Option<Oid>,
        what: &str,
    ) -> SeamResult<Oid> {
        let unreadable = |e: git2::Error| SeamError::unreadable(&local(), what, words(&e));
        let blob = self.git.blob(text.as_bytes()).map_err(unreadable)?;
        let mut tree = self.git.treebuilder(None).map_err(unreadable)?;
        tree.insert(file, blob, 0o100644).map_err(unreadable)?;
        let tree = self
            .git
            .find_tree(tree.write().map_err(unreadable)?)
            .map_err(unreadable)?;
        let when = self.commit(landed.revision())?.committer().when();
        let timber =
            git2::Signature::new("timber", "timber@localhost", &when).map_err(unreadable)?;
        let parent = parent
            .map(|p| self.git.find_commit(p))
            .transpose()
            .map_err(unreadable)?;
        let parents: Vec<&git2::Commit<'_>> = parent.iter().collect();
        self.git
            .commit(None, &timber, &timber, text, &tree, &parents)
            .map_err(unreadable)
    }

    /// The record's next commit pushed to `remote` without force, as the
    /// shared history is reached (timber-keeps-no-credential).
    fn push_root(&self, remote: &str, commit: Oid) -> SeamResult<PushedRef> {
        self.push_record(remote, commit, ROOT_REF)
    }

    /// A record's commit pushed to `remote` as `to`, without force.
    fn push_record(&self, remote: &str, commit: Oid, to: &str) -> SeamResult<PushedRef> {
        let what = format!("{remote}, pushing {to}");
        self.shared
            .push(&self.path, remote, &commit.to_string(), to, &what)
    }
}

/// What every ref of the record of marks begins with, one ref for each
/// component, beside the version tags in the shared history
/// (each-version-carries-the-path-of-what-caused-it).
const MARK_REFS: &str = "refs/timber/mark/";

/// The one file of a mark's commit, holding the mark.
const MARK_FILE: &str = "mark";

/// The ref `component`'s mark is recorded at: each byte of its name but
/// an ASCII letter, a digit and `-` written `_` and two hex digits, so any
/// name makes a ref and no two names make one.
pub fn mark_ref(component: &ComponentName) -> String {
    let mut name = String::from(MARK_REFS);
    for byte in component.as_str().bytes() {
        if byte.is_ascii_alphanumeric() || byte == b'-' {
            name.push(char::from(byte));
        } else {
            name.push_str(&format!("_{byte:02x}"));
        }
    }
    name
}

impl History {
    /// `component`'s mark, as the history every publisher shares records
    /// it, or `fresh` recorded there now where it records none
    /// (each-version-carries-the-path-of-what-caused-it). It is read from
    /// the remote the landed branch names, and from the repository's own
    /// ref where it names none, and is recorded without force. A record
    /// refused is read once more: the mark another publish recorded first
    /// is the component's, and where there is still none the answer is
    /// refused with git's words.
    pub fn mark(
        &self,
        landed: &Landed,
        component: &ComponentName,
        fresh: &Mark,
    ) -> SeamResult<Mark> {
        let name = mark_ref(component);
        let remote = self.remote(landed.branch())?;
        if let Some(mark) = self.recorded_mark(remote.as_deref(), &name, component)? {
            return Ok(mark);
        }
        let what = format!("the mark of {component}");
        let commit = self.record_commit(landed, MARK_FILE, &format!("{fresh}\n"), None, &what)?;
        let (at, said) = match &remote {
            Some(remote) => match self.push_record(remote, commit, &name)? {
                PushedRef::Held => return Ok(fresh.clone()),
                PushedRef::Rejected(said) => (Source::history(remote), said),
            },
            None => match self.git.reference(&name, commit, false, &what) {
                Ok(_) => return Ok(fresh.clone()),
                Err(e) => (local(), e.message().to_string()),
            },
        };
        self.recorded_mark(remote.as_deref(), &name, component)?
            .ok_or_else(|| SeamError::refused(&at, Why::Said, Some(said)))
    }

    /// The mark the ref `name` records, of `remote` or, where there is
    /// none, of the repository itself; none where nothing holds the ref,
    /// and unreadable where what holds it holds no mark.
    fn recorded_mark(
        &self,
        remote: Option<&str>,
        name: &str,
        component: &ComponentName,
    ) -> SeamResult<Option<Mark>> {
        let what = format!("the mark of {component}");
        let at = remote.map_or_else(local, Source::history);
        let unreadable = |e: git2::Error| SeamError::unreadable(&at, what.clone(), words(&e));
        let held = match remote {
            Some(remote) => {
                let listed = self.shared.list(&self.path, remote, name, &what)?;
                let Some((_, oid)) = listed.into_iter().find(|(listed, _)| listed == name) else {
                    return Ok(None);
                };
                self.shared.fetch(&self.path, remote, name, &what)?;
                Oid::from_str(&oid).map_err(unreadable)?
            }
            None => match self.git.refname_to_id(name) {
                Ok(oid) => oid,
                Err(e) if e.code() == ErrorCode::NotFound => return Ok(None),
                Err(e) => return Err(unreadable(e)),
            },
        };
        let tree = self
            .git
            .find_commit(held)
            .and_then(|commit| commit.tree())
            .map_err(unreadable)?;
        let text = tree
            .get_name(MARK_FILE)
            .and_then(|entry| entry.to_object(&self.git).ok())
            .and_then(|object| object.into_blob().ok())
            .and_then(|blob| String::from_utf8(blob.content().to_vec()).ok());
        match text.as_deref().map(|text| Mark::parse(text.trim_end())) {
            Some(Ok(mark)) => Ok(Some(mark)),
            Some(Err(bad)) => Err(SeamError::unreadable(&at, what, Some(bad.to_string()))),
            None => Err(SeamError::unreadable(
                &at,
                what,
                Some(format!("{held} holds no {MARK_FILE}")),
            )),
        }
    }
}

/// The root a commit's [`ROOT_FILE`] names: `<owner>/<name>` and a
/// newline, neither empty; `None` for anything else.
fn root_named(bytes: &[u8]) -> Option<RepositoryName> {
    let text = std::str::from_utf8(bytes).ok()?.strip_suffix('\n')?;
    let (owner, name) = text.split_once('/')?;
    if owner.is_empty() || name.is_empty() || name.contains('/') {
        return None;
    }
    Some(RepositoryName {
        owner: owner.into(),
        name: name.into(),
    })
}

/// The commit a tag's object names, through any annotated tags; none
/// when it names a tree or a file.
fn peeled(mut object: Object<'_>) -> Result<Option<Oid>, git2::Error> {
    loop {
        match object.kind() {
            Some(ObjectType::Commit) => return Ok(Some(object.id())),
            Some(ObjectType::Tag) => {
                object = object
                    .into_tag()
                    .map_err(|_| git2::Error::from_str("a tag that is not a tag"))?
                    .target()?
            }
            _ => return Ok(None),
        }
    }
}

impl History {
    /// The commit the local branch `branch` names, by its full id; absent
    /// when the repository holds no such branch.
    pub fn head(&self, branch: &Branch) -> SeamResult<Revision> {
        let what = format!("branch {branch}");
        match self
            .git
            .find_branch(branch.as_str(), git2::BranchType::Local)
        {
            Ok(found) => found
                .get()
                .peel_to_commit()
                .map(|c| Revision::new(c.id().to_string()))
                .map_err(|e| SeamError::unreadable(&local(), what, words(&e))),
            Err(e) if e.code() == ErrorCode::NotFound => Err(SeamError::absent(&local(), what)),
            Err(e) => Err(SeamError::unreadable(&local(), what, words(&e))),
        }
    }

    /// The newest revision of the local branch `branch` that the
    /// checkout's head descends from, their common ancestor, by its full
    /// id; absent naming the branch when the repository holds no such
    /// branch or the two share no history.
    pub fn base(&self, branch: &Branch) -> SeamResult<Revision> {
        let tip = self.head(branch)?;
        let what = format!("a revision of branch {branch} that HEAD descends from");
        let unreadable = |e: git2::Error| SeamError::unreadable(&local(), what.clone(), words(&e));
        let head = self
            .git
            .head()
            .and_then(|h| h.peel_to_commit())
            .map_err(unreadable)?;
        let tip = Oid::from_str(tip.as_str()).map_err(unreadable)?;
        match self.git.merge_base(head.id(), tip) {
            Ok(base) => Ok(Revision::new(base.to_string())),
            Err(e) if e.code() == ErrorCode::NotFound => Err(SeamError::absent(&local(), what)),
            Err(e) => Err(unreadable(e)),
        }
    }

    /// The commit `text` names, a full or short id, a branch, a tag or
    /// any revision git reads, by its full id, so every act records the
    /// revision it acted on (every-act-resolves-a-name-to-a-digest-first);
    /// absent with git's words when it names no commit.
    pub fn resolve(&self, text: &str) -> SeamResult<Revision> {
        let absent = |e: git2::Error| {
            SeamError::absent(&local(), format!("commit named {text}: {}", e.message()))
        };
        let object = match self.git.revparse_single(text) {
            Ok(object) => object,
            Err(e)
                if matches!(
                    e.code(),
                    ErrorCode::NotFound | ErrorCode::Ambiguous | ErrorCode::InvalidSpec
                ) =>
            {
                return Err(absent(e));
            }
            Err(e) => {
                return Err(SeamError::unreadable(
                    &local(),
                    format!("the revision {text}"),
                    words(&e),
                ))
            }
        };
        object
            .peel_to_commit()
            .map(|c| Revision::new(c.id().to_string()))
            .map_err(absent)
    }

    /// The remote of the repository at `at`, `origin` or else its one remote,
    /// with the default branch that git's own copy of that remote names, where
    /// it is another than `branch` and the repository holds `branch` too. Read
    /// by the git library, with no request; none where there is no such remote,
    /// where the copy names no default branch, and where any of it cannot be
    /// read.
    pub fn default_beside(at: &Path, branch: &Branch) -> Option<(String, Branch)> {
        let git = Repository::open(at).ok()?;
        let listed = git.remotes().ok()?;
        let remotes: Vec<&str> = listed.iter().flatten().flatten().collect();
        let remote = match remotes.as_slice() {
            named if named.contains(&"origin") => "origin",
            [one] => one,
            _ => return None,
        };
        let copy = format!("refs/remotes/{remote}/");
        let head = git.find_reference(&format!("{copy}HEAD")).ok()?;
        let default = Branch::new(head.symbolic_target().ok()??.strip_prefix(&copy)?);
        let holds = |space: &str| git.find_reference(&format!("{space}{branch}")).is_ok();
        let beside = default != *branch && (holds(&copy) || holds("refs/heads/"));
        beside.then(|| (remote.to_string(), default))
    }

    /// The branches that stand beside the repository at `at`, its own and those
    /// that git's copies of its remotes hold, each once, in their order. Read by
    /// the git library, with no request; those that cannot be read left out.
    pub fn branches_of(at: &Path) -> Vec<Branch> {
        let named = |git: &Repository| -> Result<Vec<Branch>, git2::Error> {
            let mut names = Vec::new();
            for branch in git.branches(None)? {
                let (branch, kind) = branch?;
                let Ok(Some(name)) = branch.name() else {
                    continue;
                };
                let name = match kind {
                    git2::BranchType::Local => name,
                    git2::BranchType::Remote => name.split_once('/').map_or(name, |(_, name)| name),
                };
                names.push(name.to_string());
            }
            names.sort();
            names.dedup();
            Ok(names.into_iter().map(Branch::new).collect())
        };
        let read = Repository::open(at).and_then(|git| named(&git));
        read.unwrap_or_default()
    }

    /// The root of the working tree that holds the folder `at`, absolute,
    /// found by the git library with no history opened; absent where the
    /// repository there is bare, and unreadable naming `at` with git's
    /// words where there is none.
    pub fn working_tree_of(at: &Path) -> SeamResult<PathBuf> {
        let git = Repository::discover(at).map_err(|e| {
            let what = format!("the repository that holds {}", at.display());
            SeamError::unreadable(&local(), what, words(&e))
        })?;
        let dir = git.workdir().ok_or_else(|| {
            SeamError::absent(&local(), format!("working tree at {}", at.display()))
        })?;
        Ok(dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf()))
    }

    /// The root of the working tree this history was opened at, absolute;
    /// none for a bare repository.
    pub fn workdir(&self) -> Option<PathBuf> {
        let dir = self.git.workdir()?;
        Some(dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf()))
    }

    /// The repository's common git directory, which every worktree of it
    /// on the host shares and no push carries
    /// (every-record-is-readable-with-no-timber-process-running).
    pub fn common_dir(&self) -> PathBuf {
        let dir = self.git.commondir();
        dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf())
    }

    /// The git directory of the worktree this history was opened at, its
    /// own and no other worktree's, which no push carries
    /// (every-record-is-readable-with-no-timber-process-running): the
    /// common directory for the main worktree, and the one git keeps for
    /// a linked worktree under it.
    pub fn git_dir(&self) -> PathBuf {
        let dir = self.git.path();
        dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf())
    }
}
