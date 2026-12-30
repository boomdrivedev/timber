//! The version a landed revision takes per component, from the history
//! alone: one property test of the rule over generated histories, one
//! example of it, and the tags another publisher claimed in the shared
//! history. Which components a landing touches, and that the build never
//! learns the version, are the conformance suite's version scenarios.

use crate::common::{author, landed, Fixture, Repo};
use proptest::prelude::*;
use semver::Version;
use timber_core::{derive, Derived, Kind, Versioned, VersionsOf};
use timber_fakes::FakeLanding;
use timber_seams::{Branch, Component, ComponentName, Revision, VersionRule};

fn component(name: &str, paths: &[&str], prefix: &str) -> Component {
    Component {
        name: ComponentName::new(name),
        outputs: vec![],
        paths: paths.iter().map(|p| p.to_string()).collect(),
        prefix: prefix.into(),
    }
}

fn lib() -> Component {
    component("lib", &["crates/lib/**"], "lib-v")
}

fn at_head(repo: &Repo, component: &Component) -> Derived {
    at_head_of(repo, "main", component)
}

/// What the rule derives at `repo`'s head as a landing of `branch`, `main`
/// being the default one.
fn at_head_of(repo: &Repo, branch: &str, component: &Component) -> Derived {
    let of = VersionsOf::branch(&FakeLanding::new(), &Branch::new(branch)).unwrap();
    derive(
        &repo.history(),
        &landed(&repo.head()),
        &of,
        &VersionRule::default(),
        component,
    )
    .unwrap()
}

fn versioned(derived: Derived) -> Versioned {
    match derived {
        Derived::Versioned(v) => v,
        Derived::Unchanged { component, .. } => panic!("{component} was not versioned"),
    }
}

/// The revisions of the commits `v` was derived from, in the order it
/// keeps them.
fn since(v: &Versioned) -> Vec<Revision> {
    v.since.iter().map(|c| c.revision.clone()).collect()
}

/// A repository whose `lib` was released at 1.2.3.
fn released(fixture: &Fixture) -> Repo {
    let repo = fixture.repo("repo");
    let rev = repo.touch("feat: lib", &["crates/lib"]);
    repo.tag("lib-v1.2.3", &rev);
    repo
}

#[test]
fn a_release_keeps_the_commits_since_the_last_release_touching_its_paths() {
    let fixture = Fixture::new();
    let repo = released(&fixture);
    let feat = repo.touch("feat: a call", &["crates/lib"]);
    repo.touch("docs: the site", &["site"]);
    let fix = repo.touch("fix: a bug", &["crates/lib"]);
    let v = versioned(at_head(&repo, &lib()));
    assert_eq!((v.version.as_str(), v.kind), ("1.3.0", Kind::Release));
    assert_eq!(v.name, "lib-v1.3.0");
    assert_eq!(since(&v), [fix, feat]);
    assert_eq!(v.since[0].message.trim_end(), "fix: a bug");
}

/// A repository whose `lib` was released at 1.2.3 and then took the
/// prerelease 1.2.4-pre.1 at a housekeeping commit on its paths, tagged
/// there as its publish claims it; that commit.
fn prereleased(fixture: &Fixture) -> (Repo, Revision) {
    let repo = released(fixture);
    let chore = repo.touch("chore: lib's build", &["crates/lib"]);
    let v = versioned(at_head(&repo, &lib()));
    assert_eq!(v.name, "lib-v1.2.4-pre.1");
    repo.tag(&v.name, &chore);
    (repo, chore)
}

/// What `derived` says `lib` is unchanged since, and whether a commit
/// since its last release touched it.
fn unchanged(derived: Derived) -> (Option<(String, Revision)>, bool) {
    match derived {
        Derived::Unchanged {
            component,
            last,
            touched,
        } => {
            assert_eq!(component.as_str(), "lib");
            (last.map(|t| (t.name, t.revision)), touched)
        }
        Derived::Versioned(v) => panic!("lib was versioned {}", v.name),
    }
}

/// A landing after a prerelease that changes none of the component's
/// paths makes no version, and names the prerelease it is unchanged
/// since; it never derives the prerelease's name again
/// (a-components-paths-hold-every-file-its-release-is-built-from).
#[test]
fn a_landing_that_leaves_the_paths_as_the_newest_prerelease_holds_them_takes_no_version() {
    let fixture = Fixture::new();
    let (repo, chore) = prereleased(&fixture);
    repo.touch("docs: the site", &["site"]);
    assert_eq!(
        unchanged(at_head(&repo, &lib())),
        (Some(("lib-v1.2.4-pre.1".to_string(), chore)), true)
    );
}

