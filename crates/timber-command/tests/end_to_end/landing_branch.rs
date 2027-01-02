//! The landing seam bound to a plain git branch, each test on a scratch
//! repository of its own: the suite's landing group over it, with no
//! remote bound and with one, and the host's copy of the remote's branch,
//! which only git proves. Runs git, so it is in the binary tier.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::scratch;
use crate::scratch::{git_fails, Scratch, MAIN};
use timber_command::profiles::landing::branch::PlainBranch;
use timber_conformance::seams::landing::{self, LandingRig, Recorded};
use timber_conformance::{run, Rig};
use timber_seams::{
    AskedCheck, Branch, Check, IsLanded, LandedResult, LandedResults, Landing, LastRead, ProvenAt,
    RanCheck, Read, Revision, SeamError,
};

/// Why the branch landing runs no scenario of a judging revision.
const NAMES_NONE: &str = "a commit's author writes its message, so none names a judging revision";

/// Why the branch landing runs no scenario of a signed result.
const NAMES_NO_RESULT: &str = "a commit's author writes its message, so none names a signed result";

/// A scratch repository and the plain branch landing over it, reading
/// the repository's own branches or, bound to it, the remote's.
struct BranchRig {
    scratch: Scratch,
    landing: PlainBranch,
    remote: bool,
}

impl BranchRig {
    fn new() -> BranchRig {
        let scratch = Scratch::new();
        let landing = PlainBranch::new(&scratch.repo.path, None);
        BranchRig {
            scratch,
            landing,
            remote: false,
        }
    }

    /// The landing bound to the scratch repository's remote, `origin`.
    fn on_a_remote() -> BranchRig {
        let scratch = Scratch::new();
        let landing = PlainBranch::new(&scratch.repo.path, Some("origin".into()));
        BranchRig {
            scratch,
            landing,
            remote: true,
        }
    }
}

impl Rig for BranchRig {
    fn profile(&self) -> String {
        "branch".into()
    }
}

impl LandingRig for BranchRig {
    fn landing(&self) -> &dyn Landing {
        &self.landing
    }

    fn branch(&self) -> Branch {
        Branch::new(MAIN)
    }

    fn records_verdicts(&self) -> bool {
        false
    }

    fn reads_a_remote(&self) -> bool {
        self.remote
    }

    /// A commit on `main`, pushed to the remote where the landing reads
    /// one; a plain branch records no verdicts, so the suite hands it
    /// none.
    fn landed(&self, verdicts: &[Recorded]) -> Revision {
        assert!(verdicts.is_empty(), "a plain branch records no verdicts");
        let repo = &self.scratch.repo;
        repo.write("landed.txt", &repo.head());
        let landed = Revision::new(repo.commit("feat: landed"));
        if self.remote {
            repo.push();
        }
        landed
    }

    /// A commit on `branch`, made from `main`'s head where the repository
    /// does not hold it, pushed where the landing reads a remote; `main`
    /// checked out after.
    fn landed_on(&self, branch: &Branch, verdicts: &[Recorded]) -> Revision {
        assert!(verdicts.is_empty(), "a plain branch records no verdicts");
        let repo = &self.scratch.repo;
        let held = format!("refs/heads/{branch}");
        if repo
            .git(&["for-each-ref", "--format=%(refname)", &held])
            .contains(&held)
        {
            repo.git(&["checkout", "-q", branch.as_str()]);
        } else {
            repo.git(&["checkout", "-q", "-b", branch.as_str()]);
        }
        repo.write("landed.txt", &repo.head());
        let landed = Revision::new(repo.commit(&format!("feat: landed on {branch}")));
        if self.remote {
            repo.git(&["push", "-q", "origin", branch.as_str()]);
        }
        repo.git(&["checkout", "-q", MAIN]);
        landed
    }

    /// `branch` deleted, from the remote where the landing reads one, and
    /// from the repository.
    fn delete(&self, branch: &Branch) {
        let repo = &self.scratch.repo;
        if self.remote {
            repo.git(&["push", "-q", "origin", &format!(":refs/heads/{branch}")]);
        }
        repo.git(&["branch", "-q", "-D", branch.as_str()]);
    }

    fn checked(&self, _: &Revision, results: &[Recorded]) {
        assert!(results.is_empty(), "a plain branch records no results");
    }

    /// Nothing runs a check on a plain branch, so every ask is refused.
    fn runs_checks(&self) -> bool {
        false
    }

