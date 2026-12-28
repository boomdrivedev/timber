//! What a landing commit says of its landing: whether a commit is one of
//! sluice's landing commits, the revision its `Sluice-Judged-At` trailer
//! names as the one whose gate judged it, and the signed results that its
//! `Sluice-Signed-Result` trailers name
//! (timber-reads-each-landing-from-its-landing-commit-alone,
//! the-policy-is-read-from-a-landed-revision). sluice writes the
//! trailers and git reads them, by its own trailer rules; nothing here
//! runs git.

use timber_seams::{Check, Digest, NamedResult, Revision};

/// The trailer that names the submission a landing commit landed.
pub(super) const SUBMISSION: &str = "Sluice-Submission";

/// The trailer that names the revision whose gate judged the landing, by
/// its full commit id.
pub(super) const JUDGED_AT: &str = "Sluice-Judged-At";

/// The trailer that names a signed result that the landing took, as
/// `<check>@<system> sha256:<64 lowercase hex digits>`, one trailer to a
/// result.
pub(super) const SIGNED_RESULT: &str = "Sluice-Signed-Result";

/// The values of [`SIGNED_RESULT`] by which sluice says that a landing names
/// no result: it has none, or a later entry of its push names them.
const NAMES_NONE: [&str; 2] = ["none", "later-entry"];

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

/// A commit of a branch's first-parent line, by its parents and the
/// values its message gives each of the three trailers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Commit {
    pub id: String,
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
            parents,
            submissions: values(),
            judged_at: values(),
            signed_results: values(),
        }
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

    /// The signed results that the commit names, in the order of its
    /// trailers, each once; none where it carries no such trailer or the one
    /// value by which sluice says so. Unreadable, in the words answered,
    /// naming the commit and the trailer, where a value is of no form that
    /// sluice writes, where `none` or `later-entry` stands beside another
    /// value, and where two values name one check and system with different
    /// digests: a landing is never read as naming no result in place of one
    /// that cannot be read
    /// (absent-refused-and-unreadable-are-three-answers).
    pub fn results(&self) -> Result<Vec<NamedResult>, String> {
        let id = &self.id;
        let values = &self.signed_results;
        if let Some(none) = values.iter().find(|v| NAMES_NONE.contains(&v.as_str())) {
            return match values.iter().find(|value| *value != none) {
                None => Ok(Vec::new()),
                Some(other) => Err(format!(
                    "{id} names \"{none}\" in {SIGNED_RESULT} beside \"{other}\""
                )),
            };
        }
        let mut results: Vec<NamedResult> = Vec::new();
        for value in values {
            let result = named_result(value).ok_or_else(|| {
                format!(
                    "{id} names \"{value}\" in {SIGNED_RESULT}, which is not \
                     <check>@<system> sha256:<64 lowercase hex digits>"
                )
            })?;
            let same = results
                .iter()
                .find(|held| (&held.check, &held.system) == (&result.check, &result.system));
            match same {
                None => results.push(result),
                Some(held) if held.digest == result.digest => {}
                Some(held) => {
                    return Err(format!(
                        "{id} names two results of {}@{} in {SIGNED_RESULT}: {} and {}",
                        held.check, held.system, held.digest, result.digest
                    ))
                }
            }
        }
        Ok(results)
    }
}