/// A change to the component's paths undone before the landing leaves
/// them as the newest tag's revision holds them: no version.
#[test]
fn a_change_undone_since_the_newest_tag_takes_no_version() {
    let fixture = Fixture::new();
    let (repo, chore) = prereleased(&fixture);
    repo.touch("chore: lib tries a build", &["crates/lib"]);
    repo.commit(
        "revert: lib tries a build",
        &[("crates/lib/touched", "chore: lib's build")],
    );
    assert_eq!(
        unchanged(at_head(&repo, &lib())),
        (Some(("lib-v1.2.4-pre.1".to_string(), chore)), true)
    );
}

/// A landing after a prerelease that changes the component's paths takes
/// the next name, numbered by every commit since the last release.
#[test]
fn a_landing_that_changes_the_paths_after_a_prerelease_takes_the_next_name() {
    let fixture = Fixture::new();
    let (repo, chore) = prereleased(&fixture);
    repo.touch("docs: the site", &["site"]);
    let again = repo.touch("chore: lib again", &["crates/lib"]);
    let v = versioned(at_head(&repo, &lib()));
    assert_eq!(
        (v.name.as_str(), v.kind, v.claimed),
        ("lib-v1.2.4-pre.2", Kind::Prerelease, false)
    );
    assert_eq!(since(&v), [again, chore]);
}

/// A landing after a release that changes none of the component's paths
/// names the release it is unchanged since, and no commit since touched
/// them.
#[test]
fn a_landing_after_a_release_that_leaves_the_paths_takes_no_version() {
    let fixture = Fixture::new();
    let repo = released(&fixture);
    let released_at = repo.head();
    repo.touch("docs: the site", &["site"]);
    assert_eq!(
        unchanged(at_head(&repo, &lib())),
        (Some(("lib-v1.2.3".to_string(), released_at)), false)
    );
}

/// A repository whose `lib` was released at `version`, and whose next
/// commit under `lib`'s paths is `message`: the version the given rule
/// derives at that commit, the rule of a policy with no `[version]`.
fn after(version: &str, message: &str) -> String {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let rev = repo.touch("feat: lib", &["crates/lib"]);
    repo.tag(&format!("lib-v{version}"), &rev);
    repo.touch(message, &["crates/lib"]);
    let v = versioned(at_head(&repo, &lib()));
    assert_eq!(v.kind, Kind::Release);
    v.version.as_str().to_string()
}

/// While the major version is 0, a breaking change bumps the minor
/// version, from 0.0.x too, and no commit makes 1.0.0; from 1.0.0 it
/// bumps the major version
/// (a-breaking-change-bumps-the-minor-version-while-the-major-is-0).
#[test]
fn a_breaking_change_bumps_the_minor_version_while_the_major_is_0() {
    assert_eq!(after("0.137.0", "feat!: a call that breaks"), "0.138.0");
    assert_eq!(after("0.0.4", "refactor!: drop the old call"), "0.1.0");
    assert_eq!(after("0.9.3", "fix!: a bug that breaks"), "0.10.0");
    assert_eq!(after("1.0.1", "feat!: a call that breaks"), "2.0.0");
}

/// While the major version is 0, a feature bumps the minor version and a
/// fix alone the patch version, as they do from 1.0.0
/// (a-breaking-change-bumps-the-minor-version-while-the-major-is-0).
#[test]
fn a_feature_bumps_the_minor_version_and_a_fix_the_patch_while_the_major_is_0() {
    assert_eq!(after("0.137.0", "feat: a call"), "0.138.0");
    assert_eq!(after("0.0.4", "feat: a call"), "0.1.0");
    assert_eq!(after("0.137.0", "fix: a bug"), "0.137.1");
}

/// Whether the version of a repository whose `lib` was released at 0.3.1,
/// and whose next commit under `lib`'s paths is `message`, breaks
/// something; and the version.
fn breaking_after(message: &str) -> (String, bool) {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let rev = repo.touch("feat: lib", &["crates/lib"]);
    repo.tag("lib-v0.3.1", &rev);
    repo.touch(message, &["crates/lib"]);
    let v = versioned(at_head(&repo, &lib()));
    (v.version.to_string(), v.breaking())
}

