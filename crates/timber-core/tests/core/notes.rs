//! A version's notes rendered from the commits it is derived from, by the
//! rule's own tool under the repository's own template for it, the same
//! bytes on every host
//! (a-versions-notes-are-rendered-by-the-version-rules-tool). The notes
//! under git-cliff's own default, where the repository keeps no template,
//! are the conformance suite's publish scenario S1.

use std::fs;

use crate::common::{landed, Fixture, Repo, CLIFF_TOML};
use crate::world::{self, World};
use timber_core::{derive, noted_of, notes, rebuild, Derived, RebuildAsk, Versioned, VersionsOf};
use timber_fakes::PolicyOp;
use timber_seams::{Component, ComponentName, DriveStore as _, Revision, SeamError};

fn lib() -> Component {
    Component {
        name: ComponentName::new("lib"),
        outputs: vec![],
        paths: vec!["crates/lib/**".into()],
        prefix: "v".into(),
    }
}

fn versioned(repo: &Repo) -> Versioned {
    match derive(
        &repo.history(),
        &landed(&repo.head()),
        &VersionsOf::Default,
        &timber_seams::VersionRule::default(),
        &lib(),
    )
    .unwrap()
    {
        Derived::Versioned(v) => v,
        Derived::Unchanged { .. } => panic!("lib was not versioned"),
    }
}

/// The notes of `v` at `repo`'s head, rendered as a publish renders them.
fn notes_of(repo: &Repo, v: &Versioned) -> String {
    rendered(repo, v).unwrap()
}

fn rendered(repo: &Repo, v: &Versioned) -> Result<String, SeamError> {
    notes::render(
        &repo.history(),
        &v.component,
        &v.version,
        &v.name,
        &repo.head(),
        &noted_of(v),
    )
    .map(|r| r.text)
}

fn short(revision: &Revision) -> &str {
    &revision.as_str()[..7]
}

/// A repository holding its own `cliff.toml`.
fn templated(fixture: &Fixture) -> Repo {
    let repo = fixture.repo("repo");
    repo.commit("chore: the notes' template", &[("cliff.toml", CLIFF_TOML)]);
    repo
}

/// A repository holding its own `cliff.toml`, whose `lib` was released
/// at `v1.2.3`.
fn released(fixture: &Fixture) -> Repo {
    let repo = templated(fixture);
    let rev = repo.touch("feat: lib", &["crates/lib"]);
    repo.tag("v1.2.3", &rev);
    repo
}

// Requirement: The notes are rendered from the commits the version is
// derived from

#[test]
fn a_feature_a_fix_a_breaking_change_and_a_plain_commit_render_under_the_repositorys_template() {
    let fixture = Fixture::new();
    let repo = released(&fixture);
    let feat = repo.touch("feat(api): a new call", &["crates/lib"]);
    let plain = repo.touch("Tidy the library", &["crates/lib"]);
    let fix = repo.touch("fix: a bug", &["crates/lib"]);
    let breaking = repo.touch("refactor!: drop the old call", &["crates/lib"]);
    let v = versioned(&repo);
    assert_eq!(v.version.as_str(), "2.0.0");

    // The template is handed the tag, the last release tag, and each
    // commit oldest first with its author, as git-cliff hands them.
    let expected = format!(
        "## v2.0.0\n\
         \n\
         Since v1.2.3.\n\
         \n\
         ### Features\n\
         \n\
         - a new call ({feat}) by A. Uthor\n\
         \n\
         ### Fixes\n\
         \n\
         - a bug ({fix}) by A. Uthor\n\
         \n\
         ### Other\n\
         \n\
         - Tidy the library ({plain}) by A. Uthor\n\
         - drop the old call (breaking) ({breaking}) by A. Uthor\n",
        feat = short(&feat),
        fix = short(&fix),
        breaking = short(&breaking),
        plain = short(&plain),
    );
    assert_eq!(notes_of(&repo, &v), expected);
}

// Requirement: The notes render under the repository's own template, and
// timber imposes none

#[test]
fn a_template_under_git_cliffs_other_names_is_the_repositorys_own() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit(
        "chore: the notes' template",
        &[(".config/cliff.toml", CLIFF_TOML)],
    );
    let feat = repo.touch("feat: lib", &["crates/lib"]);
    let v = versioned(&repo);
    assert_eq!(
        notes_of(&repo, &v),
        format!(
            "## v0.1.0\n\n### Features\n\n- lib ({}) by A. Uthor\n",
            short(&feat)
        )
    );
}

