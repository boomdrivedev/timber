//! A version's name claimed as a tag: in the local history alone where
//! the branch shares none, refused where the local history holds it at
//! another revision, and unreadable, never refused, where the shared
//! history is gone. A name claimed in both histories, claimed again and
//! held in the shared history at another revision are the conformance
//! suite's publish and version scenarios.

use std::fs;

use crate::common::{landed, Fixture, Repo};
use timber_core::{claim, derive, Claimed, Derived, Versioned, VersionsOf};
use timber_seams::{Component, ComponentName, Revision, SeamError, Why};

fn lib() -> Component {
    Component {
        name: ComponentName::new("lib"),
        outputs: vec![],
        paths: vec!["crates/lib/**".into()],
        prefix: "lib-v".into(),
    }
}

fn derived(repo: &Repo, rev: &Revision) -> Versioned {
    match derive(
        &repo.history(),
        &landed(rev),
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

fn claimed(repo: &Repo, rev: &Revision) -> Result<Claimed, SeamError> {
    claim(&repo.history(), &landed(rev), &derived(repo, rev))
}

/// A shared history holding `lib` released at 1.2.3, and a clone of it.
fn publisher(fixture: &Fixture) -> (Repo, Repo) {
    let shared = fixture.bare("shared.git");
    let first = fixture.clone_of(&shared, "first");
    let base = first.touch("feat: lib", &["crates/lib"]);
    first.tag("lib-v1.2.3", &base);
    first.push(&["refs/heads/main", "refs/tags/lib-v1.2.3"]);
    (shared, first)
}

fn refs(repo: &Repo) -> Vec<(String, String)> {
    repo.refs()
}

#[test]
fn a_branch_with_no_remote_claims_in_its_own_history_alone() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let rev = repo.touch("feat: lib", &["crates/lib"]);
    let claimed = claimed(&repo, &rev).unwrap();
    assert_eq!(claimed.shared, None);
    assert_eq!(claimed.name, "lib-v0.1.0");
    assert_eq!(repo.tag_at("lib-v0.1.0").as_deref(), Some(rev.as_str()));
}

#[test]
fn a_name_the_local_history_holds_at_another_revision_is_refused_before_any_push() {
    let fixture = Fixture::new();
    let (shared, first) = publisher(&fixture);
    let other = first.touch("fix: lib", &["crates/lib"]);
    let rev = first.touch("fix: lib again", &["crates/lib"]);
    let v = derived(&first, &rev);
    first.tag(&v.name, &other);
    let before = refs(&shared);

    let Err(SeamError::Refused(r)) = claim(&first.history(), &landed(&rev), &v) else {
        panic!("a name the local history holds elsewhere was claimed")
    };
    assert_eq!(
        r.why,
        Why::NameHeld {
            name: v.name.clone(),
            revision: rev,
            other: other.clone(),
        }
    );
    assert_eq!(r.source.profile, "git, local");
    assert_eq!(refs(&shared), before);
    assert_eq!(first.tag_at(&v.name).as_deref(), Some(other.as_str()));
}

#[test]
fn a_shared_history_that_is_gone_is_unreadable_never_refused() {
    let fixture = Fixture::new();
    let (shared, first) = publisher(&fixture);
    let rev = first.touch("fix: lib", &["crates/lib"]);
    let v = derived(&first, &rev);
    fs::remove_dir_all(&shared.path).unwrap();

    let Err(SeamError::Unreadable(u)) = claim(&first.history(), &landed(&rev), &v) else {
        panic!("a claim with the shared history gone was not unreadable")
    };
    assert_eq!(u.source.profile, "git, origin");
    let said = u.said.unwrap();
    assert!(said.contains(&shared.path.display().to_string()), "{said}");
}