/// A break that a commit names in its footer alone is one, though its
/// subject is a fix's
/// (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
#[test]
fn breaking_named_in_a_footer_is_said() {
    let footer = "fix: read the new file\n\nBREAKING CHANGE: the file moved";
    assert_eq!(breaking_after(footer), ("0.4.0".into(), true));
    assert_eq!(
        breaking_after("fix: read the file"),
        ("0.3.2".into(), false)
    );
}

/// A prerelease holds no commit that makes a release, so it breaks
/// nothing.
#[test]
fn breaking_is_not_said_of_a_prerelease() {
    assert_eq!(
        breaking_after("chore: lib's build"),
        ("0.3.2-pre.1".into(), false)
    );
}

#[test]
fn a_tag_another_publisher_claimed_is_the_last_release() {
    let fixture = Fixture::new();
    let shared = fixture.bare("shared.git");
    let first = fixture.clone_of(&shared, "first");
    let rev = first.touch("feat: lib", &["crates/lib"]);
    first.push(&["refs/heads/main"]);
    first.tag("lib-v1.2.3", &rev);
    first.push(&["refs/tags/lib-v1.2.3"]);

    let second = fixture.clone_of(&shared, "second");
    second.delete_tag("lib-v1.2.3");
    second.touch("fix: lib", &["crates/lib"]);
    let v = versioned(at_head(&second, &lib()));
    assert_eq!(v.version.as_str(), "1.2.4");
    assert_eq!(v.last.unwrap().revision, rev);
}

/// `lib`'s version at `repo`'s head as a landing of `branch`, tagged there as
/// its publish claims it; its name.
fn claimed_on(repo: &Repo, branch: &str) -> String {
    let v = versioned(at_head_of(repo, branch, &lib()));
    assert!(!v.claimed, "{} was claimed before", v.name);
    repo.tag(&v.name, &repo.head());
    v.name
}

/// A bolt's version is a prerelease of the one that `main` would give, by the
/// bolt's name and a count that starts again where that number changes
/// (a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count).
#[test]
fn a_bolts_version_is_the_coming_one_its_name_and_a_count() {
    let fixture = Fixture::new();
    let repo = released(&fixture);
    repo.touch("chore: lib's build", &["crates/lib"]);
    assert_eq!(claimed_on(&repo, "bolt/x"), "lib-v1.2.4-bolt.x.1");
    repo.touch("fix: a bug", &["crates/lib"]);
    assert_eq!(claimed_on(&repo, "bolt/x"), "lib-v1.2.4-bolt.x.2");
    repo.touch("feat: a call", &["crates/lib"]);
    assert_eq!(claimed_on(&repo, "bolt/x"), "lib-v1.3.0-bolt.x.1");
    let v = versioned(at_head_of(&repo, "bolt/x", &lib()));
    assert_eq!((v.kind, v.claimed), (Kind::Prerelease, true));
    assert_eq!(v.last.unwrap().name, "lib-v1.2.3");
    assert_eq!(v.since.len(), 3);

    // Another bolt cut from here counts its own.
    repo.touch("feat: another call", &["crates/lib"]);
    assert_eq!(claimed_on(&repo, "bolt/y"), "lib-v1.3.0-bolt.y.1");
}

/// A landing of a bolt that leaves the component's paths as the bolt's newest
/// version holds them makes none, though a prerelease of `main`'s at the same
/// number sorts after it.
#[test]
fn a_bolts_landing_that_leaves_the_paths_takes_no_version() {
    let fixture = Fixture::new();
    let (repo, _) = prereleased(&fixture);
    repo.touch("chore: lib's other build", &["crates/lib"]);
    let own = claimed_on(&repo, "bolt/x");
    assert_eq!(own, "lib-v1.2.4-bolt.x.1");
    let at = repo.head();
    repo.touch("docs: the site", &["site"]);
    let derived = at_head_of(&repo, "bolt/x", &lib());
    assert_eq!(unchanged(derived), (Some((own, at)), true));
}

/// At the commit of `main` that a bolt is cut from, `main`'s version is not the
/// bolt's to claim.
#[test]
fn a_bolt_at_mains_version_has_none_of_its_own() {
    let fixture = Fixture::new();
    let repo = released(&fixture);
    let at = repo.head();
    let derived = at_head_of(&repo, "bolt/x", &lib());
    let mains = Some(("lib-v1.2.3".to_string(), at));
    assert_eq!(unchanged(derived), (mains, false));
}

