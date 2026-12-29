//! What a landing commit says of its landing: whether a commit is one of
//! sluice's landing commits, the revision its `Sluice-Judged-At`
//! trailer names as the one whose gate judged it, and the signed results
//! that its `Sluice-Signed-Result` trailers name
//! (timber-reads-each-landing-from-its-landing-commit-alone,
//! the-policy-is-read-from-a-landed-revision). sluice writes the
//! trailers and git reads them, by its own trailer rules; nothing here
//! runs git.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use timber_seams::{
    Check, Digest, LandedResult, LandedResults, RecentLanding, Revision, UnreadLine,
};
use timber_verify::run::files::is_sha256;

/// The trailer that names the submission a landing commit landed.
pub(super) const SUBMISSION: &str = "Sluice-Submission";

/// The trailer that names the revision whose gate judged the landing, by
/// its full commit id.
pub(super) const JUDGED_AT: &str = "Sluice-Judged-At";

/// The trailer that names, once for each, a signed result of a required
/// check that makes files, as `<check>@<system> sha256:<hex>`; or, alone,
/// [`NO_RESULT`] or [`LATER_ENTRY`].
pub(super) const SIGNED_RESULT: &str = "Sluice-Signed-Result";

/// The one value of [`SIGNED_RESULT`] that says that no required check
/// makes files.
const NO_RESULT: &str = "none";

/// The one value of [`SIGNED_RESULT`] that says that the landing is an entry
/// before the last of its push, and that the last names the results.
const LATER_ENTRY: &str = "later-entry";