#[test]
fn the_template_is_the_one_the_versions_revision_holds_never_the_checkouts() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.touch("feat: lib", &["crates/lib"]);
    let v = versioned(&repo);
    let given = notes_of(&repo, &v);

    // A template in the working tree alone is no template of the revision.
    fs::write(repo.path.join("cliff.toml"), CLIFF_TOML).unwrap();
    assert_eq!(notes_of(&repo, &v), given);
    assert!(given.starts_with("## [0.1.0] - "), "{given}");

    // A template committed after the revision is not the revision's.
    let at = repo.head();
    repo.commit("chore: the notes' template", &[("cliff.toml", CLIFF_TOML)]);
    let later = notes::render(
        &repo.history(),
        &v.component,
        &v.version,
        &v.name,
        &at,
        &noted_of(&v),
    )
    .unwrap();
    assert_eq!(later.text, given);
}

/// A template that cannot be used renders no notes: one that does not
/// parse is unreadable naming the file at the revision, and one git-cliff
/// cannot render is unreadable naming the notes.
#[test]
fn a_template_that_cannot_be_used_is_unreadable_naming_where_it_failed() {
    for (template, what) in [
        ("[changelog\nbody = 1", None),
        (
            "[changelog]\nbody = \"{{ version \"\n",
            Some("the notes of lib 0.1.0"),
        ),
    ] {
        let fixture = Fixture::new();
        let repo = fixture.repo("repo");
        repo.commit("chore: the notes' template", &[("cliff.toml", template)]);
        repo.touch("feat: lib", &["crates/lib"]);
        let v = versioned(&repo);
        let Err(SeamError::Unreadable(u)) = rendered(&repo, &v) else {
            panic!("the template {template:?} rendered notes")
        };
        let what = what.map_or_else(|| format!("cliff.toml at {}", repo.head()), String::from);
        assert_eq!(u.what, what, "{template:?}");
        assert!(u.said.is_some(), "{u:?}");
    }
}

// Requirement: The same commits render the same notes

#[test]
fn two_clones_at_different_paths_render_the_same_bytes_dated_by_their_history_alone() {
    let fixture = Fixture::new();
    let shared = fixture.bare("shared.git");
    let first = fixture.clone_of(&shared, "first");
    let rev = first.touch("feat: lib", &["crates/lib"]);
    first.tag("v1.2.3", &rev);
    first.touch("feat: a new call", &["crates/lib"]);
    first.touch("fix!: a bug that breaks", &["crates/lib"]);
    first.push(&["refs/heads/main", "refs/tags/v1.2.3"]);

    // git-cliff's default prints the release's day, the tagged revision's,
    // and never the day it renders: every commit is of 2026-01-01.
    let here = notes_of(&first, &versioned(&first));
    let second = fixture.clone_of(&shared, "elsewhere/second");
    let there = notes_of(&second, &versioned(&second));
    assert_eq!(here.as_bytes(), there.as_bytes());
    assert!(here.contains(&first.day(&rev)), "{here}");
}

// Requirement: A publish's declarations are read at the judging revision

/// A version whose landing also moved its component's paths, rebuilt: its
/// commits are derived again under the declarations its publish read, those
/// at the judging revision, and are the ones it was published with
/// (the-policy-is-read-from-a-landed-revision).
#[test]
fn notes_derived_again_read_the_declarations_at_the_judging_revision() {
    let world = World::new();
    let mut moved = world::two_components();
    moved.components[0].paths = vec!["elsewhere/**".into()];
    world.fakes.policy.declares_at_revision(&world.head, moved);
    world
        .fakes
        .landing
        .land_judged(&world.main, &world.head, &world.start);
    world.publish_one(&world.ask_for("lib")).unwrap();
    let published = world.fakes.drive_store.published(None).unwrap();
    assert!(published[0].notes.is_some(), "{published:?}");

    world.fakes.drive_store.deleted();
    let before = world.fakes.policy.calls().len();
    let rebuilt = rebuild(
        &world.fakes.seams(),
        &world.history(),
        &RebuildAsk {
            branch: world.main.clone(),
            revision: world.head.clone(),
            store: world::store(),
        },
    )
    .unwrap();
    let entries: Vec<_> = rebuilt
        .entries
        .into_iter()
        .map(|(entry, _)| entry)
        .collect();
    assert_eq!(entries, published);
    let asked: Vec<_> = world.fakes.policy.calls()[before..]
        .iter()
        .filter(|c| c.op == PolicyOp::Declarations)
        .map(|c| c.given["revision"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(asked, [world.head.as_str(), world.start.as_str()]);
}