/// `main`'s newest release merged into a bolt gives the bolt's next version its
/// number.
#[test]
fn a_release_merged_into_a_bolt_moves_the_number_that_it_comes_before() {
    let fixture = Fixture::new();
    let repo = released(&fixture);
    repo.branch("bolt/x", None);
    repo.touch("feat: a call", &["crates/lib"]);
    assert_eq!(claimed_on(&repo, "bolt/x"), "lib-v1.3.0-bolt.x.1");
    repo.checkout("main");
    let release = repo.commit("feat: main's call", &[("crates/lib/mains", "a call")]);
    assert_eq!(claimed_on(&repo, "main"), "lib-v1.3.0");
    repo.checkout("bolt/x");
    let tree = repo.tree_merging(&release, &[]);
    repo.commit_tree("chore: take main", &tree, Some(&release));
    assert_eq!(claimed_on(&repo, "bolt/x"), "lib-v1.4.0-bolt.x.1");
}

/// Each bolt's version comes before every version of `main` of its number,
/// whatever word the version rule gives `main`'s prereleases, and after the
/// number below.
#[test]
fn a_bolts_version_sorts_before_each_of_mains_of_the_same_number() {
    let sorted = [
        "1.3.9",
        "1.4.0-bolt.x.2",
        "1.4.0-bolt.x.10",
        "1.4.0-0.1",
        "1.4.0-alpha.1",
        "1.4.0-pre.1",
        "1.4.0",
        "1.4.1-bolt.a.1",
    ];
    let parsed = sorted.map(|text| Version::parse(text).unwrap());
    for pair in parsed.windows(2) {
        let order = timber_core::check::by_precedence(&pair[0], &pair[1]);
        assert_eq!(order, std::cmp::Ordering::Less, "{pair:?}");
    }
}

/// Whatever a bolt published, `main` takes the next number: where the bolt's
/// merge holds the same files, and where the merge is the bolt's own commit.
#[test]
fn mains_next_version_is_free_whatever_a_bolt_published() {
    for own_commit in [false, true] {
        let fixture = Fixture::new();
        let repo = released(&fixture);
        repo.branch("bolt/x", None);
        let feat = repo.touch("feat: a call", &["crates/lib"]);
        assert_eq!(claimed_on(&repo, "bolt/x"), "lib-v1.3.0-bolt.x.1");
        if !own_commit {
            repo.checkout("main");
            let tree = repo.tree_merging(&feat, &[]);
            repo.commit_tree("chore: land bolt/x", &tree, Some(&feat));
        }
        let v = versioned(at_head(&repo, &lib()));
        assert_eq!((v.name.as_str(), v.kind), ("lib-v1.3.0", Kind::Release));
        assert!(!v.claimed);
        assert!(since(&v).contains(&feat));
        repo.tag(&v.name, &repo.head());

        // The bolt's version is the bolt's still, by the same commits.
        if own_commit {
            let bolts = versioned(at_head_of(&repo, "bolt/x", &lib()));
            assert_eq!(bolts.name, "lib-v1.3.0-bolt.x.1");
            assert_eq!(since(&bolts), [feat]);
        }
    }
}

/// A squash holds none of the bolt's commits, so the tag that the bolt's
/// version took is not in `main`'s history: `main` takes the number all the
/// same, by its own commit.
#[test]
fn mains_next_version_is_free_after_a_squash_of_a_bolt() {
    let fixture = Fixture::new();
    let repo = released(&fixture);
    repo.branch("bolt/x", None);
    let feat = repo.touch("feat: a call", &["crates/lib"]);
    assert_eq!(claimed_on(&repo, "bolt/x"), "lib-v1.3.0-bolt.x.1");
    repo.checkout("main");
    let tree = repo.tree_merging(&feat, &[]);
    let squash = repo.commit_tree("feat: a call, squashed", &tree, None);
    let v = versioned(at_head(&repo, &lib()));
    assert_eq!((v.name.as_str(), v.kind), ("lib-v1.3.0", Kind::Release));
    assert_eq!(since(&v), [squash]);

    // The bolt cut again from the squash's release comes after it.
    repo.tag(&v.name, &repo.head());
    repo.checkout("main");
    repo.branch("again", None);
    repo.touch("fix: a bug", &["crates/lib"]);
    assert_eq!(claimed_on(&repo, "bolt/x"), "lib-v1.3.1-bolt.x.1");
}