/// The fields of a commit's parts, each ended by a NUL but the last, as
/// `git log --format` takes them: its parents, and the values of each
/// trailer, one to a line.
pub(super) fn format() -> String {
    format!(
        "--format=%P%x00%(trailers:key={SUBMISSION},valueonly,unfold)%x00\
         %(trailers:key={JUDGED_AT},valueonly,unfold)%x00\
         %(trailers:key={SIGNED_RESULT},valueonly,unfold)"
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
/// separator, its id and its committer date.
pub(super) fn line_format() -> String {
    format().replacen("--format=", "--format=%x1e%H%x00%ct%x00", 1)
}

/// A commit by its parents and the values its message gives each of the
/// three trailers, and its committer date in seconds since the Unix epoch,
/// none where it was read alone or git gives no such date.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Commit {
    pub id: String,
    pub at: Option<u64>,
    pub parents: Vec<String>,
    pub submissions: Vec<String>,
    pub judged_at: Vec<String>,
    pub signed_results: Vec<String>,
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
            .splitn(4, '\0');
        let mut next = || fields.next().unwrap_or_default();
        let parents = next().split_whitespace().map(str::to_string).collect();
        let mut values = || -> Vec<String> { next().lines().map(|v| v.trim().into()).collect() };
        Commit {
            id: id.into(),
            at: None,
            parents,
            submissions: values(),
            judged_at: values(),
            signed_results: values(),
        }
    }

    /// The commits of a line, the newest first, from what git printed of
    /// them for [`line_format`].
    pub fn line(printed: &str) -> Vec<Commit> {
        printed
            .split('\x1e')
            .filter_map(|commit| {
                let (id, rest) = commit.split_once('\0')?;
                let (at, rest) = rest.split_once('\0')?;
                Some(Commit {
                    at: at.parse().ok(),
                    ..Commit::of(id, rest)
                })
            })
            .collect()
    }

    /// Whether the commit is one of sluice's landing commits: it has two
    /// parents, and a `Sluice-Submission` trailer that names a submission
    /// (a-landing-writes-one-commit-per-entry-naming-its-work-and-its-verdict).
    pub fn is_a_landing(&self) -> bool {
        self.parents.len() == 2 && self.submissions.iter().any(|s| !s.is_empty())
    }

    /// Whether the commit is a landing that says anything of signed results,
    /// `none` among it: another commit's author writes its message, so its
    /// lines count for nothing.
    fn says_its_results(&self) -> bool {
        self.is_a_landing() && !self.signed_results.is_empty()
    }

    /// What a landing commit says of its signed results: those that it names,
    /// in its order, none where it says that there is none, or that a later
    /// landing of its push names them, which it does not say by its id;
    /// `None` where it has no line of them, or is no landing. Or why its
    /// lines are in no form of sluice's, naming the line: never read as a
    /// landing that names no result
    /// (absent-refused-and-unreadable-are-three-answers). Where `of` is
    /// given, a line of any other check is not read, whatever its form.
    pub fn results(&self, of: Option<&BTreeSet<Check>>) -> Option<Result<LandedResults, String>> {
        self.says_its_results().then(|| self.named_results(of))
    }

    fn named_results(&self, of: Option<&BTreeSet<Check>>) -> Result<LandedResults, String> {
        let lines = &self.signed_results;
        if lines == &[NO_RESULT] {
            return Ok(LandedResults::Named(Vec::new()));
        }
        if self.is_before_the_last() {
            return Ok(LandedResults::LaterEntry { later: None });
        }
        // Each is said of the whole landing, so it is held to stand alone
        // whichever checks are asked about.
        if let Some(alone) = [NO_RESULT, LATER_ENTRY]
            .into_iter()
            .find(|word| lines.iter().any(|line| line == word))
        {
            return Err(format!(
                "it says \"{alone}\" beside another {SIGNED_RESULT}"
            ));
        }
        let mut named: Vec<LandedResult> = Vec::new();
        for line in lines {
            if of.is_some_and(|of| !is_of(line, of)) {
                continue;
            }
            let result = result_of(line).ok_or_else(|| {
                format!(
                    "its line \"{line}\" is not <check>@<system> sha256:<64 lowercase hex digits>"
                )
            })?;
            if named
                .iter()
                .any(|n| (&n.check, &n.system) == (&result.check, &result.system))
            {
                return Err(format!(
                    "two of its lines name {}@{}",
                    result.check, result.system
                ));
            }
            named.push(result);
        }
        Ok(if named.is_empty() {
            LandedResults::OfOthers
        } else {
            LandedResults::Named(named)
        })
    }

    /// What each of the commit's lines says on its own: the results named, in
    /// its order, and the lines that cannot be read. Neither where its one
    /// line says that it names none.
    pub fn each_line(&self) -> (Vec<LandedResult>, Vec<UnreadLine>) {
        let (mut named, mut unread) = (Vec::new(), Vec::new());
        let lines = &self.signed_results;
        if !self.is_a_landing() || lines == &[NO_RESULT] || self.is_before_the_last() {
            return (named, unread);
        }
        for line in lines {
            match result_of(line) {
                Some(result) => named.push(result),
                None => unread.push(UnreadLine {
                    line: line.clone(),
                    unknown_form: !is_plainly_broken(line),
                }),
            }
        }
        (named, unread)
    }

    /// Whether the commit says that it is an entry before the last of its
    /// push.
    fn is_before_the_last(&self) -> bool {
        self.signed_results == [LATER_ENTRY]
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

/// Whether `line`, a value of [`SIGNED_RESULT`] in any form, is of one of
/// `checks`: its first word is the check, with or without a system.
fn is_of(line: &str, checks: &BTreeSet<Check>) -> bool {
    let name = line.split_whitespace().next().unwrap_or_default();
    let check = name.rsplit_once('@').map_or(name, |(check, _)| check);
    [name, check]
        .iter()
        .any(|check| checks.contains(&Check::new(*check)))
}

/// The result that `line`, a value of [`SIGNED_RESULT`], names; none where
/// it is in another form.
fn result_of(line: &str) -> Option<LandedResult> {
    let (name, digest) = line.split_once(' ')?;
    // A check's name may hold an `@`, and a system's holds none.
    let (check, system) = name.rsplit_once('@')?;
    let hex = digest.strip_prefix("sha256:")?;
    if check.is_empty() || system.is_empty() || !is_sha256(hex) {
        return None;
    }
    Some(LandedResult {
        check: Check::new(check),
        system: system.into(),
        digest: Digest::parse(digest).ok()?,
    })
}

/// Whether `line`, a value of [`SIGNED_RESULT`] that names no result, is one
/// of the forms known here with a part missing or wrong: nothing at all, a
/// word that stands alone beside another line, a `<check>@<system>` with no
/// hash, or a name and a `sha256:` hash of which one is not whole. Any other
/// line, as one with another word, another hash, a further part or other white
/// space between a whole name and a whole hash, has a form that a newer
/// sluice may write.
fn is_plainly_broken(line: &str) -> bool {
    let parts: Vec<&str> = line.split_whitespace().collect();
    match parts[..] {
        [] | [NO_RESULT] | [LATER_ENTRY] => true,
        [name] => name.contains('@'),
        // Both whole, and not read as they stand: the form is another.
        [name, hash] => {
            hash.starts_with("sha256:") && result_of(&format!("{name} {hash}")).is_none()
        }
        _ => false,
    }
}

/// The newest landing of `line`, a first-parent line newest first, that
/// says anything of signed results; none where none does.
pub(super) fn newest_with_results(line: &[Commit]) -> Option<Revision> {
    line.iter()
        .find(|commit| commit.says_its_results())
        .map(|commit| Revision::new(&commit.id))
}

/// The landings among `commits`, in whatever order, that are dated after
/// `since` and name signed results, or have a line of them that cannot be
/// read, the newest first; one that says `none`, that a later landing names
/// them, or nothing is left out. Each line counts on its own, so one that
/// cannot be read leaves the results of the others. One with no date may be
/// after `since`, so it is answered, after every other. `own` holds the
/// commits of the first-parent line of the branch asked about.
pub(super) fn recent(commits: &[Commit], own: &BTreeSet<String>, since: u64) -> Vec<RecentLanding> {
    let mut recent = Vec::new();
    for commit in commits {
        if commit.at.is_some_and(|at| at <= since) {
            continue;
        }
        let (results, unread) = commit.each_line();
        if results.is_empty() && unread.is_empty() {
            continue;
        }
        recent.push(RecentLanding {
            revision: Revision::new(&commit.id),
            at: commit.at,
            of_branch: own.contains(&commit.id),
            results,
            unread,
        });
    }
    // One with no date is less than any that has one.
    recent.sort_by_key(|landing| Reverse(landing.at));
    recent
}

/// The last landing of the push that landed `entry`, where `above`, the
/// commits of a branch's first-parent line above it, the oldest first, holds
/// it: the first that names the push's results or says that there are none.
/// None where the line does not stand on `entry`, or where another commit
/// comes before such a landing, since one push lands its entries in a row.
pub(super) fn last_of_its_push(entry: &str, above: &[Commit]) -> Option<Revision> {
    let mut below = entry;
    for commit in above {
        let on_it = commit.parents.first().is_some_and(|first| first == below);
        if !on_it || !commit.says_its_results() {
            return None;
        }
        if !commit.is_before_the_last() {
            return Some(Revision::new(&commit.id));
        }
        below = &commit.id;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "ba5e";

    /// A landing commit `1a2d` over [`BASE`], of the submission 12.
    fn landing() -> Commit {
        Commit {
            id: "1a2d".into(),
            at: None,
            parents: vec![BASE.into(), "e47a".into()],
            submissions: vec!["12".into()],
            judged_at: vec![],
            signed_results: vec![],
        }
    }

    /// The landing commit `id` with `lines` as its signed results.
    fn with(id: &str, lines: &[&str]) -> Commit {
        Commit {
            id: id.into(),
            signed_results: lines.iter().map(|l| l.to_string()).collect(),
            ..landing()
        }
    }

    fn named(check: &str, system: &str, hex: &str) -> LandedResult {
        LandedResult {
            check: Check::new(check),
            system: system.into(),
            digest: Digest::parse(&format!("sha256:{hex}")).unwrap(),
        }
    }

    #[test]
    fn a_landings_lines_name_its_results_in_their_order() {
        let (a, b) = ("a1".repeat(32), "b2".repeat(32));
        let lines = [
            format!("@acme/cli:build@linux-x64 sha256:{b}"),
            format!("cli:build@darwin-arm64 sha256:{a}"),
            format!("cli:build@linux-x64 sha256:{a}"),
        ];
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        assert_eq!(
            with("1a2d", &lines).results(None),
            Some(Ok(LandedResults::Named(vec![
                named("@acme/cli:build", "linux-x64", &b),
                named("cli:build", "darwin-arm64", &a),
                named("cli:build", "linux-x64", &a),
            ])))
        );
    }

    #[test]
    fn none_alone_names_no_result_and_no_line_says_nothing() {
        let none = Some(Ok(LandedResults::Named(vec![])));
        assert_eq!(with("1a2d", &["none"]).results(None), none);
        // It is what the landing says of every check.
        let of = checks(&["cli:build"]);
        assert_eq!(with("1a2d", &["none"]).results(Some(&of)), none);
        assert_eq!(with("1a2d", &[]).results(None), None);
    }

    #[test]
    fn a_line_in_another_form_is_unreadable_naming_it() {
        let hex = "a1".repeat(32);
        for line in [
            String::new(),
            "cli:build@linux-x64".into(),
            "cli:build@linux-x64 sha256:".into(),
            format!("cli:build sha256:{hex}"),
            format!("@linux-x64 sha256:{hex}"),
            format!("cli:build@ sha256:{hex}"),
            format!("cli:build@linux-x64 {hex}"),
            format!("cli:build@linux-x64 sha256:{}", &hex[1..]),
            format!("cli:build@linux-x64 sha256:{}", hex.to_uppercase()),
            format!("cli:build@linux-x64  sha256:{hex}"),
            format!("cli:build@linux-x64 sha256:{hex} again"),
        ] {
            let why = with("1a2d", &[&line]).results(None).unwrap().unwrap_err();
            assert!(why.contains(&format!("\"{line}\"")), "{line:?}: {why}");
        }
    }

    #[test]
    fn one_check_twice_and_none_beside_a_result_are_unreadable() {
        let line = |digit: &str| format!("cli:build@linux-x64 sha256:{}", digit.repeat(64));
        let twice = with("1a2d", &[&line("a"), &line("b")]).results(None);
        assert!(twice.unwrap().unwrap_err().contains("cli:build@linux-x64"));
        for lines in [["none", &line("a")], [&line("a"), "none"], ["none", "none"]] {
            let why = with("1a2d", &lines).results(None).unwrap().unwrap_err();
            assert!(why.contains("\"none\" beside another"), "{why}");
        }
    }

    fn checks(named: &[&str]) -> BTreeSet<Check> {
        named.iter().map(|check| Check::new(*check)).collect()
    }

    #[test]
    fn a_line_of_a_check_not_asked_about_is_not_read() {
        let hex = "a1".repeat(32);
        let ours = format!("cli:build@linux-x64 sha256:{hex}");
        let site = format!("site:build@linux-x64 sha256:{hex}");
        let of = checks(&["cli:build"]);
        for others in [
            vec![site.as_str()],
            vec![site.as_str(), site.as_str()],
            vec!["site:build@linux-x64 sha256:c0ffee"],
            vec!["site:build"],
            vec![""],
        ] {
            let mut lines = vec![ours.as_str()];
            lines.extend(&others);
            let read = with("1a2d", &lines).results(Some(&of));
            let named = LandedResults::Named(vec![named("cli:build", "linux-x64", &hex)]);
            assert_eq!(read, Some(Ok(named)), "{others:?}");
            let read = with("1a2d", &others).results(Some(&of));
            assert_eq!(read, Some(Ok(LandedResults::OfOthers)), "{others:?}");
        }
    }

    #[test]
    fn a_line_of_a_check_asked_about_is_held_to_its_form() {
        let hex = "a1".repeat(32);
        let ours = format!("@acme/cli:build@linux-x64 sha256:{hex}");
        let of = checks(&["@acme/cli:build"]);
        for lines in [
            vec!["@acme/cli:build@linux-x64 sha256:c0ffee"],
            vec!["@acme/cli:build"],
            vec![ours.as_str(), ours.as_str()],
            vec![ours.as_str(), "none"],
            vec!["site:build", "none"],
        ] {
            let read = with("1a2d", &lines).results(Some(&of));
            assert!(matches!(read, Some(Err(_))), "{lines:?}: {read:?}");
        }
    }

    #[test]
    fn later_entry_alone_says_that_a_later_landing_holds_the_results() {
        let later = Some(Ok(LandedResults::LaterEntry { later: None }));
        let of = checks(&["cli:build"]);
        for of in [None, Some(&of)] {
            assert_eq!(with("1a2d", &[LATER_ENTRY]).results(of), later);
        }
        let line = format!("cli:build@linux-x64 sha256:{}", "a1".repeat(32));
        for lines in [
            [LATER_ENTRY, line.as_str()],
            [line.as_str(), LATER_ENTRY],
            [LATER_ENTRY, LATER_ENTRY],
            [LATER_ENTRY, "none"],
        ] {
            let why = with("1a2d", &lines)
                .results(Some(&of))
                .unwrap()
                .unwrap_err();
            assert!(why.contains("beside another"), "{why}");
        }
    }

    /// `landing` as the commit whose first parent is `below`.
    fn over(below: &str, landing: Commit) -> Commit {
        Commit {
            parents: vec![below.into(), "e47a".into()],
            ..landing
        }
    }

    #[test]
    fn the_last_of_a_push_is_the_first_above_that_says_what_the_results_are() {
        let result = format!("cli:build@linux-x64 sha256:{}", "a1".repeat(32));
        for says in ["none", result.as_str()] {
            let above = [
                over("a1", with("b2", &[LATER_ENTRY])),
                over("b2", with("c3", &[says])),
                over("c3", with("d4", &[&result])),
            ];
            assert_eq!(last_of_its_push("a1", &above), Some(Revision::new("c3")));
        }
    }

    #[test]
    fn a_push_whose_last_landing_is_not_there_names_none() {
        let result = format!("cli:build@linux-x64 sha256:{}", "a1".repeat(32));
        let owners = Commit {
            parents: vec!["a1".into()],
            ..with("b2", &[&result])
        };
        for above in [
            vec![],
            vec![over("a1", with("b2", &[LATER_ENTRY]))],
            vec![over("a1", with("b2", &[]))],
            vec![owners],
            // Commits that do not stand on it by their first parents.
            vec![over("f00d", with("b2", &[&result]))],
        ] {
            assert_eq!(last_of_its_push("a1", &above), None, "{above:?}");
        }
    }

    #[test]
    fn the_newest_landing_before_that_has_a_line_is_found_whatever_it_says() {
        let result = format!("cli:build@linux-x64 sha256:{}", "a1".repeat(32));
        for says in ["none", LATER_ENTRY, result.as_str()] {
            let line = [with("c3", &[]), with("b2", &[says]), with("a1", &[&result])];
            assert_eq!(newest_with_results(&line), Some(Revision::new("b2")));
        }
        assert_eq!(newest_with_results(&[with("c3", &[])]), None);
    }

    #[test]
    fn an_owners_commit_with_a_line_says_nothing() {
        let owners = Commit {
            parents: vec![BASE.into()],
            ..with("0b1", &["none"])
        };
        assert_eq!(owners.results(None), None);
        assert_eq!(newest_with_results(&[with("c3", &[]), owners]), None);
    }

    /// The landing commit `id` of the moment `at` with `lines`.
    fn dated(id: &str, at: u64, lines: &[&str]) -> Commit {
        Commit {
            at: Some(at),
            ..with(id, lines)
        }
    }

    /// A line that names one result.
    fn a_line() -> String {
        format!("cli:build@linux-x64 sha256:{}", "a1".repeat(32))
    }

    /// The revision and the date of each landing that `recent` picks.
    fn picked(commits: &[Commit], since: u64) -> Vec<(String, u64)> {
        let recent = recent(commits, &BTreeSet::new(), since).into_iter();
        recent
            .map(|r| (r.revision.to_string(), r.at.unwrap()))
            .collect()
    }

    #[test]
    fn a_landing_after_the_moment_is_recent_and_one_at_it_is_not() {
        let line = a_line();
        let commits = [dated("a1", 100, &[&line]), dated("b2", 101, &[&line])];
        assert_eq!(
            recent(&commits, &BTreeSet::from(["b2".to_string()]), 100),
            [RecentLanding {
                revision: Revision::new("b2"),
                at: Some(101),
                of_branch: true,
                results: vec![named("cli:build", "linux-x64", &"a1".repeat(32))],
                unread: vec![],
            }]
        );
    }

    #[test]
    fn a_landing_that_names_no_result_is_not_recent() {
        let line = a_line();
        let owners = Commit {
            parents: vec![BASE.into()],
            ..dated("0b1", 103, &[&line])
        };
        let commits = [dated("c3", 101, &["none"]), dated("d4", 102, &[]), owners];
        assert_eq!(picked(&commits, 100), []);
    }

    #[test]
    fn a_newer_landing_below_an_older_commit_is_recent_and_newest_first() {
        let line = a_line();
        let commits = [
            dated("c3", 101, &[&line]),
            dated("b2", 50, &[&line]),
            dated("a1", 102, &[&line]),
        ];
        assert_eq!(
            picked(&commits, 100),
            [("a1".to_string(), 102), ("c3".to_string(), 101)]
        );
    }

    #[test]
    fn a_line_that_cannot_be_read_is_answered_beside_the_results_of_the_others() {
        let line = a_line();
        let commits = [
            dated("c3", 102, &["another", &line]),
            dated("b2", 101, &["another"]),
            dated("a1", 100, &[LATER_ENTRY]),
        ];
        let recent = recent(&commits, &BTreeSet::from(["b2".to_string()]), 0);
        let another = UnreadLine {
            line: "another".into(),
            unknown_form: true,
        };
        let answered = |id: &str, at, of_branch, results| RecentLanding {
            revision: Revision::new(id),
            at: Some(at),
            of_branch,
            results,
            unread: vec![another.clone()],
        };
        assert_eq!(
            recent,
            [
                answered("c3", 102, false, vec![result_of(&line).unwrap()]),
                answered("b2", 101, true, vec![]),
            ]
        );
    }

    #[test]
    fn a_broken_line_is_told_from_one_in_a_form_that_is_not_known() {
        let hex = "a1".repeat(32);
        let forms = |line: &str| {
            let (named, unread) = with("1a2d", &[line, &a_line()]).each_line();
            assert_eq!(named, [result_of(&a_line()).unwrap()], "{line:?}");
            let [unread] = &unread[..] else {
                panic!("{line:?}: {unread:?}")
            };
            assert_eq!(unread.line, line);
            unread.unknown_form
        };
        for broken in [
            "",
            NO_RESULT,
            LATER_ENTRY,
            "cli:build@linux-x64",
            "cli:build@linux-x64 sha256:c0ffee",
            &format!("cli:build sha256:{hex}"),
            &format!("@linux-x64 sha256:{hex}"),
            &format!("cli:build@linux-x64 sha256:{}", hex.to_uppercase()),
        ] {
            assert!(!forms(broken), "{broken:?}");
        }
        for unknown in [
            "another",
            &format!("cli:build@linux-x64 sha512:{hex}{hex}"),
            &format!("cli:build@linux-x64 {hex}"),
            &format!("cli:build@linux-x64 sha256:{hex} again"),
            &format!("cli:build@linux-x64  sha256:{hex}"),
        ] {
            assert!(forms(unknown), "{unknown:?}");
        }
    }

    #[test]
    fn a_landing_with_no_date_is_answered_last_with_none() {
        let line = a_line();
        let commits = [with("a1", &[&line]), dated("b2", 101, &[&line])];
        let recent = recent(&commits, &BTreeSet::new(), 100);
        let dates: Vec<_> = recent.iter().map(|r| (r.revision.as_str(), r.at)).collect();
        assert_eq!(dates, [("b2", Some(101)), ("a1", None)]);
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
        let line = Commit::line(
            "\x1ec2\x00102\x00b1 e2\x00\n\x00\n\n\x1eb1\x00101\x00a0 e1\x0012\n\x00ba5e\n\n",
        );
        let commit = |id: &str, at, parents: [&str; 2], submission: &str, judged_at: &str| Commit {
            id: id.into(),
            at: Some(at),
            parents: parents.map(str::to_string).to_vec(),
            submissions: vec![submission.into()],
            judged_at: vec![judged_at.into()],
            signed_results: vec![],
        };
        assert_eq!(
            line,
            [
                commit("c2", 102, ["b1", "e2"], "", ""),
                commit("b1", 101, ["a0", "e1"], "12", "ba5e"),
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
            Commit::of("1a2d", "ba5e e47a\x0012\n\x00ba5e\nf00d\n\x00none\n\n"),
            Commit {
                judged_at: vec!["ba5e".into(), "f00d".into()],
                signed_results: vec!["none".into()],
                ..landing()
            }
        );
        assert_eq!(Commit::of("1a2d", "ba5e e47a\x0012\n\x00\n"), landing());
        assert_eq!(
            Commit::of("1a2d", "ba5e e47a\x0012\n\x00\x00none\n\n"),
            with("1a2d", &["none"])
        );
        // A trailer with no value names nothing, and is there.
        assert_eq!(
            Commit::of("1a2d", "ba5e e47a\x0012\n\x00\n\x00\n").judged_at,
            [""]
        );
    }
}
