//! The shared history's contract: one walk over a shared history and two
//! clones of it, which every way the core reaches a shared history
//! answers as the git command does. The fake answers it in the suite's
//! own tests and the git command in the command line's `end_to_end`, so
//! the fake is proved by the walk alone and a unit test can trust it
//! (a-fake-is-proved-by-its-seams-suite-alone).

use timber_core::ROOT_REF;
use timber_seams::{SeamError, SeamResult, SharedHistory};

use crate::fixture::Fixture;

/// What the git command answers each step of [`reached_as`], its
/// revisions by name and a refusal by git's reason alone: tags pushed,
/// again, and refused; an annotated tag listed with its commit; the
/// record's ref pushed, moved forward, refused, fetched and refused again;
/// and what neither holds.
pub const AS_GIT_ANSWERS: &[&str] = &[
    "Held",
    "Held",
    "Held",
    "rejected (already exists)",
    r#"[("refs/tags/v1.0.0", "one"), ("refs/tags/v1.1.0^{}", "one")]"#,
    "Held",
    "Held",
    "rejected (fetch first)",
    "()",
    "rejected (non-fast-forward)",
    r#"[("refs/timber/root", "three")]"#,
    "fetched true, no ref true",
    "unreadable",
    "unreadable",
];

/// That `shared` answers each step of [`reached_as`] as the git command
/// does, [`AS_GIT_ANSWERS`].
pub fn answers_as_git(shared: &dyn SharedHistory) {
    let said = reached_as(shared);
    assert_eq!(said, AS_GIT_ANSWERS, "{said:#?}");
}

/// What `answer` came to, its revisions named by `names` and a refusal by
/// git's reason alone, so two ways of reaching a history compare.
fn told<T: std::fmt::Debug>(answer: SeamResult<T>, names: &[(String, &str)]) -> String {
    let mut text = match answer {
        Ok(value) => format!("{value:?}"),
        Err(SeamError::Unreadable(_)) => "unreadable".into(),
        Err(other) => format!("{other:?}"),
    };
    if let Some(at) = text.find("[rejected] (") {
        let reason = &text[at..];
        let end = reason.find(')').expect("a reason ends");
        text = format!("rejected {}", &reason["[rejected] ".len()..=end]);
    }
    for (id, name) in names {
        text = text.replace(id.as_str(), name);
    }
    text
}

/// One shared history and two clones of it, reached as `shared`, each
/// step's answer as [`told`] words it.
pub fn reached_as(shared: &dyn SharedHistory) -> Vec<String> {
    let fixture = Fixture::new();
    let first = &fixture.repo;
    let second = fixture.clone_again();
    let one = first.commit(&[("a", "1")], "feat: one");
    first.tag("v1.0.0", &one);
    first.annotated("v1.1.0", &one);
    let two = second.commit(&[("b", "2")], "feat: two");
    second.tag("v1.0.0", &two);
    let three = first.commit(&[("a", "3")], "feat: three");
    let names = [
        (one.as_str().to_string(), "one"),
        (two.as_str().to_string(), "two"),
        (three.as_str().to_string(), "three"),
    ];
    let w = "the test's read";
    let (a, b) = (&first.path, &second.path);
    let tag = |name: &str| format!("refs/tags/{name}");
    let mut said = vec![
        told(
            shared.push(a, "origin", &tag("v1.0.0"), &tag("v1.0.0"), w),
            &names,
        ),
        told(
            shared.push(a, "origin", &tag("v1.0.0"), &tag("v1.0.0"), w),
            &names,
        ),
        told(
            shared.push(a, "origin", &tag("v1.1.0"), &tag("v1.1.0"), w),
            &names,
        ),
        told(
            shared.push(b, "origin", &tag("v1.0.0"), &tag("v1.0.0"), w),
            &names,
        ),
    ];
    let listed = shared.list(a, "origin", "refs/tags/v*", w).map(|refs| {
        refs.into_iter()
            .filter(|(name, _)| !name.starts_with("refs/tags/v1.1.0") || name.ends_with("^{}"))
            .collect::<Vec<_>>()
    });
    said.push(told(listed, &names));
    said.push(told(
        shared.push(a, "origin", one.as_str(), ROOT_REF, w),
        &names,
    ));
    said.push(told(
        shared.push(a, "origin", three.as_str(), ROOT_REF, w),
        &names,
    ));
    said.push(told(
        shared.push(b, "origin", two.as_str(), ROOT_REF, w),
        &names,
    ));
    said.push(told(shared.fetch(b, "origin", ROOT_REF, w), &names));
    said.push(told(
        shared.push(b, "origin", two.as_str(), ROOT_REF, w),
        &names,
    ));
    said.push(told(shared.list(b, "origin", ROOT_REF, w), &names));
    said.push(format!(
        "fetched {}, no ref {}",
        second.holds(&three),
        second.at(ROOT_REF).is_none()
    ));
    said.push(told(
        shared.fetch(b, "origin", "refs/timber/none", w),
        &names,
    ));
    said.push(told(shared.list(b, "nowhere", ROOT_REF, w), &names));
    said
}