/// Two bolts whose names a version spells alike count on one count, since every
/// tag counts, so no version is ever both of theirs.
#[test]
fn two_bolts_of_one_spelling_never_share_a_version() {
    let fixture = Fixture::new();
    let repo = released(&fixture);
    repo.branch("bolt/a_b", None);
    repo.touch("fix: of the first", &["crates/lib"]);
    assert_eq!(claimed_on(&repo, "bolt/a_b"), "lib-v1.2.4-bolt.a-b.1");
    repo.checkout("main");
    repo.branch("bolt/a-b", None);
    repo.touch("fix: of the second", &["crates/lib"]);
    assert_eq!(claimed_on(&repo, "bolt/a-b"), "lib-v1.2.4-bolt.a-b.2");
    repo.checkout("bolt/a_b");
    repo.touch("fix: of the first again", &["crates/lib"]);
    assert_eq!(claimed_on(&repo, "bolt/a_b"), "lib-v1.2.4-bolt.a-b.3");
}

/// A release's plain number that a bolt's tag holds outside `main`'s history is
/// refused at every landing, until a merge takes that history in without its
/// files: the next version then comes after it.
#[test]
fn a_plain_number_that_a_bolt_took_is_passed_once_main_holds_its_tag() {
    let fixture = Fixture::new();
    let repo = released(&fixture);
    repo.branch("bolt/x", None);
    let bolts = repo.touch("feat: of the bolt", &["crates/lib"]);
    repo.tag("lib-v1.3.0", &bolts);
    repo.checkout("main");
    let feat = repo.touch("feat: of main", &["crates/lib"]);
    let v = versioned(at_head(&repo, &lib()));
    let refused = timber_core::claim(&repo.history(), &landed(&feat), &v);
    let Err(timber_seams::SeamError::Refused(not)) = refused else {
        panic!("answered {refused:?}")
    };
    let held = timber_seams::Why::NameHeld {
        name: "lib-v1.3.0".into(),
        revision: feat,
        other: bolts.clone(),
    };
    assert_eq!(not.why, held);

    // As `git merge -s ours lib-v1.3.0`.
    let tree = repo.tree_with(&[]);
    repo.commit_tree("chore: take the tag's history in", &tree, Some(&bolts));
    assert_eq!(repo.tag_at("lib-v1.3.0").as_deref(), Some(bolts.as_str()));
    let v = versioned(at_head(&repo, &lib()));
    assert_eq!(v.name, "lib-v1.4.0");
    timber_core::claim(&repo.history(), &landed(&repo.head()), &v).unwrap();
}

/// A bolt dropped and cut again by the same name takes no name that its tags
/// hold, though its history reaches none of them.
#[test]
fn a_bolt_cut_again_counts_on_from_the_tags_that_stay() {
    let fixture = Fixture::new();
    let repo = released(&fixture);
    for (branch, name) in [
        ("one", "lib-v1.2.4-bolt.x.1"),
        ("two", "lib-v1.2.4-bolt.x.2"),
    ] {
        repo.checkout("main");
        repo.branch(branch, None);
        repo.touch(&format!("fix: {branch}"), &["crates/lib"]);
        assert_eq!(claimed_on(&repo, "bolt/x"), name);
    }
}

/// A branch's name is spelled as a version can hold it, and a branch under no
/// `bolt/` by its whole name.
#[test]
fn a_branchs_name_is_spelled_as_a_version_holds_it() {
    let fixture = Fixture::new();
    let repo = released(&fixture);
    repo.touch("fix: a bug", &["crates/lib"]);
    for (branch, spelled) in [
        ("bolt/reads-its-store", "reads-its-store"),
        ("bolt/a_b/c", "a-b-c"),
        ("bolt/v1.02", "v1.2"),
        ("bolt/007", "7"),
        ("release/2", "release-2"),
    ] {
        let v = versioned(at_head_of(&repo, branch, &lib()));
        assert_eq!(v.name, format!("lib-v1.2.4-bolt.{spelled}.1"), "{branch}");
    }
}

/// A commit's subject, by what the rule reads of it.
#[derive(Clone, Copy, Debug)]
enum Subject {
    Feature,
    Fix,
    Breaking,
    Housekeeping,
    Unconventional,
}

