//! What a landing commit says of its landing: whether a commit is one of
//! sluice's landing commits, and the revision its `Sluice-Judged-At`
//! trailer names as the one whose gate judged it
//! (timber-reads-each-landing-from-its-landing-commit-alone,
//! the-policy-is-read-from-a-landed-revision). sluice writes both
//! trailers and git reads them, by its own trailer rules; nothing here
//! runs git.

use timber_seams::Revision;

/// The trailer that names the submission a landing commit landed.
pub(super) const SUBMISSION: &str = "Sluice-Submission";

/// The trailer that names the revision whose gate judged the landing, by
/// its full commit id.
pub(super) const JUDGED_AT: &str = "Sluice-Judged-At";

/// The fields of a commit's parts, each ended by a NUL but the last, as
/// `git log --format` takes them: its parents, and the values of each
/// trailer, one to a line.
pub(super) fn format() -> String {
    format!(
        "--format=%P%x00%(trailers:key={SUBMISSION},valueonly,unfold)%x00\
         %(trailers:key={JUDGED_AT},valueonly,unfold)"
    )
}

/// The arguments that have `git log` leave out most commits that are no
/// landing: those of other than two parents, and those whose message holds
/// no word of the trailer. What it gives is still read as a landing or not.
pub(super) const MAY_BE_LANDINGS: [&str; 5] = [
    "--min-parents=2",
    "--max-parents=2",
    "--fixed-strings",
    "--regexp-ignore-case",
    "--grep=Sluice-Submission",
];

/// [`format`] for each commit of a line, each started by a record
/// separator and its id.
pub(super) fn line_format() -> String {
    format().replacen("--format=", "--format=%x1e%H%x00", 1)
}

/// A commit of a branch's first-parent line, by its parents and the
/// values its message gives each of the two trailers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Commit {
    pub id: String,
    pub parents: Vec<String>,
    pub submissions: Vec<String>,
    pub judged_at: Vec<String>,
}

/// A value of `Sluice-Judged-At` as git resolved it against the commit
/// that names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Named {
    /// A commit on the first-parent line below the commit.
    OnTheLine(String),
    /// A commit the repository holds off that line.
    OffTheLine(String),
    /// A value that is the full id of no commit the repository holds.
    NotHeld(String),
}

impl Named {
    fn value(&self) -> &str {
        match self {
            Named::OnTheLine(value) | Named::OffTheLine(value) | Named::NotHeld(value) => value,
        }
    }
}

/// Whether a commit landed, and with a yes the revision whose gate judged
/// it, or none where it names none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Read {
    NotLanded,
    Landed(Option<Revision>),
}

impl Commit {
    /// The commit `id` from what git printed of it for [`format`].
    pub fn of(id: &str, printed: &str) -> Commit {
        let mut fields = printed
            .strip_suffix('\n')
            .unwrap_or(printed)
            .splitn(3, '\0');
        let mut next = || fields.next().unwrap_or_default();
        let parents = next().split_whitespace().map(str::to_string).collect();
        let mut values = || -> Vec<String> { next().lines().map(|v| v.trim().into()).collect() };
        Commit {
            id: id.into(),
            parents,
            submissions: values(),
            judged_at: values(),
        }
    }

    /// The commits of a line, the newest first, from what git printed of
    /// them for [`line_format`].
    pub fn line(printed: &str) -> Vec<Commit> {
        printed
            .split('\x1e')
            .filter_map(|commit| commit.split_once('\0'))
            .map(|(id, rest)| Commit::of(id, rest))
            .collect()
    }

    /// Whether the commit is one of sluice's landing commits: it has two
    /// parents, and a `Sluice-Submission` trailer that names a submission
    /// (a-landing-writes-one-commit-per-entry-naming-its-work-and-its-verdict).
    pub fn is_a_landing(&self) -> bool {
        self.parents.len() == 2 && self.submissions.iter().any(|s| !s.is_empty())
    }