/// The signed result that `value` of [`SIGNED_RESULT`] names, its check and
/// its system cut at the last `@`; none where it is of another form.
fn named_result(value: &str) -> Option<NamedResult> {
    let (of, digest) = value.split_once(' ')?;
    let (check, system) = of.rsplit_once('@')?;
    let hex = digest.strip_prefix("sha256:")?;
    let is_sha256 = hex.len() == 64
        && hex
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    if check.is_empty() || system.is_empty() || !is_sha256 {
        return None;
    }
    Some(NamedResult {
        check: Check::new(check),
        system: system.into(),
        digest: Digest::parse(digest).ok()?,
    })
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
            signed_results: vec![],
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
    fn a_commits_parts_are_read_as_git_prints_them() {
        assert_eq!(
            Commit::of("1a2d", "ba5e e47a\x0012\n\x00ba5e\nf00d\n\x00none\n\n"),
            Commit {
                judged_at: vec!["ba5e".into(), "f00d".into()],
                signed_results: vec!["none".into()],
                ..landing()
            }
        );
        assert_eq!(
            Commit::of("1a2d", "ba5e e47a\x0012\n\x00\x00\n"),
            landing()
        );
        // A trailer with no value names nothing, and is there.
        assert_eq!(
            Commit::of("1a2d", "ba5e e47a\x0012\n\x00\n\x00\n").judged_at,
            [""]
        );
    }

    /// [`landing`] whose `Sluice-Signed-Result` trailers hold `values`.
    fn naming(values: &[&str]) -> Commit {
        Commit {
            signed_results: values.iter().map(|v| v.to_string()).collect(),
            ..landing()
        }
    }

    #[test]
    fn two_results_are_read_with_their_checks_systems_and_digests() {
        let (one, two) = (Digest::of(b"one result"), Digest::of(b"another"));
        let site = format!("site:release@darwin-arm64 {one}");
        let cli = format!("cli:dist@linux-x64 {two}");
        let named = |check: &str, system: &str, digest: &Digest| NamedResult {
            check: Check::new(check),
            system: system.into(),
            digest: digest.clone(),
        };
        let both = [
            named("site:release", "darwin-arm64", &one),
            named("cli:dist", "linux-x64", &two),
        ];
        let read = |values: &[&str]| naming(values).results().unwrap();
        assert_eq!(read(&[&site, &cli]), both);
        // One written twice is named once.
        assert_eq!(read(&[&site, &cli, &site]), both);
        // One check on two systems is two results, and a check that holds
        // an `@` is cut at the last.
        let scoped = format!("@acme/web:build@linux-x64 {two}");
        let arm = format!("site:release@linux-arm64 {two}");
        assert_eq!(
            read(&[&site, &arm, &scoped]),
            [
                named("site:release", "darwin-arm64", &one),
                named("site:release", "linux-arm64", &two),
                named("@acme/web:build", "linux-x64", &two),
            ]
        );
    }

    #[test]
    fn none_and_later_entry_and_no_trailer_name_no_result() {
        for values in [&[][..], &["none"], &["later-entry"], &["none", "none"]] {
            assert_eq!(naming(values).results(), Ok(vec![]), "{values:?}");
        }
    }

    #[test]
    fn a_result_of_another_form_is_unreadable() {
        let (one, two) = (Digest::of(b"one result"), Digest::of(b"another"));
        let of = |digest: &Digest| format!("site:release@darwin-arm64 {digest}");
        let upper = format!(
            "site:release@darwin-arm64 sha256:{}",
            one.hex().to_uppercase()
        );
        for value in [
            "site:release@darwin-arm64 sha256:4be1",
            "site:release@darwin-arm64",
            &format!("site:release {one}"),
            &format!("@darwin-arm64 {one}"),
            &format!("site:release@ {one}"),
            &format!("site:release@darwin-arm64 {}", one.hex()),
            &format!("{} and more", of(&one)),
            &upper,
            "",
        ] {
            let words = naming(&[value]).results().unwrap_err();
            for part in ["1a2d", SIGNED_RESULT, &format!("\"{value}\"")] {
                assert!(words.contains(part), "{words:?} does not say {part:?}");
            }
        }
        for none in NAMES_NONE {
            for values in [[none, &of(&one)], [&of(&one), none]] {
                let words = naming(&values).results().unwrap_err();
                for part in ["1a2d", SIGNED_RESULT, none, one.as_str()] {
                    assert!(words.contains(part), "{words:?} does not say {part:?}");
                }
            }
        }
        let words = naming(&["none", "later-entry"]).results().unwrap_err();
        assert!(words.contains("later-entry"), "{words:?}");
        let words = naming(&[&of(&one), &of(&two)]).results().unwrap_err();
        for part in ["1a2d", SIGNED_RESULT, one.as_str(), two.as_str()] {
            assert!(words.contains(part), "{words:?} does not say {part:?}");
        }
    }
}