impl Subject {
    fn spelled(self, n: usize) -> String {
        match self {
            Subject::Feature => format!("feat(lib): change {n}"),
            Subject::Fix => format!("fix: change {n}"),
            Subject::Breaking => format!("refactor!: change {n}"),
            Subject::Housekeeping => format!("chore: change {n}"),
            Subject::Unconventional => format!("change {n}, not conventional"),
        }
    }

    fn releases(self) -> bool {
        matches!(self, Subject::Feature | Subject::Fix | Subject::Breaking)
    }
}

/// A tag a step puts on its commit: a release or a prerelease of `lib`,
/// or another component's, which `lib` never reads.
#[derive(Clone, Debug)]
enum Tagged {
    Lib(Version),
    Other(String),
}

/// One commit of a generated history: its subject, whether it touches
/// `lib`'s paths or another place, and the tag put on it.
#[derive(Clone, Debug)]
struct Step {
    subject: Subject,
    lib: bool,
    tag: Option<Tagged>,
}

fn subject() -> impl Strategy<Value = Subject> {
    prop_oneof![
        Just(Subject::Feature),
        Just(Subject::Fix),
        Just(Subject::Breaking),
        Just(Subject::Housekeeping),
        Just(Subject::Unconventional),
    ]
}

fn version() -> impl Strategy<Value = Version> {
    (0..3u64, 0..12u64, 0..3u64, prop::option::of(1..4u64)).prop_map(
        |(major, minor, patch, pre)| {
            let mut v = Version::new(major, minor, patch);
            if let Some(pre) = pre {
                v.pre = semver::Prerelease::new(&format!("pre.{pre}")).unwrap();
            }
            v
        },
    )
}

fn tagged() -> impl Strategy<Value = Option<Tagged>> {
    prop_oneof![
        3 => Just(None),
        2 => version().prop_map(|v| Some(Tagged::Lib(v))),
        1 => (prop_oneof![Just("web-v"), Just("v")], version())
            .prop_map(|(prefix, v)| Some(Tagged::Other(format!("{prefix}{v}")))),
    ]
}

fn step() -> impl Strategy<Value = Step> {
    (subject(), any::<bool>(), tagged()).prop_map(|(subject, lib, tag)| Step { subject, lib, tag })
}

/// What the rule gives `lib` at a revision, read from the steps alone.
#[derive(Debug)]
struct Expected {
    /// The version, none where the component gets no new one.
    version: Option<(Version, Kind)>,
    /// The last release tag's name.
    last: Option<String>,
    /// Where the component gets no new version, the tag whose revision
    /// the head leaves its paths as: the last release where no commit
    /// since it touched them, else the newest tag below the head.
    unchanged_since: Option<String>,
    /// Whether a commit since the last release touched `lib`'s paths.
    touched: bool,
    /// The revisions of the commits the version is derived from.
    since: Vec<Revision>,
    /// Whether a tag of `lib` at the revision gives the version.
    claimed: bool,
}

