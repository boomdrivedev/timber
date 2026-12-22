//! The landing seam bound to a plain git branch, each test on a scratch
//! repository of its own: the suite's landing group over it, with no
//! remote bound and with one, and the host's copy of the remote's branch,
//! which only git proves. Runs git, so it is in the binary tier.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::scratch;
use crate::scratch::{git_fails, Scratch, MAIN};
use timber::profiles::landing::branch::PlainBranch;
use timber_conformance::seams::landing::{self, LandingRig, Recorded};
use timber_conformance::{run, Rig};
use timber_seams::{Branch, IsLanded, Landing, Read, Revision, SeamError};

/// Why the branch landing runs no scenario of a judging revision.
const NAMES_NONE: &str = "a commit's author writes its message, so none names a judging revision";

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

    /// A plain branch's commit names no judging revision, since its
    /// author writes its message.
    fn judged(&self) -> Result<(Revision, Revision), &'static str> {
        Err(NAMES_NONE)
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
            ("the judging revision as the landing named it", NAMES_NONE),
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
            ("the judging revision as the landing named it", NAMES_NONE),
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