    fn answers(&self, _: &Revision, answer: &[AskedCheck]) {
        panic!("a plain branch runs no check, and was given {answer:?} to answer");
    }

    fn cannot_be_asked(&self) -> String {
        panic!("a plain branch refuses every ask, whatever can be reached");
    }

    /// A plain branch's commit names no judging revision, since its
    /// author writes its message.
    fn judged(&self) -> Result<(Revision, Revision), &'static str> {
        Err(NAMES_NONE)
    }

    fn landed_by(&self, _: &[LandedResult]) -> Result<Revision, &'static str> {
        Err(NAMES_NO_RESULT)
    }

    fn landed_at(&self, _: &Branch, _: u64, _: &[LandedResult]) -> Result<Revision, &'static str> {
        Err(NAMES_NO_RESULT)
    }

    /// `branch` merged into `main`.
    fn lands(&self, branch: &Branch, _: &Revision) {
        let repo = &self.scratch.repo;
        repo.git(&["merge", "-q", "--no-ff", "--no-edit", branch.as_str()]);
        if self.remote {
            repo.push();
        }
    }

    fn signed_result(&self, _: &str, _: &[RanCheck]) -> Result<Vec<u8>, &'static str> {
        Err(NAMES_NO_RESULT)
    }

    /// A commit on another branch only.
    fn not_landed(&self) -> Revision {
        let repo = &self.scratch.repo;
        repo.git(&["checkout", "-q", "-b", "elsewhere"]);
        repo.write("elsewhere.txt", "elsewhere");
        let commit = repo.commit("feat: elsewhere");
        repo.git(&["checkout", "-q", MAIN]);
        Revision::new(commit)
    }

    /// The remote removed, and git's words for listing it, where the
    /// landing reads one; otherwise the repository removed, and git's
    /// words for reading it.
    fn unreachable(&self) -> String {
        let repo = &self.scratch.repo.path;
        if self.remote {
            self.scratch.repo.forget_gits_copy();
            fs::remove_dir_all(&self.scratch.remote).unwrap();
            return git_fails(repo, &["ls-remote", "origin", "refs/heads/*"]);
        }
        fs::remove_dir_all(repo).unwrap();
        git_fails(repo, &["rev-parse", "--git-common-dir"])
    }
}

fn main_branch() -> Branch {
    Branch::new(MAIN)
}

#[test]
fn the_landing_group_over_a_branch() {
    let report = run(landing::GROUP, &landing::scenarios(), &|| {
        Box::new(BranchRig::new())
    });
    assert_eq!(report.profile, "branch");
    let skipped: Vec<(&str, &str)> = report
        .not_applicable
        .iter()
        .map(|n| (n.scenario, n.why.as_str()))
        .collect();
    assert_eq!(
        skipped,
        [
            (
                "verdicts as the landing recorded them",
                "the landing records no verdicts"
            ),
            (
                "two signers, each by its own name",
                "the landing records no verdicts"
            ),
            (
                "a landing read as last fetched",
                "the landing reads no remote: the repository is the landing itself"
            ),
            (
                "results recorded at a revision",
                "the landing records no verdicts"
            ),
            (
                "results at a revision as last fetched",
                "the landing reads no remote: the repository is the landing itself"
            ),
            ("the judging revision as the landing named it", NAMES_NONE),
            ("the signed results a landing names", NAMES_NO_RESULT),
            ("the recent landings that name results", NAMES_NO_RESULT),
            (
                "a landing that says nothing after one that names its results",
                NAMES_NO_RESULT
            ),
            ("a signed result read from its bytes", NAMES_NO_RESULT),
            ("the command that makes a result again", NAMES_NO_RESULT),
        ],
        "{report:?}"
    );
    report.assert();
}