/// What the rule derives for `lib` at the head of `steps`, by reading the
/// steps alone: the highest release tag below the head is the last
/// release, and the commits since it under `lib`'s paths are what the
/// version is derived from; a tag of `lib` at the head is the version
/// itself, a release over a prerelease; else no such commit is no
/// version, nor is a head with no commit under `lib`'s paths since the
/// highest tag below it, a release or a prerelease, whose revision then
/// holds them as the head does; else a feature, a fix or a breaking
/// change bumps the last release (or takes the initial version), a
/// breaking change the minor version while the major is 0, and anything
/// else is a prerelease of the next patch numbered by how many commits
/// there are.
fn expected(
    steps: &[Step],
    revisions: &[Revision],
    tags: &[(String, Version, usize)],
    rule: &VersionRule,
) -> Expected {
    let head = steps.len();
    let highest = |tags: &mut dyn Iterator<Item = &(String, Version, usize)>| {
        tags.max_by(|a, b| a.1.cmp_precedence(&b.1)).cloned()
    };
    let last = highest(&mut tags.iter().filter(|t| t.2 < head && t.1.pre.is_empty()));
    let from = last.as_ref().map_or(1, |t| t.2 + 1);
    let since: Vec<usize> = (from..=head).filter(|i| steps[*i - 1].lib).collect();
    let subjects: Vec<Subject> = since.iter().map(|i| steps[*i - 1].subject).collect();
    let here = || tags.iter().filter(|t| t.2 == head);
    let held = highest(&mut here().filter(|t| t.1.pre.is_empty())).or(highest(&mut here()));
    let newest = highest(&mut tags.iter().filter(|t| t.2 < head));
    let same_as_newest = newest
        .as_ref()
        .filter(|t| !(t.2 + 1..=head).any(|i| steps[i - 1].lib));

    let version = match (&held, &last) {
        (Some((_, v, _)), _) if v.pre.is_empty() => Some((v.clone(), Kind::Release)),
        (Some((_, v, _)), _) => Some((v.clone(), Kind::Prerelease)),
        _ if subjects.is_empty() || same_as_newest.is_some() => None,
        (None, None) if subjects.iter().any(|s| s.releases()) => {
            Some((rule.initial.clone(), Kind::Release))
        }
        (None, Some((_, l, _))) if subjects.iter().any(|s| s.releases()) => {
            let breaking = subjects.iter().any(|s| matches!(s, Subject::Breaking));
            let bumped = if breaking && l.major > 0 {
                Version::new(l.major + 1, 0, 0)
            } else if breaking || subjects.iter().any(|s| matches!(s, Subject::Feature)) {
                Version::new(l.major, l.minor + 1, 0)
            } else {
                Version::new(l.major, l.minor, l.patch + 1)
            };
            Some((bumped, Kind::Release))
        }
        (None, last) => {
            let mut next = match last {
                Some((_, l, _)) => Version::new(l.major, l.minor, l.patch + 1),
                None => rule.initial.clone(),
            };
            let pre = format!("{}.{}", rule.prerelease, since.len());
            next.pre = semver::Prerelease::new(&pre).unwrap();
            Some((next, Kind::Prerelease))
        }
    };
    let unchanged_since = match (&version, subjects.is_empty()) {
        (Some(_), _) => None,
        (None, true) => last.as_ref().map(|t| t.0.clone()),
        (None, false) => same_as_newest.map(|t| t.0.clone()),
    };
    Expected {
        version,
        unchanged_since,
        touched: !subjects.is_empty(),
        last: last.map(|t| t.0),
        since: since.iter().map(|i| revisions[*i].clone()).collect(),
        claimed: held.is_some(),
    }
}

/// A commit on `repo`'s `main` with `message` changing one file under
/// `place`, written straight into the object store with no working tree
/// or index, so a case makes its history in a few milliseconds; its
/// revision.
fn quick_commit(repo: &git2::Repository, message: &str, place: &str) -> Revision {
    let parent = repo.head().ok().map(|h| h.peel_to_commit().unwrap());
    let base = match &parent {
        Some(p) => p.tree().unwrap(),
        None => repo
            .find_tree(repo.treebuilder(None).unwrap().write().unwrap())
            .unwrap(),
    };
    let blob = repo.blob(message.as_bytes()).unwrap();
    let tree = git2::build::TreeUpdateBuilder::new()
        .upsert(format!("{place}/touched"), blob, git2::FileMode::Blob)
        .create_updated(repo, &base)
        .unwrap();
    let tree = repo.find_tree(tree).unwrap();
    let parents: Vec<&git2::Commit> = parent.iter().collect();
    let sig = author();
    let made = repo
        .commit(
            Some("HEAD"),
            &sig,
            &sig,
            &format!("{message}\n"),
            &tree,
            &parents,
        )
        .unwrap();
    Revision::new(made.to_string())
}