    /// The commit read as a landing, `named` being its `Sluice-Judged-At`
    /// values as git resolved them, which only a landing commit's are read
    /// for. Unreadable, in the words answered, naming the commit and the
    /// trailer, where two values differ, where one is no commit the
    /// repository holds, and where one is off the commit's first-parent
    /// line: a landing is never read under its own revision in place of a
    /// judging revision that cannot be read
    /// (absent-refused-and-unreadable-are-three-answers).
    pub fn read(&self, named: &[Named]) -> Result<Read, String> {
        if !self.is_a_landing() {
            return Ok(Read::NotLanded);
        }
        let Some(first) = named.first() else {
            return Ok(Read::Landed(None));
        };
        let id = &self.id;
        if let Some(other) = named.iter().find(|n| n.value() != first.value()) {
            return Err(format!(
                "{id} names two revisions in {JUDGED_AT}: {} and {}",
                first.value(),
                other.value()
            ));
        }
        match first {
            Named::OnTheLine(at) => Ok(Read::Landed(Some(Revision::new(at)))),
            Named::OffTheLine(at) => Err(format!(
                "{id} names {at} in {JUDGED_AT}, which is off the commit's first-parent line"
            )),
            Named::NotHeld(at) => Err(format!(
                "{id} names \"{at}\" in {JUDGED_AT}, which is no commit the repository holds"
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "ba5e";

    /// A landing commit `1a2d` over [`BASE`], of the submission 12.
    fn landing() -> Commit {
        Commit {
            id: "1a2d".into(),
            parents: vec![BASE.into(), "e47a".into()],
            submissions: vec!["12".into()],
            judged_at: vec![],
        }
    }

    /// The words `named` makes unreadable, each naming the commit, the
    /// trailer and `says`.
    fn unreadable(named: &[Named], says: &[&str]) {
        let words = landing().read(named).unwrap_err();
        for part in ["1a2d", JUDGED_AT].iter().chain(says) {
            assert!(words.contains(part), "{words:?} does not say {part:?}");
        }
    }

    #[test]
    fn a_commit_of_one_parent_or_three_is_no_landing() {
        for parents in [vec![], vec![BASE], vec![BASE, "e47a", "f00d"]] {
            let commit = Commit {
                parents: parents.into_iter().map(str::to_string).collect(),
                ..landing()
            };
            let named = [Named::NotHeld("beef".into())];
            assert_eq!(commit.read(&named), Ok(Read::NotLanded), "{commit:?}");
        }
    }

    #[test]
    fn a_merge_that_names_no_submission_is_no_landing() {
        for submissions in [vec![], vec![String::new()]] {
            let commit = Commit {
                submissions,
                ..landing()
            };
            assert_eq!(commit.read(&[]), Ok(Read::NotLanded), "{commit:?}");
        }
    }

    #[test]
    fn a_landing_that_names_no_judging_revision_names_none() {
        assert_eq!(landing().read(&[]), Ok(Read::Landed(None)));
    }

    #[test]
    fn a_revision_on_the_line_is_the_judging_revision_named_once_or_twice() {
        let on = || Named::OnTheLine(BASE.into());
        let judged = Ok(Read::Landed(Some(Revision::new(BASE))));
        assert_eq!(landing().read(&[on()]), judged);
        assert_eq!(landing().read(&[on(), on()]), judged);
    }

    #[test]
    fn two_revisions_that_differ_are_unreadable() {
        unreadable(
            &[
                Named::OnTheLine(BASE.into()),
                Named::OnTheLine("ba5e0".into()),
            ],
            &["two revisions", BASE, "ba5e0"],
        );
    }

    #[test]
    fn a_revision_off_the_line_is_unreadable() {
        unreadable(
            &[Named::OffTheLine("e47a".into())],
            &["e47a", "off the commit's first-parent line"],
        );
    }

    #[test]
    fn a_revision_not_held_is_unreadable() {
        for value in ["beef", ""] {
            unreadable(
                &[Named::NotHeld(value.into())],
                &[&format!("\"{value}\""), "no commit the repository holds"],
            );
        }
    }

    #[test]
    fn a_lines_commits_are_read_newest_first() {
        let line = Commit::line("\x1ec2\x00b1 e2\x00\n\x00\n\n\x1eb1\x00a0 e1\x0012\n\x00ba5e\n\n");
        let commit = |id: &str, parents: [&str; 2], submission: &str, judged_at: &str| Commit {
            id: id.into(),
            parents: parents.map(str::to_string).to_vec(),
            submissions: vec![submission.into()],
            judged_at: vec![judged_at.into()],
        };
        assert_eq!(
            line,
            [
                commit("c2", ["b1", "e2"], "", ""),
                commit("b1", ["a0", "e1"], "12", "ba5e"),
            ]
        );
        // The merge that names no submission is passed over.
        let newest = line.iter().find(|commit| commit.is_a_landing());
        assert_eq!(newest.map(|commit| commit.id.as_str()), Some("b1"));
        assert_eq!(Commit::line(""), []);
    }

    #[test]
    fn a_commits_parts_are_read_as_git_prints_them() {
        assert_eq!(
            Commit::of("1a2d", "ba5e e47a\x0012\n\x00ba5e\nf00d\n\n"),
            Commit {
                judged_at: vec!["ba5e".into(), "f00d".into()],
                ..landing()
            }
        );
        assert_eq!(Commit::of("1a2d", "ba5e e47a\x0012\n\x00\n"), landing());
        // A trailer with no value names nothing, and is there.
        assert_eq!(
            Commit::of("1a2d", "ba5e e47a\x0012\n\x00\n\n").judged_at,
            [""]
        );
    }
}