#[test]
fn the_landing_group_over_a_branch_on_a_remote() {
    let report = run(landing::GROUP, &landing::scenarios(), &|| {
        Box::new(BranchRig::on_a_remote())
    });
    assert_eq!(report.profile, "branch");
    let skipped: Vec<(&str, &str)> = report
        .not_applicable
        .iter()
        .map(|n| (n.scenario, n.why.as_str()))
        .collect();
    assert_eq!(
        skipped,
        [
            (
                "verdicts as the landing recorded them",
                "the landing records no verdicts"
            ),
            (
                "two signers, each by its own name",
                "the landing records no verdicts"
            ),
            (
                "results recorded at a revision",
                "the landing records no verdicts"
            ),
            ("the judging revision as the landing named it", NAMES_NONE),
            ("the signed results a landing names", NAMES_NO_RESULT),
            ("the recent landings that name results", NAMES_NO_RESULT),
            (
                "a landing that says nothing after one that names its results",
                NAMES_NO_RESULT
            ),
            ("a signed result read from its bytes", NAMES_NO_RESULT),
            ("the command that makes a result again", NAMES_NO_RESULT),
        ],
        "{report:?}"
    );
    report.assert();
}

/// The repository's refs but the landing's copy, each by the object it
/// names.
fn refs_but_the_copy(repo: &scratch::Repo) -> Vec<String> {
    repo.git(&["for-each-ref"])
        .lines()
        .filter(|line| !line.contains("refs/timber/landing/"))
        .map(str::to_string)
        .collect()
}

/// The copy the landing keeps of the remote's `main`.
const COPY_OF_MAIN: &str = "refs/timber/landing/heads/main";

/// When the copy of `main` was fetched, from its reflog, and how many
/// entries the reflog holds.
fn copied_at(repo: &scratch::Repo) -> (u64, usize) {
    let log = repo.git(&[
        "reflog",
        "show",
        "--date=unix",
        "--format=%gd",
        COPY_OF_MAIN,
    ]);
    let at = log
        .lines()
        .next()
        .and_then(|l| l.rsplit_once("@{"))
        .and_then(|(_, rest)| rest.strip_suffix('}'))
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("the copy's reflog says no time: {log}"));
    (at, log.lines().count())
}