/// `steps` made as a repository of `fixture`, after one commit outside
/// `lib`'s paths: each commit's revision, and each tag of `lib` with the
/// place of its commit among them.
fn made(fixture: &Fixture, steps: &[Step]) -> (Repo, Vec<Revision>, Vec<(String, Version, usize)>) {
    let repo = fixture.repo("repo");
    let git = git2::Repository::open(&repo.path).unwrap();
    let mut revisions = vec![quick_commit(&git, "chore: start", "site")];
    let mut tags: Vec<(String, Version, usize)> = Vec::new();
    let mut names = std::collections::BTreeSet::new();
    for (i, step) in steps.iter().enumerate() {
        let place = if step.lib { "crates/lib" } else { "site" };
        let rev = quick_commit(&git, &step.subject.spelled(i), place);
        let name = match &step.tag {
            Some(Tagged::Lib(v)) => Some(format!("lib-v{v}")),
            Some(Tagged::Other(name)) => Some(name.clone()),
            None => None,
        };
        if let Some(name) = name.filter(|n| names.insert(n.clone())) {
            let at = git
                .find_object(rev.as_str().parse().unwrap(), None)
                .unwrap();
            git.tag_lightweight(&name, &at, false).unwrap();
            if let Some(Tagged::Lib(v)) = &step.tag {
                tags.push((name, v.clone(), i + 1));
            }
        }
        revisions.push(rev);
    }
    (repo, revisions, tags)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(16))]

    /// A version is a function of the landed history under the authors'
    /// rule: for every history of conventional and other commits, some
    /// under the component's paths, and tags of it and of others in any
    /// order of versions, the rule derives, at each revision of the
    /// history, the version, the last release and the commits since it as
    /// read from the history, and the same again for the same history
    /// (the-version-is-derived-from-history-after-the-landing,
    /// a-version-is-derived-for-one-declared-component). Each case makes a
    /// repository on disk, where git-cliff caches each commit's changed
    /// files, so the cases are 16 and each checks every revision of its
    /// history.
    #[test]
    fn the_version_is_the_rule_over_the_history_and_the_same_for_the_same(
        steps in prop::collection::vec(step(), 0..8),
        initial in (0..2u64, 0..3u64).prop_map(|(major, minor)| Version::new(major, minor, 0)),
    ) {
        let fixture = Fixture::new();
        let (repo, revisions, tags) = made(&fixture, &steps);
        let rule = VersionRule { initial, ..VersionRule::default() };
        let history = repo.history();

        for head in 0..=steps.len() {
            let at = landed(&revisions[head]);
            let derived = derive(&history, &at, &VersionsOf::Default, &rule, &lib()).unwrap();
            prop_assert_eq!(&derive(&history, &at, &VersionsOf::Default, &rule, &lib()).unwrap(), &derived);

            let reached: Vec<_> = tags.iter().filter(|t| t.2 <= head).cloned().collect();
            let rule_gives = expected(&steps[..head], &revisions[..=head], &reached, &rule);
            match (derived, rule_gives.version) {
                (Derived::Unchanged { component, last, touched }, None) => {
                    prop_assert_eq!(component.as_str(), "lib");
                    prop_assert_eq!(last.map(|t| t.name), rule_gives.unchanged_since);
                    prop_assert_eq!(touched, rule_gives.touched);
                }
                (Derived::Versioned(v), Some((version, kind))) => {
                    prop_assert_eq!(v.component.as_str(), "lib");
                    prop_assert_eq!(v.version.as_str(), version.to_string());
                    prop_assert_eq!(&v.name, &format!("lib-v{version}"));
                    prop_assert_eq!(v.kind, kind);
                    prop_assert_eq!(v.last.map(|t| t.name), rule_gives.last);
                    prop_assert_eq!(v.claimed, rule_gives.claimed);
                    // Every commit of the fixture carries one moment, so
                    // the history orders them by nothing a case can
                    // foresee: the set is the rule's.
                    let mut since: Vec<Revision> =
                        v.since.iter().map(|c| c.revision.clone()).collect();
                    since.sort();
                    let mut rule_since = rule_gives.since;
                    rule_since.sort();
                    prop_assert_eq!(since, rule_since);
                }
                (derived, version) => {
                    prop_assert!(
                        false,
                        "at {} derived {:?} where the rule gives {:?}",
                        head,
                        derived,
                        version
                    );
                }
            }
        }
    }

    /// A version says that it breaks something exactly where a commit it
    /// is derived from is a breaking change, at each revision of every
    /// history and whatever part of the number changed; and a version whose
    /// number no tag gave is a prerelease only where it says no
    /// (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
    #[test]
    fn breaking_is_said_where_a_commit_of_the_version_breaks(
        steps in prop::collection::vec(step(), 0..8),
    ) {
        let fixture = Fixture::new();
        let (repo, revisions, _) = made(&fixture, &steps);
        let history = repo.history();
        for at in &revisions {
            let derived = derive(
                &history,
                &landed(at),
                &VersionsOf::Default,
                &VersionRule::default(),
                &lib(),
            ).unwrap();
            let Derived::Versioned(v) = derived else { continue };
            let breaks = v.since.iter().any(|commit| {
                let of = revisions.iter().position(|r| *r == commit.revision).unwrap();
                // The first commit is no step.
                of > 0 && matches!(steps[of - 1].subject, Subject::Breaking)
            });
            prop_assert_eq!(v.breaking(), breaks, "{} from {:?}", v.name, v.since);
            if v.kind == Kind::Prerelease && !v.claimed {
                prop_assert!(!v.breaking());
            }
        }
    }
}