/// The host's copy of what a landing reads from its remote, which the
/// branch and sluice landings share
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target): each
/// read remakes it from the remote's listing and writes nothing else, no
/// other ref and no `FETCH_HEAD`; its reflog holds the last fetch's time
/// alone, whether the branch moved or not; a copy the remote still lists
/// is never deleted, so two reads of one checkout at once, as two panes'
/// status from one serving process make, both answer, which a hook the
/// scratch git runs after each ref transaction records; a branch the
/// remote no longer lists leaves the copy; and once the remote is gone a
/// landing made anew answers from the copy as last fetched, and a branch
/// the copy does not hold unreadable, never not landed.
#[test]
fn each_read_remakes_the_copy_from_the_remotes_listing_and_writes_no_other_ref() {
    let scratch = Scratch::new();
    scratch.repo.git(&["push", "-q", "origin", "main:next"]);
    let landing = PlainBranch::new(&scratch.repo.path, Some("origin".into()));
    let refs = refs_but_the_copy(&scratch.repo);
    let head = Revision::new(scratch.repo.head());
    let deleted = scratch.repo.path.join(".git/deleted");
    let hooks = scratch.repo.path.join(".git/hooks");
    fs::create_dir_all(&hooks).unwrap();
    let hook = hooks.join("reference-transaction");
    fs::write(
        &hook,
        format!(
            "#!/bin/sh\n\
             [ \"$1\" = committed ] || exit 0\n\
             while read -r old new ref; do\n\
             \x20 case \"$new\" in *[!0]*) ;; *) echo \"$ref\" >> '{}' ;; esac\n\
             done\n",
            deleted.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();

    assert!(landing.landed(&main_branch(), &head).unwrap().landed);
    assert_eq!(
        scratch.repo.git(&["rev-parse", COPY_OF_MAIN]),
        head.as_str()
    );
    let (first, entries) = copied_at(&scratch.repo);
    assert_eq!(entries, 1);

    // Read again where the branch has not moved: the copy's time is the
    // second read's, and the copy was not deleted to make it.
    std::thread::sleep(std::time::Duration::from_millis(1_100));
    assert_eq!(
        landing.landed(&main_branch(), &head),
        Ok(IsLanded {
            landed: true,
            judging: None,
            read: Read::Source
        })
    );
    let (second, entries) = copied_at(&scratch.repo);
    assert!(second > first, "the copy's time stayed at {first}");
    assert_eq!(
        entries, 1,
        "the copy's reflog holds more than its last fetch"
    );

    // Read, a second later, where another clone moved the remote's
    // branch: the copy moves, and keeps that read's time alone.
    std::thread::sleep(std::time::Duration::from_millis(1_100));
    let other = scratch.clone_as("other");
    other.write("pushed.txt", "pushed");
    let pushed = Revision::new(other.commit("feat: pushed from another clone"));
    other.push();
    assert!(landing.landed(&main_branch(), &pushed).unwrap().landed);
    assert_eq!(
        scratch.repo.git(&["rev-parse", COPY_OF_MAIN]),
        pushed.as_str()
    );
    let (third, entries) = copied_at(&scratch.repo);
    assert!(third > second, "the copy's time stayed at {second}");
    assert_eq!(
        entries, 1,
        "the copy's reflog holds more than its last fetch"
    );
    assert_eq!(
        refs_but_the_copy(&scratch.repo),
        refs,
        "a read moved a ref beside the copy"
    );
    assert!(
        !scratch.repo.path.join(".git/FETCH_HEAD").exists(),
        "a read wrote FETCH_HEAD"
    );
    assert_eq!(
        fs::read_to_string(&deleted).unwrap_or_default(),
        "",
        "a read deleted a copy the remote lists"
    );

    // A branch the remote no longer lists leaves the copy.
    let next = Branch::new("next");
    assert!(landing.landed(&next, &head).unwrap().landed);
    scratch.repo.git(&["push", "-q", "origin", ":next"]);
    assert_eq!(
        landing.landed(&next, &head),
        Ok(IsLanded {
            landed: false,
            judging: None,
            read: Read::Source
        })
    );
    assert_eq!(
        scratch
            .repo
            .git(&["for-each-ref", "refs/timber/landing/heads/next"]),
        ""
    );

    // The remote gone, a landing made anew reads the copy the last read
    // left.
    fs::remove_dir_all(&scratch.remote).unwrap();
    let words = git_fails(&scratch.repo.path, &["ls-remote", "origin", "refs/heads/*"]);
    let fresh = PlainBranch::new(&scratch.repo.path, Some("origin".into()));
    let Ok(IsLanded {
        landed: true,
        judging: None,
        read: Read::Kept { at, said },
        ..
    }) = fresh.landed(&main_branch(), &pushed)
    else {
        panic!("a landed revision was not answered landed from the copy")
    };
    assert_eq!((at, said), (third, words.clone()));
    match fresh.landed(&next, &head) {
        Err(SeamError::Unreadable(u)) => assert_eq!(u.said, Some(words)),
        other => panic!("a branch the copy does not hold answered {other:?}"),
    }
}

#[test]
fn a_commit_that_carries_sluices_line_names_no_result() {
    let scratch = Scratch::new();
    let repo = &scratch.repo;
    repo.write("landed.txt", "landed");
    let line = format!(
        "Sluice-Signed-Result: app:build@linux-x64 sha256:{}",
        "a1".repeat(32)
    );
    let landed =
        Revision::new(repo.commit(&format!("feat: landed\n\nSluice-Submission: 12\n{line}")));
    let landing = PlainBranch::new(&repo.path, None);
    assert_eq!(landing.results_of(&landed, None), Ok(LandedResults::Before));
    assert!(matches!(
        landing.read_result(b"any"),
        Err(SeamError::Absent(_))
    ));
    assert!(matches!(
        landing.again(&main_branch(), &landed, &Check::new("app:build")),
        Err(SeamError::Absent(_))
    ));
}

/// A merge that carries sluice's lines is no recent landing on a plain
/// branch, and a clone with a depth of one is refused, a remote bound or not.
#[test]
fn a_plain_branch_has_no_recent_landing_and_refuses_a_shallow_clone() {
    let scratch = Scratch::new();
    let repo = &scratch.repo;
    let before = repo.head();
    let entry = repo.commit("feat: an entry");
    let tree = repo.git(&["rev-parse", "HEAD^{tree}"]);
    let line = format!(
        "Sluice-Signed-Result: app:build@linux-x64 sha256:{}",
        "a1".repeat(32)
    );
    let message = format!("feat: landed\n\nSluice-Submission: 12\n{line}");
    let args = ["commit-tree", &tree, "-p", &before, "-p", &entry];
    let merge = repo.git(&[&args[..], &["-m", &message]].concat());
    repo.git(&["reset", "-q", "--hard", &merge]);
    repo.push();
    let shallow = scratch.clone_with("shallow", &["--depth=1"]);
    for remote in [None, Some("origin".to_string())] {
        let whole = PlainBranch::new(&repo.path, remote.clone());
        assert_eq!(whole.naming_since(&Branch::new("main"), 0), Ok(vec![]));
        match PlainBranch::new(&shallow.path, remote).naming_since(&Branch::new("main"), 0) {
            Err(SeamError::Refused(r)) => {
                let said = r.said.unwrap();
                assert!(said.contains("the clone is shallow"), "{said}");
            }
            answer => panic!("a shallow clone answered {answer:?}"),
        }
    }
    fs::remove_dir_all(&scratch.remote).unwrap();
    let silent =
        PlainBranch::new(&repo.path, Some("origin".into())).naming_since(&Branch::new("main"), 0);
    assert!(
        matches!(silent, Err(SeamError::Unreadable(_))),
        "{silent:?}"
    );
}

/// On a plain branch a commit's author writes its message, so sluice's
/// trailers there name no judging revision.
#[test]
fn a_commit_that_carries_sluices_trailer_names_no_judging_revision() {
    let scratch = Scratch::new();
    let parent = scratch.repo.head();
    scratch.repo.write("landed.txt", "landed");
    let landed = Revision::new(scratch.repo.commit(&format!(
        "feat: landed\n\nSluice-Submission: 12\nSluice-Judged-At: {parent}"
    )));
    scratch.repo.push();
    for remote in [None, Some("origin".to_string())] {
        let landing = PlainBranch::new(&scratch.repo.path, remote.clone());
        assert_eq!(
            landing.landed(&main_branch(), &landed),
            Ok(IsLanded {
                landed: true,
                judging: None,
                read: Read::Source
            }),
            "{remote:?}"
        );
    }
}

/// A branch `next` on the remote, one commit over `main`, and a host whose
/// checkout does not hold that commit.
fn next_unheld() -> (Scratch, scratch::Repo, Revision) {
    let scratch = Scratch::new();
    scratch.repo.write("next.txt", "next");
    let next = scratch.repo.commit("feat: next");
    scratch.repo.git(&["push", "-q", "origin", "main:next"]);
    let host = scratch.checkout_of_main("host");
    git_fails(&host.path, &["cat-file", "-e", &next]);
    (scratch, host, Revision::new(next))
}

const LANDED: IsLanded = IsLanded {
    landed: true,
    judging: None,
    read: Read::Source,
};

/// The default branch is the one that the remote names, whichever is checked
/// out; with no remote `main`, else the one branch held, and unreadable where
/// several are.
#[test]
fn the_default_branch_is_never_the_one_checked_out() {
    let scratch = Scratch::new();
    let host = scratch.clone_as("host");
    host.git(&["checkout", "-q", "-b", "bolt/x"]);
    let default = |remote: Option<&str>| {
        PlainBranch::new(&host.path, remote.map(Into::into)).default_branch()
    };
    assert_eq!(default(Some("origin")), Ok(main_branch()));
    assert_eq!(default(None), Ok(main_branch()));

    host.git(&["branch", "-m", "main", "trunk"]);
    let Err(SeamError::Unreadable(not)) = default(None) else {
        panic!("answered {:?}", default(None))
    };
    let said = not.said.unwrap();
    assert!(said.contains("trunk") && said.contains("bolt/x"), "{said}");
    host.git(&["checkout", "-q", "trunk"]);
    host.git(&["branch", "-q", "-D", "bolt/x"]);
    assert_eq!(default(None), Ok(Branch::new("trunk")));
}

/// The remote's own word is the default branch, whatever it is called, asked
/// again at each read. With the remote away it is the one that it named last, by
/// timber's copy before git's, which no fetch moves, and unreadable in the
/// remote's words where neither says, since `main` would then be a guess.
#[test]
fn the_default_branch_of_a_remote_whose_head_is_not_main() {
    let scratch = Scratch::new();
    let host = scratch.clone_as("host");
    host.git(&["push", "-q", "origin", "main:refs/heads/develop"]);
    let remote = scratch.remote.to_str().unwrap();
    let head_is = |branch: &str| {
        let name = format!("refs/heads/{branch}");
        host.git(&["-C", remote, "symbolic-ref", "HEAD", &name]);
    };
    let landing = PlainBranch::new(&host.path, Some("origin".into()));
    let develop = Branch::new("develop");
    assert_eq!(landing.default_branch(), Ok(main_branch()));
    head_is("develop");
    assert_eq!(landing.default_branch(), Ok(develop.clone()));

    // Another clone, which timber never read: git's copy alone says it.
    let other = scratch.clone_as("other");
    let unread = PlainBranch::new(&other.path, Some("origin".into()));
    let away = scratch.remote.with_extension("away");
    fs::rename(&scratch.remote, &away).unwrap();
    assert_eq!(landing.default_branch(), Ok(develop.clone()));
    host.git(&["remote", "set-head", "origin", "--delete"]);
    assert_eq!(landing.default_branch(), Ok(develop.clone()));
    assert_eq!(unread.default_branch(), Ok(develop));
    other.git(&["remote", "set-head", "origin", "--delete"]);
    let answer = unread.default_branch();
    assert!(
        matches!(&answer, Err(SeamError::Unreadable(not)) if not.said.is_some()),
        "{answer:?}"
    );
}

/// The newest landing that the host read, by timber's copy or by git's own of
/// the remote, whichever holds the other, and never the clone's own `main`.
#[test]
fn the_last_read_is_the_newer_of_the_copy_and_gits_own() {
    let scratch = Scratch::new();
    let host = scratch.clone_as("host");
    let landing = PlainBranch::new(&host.path, Some("origin".into()));
    let main = main_branch();
    let last = || landing.last_read(&main);
    let dated = |commit: &str| {
        let date = host.git(&["log", "-1", "--format=%ct", commit]);
        date.trim().parse::<u64>().unwrap()
    };
    let lands = |file: &str| {
        scratch.repo.write(file, file);
        let landed = scratch.repo.commit("feat: more");
        scratch.repo.push();
        landed
    };

    let first = scratch.repo.head();
    let by_git = |revision: &str| LastRead {
        revision: Revision::new(revision),
        when: ProvenAt::Merged(dated(revision)),
    };
    assert_eq!(last(), Ok(by_git(&first)));
    let first = Revision::new(first);
    assert_eq!(landing.landed(&main, &first), Ok(LANDED));
    let (at, _) = copied_at(&host);
    let by_timber = |revision: &Revision, at| LastRead {
        revision: revision.clone(),
        when: ProvenAt::Read(at),
    };
    assert_eq!(last(), Ok(by_timber(&first, at)));

    // A pull moves git's own, and a commit of the clone's own neither.
    let second = lands("second.txt");
    host.git(&["pull", "-q", "origin", "main"]);
    host.write("own.txt", "own");
    let own = Revision::new(host.commit("feat: never landed"));
    assert_eq!(last(), Ok(by_git(&second)));
    let away = scratch.remote.with_extension("away");
    fs::rename(&scratch.remote, &away).unwrap();
    let answer = |revision: &Revision| {
        let answer = landing.landed(&main, revision).unwrap();
        let (when, _) = answer.read.away().expect("the remote is away");
        (answer.landed, when)
    };
    let merged = |revision: &str| ProvenAt::Merged(dated(revision));
    assert_eq!(answer(&Revision::new(&second)), (true, merged(&second)));
    assert_eq!(answer(&first), (true, ProvenAt::Read(at)));
    assert_eq!(answer(&own), (false, ProvenAt::Read(at)));
    fs::rename(&away, &scratch.remote).unwrap();

    // timber reads a landing that git's own copy lacks.
    let third = Revision::new(lands("third.txt"));
    assert_eq!(landing.landed(&main, &third), Ok(LANDED));
    let (at, _) = copied_at(&host);
    assert_eq!(last(), Ok(by_timber(&third, at)));

    // Neither holds the other.
    host.git(&["update-ref", "refs/remotes/origin/main", own.as_str()]);
    let Err(SeamError::Refused(not)) = last() else {
        panic!("not refused: {:?}", last())
    };
    let said = not.said.unwrap();
    for words in [own.as_str(), third.as_str(), "neither holds the other"] {
        assert!(said.contains(words), "{words} is not in {said}");
    }
    let unbound = PlainBranch::new(&host.path, None).last_read(&main);
    assert!(matches!(unbound, Err(SeamError::Absent(_))), "{unbound:?}");
}

/// The branch `next`, which the shell `before` changes in the remote once
/// timber listed it, read as it was listed.
fn read_as_listed(before: &str) {
    let (scratch, host, next) = next_unheld();
    let landing = PlainBranch::new(&host.path, Some("origin".into()))
        .git_program(scratch.git_before_a_fetch(before));
    assert_eq!(landing.landed(&Branch::new("next"), &next), Ok(LANDED));
    assert_eq!(
        host.git(&["rev-parse", "refs/timber/landing/heads/next"]),
        next.as_str()
    );
    assert_eq!(scratch.looks(), 1);
}

#[test]
fn a_branch_deleted_while_timber_reads_is_read_as_listed() {
    read_as_listed("git update-ref -d refs/heads/next");
}

#[test]
fn a_branch_replaced_while_timber_reads_is_read_as_listed() {
    read_as_listed(
        "git update-ref refs/heads/next \
         $(git -c user.name=a -c user.email=a@example.com commit-tree -m other main^{tree})",
    );
}

/// A branch deleted with its commits swept away once timber listed it is
/// looked for again, and answered as a branch the remote does not have.
#[test]
fn a_branch_swept_away_while_timber_reads_is_looked_for_again() {
    let (scratch, host, next) = next_unheld();
    let landing = PlainBranch::new(&host.path, Some("origin".into())).git_program(
        scratch.git_before_a_fetch("git update-ref -d refs/heads/next && git gc -q --prune=now"),
    );
    assert_eq!(
        landing.landed(&Branch::new("next"), &next),
        Ok(IsLanded {
            landed: false,
            ..LANDED
        })
    );
    assert_eq!(scratch.looks(), 2);
}

/// A remote that lists an object and never gives it is looked at three
/// times, and then answered as one that does not answer: from the copy
/// with its time, and unreadable with git's words where there is none.
#[test]
fn a_remote_that_never_gives_what_it_lists_is_answered_as_one_that_does_not_answer() {
    let (scratch, host, next) = next_unheld();
    let missing = "1".repeat(40);
    let program = scratch.stand_in_git(&format!(
        "if [ \"$asked\" = ls-remote ]; then\n\
         echo look >> '{}'\n\
         printf '{missing}\\trefs/heads/next\\n'\n\
         exit 0\n\
         fi",
        scratch.path().join("looks").display()
    ));
    let landing = PlainBranch::new(&host.path, Some("origin".into()));
    let lacking = landing.clone().git_program(program);
    let branch = Branch::new("next");
    match lacking.landed(&branch, &next) {
        Err(SeamError::Unreadable(u)) => {
            let said = u.said.unwrap_or_default();
            assert!(said.contains(&missing), "{said}");
        }
        other => panic!("an object never given answered {other:?}"),
    }
    assert_eq!(scratch.looks(), 3);

    assert_eq!(landing.landed(&branch, &next), Ok(LANDED));
    match lacking.landed(&branch, &next) {
        Ok(IsLanded {
            landed: true,
            judging: None,
            read: Read::Kept { said, .. },
            ..
        }) => assert!(said.contains(&missing), "{said}"),
        other => panic!("an object never given was not answered from the copy: {other:?}"),
    }
    assert_eq!(scratch.looks(), 6);
}

/// Two reads at once of a branch that moved both answer: each waits at its
/// fetch until the other listed the remote too.
#[test]
fn two_reads_at_once_of_a_branch_that_moved_both_answer() {
    let (scratch, host, next) = next_unheld();
    let landing = PlainBranch::new(&host.path, Some("origin".into()));
    assert_eq!(landing.landed(&Branch::new("next"), &next), Ok(LANDED));
    scratch.repo.write("moved.txt", "moved");
    let moved = Revision::new(scratch.repo.commit("feat: moved"));
    scratch.repo.git(&["push", "-q", "origin", "main:next"]);
    let program = scratch.git_before_a_fetch(
        "{ : > \"met-$$\"; n=0; \
         while [ $(ls | grep -c '^met-') -lt 2 ]; do \
         n=$((n+1)); [ $n -lt 200 ] || exit 1; sleep 0.05; done; }",
    );
    let answers: Vec<_> = std::thread::scope(|scope| {
        let reads: Vec<_> = (0..2)
            .map(|_| {
                let landing = landing.clone().git_program(&program);
                let moved = &moved;
                scope.spawn(move || landing.landed(&Branch::new("next"), moved))
            })
            .collect();
        reads.into_iter().map(|r| r.join().unwrap()).collect()
    });
    assert_eq!(answers, [Ok(LANDED), Ok(LANDED)]);
    assert_eq!(
        host.git(&["rev-parse", "refs/timber/landing/heads/next"]),
        moved.as_str()
    );
}
